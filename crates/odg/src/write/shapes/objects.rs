//! A callout, a dimension line and a 3-D scene written as their own elements again (the bullet on objects written again, items 1 to 4; the owner's ruling Q-ODGCOPY (a),
//! 2026-12-06, "Write originals again").
//!
//! The reader holds the element each was read from beside its stamp of no `Geometry` sections, and the turn and the flips it gave the shape ([`super::asread::AsRead::object`] and
//! [`super::asread::ReadPose`]). **The element is written again while the stamp holds** ([`object_fits`]): the shape has no members, no text of the model's, and no outline drawn on it, its
//! dimension is the element's, and a callout has both its points. It is written with its held start-tag attributes (its ids, its layer, its name), its own style as a plain shape's is
//! (the name the file gave while its cells are as they were, else a style of its own that holds the properties no cell reads, `draw:caption-type` and the like), its kept attributes and
//! children in place (its words, its lights and solids, its glue points), and a frame or ends from the cells:
//!
//! * a **callout** (`draw:caption`): the frame, upright, and its point **mirrored across the frame** along each axis whose flip differs from the flip the reader gave (`draw:caption-point-x`
//!   and `-y` are measured from the frame's top left corner): the width now minus the point's x, the height now minus its y;
//! * a **dimension line** (`draw:measure`): its two points from the ends on the page, **in the other order** when exactly one of its flips is on (the reader reads the points of such a line
//!   swapped, and the flips are DiaCraft's data);
//! * a **3-D scene** (`dr3d:scene`): the frame from the cells, every `dr3d:` attribute as kept, **`dr3d:transform` taking the mirror of each flip that differs from the flip the reader gave**
//!   (`scene_flipped`, the list as the splice writer makes it), the lights and the solids whole, in order. A scene holds no text.
//!
//! The flips are DiaCraft's data on the shape's own style, as for any shape written unflipped: the prediction of the rebuild ([`crate::ext::native::Native`]) says the markup flips nothing.

use diacraft_doc::KeptStyle;

use super::asread::{AsRead, ObjectKind};
use super::{Editor, Element, NewShape, NewWrote, ScanPage, TierCtx, WriteError, local_of, native, rebuilt_connection, refuse, turn_and_flips};
use crate::read::names::Ns;
use crate::read::units::length;
use crate::write::compare::PageDiff;
use crate::write::emit::Pfx;
use crate::write::lengths::{length_text, unit_of_suffix};
use crate::write::own::{self, PageTurn, Pose};
use crate::write::scan::{DR3D_URI, DRAW_URI};
use crate::write::scene_turn::{Now, SceneIn, Turned, Was, turned_scene};

/// The flips the shape has on the page now (the product of its own and those of the groups round it), as the model's cells say them: `None` for a flip that is no number.
fn flips_now(n: &NewShape) -> Option<(bool, bool)> {
    own::page_flips(&n.shape.sheet, n.outer_turn).map(|(x, y)| (x == -1.0, y == -1.0))
}

/// The text of the attribute `name` among those the shape kept.
fn kept_text<'a>(n: &'a NewShape, name: &str) -> Option<&'a str> {
    n.shape.ext.get().and_then(|data| data.odf.kept.raw.get(name))
}

/// **A scene written for the flips and the turn it has now** ([`turned_scene`]): from the attributes and the children the shape kept, the solids' styles among `styles`, against the turn, the flips
/// and the frame the reader gave it. `None` for a camera that gives no axis to mirror or turn across, or a frame that is no numbers.
fn scene_turn(n: &NewShape, read: &AsRead, styles: &[KeptStyle]) -> Option<Turned> {
    let sheet = &n.shape.sheet;
    let pose = own::pose_2d(sheet, &n.outer)?;
    let (angle, _) = turn_and_flips(sheet, &pose, n.outer_turn).ok()?;
    let now = flips_now(n)?;
    let toggled = (now.0 != read.pose.flips.0, now.1 != read.pose.flips.1);
    let attr = |name: &str| kept_text(n, name).map(str::to_owned);
    let children = n.shape.ext.get().map(|data| data.odf.kept.kept.clone()).unwrap_or_default();
    let scene = SceneIn::of(&attr, &children, styles)?;
    let was = Was { turn: read.pose.angle, size: read.pose.size };
    turned_scene(kept_text(n, "dr3d:transform").unwrap_or(""), &scene, toggled, &was, &Now { centre: pose.centre, size: pose.size, turn: angle })
}

/// Whether the element the shape held says what the drawing holds of it, so that it is written as that element again and not as the stand-in a copy wrote before ([`AsRead::object`] is
/// set): its stamp of the `Geometry` sections holds (no outline drawn on it), it has no members and no text of the model's (an object's words are the element's), its dimension is its
/// element's (a dimension line is one-dimensional, a callout and a scene are not), a callout has both of its points, and a scene that is flipped has a camera to mirror across.
pub(super) fn object_fits(read: &AsRead, n: &NewShape) -> bool {
    let Some(object) = read.object else { return false };
    if !read.outline_holds || !n.shape.children.is_empty() {
        return false;
    }
    if n.shape.text.as_ref().is_some_and(|text| !text.parts.is_empty()) {
        return false;
    }
    if n.shape.sheet.cell("BeginX").is_some() != (object == ObjectKind::Measure) {
        return false;
    }
    match object {
        ObjectKind::Caption => kept_text(n, "draw:caption-point-x").is_some() && kept_text(n, "draw:caption-point-y").is_some(),
        ObjectKind::Measure => true,
        ObjectKind::Scene => scene_turn(n, read, &[]).is_some(),
    }
}

impl Editor<'_, '_> {
    /// A length kept as text (`-0.5in`) mirrored across `extent` (inches): `extent` minus the length, in the unit the text was written in (the document's otherwise).
    fn mirrored_length(&self, value: &str, extent: f64) -> Result<String, WriteError> {
        let inches = length(value).map(|l| l.inches).ok_or(WriteError::Unsupported("a callout's point that is no length"))?;
        let unit = value.get(value.len().saturating_sub(2)..).and_then(unit_of_suffix).unwrap_or(self.unit);
        length_text(extent - inches, unit).ok_or(WriteError::Unsupported("a length too large to write"))
    }

    /// **A callout's point mirrored across its frame** along each axis of `toggled` (x, y), in the attributes the shape kept for its start tag: the frame is `size`.
    fn mirror_callout_point(&mut self, toggled: (bool, bool), size: (f64, f64)) -> Result<(), WriteError> {
        for (local, on, extent) in [("caption-point-x", toggled.0, size.0), ("caption-point-y", toggled.1, size.1)] {
            if !on {
                continue;
            }
            let at = self.kept.attrs.iter().position(|(name, _, uri)| uri.as_deref() == Some(DRAW_URI) && local_of(name) == local);
            let Some(at) = at else { return Err(WriteError::Mismatch("a callout without the point it was written with")) };
            let held = self.kept.attrs.get(at).map(|(_, value, _)| value.clone()).unwrap_or_default();
            let text = self.mirrored_length(&held, extent)?;
            self.work.charge_copy(text.len(), self.limits)?;
            if let Some(slot) = self.kept.attrs.get_mut(at) {
                slot.1 = text;
            }
        }
        Ok(())
    }

    /// **A scene's `dr3d:transform` as the fit made it** (`list`), in the attributes the shape kept for its start tag (the attribute is added when the file had none, and taken out when no term is
    /// left, so that a flip and a flip back, a turn and a turn back, leave the file's own).
    fn set_scene_transform(&mut self, list: &str) -> Result<(), WriteError> {
        let now = list.to_owned();
        self.work.charge_copy(now.len(), self.limits)?;
        let at = self.kept.attrs.iter().position(|(name, _, uri)| uri.as_deref() == Some(DR3D_URI) && local_of(name) == "transform");
        match (at, now.is_empty()) {
            (Some(at), true) => {
                self.kept.attrs.remove(at);
            }
            (Some(at), false) => {
                if let Some(slot) = self.kept.attrs.get_mut(at) {
                    slot.1 = now;
                }
            }
            (None, true) => {}
            (None, false) => self.kept.attrs.push(("dr3d:transform".to_owned(), now, Some(DR3D_URI.to_owned()))),
        }
        Ok(())
    }

    /// A callout, a dimension line or a 3-D scene of a copy (or a duplicate of one in a save into the file), written as the element `read` says it was read from. See the module documentation.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn object_text(
        &mut self,
        n: &NewShape,
        diff: &PageDiff,
        scan: &ScanPage,
        pfx: &Pfx,
        (id, z): (Option<&str>, Option<i64>),
        tc: &TierCtx<'_>,
        read: &AsRead,
    ) -> Result<Element, WriteError> {
        let _ = scan;
        let Some(object) = read.object else { return refuse("a shape read from an element the writer does not write back") };
        let sheet = &*n.shape.sheet;
        if n.shape.name_u.as_deref().is_some_and(crate::write::splice::has_bad_char)
            || n.shape.name.as_deref().is_some_and(crate::write::splice::has_bad_char)
        {
            return refuse(crate::write::splice::WORDS_XML_CHAR);
        }
        let parent = self.parent_of(sheet)?;
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let alt = std::mem::take(&mut self.kept.alt);
        let now = flips_now(n).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
        // The flips that differ from the ones the reader gave the shape: what the element's own kept markup is toggled by.
        let toggled = (now.0 != read.pose.flips.0, now.1 != read.pose.flips.1);
        // The style as a plain shape's is (the file's name while the cells are as they were, else a style of its own with the properties no cell reads), and the prediction of what the reader
        // rebuilds of it.
        let look = crate::write::shadow::shown(&self.resolver, &n.at, sheet);
        let (_, mut ops, mut style_names) = super::native_style_as(&look, &[], true, true);
        crate::write::held::graphic_ops_said(&n.shape, &mut ops, &mut style_names);
        let ops = self.in_cell_units(ops, sheet);
        let mut display = crate::write::fx::display_of(sheet, &ops);
        crate::write::shadow::unsay(sheet, &look, &ops, &mut style_names, &mut display);
        let layer_row = read.layer.as_deref().and_then(|name| diff.layers.row_named(name));
        let doc = self.doc;
        let styles = doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default();
        let turned = if object == ObjectKind::Scene {
            let words = WriteError::Unsupported("a flip or a turn of a 3-D scene whose camera gives no axis to mirror it or turn it across");
            let found = scene_turn(n, read, styles).ok_or(words)?;
            self.work.charge_steps(found.work)?;
            Some(found)
        } else {
            None
        };
        let (pose, frame) = if object == ObjectKind::Measure {
            (None, native::Frame::OneD)
        } else {
            let pose = own::pose_2d(sheet, &n.outer).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
            let here =
                own::pose_2d(sheet, &crate::read::Affine::IDENTITY).ok_or(WriteError::Unsupported("a new shape whose frame is not numbers"))?;
            // The frame is written upright of flips: its turn is the shape's own, and its flips are DiaCraft's data.
            let (own_turn, _) = turn_and_flips(sheet, &here, PageTurn::NONE)?;
            // **A callout is written upright whatever its turn** (Q39 (a)): its turn rides in DiaCraft's data, `Angle` in tier 2.
            // **A scene is written in the box LibreOffice fits it into** (Q38 (b); `write::scene_turn`), its turn a term of `dr3d:transform` and data, and a callout upright: the reader sees the box.
            let own_turn = if matches!(object, ObjectKind::Caption | ObjectKind::Scene) { 0.0 } else { own_turn };
            let ((dx, dy), (w, h)) =
                turned.as_ref().map_or(((0.0, 0.0), pose.size), |t| ((t.centre.0 - pose.centre.0, t.centre.1 - pose.centre.1), t.size));
            let frame = native::Frame::TwoD { cx: here.centre.0 + dx, cy: here.centre.1 + dy, w, h, angle: own_turn, flip: (false, false) };
            (Some(pose), frame)
        };
        let native = native::Native {
            alt: Some((alt.0.as_str(), alt.1.as_str())),
            frame,
            style: &style_names,
            display: Some(&display),
            // The reader makes no `Geometry` section of an object: every one the model holds is tier 2 (a picture frame's prediction).
            geometry: false,
            outline_sections: 0,
            picture: true,
            // The glue points the file listed are written back with the element, so the rows they made are the reader's again.
            connection: rebuilt_connection(sheet, true) && !self.kept.rows_ride,
            connector: false,
            route: None,
            glued: [false, false],
            text: "",
            text_native: false,
            format: self.format_written(diff, n, "", false),
            picture_bytes: None,
            expected: diacraft_doc::ShapeType::Foreign,
            name: n.shape.name_u.as_deref(),
            layer: layer_row,
            outline: None,
            object: true,
        };
        let (tier2, dia) = self.extension_of(n, &native, tc)?;
        let graphic = self.graphic_style((Some(read), &n.shape), ops, &dia, parent.as_deref())?;
        let element = match object {
            ObjectKind::Caption => format!("{}:caption", pfx.draw),
            ObjectKind::Measure => format!("{}:measure", pfx.draw),
            ObjectKind::Scene => "dr3d:scene".to_owned(),
        };
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut tag = format!("<{element}{}", pfx.declare);
        // A scene's prefix is bound on its own tag, unless an attribute it keeps already declares it.
        if object == ObjectKind::Scene && !self.kept.declare.iter().any(|(prefix, _)| prefix == "dr3d") {
            tag.push_str(&format!(" xmlns:dr3d=\"{DR3D_URI}\""));
        }
        tag.push_str(&self.head_attrs(n, pfx, (graphic.as_deref(), None, read.layer.as_deref()), z, id, &mut wrote));
        match (object, pose) {
            (ObjectKind::Measure, _) => {
                let ends = own::ends(sheet, &n.outer).ok_or(WriteError::Unsupported("a new dimension line whose ends are not numbers"))?;
                // The reader reads the points of a line with exactly one flip swapped: the flips are DiaCraft's data, and the points in the file are the other way round.
                let in_file = if now.0 != now.1 { [ends[1], ends[0]] } else { ends };
                tag.push_str(&self.ends_attrs(Some(read), sheet, in_file, pfx, &mut wrote)?);
            }
            (_, Some(pose)) => {
                // A callout is written upright, a scene in the box of its fit: the turn is DiaCraft's data (and a scene's terms of `dr3d:transform`).
                let boxed = turned.as_ref().map(|t| Pose { centre: t.centre, lin: [1.0, 0.0, 0.0, 1.0], size: t.size });
                tag.push_str(&self.frame_attrs(Some(read), (sheet, boxed.as_ref().unwrap_or(&pose), 0.0, false), pfx, &mut wrote)?);
                match &turned {
                    None => self.mirror_callout_point(toggled, pose.size)?,
                    Some(t) => {
                        self.set_scene_transform(&t.list)?;
                        if t.unfit.is_some() {
                            self.notes.push(crate::SaveNote::SceneTurnApproximate { page: diff.page_at, shape: n.shape.id });
                        }
                    }
                }
            }
            (_, None) => return Err(WriteError::Unsupported("a new shape whose frame is not numbers")),
        }
        self.text_style_element()?;
        self.kept_tag(&mut tag, pfx)?;
        self.work.charge_attribute(self.limits)?;
        let tier2 = (!dia.is_empty()).then(|| std::sync::Arc::new(tier2));
        Ok((format!("{tag}>{kept_before}{kept_body}</{element}>"), NewWrote { attrs: wrote, tier2, ..NewWrote::default() }))
    }
}
