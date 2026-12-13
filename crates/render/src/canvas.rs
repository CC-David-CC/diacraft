//! The drawing surface: a `vello_cpu` context, with the checks every path passes before the rasteriser sees it.
//!
//! Everything is drawn in **paper inches, y up**, through the view's transform to pixels. A stroke's width is in paper inches too, which
//! is why a line weight does not follow the drawing scale while geometry does (the shape's transform
//! carries the page's scale into paper inches before it reaches here).

use std::sync::Arc;

use diacraft_color::Rgba;
use kurbo::{Affine, BezPath, Rect, Stroke};
use vello_cpu::filter_effects::{EdgeMode, Filter, FilterPrimitive};
use vello_cpu::peniko::{self, ColorStop, Extend, Fill};
use vello_cpu::{Pixmap, PixmapMut, RenderContext, RenderSettings, Resources};

use crate::target::{Gradient, GradientKind, Layer, LayerPixels, Paint, Target};

fn to_vello(paint: &Paint) -> vello_cpu::PaintType {
    match paint {
        Paint::Solid(c) => vello_cpu::PaintType::Solid(color_of(*c)),
        Paint::Gradient(g) => vello_cpu::PaintType::Gradient(gradient_of(g)),
    }
}

/// A colour for the rasteriser. `Rgba` here is straight (not premultiplied) alpha.
pub(crate) fn color_of(c: Rgba) -> peniko::Color {
    peniko::Color::from_rgba8(c.r, c.g, c.b, c.a)
}

/// A gradient for the rasteriser: held beyond its ends, blended as the straight bytes and not the premultiplied ones.
fn gradient_of(g: &Gradient) -> peniko::Gradient {
    let mut out = match g.kind {
        GradientKind::Linear { start, end } => peniko::Gradient::new_linear(start, end),
        GradientKind::Radial { center, radius } => peniko::Gradient::new_radial(center, radius as f32),
    };
    out.extend = Extend::Pad;
    out.interpolation_alpha_space = peniko::InterpolationAlphaSpace::Unpremultiplied;
    let stops: Vec<ColorStop> = g.stops.iter().map(|s| ColorStop::from((s.offset as f32, color_of(s.color)))).collect();
    out.with_stops(stops.as_slice())
}

/// The narrowest stroke the raster draws, in pixels (a project rule). A stroke under a pixel wide comes out as a grey
/// as light as it is thin, so the walk draws one a pixel wide at the line's full colour. **Change it here** if a render disagrees.
pub(crate) const MIN_STROKE_PX: f64 = 1.0;

/// A drawing context of the rasteriser, and where it lies in the frame.
struct Surface {
    ctx: RenderContext,
    /// Paper inches to this surface's pixels.
    to_px: Affine,
    /// The surface's left top corner in the frame's pixels.
    origin: (i32, i32),
    width: u16,
    height: u16,
}

impl Surface {
    fn new(width: u16, height: u16, view: Affine, origin: (i32, i32)) -> Surface {
        let settings = RenderSettings { num_threads: 0, ..RenderSettings::default() };
        let ctx = RenderContext::new_with(width, height, settings);
        let mut surface = Surface { ctx, to_px: view, origin, width, height };
        surface.through(view);
        surface
    }

    /// Draws through `view` (paper inches to the frame's pixels) from now on.
    fn through(&mut self, view: Affine) {
        self.to_px = Affine::translate((-f64::from(self.origin.0), -f64::from(self.origin.1))) * view;
        self.ctx.set_transform(self.to_px);
    }

    fn render(mut self) -> Pixmap {
        let mut target = Pixmap::new(self.width, self.height);
        let mut resources = Resources::new();
        self.ctx.flush();
        self.ctx.render(&mut target, &mut resources);
        target
    }
}

/// A clip, a layer or a transform pushed and not yet popped.
enum Open {
    Clip,
    Layer,
    /// A transform of [`Target::push_transform`]: the view as it was before it.
    Transform(Affine),
    /// The mask of a masked layer is being drawn, on a surface of its own: `under` is what the layer goes onto.
    Mask {
        under: Box<Surface>,
        layer: Layer,
        at: Option<LayerPixels>,
    },
    /// The content of a masked layer is being drawn, its mask made.
    Content {
        under: Box<Surface>,
        layer: Layer,
        at: Option<LayerPixels>,
        mask: Pixmap,
    },
}

pub(crate) struct Canvas {
    /// What is drawn on now: the frame, or the mask or content of a masked layer.
    surface: Surface,
    /// The view, with the transforms in force: paper inches to the frame's pixels.
    to_px: Affine,
    /// The frame's size, which the canvas of a band of it is shorter than.
    frame: (u16, u16),
    /// The clips, layers and transforms in force, innermost last: what [`Canvas::rewind`] pops when a drawing is cut short by a panic.
    open: Vec<Open>,
}

impl Canvas {
    /// A canvas of `width` by `height` pixels (each at most 65,535: the caller checks the size against the limits) drawn through `to_px`.
    pub(crate) fn new(width: u16, height: u16, to_px: Affine) -> Canvas {
        Canvas { surface: Surface::new(width, height, to_px, (0, 0)), to_px, frame: (width, height), open: Vec::new() }
    }

    /// A canvas of the first `rows` rows of a frame `height` pixels tall, for a band of it (`par.rs`).
    pub(crate) fn band(width: u16, rows: u16, height: u16, to_px: Affine) -> Canvas {
        Canvas { frame: (width, height), ..Canvas::new(width, rows, to_px) }
    }

    /// The pixels, premultiplied RGBA, row by row from the top.
    pub(crate) fn finish(self) -> Vec<u8> {
        let height = self.surface.height;
        self.finish_rows(height).data_as_u8_slice().to_vec()
    }

    /// The first `rows` rows of the pixels (at most the canvas's height), premultiplied RGBA. The rasteriser cuts what it draws off at
    /// the pixmap's edge, so a band of a frame is drawn without the rows below it (`par.rs`).
    pub(crate) fn finish_rows(mut self, rows: u16) -> Pixmap {
        let mut target = Pixmap::new(self.surface.width, rows.min(self.surface.height));
        let mut resources = Resources::new();
        self.surface.ctx.flush();
        self.surface.ctx.render(&mut target, &mut resources);
        target
    }

    /// As [`Canvas::finish_rows`], into `scratch`, which a band's thread keeps from one band to the next (it grows to the biggest band and is
    /// not cleared: the rasteriser writes every pixel of the rows it is given). The rows are the first bytes of `scratch`; `None` if they
    /// cannot be made (a size that is not what the pixmap takes).
    pub(crate) fn finish_rows_into(mut self, rows: u16, scratch: &mut Vec<u8>) -> Option<usize> {
        let rows = rows.min(self.surface.height);
        let need = usize::from(self.surface.width) * usize::from(rows) * 4;
        if scratch.len() < need {
            scratch.resize(need, 0);
        }
        let target = PixmapMut::new(self.surface.width, rows, scratch.get_mut(..need)?)?;
        let mut resources = Resources::new();
        self.surface.ctx.flush();
        self.surface.ctx.render(target, &mut resources);
        Some(need)
    }

    /// Draws a layer's pixels onto the surface, one pixel for one, cut by the clips in force.
    fn stamp(&mut self, pixels: Pixmap, at: LayerPixels) {
        let (width, height) = (pixels.width(), pixels.height());
        let source = vello_cpu::ImageSource::Pixmap(Arc::new(pixels));
        let sampler = peniko::ImageSampler { quality: peniko::ImageQuality::Low, ..peniko::ImageSampler::default() };
        let (ox, oy) = self.surface.origin;
        let place = Affine::translate((f64::from(at.x) - f64::from(ox), f64::from(at.y) - f64::from(oy)));
        let ctx = &mut self.surface.ctx;
        ctx.set_transform(place);
        // A paint transform left by a gradient would move the pixels under the rectangle.
        ctx.reset_paint_transform();
        ctx.set_paint(vello_cpu::PaintType::Image(vello_cpu::Image { image: source, sampler }));
        ctx.set_fill_rule(Fill::NonZero);
        ctx.fill_rect(&Rect::new(0.0, 0.0, f64::from(width), f64::from(height)));
        ctx.set_transform(self.surface.to_px);
    }
}

/// Cuts the premultiplied pixels of a layer's content by what its mask covers (by what it does not, for `outside`), and by the layer's opacity.
fn cut_by_mask(content: &mut Pixmap, mask: &Pixmap, outside: bool, opacity: f64) {
    // Between 0 and 255, so the cast keeps it.
    let opacity = (opacity.clamp(0.0, 1.0) * 255.0).round() as u32;
    let of_255 = |a: u32, b: u32| (a * b + 127) / 255;
    for ([r, g, b, a], [_, _, _, covered]) in
        content.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut().zip(mask.data_as_u8_slice().as_chunks::<4>().0)
    {
        let cover = u32::from(*covered);
        let keep = of_255(if outside { 255 - cover } else { cover }, opacity);
        for channel in [r, g, b, a] {
            // A share of a byte is a byte.
            *channel = of_255(u32::from(*channel), keep) as u8;
        }
    }
    content.set_may_have_transparency(true);
}

impl Target for Canvas {
    fn to_px(&self) -> Affine {
        self.to_px
    }

    fn size(&self) -> (f64, f64) {
        (f64::from(self.frame.0), f64::from(self.frame.1))
    }

    fn min_stroke(&self) -> f64 {
        MIN_STROKE_PX
    }

    fn mark(&self) -> usize {
        self.open.len()
    }

    /// Pops the clips, layers and transforms pushed since `mark` and puts the transform and the paint transform back, so that a drawing that was
    /// cut short (a panic caught between a push and its pop) does not clip, blur or move what is drawn after it.
    fn rewind(&mut self, mark: usize) {
        while self.open.len() > mark {
            match self.open.pop() {
                Some(Open::Clip) => self.surface.ctx.pop_clip(),
                Some(Open::Layer) => self.surface.ctx.pop_layer(),
                // A masked layer cut short is dropped whole: half a mask would show what it was to hide.
                Some(Open::Mask { under, .. } | Open::Content { under, .. }) => self.surface = *under,
                Some(Open::Transform(before)) => {
                    self.to_px = before;
                    self.surface.through(before);
                }
                None => break,
            }
        }
        self.surface.ctx.reset_paint_transform();
        self.surface.ctx.set_transform(self.surface.to_px);
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        let ctx = &mut self.surface.ctx;
        ctx.set_transform(self.surface.to_px);
        ctx.set_paint(to_vello(paint));
        ctx.set_fill_rule(if even_odd { Fill::EvenOdd } else { Fill::NonZero });
        ctx.fill_path(path);
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        self.surface.ctx.set_paint_transform(paint_transform);
        self.fill(path, paint, even_odd);
        self.surface.ctx.reset_paint_transform();
    }

    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        let ctx = &mut self.surface.ctx;
        ctx.set_transform(self.surface.to_px);
        ctx.set_paint(to_vello(paint));
        ctx.set_stroke(stroke.clone());
        ctx.stroke_path(path);
    }

    fn blurred<F: FnOnce(&mut Canvas)>(&mut self, sigma: f64, draw: F) {
        self.push_blur(sigma);
        draw(self);
        self.pop_blur();
    }

    fn push_blur(&mut self, sigma: f64) {
        // The deviation is in the user units of the transform in force when the layer is pushed (a probe of `vello_cpu` 0.2 and again of 0.3
        // shows it scaled by the transform: 0.2 inch at 100 pixels to the inch blurs as 20 pixels do at 1), and our user unit is the paper inch.
        // In 0.4 each axis has its own deviation, scaled through the transform's linear part (a turned or sheared view blurs per axis, where 0.3
        // used the average scale factor), and `gaussian_blur` gives both axes the one value. `a_blur_reaches_the_same_paper_inches_at_every_pixel_density` holds it.
        let filter = Filter::from_primitive(FilterPrimitive::gaussian_blur(sigma as f32, EdgeMode::None));
        self.surface.ctx.set_transform(self.surface.to_px);
        self.surface.ctx.push_filter_layer(filter);
        self.open.push(Open::Layer);
    }

    fn pop_blur(&mut self) {
        if matches!(self.open.last(), Some(Open::Layer)) {
            self.open.pop();
            self.surface.ctx.pop_layer();
        }
    }

    fn can_mask(&self) -> bool {
        true
    }

    fn push_mask(&mut self, layer: &Layer) {
        // A view's side and a blur's reach past it fit a `u16` many times over; a layer that did not would be drawn on one pixel and dropped.
        let at = layer.pixels(self.to_px, self.size()).filter(|p| u16::try_from(p.width).is_ok() && u16::try_from(p.height).is_ok());
        let surface = match at {
            Some(p) => Surface::new(p.width as u16, p.height as u16, self.to_px, (p.x, p.y)),
            None => Surface::new(1, 1, self.to_px, (0, 0)),
        };
        let under = Box::new(std::mem::replace(&mut self.surface, surface));
        self.open.push(Open::Mask { under, layer: *layer, at });
    }

    fn mask_content(&mut self) {
        match self.open.pop() {
            Some(Open::Mask { under, layer, at }) => {
                let empty = Surface::new(self.surface.width, self.surface.height, self.to_px, self.surface.origin);
                let mask = std::mem::replace(&mut self.surface, empty).render();
                self.open.push(Open::Content { under, layer, at, mask });
            }
            Some(other) => self.open.push(other),
            None => {}
        }
    }

    fn pop_mask(&mut self) {
        match self.open.pop() {
            Some(Open::Content { under, layer, at, mask }) => {
                let mut content = std::mem::replace(&mut self.surface, *under).render();
                if let Some(at) = at {
                    cut_by_mask(&mut content, &mask, layer.outside, layer.opacity);
                    self.stamp(content, at);
                }
            }
            Some(other) => self.open.push(other),
            None => {}
        }
    }

    fn push_transform(&mut self, transform: Affine) {
        self.open.push(Open::Transform(self.to_px));
        self.to_px *= transform;
        self.surface.through(self.to_px);
    }

    fn pop_transform(&mut self) {
        match self.open.pop() {
            Some(Open::Transform(before)) => {
                self.to_px = before;
                self.surface.through(before);
            }
            Some(other) => self.open.push(other),
            None => {}
        }
    }

    fn push_clip(&mut self, path: &BezPath) {
        self.surface.ctx.set_transform(self.surface.to_px);
        // Clipped by the odd-crossings rule, as the SVG and PDF writers clip: the rasteriser takes the rule last set for a fill, which would make
        // a clip depend on the fill before it. The parts of a metafile's clip (an exclusion is a frame with a hole) rely on it.
        self.surface.ctx.set_fill_rule(Fill::EvenOdd);
        self.surface.ctx.push_clip_path(path);
        self.open.push(Open::Clip);
    }

    fn pop_clip(&mut self) {
        if self.open.pop().is_some() {
            self.surface.ctx.pop_clip();
        }
    }

    /// The image is stretched, not tiled, and what is drawn is cut by the clip in force.
    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        let source = vello_cpu::ImageSource::Pixmap(Arc::clone(image));
        let paint = vello_cpu::Image { image: source, sampler: peniko::ImageSampler::default() };
        let ctx = &mut self.surface.ctx;
        ctx.set_transform(self.surface.to_px * place);
        ctx.set_paint(vello_cpu::PaintType::Image(paint));
        ctx.set_fill_rule(Fill::NonZero);
        ctx.fill_rect(&Rect::new(0.0, 0.0, f64::from(image.width()), f64::from(image.height())));
        ctx.set_transform(self.surface.to_px);
    }
}
