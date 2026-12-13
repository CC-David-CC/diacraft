//! What a PDF makes of a blur and of a masked layer (the owner's ruling (a)). PDF has soft masks and no blur.
//!
//! * **A masked layer** (a glow, soft edges, a reflection's fade, an inner shadow) is its content, written as the page is, under a soft mask
//!   of luminance made of its mask's steps: white where the content shows. A fade by a gradient is an axial shading of greys.
//! * **A blur** is a picture at [`PIXELS_PER_POINT`] (300 dots to the inch of paper), made by the canvas's own rasteriser from the steps
//!   inside it and cut to where they can ink. Where they are all of one colour (a shadow, a glow) the picture is a grey one of their cover,
//!   the soft mask that colour is painted through; where the blur is the whole of a layer's mask (soft edges, an inner shadow) it is that
//!   mask's grey; where there are more colours (a blurred reflection) it is a picture of them with a soft mask of its own.
//! * Everything else stays vector.
//!
//! **Bounds.** The walk counts what these pictures hold against the frame's soft pixels before it asks for them
//! ([`diacraft_render::Target::layer_pixels`], [`diacraft_render::Target::blur_layer_pixels`]) and narrows a blur that would reach past 320
//! of them. A print counts a byte for each eight bytes of a picture's samples against its budget: a picture of a blur is smooth and is
//! written compressed.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use craft_pdf::write::backend as krilla;
use diacraft_color::Rgba;
use diacraft_render::export::ExportError;
use diacraft_render::limits::{MAX_BLUR_PIXELS_PER_FRAME, MAX_VIEW_SIDE};
use diacraft_render::{Gradient, GradientStop, Layer, Node, Op, Paint, Target as _, blurred_pixels, ink_bounds};
use krilla::geom::{PathBuilder, Size};
use krilla::image::{BitsPerComponent, CustomImage, Image, ImageColorspace};
use krilla::mask::{Mask, MaskType};
use krilla::num::NormalizedF32;
use krilla::paint::{Fill, FillRule};
use krilla::stream::Stream;
use kurbo::{Affine, Rect};

use super::{BYTES_PER_PAINT, PdfTarget, in_range, rgb_of, unit, xf};

/// The samples of a picture of a blur to a point, along each side: 300 to the inch of the paper the page is printed on.
pub(super) const PIXELS_PER_POINT: f64 = 300.0 / 72.0;

/// The deepest steps may be nested: the walk nests a handful (a blur, a layer, a transform, a layer, a blur).
const MAX_DEPTH: usize = 32;

/// How many bytes of a picture's samples a print counts as one of its bytes.
const SAMPLE_BYTES_PER_PRINT_BYTE: u64 = 8;

/// Where the steps being written are.
#[derive(Clone, Copy, Default)]
struct Within {
    /// The box of the innermost layer, in points: nothing shows past it.
    area: Option<Rect>,
    /// Inside a soft mask's own content: the grey it is composited over.
    backdrop: Option<u8>,
    /// Inside a mask: whether each list of steps from the mask down to here holds one step, so nothing of the mask lies under or over it.
    whole: bool,
}

/// The picture to be made of a blur.
struct Shot {
    /// Paper inches to the picture's samples.
    from_paper: Affine,
    /// Where it lies, in points.
    place: Rect,
    width: u16,
    height: u16,
}

impl Shot {
    fn samples(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// A picture of samples: grey or RGB, with or without a soft mask of its own.
#[derive(Clone, Hash)]
struct Samples {
    width: u32,
    height: u32,
    grey: bool,
    color: Arc<Vec<u8>>,
    alpha: Option<Arc<Vec<u8>>>,
}

impl CustomImage for Samples {
    fn color_channel(&self) -> &[u8] {
        &self.color
    }

    fn alpha_channel(&self) -> Option<&[u8]> {
        self.alpha.as_ref().map(|a| a.as_slice())
    }

    fn bits_per_component(&self) -> BitsPerComponent {
        BitsPerComponent::Eight
    }

    fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn icc_profile(&self) -> Option<&[u8]> {
        None
    }

    fn color_space(&self) -> ImageColorspace {
        if self.grey { ImageColorspace::Luma } else { ImageColorspace::Rgb }
    }
}

/// `grey` of alpha `a` (premultiplied by it) over the grey `under`.
fn over(grey: u8, a: u8, under: u8) -> u8 {
    // At most 255: the premultiplied grey is no more than `a`, and the rest no more than 255 - a.
    let rest = (u16::from(under) * u16::from(255 - a) + 127) / 255;
    u8::try_from(u16::from(grey) + rest).unwrap_or(u8::MAX)
}

/// The paint as a soft mask's content takes it: a gradient that is all of the mask (a reflection's fade) in opaque greys of what it covers
/// over `backdrop`, so that the mask is one axial shading and needs no mask of its own. Any other paint is as it is.
fn for_mask(paint: &Paint, backdrop: Option<u8>) -> Cow<'_, Paint> {
    let (Paint::Gradient(g), Some(under)) = (paint, backdrop) else { return Cow::Borrowed(paint) };
    let stops = g
        .stops
        .iter()
        .map(|s| {
            let a = s.color.a;
            let covered = (u16::from(s.color.gray().r) * u16::from(a) + 127) / 255;
            let v = over(u8::try_from(covered).unwrap_or(u8::MAX), a, under);
            GradientStop { offset: s.offset, color: Rgba::rgb(v, v, v) }
        })
        .collect();
    Cow::Owned(Paint::Gradient(Gradient { kind: g.kind, stops }))
}

/// The one colour every step paints in, if it is one; how see-through each is belongs to the picture of their cover.
fn one_colour(nodes: &[Node]) -> Option<Rgba> {
    fn all_in(nodes: &[Node], found: &mut Option<Rgba>) -> bool {
        nodes.iter().all(|node| match &node.op {
            Op::Fill { paint, .. } | Op::FillWithPaintTransform { paint, .. } | Op::Stroke { paint, .. } => match paint {
                Paint::Solid(c) => {
                    let opaque = Rgba { a: u8::MAX, ..*c };
                    *found.get_or_insert(opaque) == opaque
                }
                Paint::Gradient(_) => false,
            },
            Op::Transform { inner, .. } | Op::Clip { inner, .. } => all_in(inner, found),
            Op::Image { .. } | Op::Blur { .. } | Op::Masked { .. } => false,
        })
    }
    let mut found = None;
    if all_in(nodes, &mut found) { found } else { None }
}

impl PdfTarget<'_> {
    /// The recording of what is inside the blurs and layers, begun if there is none.
    pub(super) fn capturing(&mut self) -> &mut diacraft_render::Recorder {
        let to_px = self.to_px;
        // The recording's own size is not asked for: this target answers for its size.
        self.capture.get_or_insert_with(|| Box::new(diacraft_render::Recorder::new(1, 1, to_px)))
    }

    /// Writes what was recorded, once the outermost blur or layer of it is closed.
    pub(super) fn write_when_whole(&mut self) {
        if self.capture.as_ref().is_some_and(|c| c.mark() == 0) {
            self.write_captured();
        }
    }

    /// Writes what was recorded.
    pub(super) fn write_captured(&mut self) {
        let Some(recorder) = self.capture.take() else { return };
        let recording = recorder.finish();
        self.write_steps(&recording.nodes, Within::default(), 0);
    }

    fn write_steps(&mut self, nodes: &[Node], within: Within, depth: usize) {
        if depth > MAX_DEPTH {
            self.failed.get_or_insert(ExportError::Encode("effects nested too deeply to be written".to_owned()));
            return;
        }
        // A step that is all of a mask's content may be written opaque, over the mask's own grey: no other step is there to be covered.
        let alone = within.whole && nodes.len() == 1;
        let under = within.backdrop.filter(|_| alone);
        let inside = Within { whole: alone, ..within };
        for node in nodes {
            let open = self.scopes.len();
            match &node.op {
                Op::Fill { path, paint, even_odd } => self.fill_with(path, &for_mask(paint, under), *even_odd, Affine::IDENTITY),
                Op::FillWithPaintTransform { path, paint, even_odd, paint_transform } => {
                    self.fill_with(path, &for_mask(paint, under), *even_odd, *paint_transform);
                }
                Op::Stroke { path, stroke, paint } => self.stroke_with(path, stroke, &for_mask(paint, under)),
                Op::Image { image, place } => self.picture(image, *place),
                Op::Transform { transform, inner } => {
                    self.move_by(*transform);
                    self.write_steps(inner, inside, depth + 1);
                }
                Op::Clip { path, inner } => {
                    self.clip(path);
                    self.write_steps(inner, inside, depth + 1);
                }
                // A blur that is all of a mask's content is that mask's grey.
                Op::Blur { sigma, inner } => self.write_blur(*sigma, inner, within.area, under),
                Op::Masked { layer, mask, content } => self.write_masked(layer, mask, content, within, depth + 1),
            }
            self.unwind(open);
        }
    }

    fn write_masked(&mut self, layer: &Layer, mask: &[Node], content: &[Node], within: Within, depth: usize) {
        if !self.visible() {
            return;
        }
        let mut area = self.to_px.transform_rect_bbox(layer.area);
        if let Some(outer) = within.area {
            area = area.intersect(outer);
        }
        let shows = area.width() > 0.0 && area.height() > 0.0 && in_range(&[area.x0, area.y0, area.x1, area.y1]);
        if !shows || !self.charge(2 * BYTES_PER_PAINT) {
            return;
        }
        // Where the content shows outside the mask's ink, the ink is black on a white that is painted: no reader's idea of what lies past a
        // mask's group is relied on. Where it shows inside, white ink on the black a mask of luminance starts from.
        let under = if layer.outside { u8::MAX } else { 0 };
        let stream = self.stream_of(|sub| {
            if layer.outside {
                sub.fill_points(area, Rgba::WHITE);
            }
            sub.write_steps(mask, Within { area: Some(area), backdrop: Some(under), whole: true }, depth);
        });
        self.surface.push_opacity(unit(layer.opacity as f32));
        self.surface.push_mask(Mask::new(stream, MaskType::Luminosity));
        self.write_steps(content, Within { area: Some(area), whole: false, ..within }, depth);
        self.surface.pop();
        self.surface.pop();
    }

    /// The picture of a blur, `mask_over` being the grey under it when it is the whole of a mask.
    fn write_blur(&mut self, sigma: f64, inner: &[Node], area: Option<Rect>, mask_over: Option<u8>) {
        if !self.visible() {
            return;
        }
        let Some(shot) = self.shot(sigma, inner, area) else { return };
        let colour = one_colour(inner);
        let planes = if mask_over.is_some() || colour.is_some() { 1 } else { 4 };
        if !self.charge(BYTES_PER_PAINT + shot.samples() * planes / SAMPLE_BYTES_PER_PRINT_BYTE) {
            return;
        }
        let pixels = blurred_pixels(inner, sigma, shot.from_paper, shot.width, shot.height);
        let (rgba, _) = pixels.data_as_u8_slice().as_chunks::<4>();
        let (width, height) = (u32::from(shot.width), u32::from(shot.height));
        let grey = |samples: Vec<u8>| Samples { width, height, grey: true, color: Arc::new(samples), alpha: None };
        match (mask_over, colour) {
            (Some(under), _) => {
                // Premultiplied, so the luminance of the colour is what it adds.
                let values = rgba.iter().map(|&[r, g, b, a]| over(Rgba::rgb(r, g, b).gray().r, a, under)).collect();
                self.place(grey(values), shot.place);
            }
            (None, Some(colour)) => {
                let cover = grey(rgba.iter().map(|p| p[3]).collect());
                let stream = self.stream_of(|sub| sub.place(cover, shot.place));
                self.surface.push_mask(Mask::new(stream, MaskType::Luminosity));
                self.fill_points(shot.place, colour);
                self.surface.pop();
            }
            (None, None) => {
                let straight = |c: u8, a: u8| {
                    let whole = (u32::from(c) * 255 + u32::from(a) / 2).checked_div(u32::from(a)).unwrap_or(0);
                    u8::try_from(whole).unwrap_or(u8::MAX)
                };
                let color = rgba.iter().flat_map(|&[r, g, b, a]| [straight(r, a), straight(g, a), straight(b, a)]).collect();
                let alpha = rgba.iter().map(|p| p[3]).collect();
                self.place(Samples { width, height, grey: false, color: Arc::new(color), alpha: Some(Arc::new(alpha)) }, shot.place);
            }
        }
    }

    /// Where the picture of a blur of `sigma` over `inner` is to be and how large: what the steps can ink and three deviations past it, no
    /// farther than that past the page (or a print's printable part), within `area`, in whole samples. `None` when none of it shows.
    fn shot(&self, sigma: f64, inner: &[Node], area: Option<Rect>) -> Option<Shot> {
        let [a, b, c, d, ..] = self.to_px.as_coeffs();
        let reach = 3.0 * sigma.abs() * a.hypot(b).max(c.hypot(d));
        if !reach.is_finite() {
            return None;
        }
        let page = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        let mut seen = ink_bounds(inner, self.to_px)?.inflate(reach, reach).intersect(page.inflate(reach, reach));
        if let Some(area) = area {
            seen = seen.intersect(area);
        }
        if let Some(limits) = &self.print {
            seen = seen.intersect(self.page_to_px.transform_rect_bbox(limits.clip).inflate(reach, reach));
        }
        if !(seen.width() > 0.0 && seen.height() > 0.0) {
            return None;
        }
        // Coarser if it would be more than a frame's soft pixels or wider than the rasteriser takes; the walk's counts keep it under both.
        let side = f64::from(MAX_VIEW_SIDE);
        let (wide, high) = (seen.width() * PIXELS_PER_POINT, seen.height() * PIXELS_PER_POINT);
        let fit = (MAX_BLUR_PIXELS_PER_FRAME as f64 / (wide * high)).sqrt().min(side / wide).min(side / high).min(1.0);
        let density = PIXELS_PER_POINT * fit;
        let (x0, y0) = ((seen.x0 * density).floor(), (seen.y0 * density).floor());
        // Between 1 and the side, so the casts keep them.
        let width = ((seen.x1 * density).ceil() - x0).clamp(1.0, side) as u16;
        let height = ((seen.y1 * density).ceil() - y0).clamp(1.0, side) as u16;
        let from_paper = Affine::translate((-x0, -y0)) * Affine::scale(density) * self.to_px;
        let place = Rect::new(x0 / density, y0 / density, (x0 + f64::from(width)) / density, (y0 + f64::from(height)) / density);
        Some(Shot { from_paper, place, width, height })
    }

    /// Draws a picture of samples over `place`, in points.
    fn place(&mut self, samples: Samples, place: Rect) {
        let at = Affine::translate((place.x0, place.y0));
        let size = Size::from_wh(place.width() as f32, place.height() as f32);
        let (Some(size), true) = (size, in_range(&at.as_coeffs())) else { return };
        match Image::from_custom(samples, true) {
            Ok(image) => {
                self.surface.push_transform(&xf(at));
                self.surface.draw_image(image, size);
                self.surface.pop();
            }
            Err(why) => {
                self.failed.get_or_insert(ExportError::Encode(format!("the picture of a blur could not be written: {why}")));
            }
        }
    }

    /// Fills the rectangle `r`, in points, with the colour.
    fn fill_points(&mut self, r: Rect, colour: Rgba) {
        if !in_range(&[r.x0, r.y0, r.x1, r.y1]) {
            return;
        }
        let mut path = PathBuilder::new();
        path.move_to(r.x0 as f32, r.y0 as f32);
        path.line_to(r.x1 as f32, r.y0 as f32);
        path.line_to(r.x1 as f32, r.y1 as f32);
        path.line_to(r.x0 as f32, r.y1 as f32);
        path.close();
        let Some(path) = path.finish() else { return };
        self.surface.set_stroke(None);
        self.surface.set_fill(Some(Fill { paint: rgb_of(colour).into(), opacity: NormalizedF32::ONE, rule: FillRule::NonZero }));
        self.surface.draw_path(&path);
    }

    /// What `draw` writes as a stream of its own, for a soft mask: in the same place, against the same budget, with the same failures.
    fn stream_of(&mut self, draw: impl FnOnce(&mut PdfTarget<'_>)) -> Stream {
        let (to_px, size, scale, page_to_px) = (self.to_px, self.size, self.scale, self.page_to_px);
        let (moved, text, print, written) = (self.moved, self.text, self.print, self.written);
        let mut builder = self.surface.stream_builder();
        // The stream's surface is finished where `sub` ends, which gives `builder` back.
        let (written, print, failed) = {
            let mut sub = PdfTarget {
                surface: builder.surface(),
                to_px,
                size,
                scale,
                page_to_px,
                scopes: Vec::new(),
                nothing: 0,
                moved,
                text,
                fonts: HashMap::new(),
                failed: None,
                print,
                written,
                capture: None,
            };
            draw(&mut sub);
            sub.unwind(0);
            (sub.written, sub.print, sub.failed.take())
        };
        let stream = builder.finish();
        self.written = written;
        self.print = print;
        if self.failed.is_none() {
            self.failed = failed;
        }
        stream
    }

    /// The samples the pictures of a layer would hold, which the walk counts against the frame's soft pixels; `None` when none of it shows.
    pub(super) fn samples_of_layer(&self, layer: &Layer) -> Option<u64> {
        let to_px = self.to_px();
        layer.pixels(to_px, self.size)?;
        // A layer with no blur is all vector.
        if layer.reach <= 0.0 {
            return Some(0);
        }
        let finer = (self.size.0 * PIXELS_PER_POINT, self.size.1 * PIXELS_PER_POINT);
        layer.pixels(Affine::scale(PIXELS_PER_POINT) * to_px, finer).map(|p| p.count())
    }

    /// The most samples the picture of a blur of what lies in `paper` can hold, reaching `spread` points past it.
    pub(super) fn samples_of_blur(&self, paper: Rect, spread: f64) -> u64 {
        let spread = spread.max(0.0);
        let page = Rect::new(0.0, 0.0, self.size.0, self.size.1);
        let seen = self.to_px().transform_rect_bbox(paper).inflate(spread, spread).intersect(page.inflate(spread, spread));
        if !(seen.width() > 0.0 && seen.height() > 0.0) {
            return 0;
        }
        // Two more for the rounding to whole samples.
        let samples = (seen.width() * PIXELS_PER_POINT + 2.0) * (seen.height() * PIXELS_PER_POINT + 2.0);
        if samples.is_finite() { samples as u64 } else { u64::MAX }
    }
}
