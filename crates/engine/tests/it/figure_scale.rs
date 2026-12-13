//! Owner ruling, 2026-11-27: **every built-in master's fixed inner lengths follow the page's drop scale.** A master dropped on a page whose drawing scale is beyond the
//! range of eight of its own keeps its size on paper, and the owner ruled that its figure must look the same on paper as at 1:1: the lifeline's head, the
//! actor's figure, the tag of a fragment, the markers of BPMN, the label bands of C4, the corner of a rounded box and the tab of a package were constants in the master's formulas, which a drop
//! never scales, so at 1:20 and 1:100 they were a twentieth and a hundredth of their size on paper. Each such length now multiplies the factor the drop wrote (`0.4*IF(DropOnPageScale>0,
//! DropOnPageScale,1)`, and `Sheet.5!DropOnPageScale` in a member of a group, which no drop writes a factor on).
//!
//! * **The sweep.** Every master of every built-in stencil, dropped at 1:1, 1:20, 1:100 and 20:1, has the same lengths on paper: the frame and the text block, every row of every `Geometry` and
//!   `Connection` section and the margin of a container, in the shape and in each member of a group.
//! * **The picture.** The same masters, rendered at paper scale, are drawn the same.
//! * **Within the range nothing changes**: at 1:2, 1:4, 1:8, 2:1 and 8:1 each length is the master's, in drawing units.
//! * **A drawing whose root has no `DropOnPageScale`** (an older file) keeps the figure it had.
//! * **Files.** `.vsdx`, `.diacraft` and `.odg` keep the lengths on paper and the formulas that make them.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{StencilSpec, find_master, find_stencil, stencils};
use diacraft_render::{Rendered, Renderer, View};
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::edit::{doc, id_of};
use crate::stencil_open::Dir;
use crate::{blank_session, check_session, run};

/// The scales beyond the range of eight, as drawing inches to a paper inch (a page drawn 20 to 1 is a twentieth of a drawing inch to the paper inch: the master is then the larger), and those
/// within it.
const BEYOND: [f64; 3] = [20.0, 100.0, 0.05];
const WITHIN: [f64; 5] = [2.0, 4.0, 8.0, 0.5, 0.125];

/// Where a master is dropped, in paper inches.
const AT: (f64, f64) = (5.3, 4.1);

pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0e-9 * a.abs().max(b.abs()).max(1.0)
}

/// A blank drawing whose page is at `k` to 1.
pub(crate) fn page_at(k: f64) -> Session {
    let mut s = blank_session();
    if k != 1.0 {
        run(&mut s, "page.scale", json!({"paper": 1.0, "drawing": k}));
    }
    s
}

/// The `ID` of the first page: 1 in a drawing made here, and 0 in one read from an `.odg`.
pub(crate) fn first_page(d: &Document) -> u32 {
    d.pages.get(0).unwrap().id
}

/// What a drop of `master` makes on `s`.
pub(crate) fn drop_on(s: &mut Session, master: &str) -> Value {
    run(s, "shape.drop", json!({"master": master, "page": 1, "x": AT.0, "y": AT.1}))
}

/// The drawing scale of the master a drop made, as drawing inches to a paper inch: 1 for a master drawn at 1:1, and its own for a master of a stencil drawn to scale (MAPSCALE: the Building
/// Plan's masters hold 1:100 and others on their page sheet). The sweeps take a master's own scale as their 1:1, so that "beyond" and "within the range of eight" are of the master's scale.
pub(crate) fn master_scale(d: &Document, dropped: &Value) -> f64 {
    let Some(at) = d.find_shape(Owner::Page(first_page(d)), id_of(dropped)) else { return 1.0 };
    let Some(master) = d.shape(&at).and_then(|shape| shape.master).and_then(|m| d.master(m)) else { return 1.0 };
    let cell = |name: &str| {
        master.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).filter(|n| n.is_finite() && *n > 0.0)
    };
    match (cell("PageScale"), cell("DrawingScale")) {
        (Some(paper), Some(drawing)) => drawing / paper,
        _ => 1.0,
    }
}

/// Whether the instance a drop made keeps a least size in drawing units: a stair, a lift or a countertop sized by its Shape Data, whose width is the larger of its data
/// times the drop factor and its least size, so that far beyond the range it is as large as its least size, not its size on paper (held by the family's tests); or a parking
/// stall, strip, lane, junction or road laid out from its data, a side of which is a guarded length of its data in drawing units on every page. So does a sheet
/// frame that takes the page's size (S-R8: its Width is the page's, held by the family's tests).
pub(crate) fn keeps_least_size(d: &Document, dropped: &Value) -> bool {
    let Some(at) = d.find_shape(Owner::Page(first_page(d)), id_of(dropped)) else { return false };
    let formula = |cell: &str| {
        Resolver::new(d)
            .resolve(&SheetRef::Shape(at.clone()), &CellAddr::direct(cell))
            .and_then(|found| found.value.cell.and_then(|c| c.formula.text().map(str::to_owned)))
    };
    let laid_out = |text: &str| {
        text.starts_with("GUARD(") && (text.contains("User.") || text.contains("Prop.") || text.contains(" mm)")) && !text.contains("RoadSpan")
    };
    formula("Width").is_some_and(|t| t.starts_with("GUARD(MAX(") || t.starts_with("GUARD(ThePage!PageWidth") || laid_out(&t))
        || formula("Height").is_some_and(|t| laid_out(&t))
}

/// A drop of `master` on a page at `k` times the master's own scale: the session and the drop's answer.
pub(crate) fn drop_at(k: f64, master: &str) -> (Session, Value) {
    let mut s = page_at(k);
    let r = drop_on(&mut s, master);
    if !is_instance(&r) {
        return (s, r);
    }
    let own = master_scale(doc(&s), &r);
    if (own - 1.0).abs() <= 1e-12 {
        return (s, r);
    }
    let mut s = page_at(k * own);
    let r = drop_on(&mut s, master);
    (s, r)
}

/// The drawing inches to a paper inch of the master `id`'s own scale: 1 for a master drawn at 1:1, 20 for the rack's (the `rack-equipment` row, drawn at 1:20). A page
/// is picked relative to it: the rack's masters drop at the counts of units the Rack Diagram measured within the range of eight of their scale and at the blank page's beyond
/// it, so a page beyond the range is compared with a page beyond it, and one within with one within.
pub(crate) fn own_scale(id: &str) -> f64 {
    find_master(id).map_or(1.0, |m| {
        let (drawn, _) = m.size_in(diacraft_engine::stencil::Units::Metric);
        // A master with a size for each unit system is at 1:1 with either: only a drawing scale of its own, far from 1, counts.
        let ratio = if m.width > 0.0 && drawn > 0.0 { drawn / m.width } else { 1.0 };
        if (0.5..=2.0).contains(&ratio) { 1.0 } else { ratio }
    })
}

/// Whether `id` is compared beyond its range with beyond it: the rack's masters count their units by the page's scale within the range of eight of
/// their own scale and at the blank page's beyond it, so the sweep's 1:1 for them is the blank page, set against pages `k` times their own scale ([`own_scale`]), where
/// [`drop_at`] gives the other masters drawn to scale their own scale as their 1:1.
fn on_blank_page(id: &str) -> bool {
    id.starts_with("rack-equipment.")
}

// ---- what a shape's lengths are -----------------------------------------------------------------------------------------------------------

/// The cells of the frame and of the text block of a shape, which are lengths.
const FRAME: [&str; 8] = ["Width", "Height", "LocPinX", "LocPinY", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY"];
const TEXT_BLOCK: [&str; 2] = ["TxtWidth", "TxtHeight"];

fn number_of(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<f64> {
    res.resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).filter(|n| n.is_finite())
}

/// Every length of the shape `at` and of its members, by a name that says where it is: the cells of its frame and text block, the lengths of each row of its `Geometry` and `Connection`
/// sections (the cells whose unit is inches), and the margin a container holds in its `User` rows. The pin of the top-level shape is where it was dropped and is left out, and so are the
/// ends of a one-dimensional shape.
fn lengths(d: &Document, at: &diacraft_doc::ShapeRef, path: &str, top: bool, out: &mut BTreeMap<String, f64>) {
    let res = Resolver::new(d);
    let sheet = SheetRef::Shape(at.clone());
    let mut names: Vec<&str> = FRAME.into_iter().chain(TEXT_BLOCK).collect();
    if !top {
        names.extend(["PinX", "PinY"]);
    }
    for name in names {
        if let Some(n) = number_of(&res, &sheet, name) {
            out.insert(format!("{path}{name}"), n);
        }
    }
    for section in ["Geometry", "Connection", "User"] {
        for key in res.effective_sections(&sheet, section).unwrap_or_default() {
            for (r, row) in res.effective_rows(&sheet, &key).unwrap_or_default().iter().enumerate() {
                for (cell, found) in &row.cells {
                    if !found.formula.cell.is_some_and(|c| c.unit.as_deref() == Some("IN")) {
                        continue;
                    }
                    if let Some(n) = found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).filter(|n| n.is_finite()) {
                        out.insert(format!("{path}{section}{:?}#{r}.{}", key.ix, cell.as_str()), n);
                    }
                }
            }
        }
    }
    for (i, member) in res.effective_members(at).unwrap_or_default().into_iter().enumerate() {
        if let Member::Local(child) = member {
            lengths(d, &child, &format!("{path}m{i}."), false, out);
        }
    }
}

/// The lengths of the shape `id` that a drop on `page` made.
pub(crate) fn lengths_of(d: &Document, id: u32) -> BTreeMap<String, f64> {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap_or_else(|| panic!("no shape {id}"));
    let mut out = BTreeMap::new();
    lengths(d, &at, "", true, &mut out);
    out
}

/// Whether the drop of `master` is a shape of the master (BPMN's Pool is a structure made by code, a Swimlane is put into a list of lanes: their answer has no master).
fn is_instance(r: &Value) -> bool {
    !r["master"].is_null()
}

/// The lengths a drop of every master of `stencil` makes at the scale `k`, by the master's id: a master whose drop is no instance of it is left out (BPMN's Pool, a structure made by
/// code, is dropped at every scale all the same, and the drawing it makes is checked). A master drawn at a scale of its own is dropped at `k` times it ([`drop_at`]); with `blank`, a master [`on_blank_page`] is dropped on the blank
/// page instead.
/// The lengths the sweep compares, and the masters whose lengths it leaves to the family's tests because they keep a least size.
type Lengths = (BTreeMap<&'static str, BTreeMap<String, f64>>, BTreeSet<&'static str>);

fn stencil_lengths(stencil: &StencilSpec, k: f64, blank: bool) -> Lengths {
    let mut out = BTreeMap::new();
    let mut kept = BTreeSet::new();
    // A Separator on a bare page is refused, and so are the shapes that follow another.
    // A report master places no shape of its own but a report's table, and a master of a built group none but that group.
    for spec in stencil.masters().iter().filter(|spec| {
        !spec.id.starts_with("xfunc.separator")
            && spec.report().is_none()
            && spec.built().is_none()
            && !spec.is_pattern_only()
            && !diacraft_engine::schedule::follows_another(spec.id)
    }) {
        // A master compared with its blank page is dropped at the blank page for the base, else at `k` times its own scale ([`own_scale`], as measured it).
        let (s, r) = if on_blank_page(spec.id) {
            let mut s = page_at(if blank { 1.0 } else { k * own_scale(spec.id) });
            let r = drop_on(&mut s, spec.id);
            (s, r)
        } else {
            drop_at(k, spec.id)
        };
        if is_instance(&r) {
            if keeps_least_size(doc(&s), &r) {
                kept.insert(spec.id);
            } else {
                out.insert(spec.id, lengths_of(doc(&s), id_of(&r)));
            }
        }
        assert_eq!(check_session(&s), Ok(()), "{} at 1:{k}", spec.id);
    }
    (out, kept)
}

// ---- the sweep: the lengths on paper ----------------------------------------------------------------------------------------------------

/// Whether the cell `name` of `id` is of a text block that is as wide as its words: words keep their size on paper, so within the range they take more of the drawing's
/// units, and a measure's label is another number on a page of another scale. The sweeps hold every other length of these masters.
fn follows_its_words(id: &str, name: &str) -> bool {
    const WORDED: [&str; 8] = [
        "dimensioning-engineering.aligned-uneven",
        "dimensioning-engineering.aligned-out-uneven",
        "drawing-tools.horizontal-measure",
        "drawing-tools.vertical-measure",
        "ee-telecom.switching-stage",
        "ee-transmission-paths-classic.3-line-bus-elbow",
        // An actor's name hangs under the figure as wide as its words (M6, M6).
        "uml-communication.actor",
        "uml-usecase.actor",
    ];
    matches!(name, "TxtWidth" | "TxtLocPinX") && WORDED.contains(&id)
}

/// **The ruling, one stencil.** Every master of the stencil, dropped at 1:20, 1:100 and 20:1, has each of its lengths as long on paper as it is at 1:1: the frame, the text block, each row
/// of each section of geometry and of connection points, the margin of a container, in the shape and in every member. The test names each master that fails, with its first lengths that differ.
fn sweep_on_paper(stencil: &str) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let (base, base_kept) = stencil_lengths(spec, 1.0, true);
    assert!(!base.is_empty() || !base_kept.is_empty(), "{stencil}: no master was measured at 1:1 and none keeps a least size");
    let mut failed: Vec<String> = Vec::new();
    for page in BEYOND {
        let (scaled, scaled_kept) = stencil_lengths(spec, page, false);
        let kept: BTreeSet<&str> = base_kept.union(&scaled_kept).copied().collect();
        let ids: BTreeSet<&str> = base.keys().copied().chain(scaled.keys().copied()).collect();
        for id in ids {
            if kept.contains(id) {
                continue;
            }
            // A master compared with its blank page is on a page that many times its own scale: beyond the range of eight, as the base's 1:1 page is (`on_blank_page`).
            let k = if on_blank_page(id) { page * own_scale(id) } else { page };
            let (Some(at_one), Some(want)) = (base.get(id), scaled.get(id)) else {
                failed.push(format!(
                    "{id} at 1:{k}: {} at 1:1 and {} at the scale (a master whose drop stops making an instance at one scale)",
                    base.contains_key(id),
                    scaled.contains_key(id)
                ));
                continue;
            };
            let mut wrong: Vec<String> = Vec::new();
            if at_one.keys().ne(want.keys()) {
                wrong.push(format!("the cells differ: {:?}", at_one.keys().filter(|n| !want.contains_key(*n)).take(3).collect::<Vec<_>>()));
            }
            // A routed connector's geometry is the router's path, written to nine places of a drawing inch: at 1:0.05 its rounding is twenty times as long on paper. Its ends and the rows
            // its master gives it (connection points along the line) are held here all the same, and its path at 1:20 and 1:100.
            let routed = (k < 1.0 && find_master(id).is_some_and(|spec| spec.is_connector() && !spec.is_fixed_1d())) || notation_route(id);
            for (name, n) in want {
                if routed && name.starts_with("Geometry") || follows_its_words(id, name) {
                    continue;
                }
                if let Some(one) = at_one.get(name)
                    && !near(n / k, *one)
                {
                    wrong.push(format!("{name}: {} on paper against {one} at 1:1", n / k));
                }
            }
            if !wrong.is_empty() {
                let count = wrong.len();
                wrong.truncate(3);
                failed.push(format!("{id} at 1:{k}: {count} of {} lengths differ, e.g. {}", want.len(), wrong.join("; ")));
            }
        }
    }
    assert!(failed.is_empty(), "{stencil}: {} masters differ on paper:\n{}", failed.len(), failed.join("\n"));
}

/// Whether `id` is a routed relationship of the UML, database and data flow stencils, which drops along a slanted vector its spec records: the router's path between its ends,
/// the side its middle leg takes first, is the router's choice and not a length of the master, and that choice differs with the page's scale (a finding for the router's owner). Their ends,
/// frame, text block and points are held all the same.
fn notation_route(id: &str) -> bool {
    const STENCILS: [&str; 9] = [
        "uml-class.",
        "uml-component.",
        "uml-deployment.",
        "uml-usecase.",
        "uml-database.",
        "crows-foot.",
        "idef1x.",
        "entity-relationship.",
        "data-flow.",
    ];
    (STENCILS.iter().any(|p| id.starts_with(p)) || SQUARE.contains(&id))
        && find_master(id).is_some_and(|spec| spec.is_connector() && !spec.is_fixed_1d())
}

/// The Dynamic connectors that drop as far down as across (26 mm each way, or 25.4 mm): between such ends neither leg is the longer, and which the router takes first differs with the page's
/// scale, as for the others of [`notation_route`].
const SQUARE: [&str; 20] = [
    "computers-3d.dynamic-connector",
    "computers.dynamic-connector",
    "detailed-network-3d.dynamic-connector",
    "network-3d.dynamic-connector",
    "network-locations-3d.dynamic-connector",
    "network-symbols-3d.dynamic-connector",
    "network.dynamic-connector",
    "orgchart-raised.dynamic-connector",
    "orgchart-round.dynamic-connector",
    "orgchart-shaded.dynamic-connector",
    "orgchart-side-bar.dynamic-connector",
    "orgchart-spacious.dynamic-connector",
    "orgchart-split.dynamic-connector",
    "orgchart-stack.dynamic-connector",
    "orgchart-tab.dynamic-connector",
    "orgchart-underline.dynamic-connector",
    "orgchart.dynamic-connector",
    "rack-servers-3d.dynamic-connector",
    "servers-3d.dynamic-connector",
    "timeline.dynamic-connector",
];

/// **Within the range nothing changes**, one stencil: a drop at 1:2, 1:4, 1:8, 2:1 or 8:1 keeps the master's lengths in drawing units, which are the ones it has at 1:1.
fn sweep_within_range(stencil: &str) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let (base, base_kept) = stencil_lengths(spec, 1.0, false);
    assert!(!base.is_empty() || !base_kept.is_empty(), "{stencil}: no master was measured at 1:1 and none keeps a least size");
    let mut failed: Vec<String> = Vec::new();
    for k in WITHIN {
        let (scaled, scaled_kept) = stencil_lengths(spec, k, false);
        let kept: BTreeSet<&str> = base_kept.union(&scaled_kept).copied().collect();
        let ids: BTreeSet<&str> = base.keys().copied().chain(scaled.keys().copied()).collect();
        for id in ids {
            if kept.contains(id) {
                continue;
            }
            // A classifier is as tall as its items, and a Member as tall as its words need on this page: its height follows the page's scale within the range
            // (`stencil::uml_class::tests` holds the sum). Crow's Foot's entities are lists too (Entity with Keys drops an Entity), and an attribute as tall as its words need (
            // `tests/it/crows_foot_lists.rs`).
            if matches!(
                id,
                "uml-class.class"
                    | "uml-class.interface"
                    | "uml-class.enumeration"
                    | "crows-foot.entity"
                    | "crows-foot.entity-with-attributes"
                    | "crows-foot.entity-with-keys"
                    | "crows-foot.attribute"
                    | "crows-foot.primary-key-attribute"
            ) {
                continue;
            }
            let (Some(want), Some(got)) = (base.get(id), scaled.get(id)) else {
                failed.push(format!(
                    "{id} at 1:{k}: {} at 1:1 and {} at the scale (a master whose drop stops making an instance at one scale)",
                    base.contains_key(id),
                    scaled.contains_key(id)
                ));
                continue;
            };
            let wrong: Vec<String> = got
                .iter()
                .filter(|(name, _)| !(notation_route(id) && name.starts_with("Geometry") || follows_its_words(id, name)))
                .filter(|(name, n)| want.get(*name).is_some_and(|one| !near(**n, *one)))
                .map(|(name, n)| format!("{name}: {n}"))
                .collect();
            if got.keys().ne(want.keys()) || !wrong.is_empty() {
                failed.push(format!("{id} at 1:{k}: {:?}", wrong.iter().take(3).collect::<Vec<_>>()));
            }
        }
    }
    assert!(failed.is_empty(), "{stencil}: {} masters changed within the range:\n{}", failed.len(), failed.join("\n"));
}

// ---- the picture ------------------------------------------------------------------------------------------------------------------------

const PX_PER_INCH: f64 = 40.0;

/// A page at paper scale, as the renderer draws it.
fn render(s: &Session) -> Rendered {
    let d = doc(s);
    let page = first_page(d);
    let view = View::fit_page(d, page, PX_PER_INCH).expect("a view of the page");
    let r = Renderer::new().render(d, page, &view);
    // Dotted Line's round dots (pattern 23 at 0.24 pt, M13) and Weak reference's dots (pattern 3 at 0.24 pt, M13) repeat closer than a pixel in this view, so the renderer
    // draws those lines solid and says so.
    let said: Vec<String> = r
        .skipped
        .iter()
        .map(|k| format!("{k:?}"))
        .filter(|k| !(k.contains("DashesTooMany") && (k.contains("pattern 23") || k.contains("pattern 3 "))))
        .collect();
    assert!(said.is_empty(), "everything was drawn: {said:?}");
    r
}

/// How many pixels differ clearly (a channel by more than 100 of 255), and how many carry ink in either picture. The edge of a curve is anti-aliased from a number that is not the same at a
/// hundredth of the scale, so a pixel on it may differ by a little (up to 14 pixels of 240 on a stick figure's head differ by a fifth of a channel), but never by this much: where a corner is
/// round in one picture and square in the other, or a head is a fifth of an inch high in one and none in the other, a dozen pixels or a thousand differ clearly (measured with the factor of
/// the drop scale left out of every formula: no master that has a fixed length is under 2, and none that has not is over 0).
fn compare(a: &Rendered, b: &Rendered) -> (usize, usize) {
    // A page of a master drawn to scale is set at a ratio of its own (1:960 for a 1/4 in to the foot master at twenty times): its size on paper may round a pixel apart.
    assert!(a.width.abs_diff(b.width) <= 1 && a.height.abs_diff(b.height) <= 1, "the pages are the same size on paper");
    let (width, height) = (a.width.min(b.width) as usize, a.height.min(b.height) as usize);
    let (mut clear, mut ink) = (0, 0);
    let ((pixels_a, _), (pixels_b, _)) = (a.rgba_premul.as_chunks::<4>(), b.rgba_premul.as_chunks::<4>());
    let row = |pixels: &[[u8; 4]], w: u32, y: usize| pixels[y * w as usize..y * w as usize + width].to_vec();
    let rows_a: Vec<[u8; 4]> = (0..height).flat_map(|y| row(pixels_a, a.width, y)).collect();
    let rows_b: Vec<[u8; 4]> = (0..height).flat_map(|y| row(pixels_b, b.width, y)).collect();
    for (p, q) in rows_a.iter().zip(&rows_b) {
        let (dp, dq) = (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]) < 700, u32::from(q[0]) + u32::from(q[1]) + u32::from(q[2]) < 700);
        ink += usize::from(dp || dq);
        if p.iter().zip(q).any(|(x, y)| x.abs_diff(*y) > 100) {
            clear += 1;
        }
    }
    (clear, ink)
}

/// Writes the two pictures where `DIACRAFT_FIGURESCALE_DUMP` says, for a person to look at.
fn dump(name: &str, k: f64, a: &Rendered, b: &Rendered) {
    let Ok(dir) = std::env::var("DIACRAFT_FIGURESCALE_DUMP") else { return };
    for (tag, r) in [("one", a), (&format!("{k}"), b)] {
        let file = std::fs::File::create(format!("{dir}/{name}-{tag}.png")).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), r.width, r.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&r.rgba_premul).unwrap();
    }
}

/// The Automatic dimension's words are the length it measures, in drawing units, so they are not the same at two drawing scales: they are taken away before its figure is compared.
fn without_measured_words(s: &mut Session, master: &str, dropped: &Value) {
    // The Drawing Aids masters whose words are a measure in drawing units or the page's scale (dimensions, Room measure, the measure tools, Drawing scale, Scale symbol).
    let aids = master.starts_with("dimensioning-")
        || [
            "drawing-tools.measure-tool",
            "drawing-tools.horizontal-measure",
            "drawing-tools.vertical-measure",
            "annotations.drawing-scale",
            "annotations.scale-symbol",
        ]
        .contains(&master);
    if master == "callouts.automatic-dimension" || aids {
        run(s, "shape.set_text", json!({"id": id_of(dropped), "text": ""}));
    }
}

/// **The picture, one stencil.** Every master of the stencil that a drop makes an instance of, dropped on a page at 1:20 and at 1:100 and drawn at paper scale, is the picture it is at 1:1:
/// the same pixels, but for the anti-aliasing of an edge. (The sweep above is the exact check, in cells; this one reads what the renderer makes of them.)
fn sweep_picture(stencil: &str) {
    let spec = find_stencil(stencil).unwrap_or_else(|| panic!("no built-in stencil {stencil}"));
    let mut failed: Vec<String> = Vec::new();
    // A report master places no shape of its own but a report's table.
    for master in spec.masters().iter().filter(|spec| {
        !spec.id.starts_with("xfunc.separator")
            && spec.report().is_none()
            && spec.built().is_none()
            && !spec.is_pattern_only()
            && !notation_route(spec.id)
            && !diacraft_engine::schedule::follows_another(spec.id)
    }) {
        let (mut one, r) = if on_blank_page(master.id) {
            let mut one = page_at(1.0);
            let r = drop_on(&mut one, master.id);
            (one, r)
        } else {
            drop_at(1.0, master.id)
        };
        if !is_instance(&r) || keeps_least_size(doc(&one), &r) {
            continue;
        }
        without_measured_words(&mut one, master.id, &r);
        let picture = render(&one);
        for k in BEYOND {
            // A master compared with its blank page beside a page as far beyond its own scale (`on_blank_page`).
            let (mut s, r) = if on_blank_page(master.id) {
                let mut s = page_at(k * own_scale(master.id));
                let r = drop_on(&mut s, master.id);
                (s, r)
            } else {
                drop_at(k, master.id)
            };
            without_measured_words(&mut s, master.id, &r);
            let other = render(&s);
            let (clear, ink) = compare(&picture, &other);
            dump(master.id, k, &picture, &other);
            if clear > 1 {
                failed.push(format!("{} at 1:{k}: {clear} pixels differ clearly, of {ink} with ink", master.id));
            }
        }
    }
    assert!(failed.is_empty(), "{stencil}: {} pictures differ:\n{}", failed.len(), failed.join("\n"));
}

/// One family of tests for each shipped stencil, so that nextest runs the sweeps in parallel and each test stays well under the 120-second limit. The guard below holds the list to the
/// catalogue: a stencil added to the catalogue without a line here fails, and so does an id here that the catalogue no longer ships.
macro_rules! sweep_per_stencil {
    ($($test:ident => $stencil:literal),* $(,)?) => {
        $(
            mod $test {
                /// The lengths on paper of one stencil.
                #[test]
                fn on_paper() {
                    super::sweep_on_paper($stencil);
                }

                /// The lengths within the range of eight of one stencil.
                #[test]
                fn within_the_range() {
                    super::sweep_within_range($stencil);
                }

                /// The picture of one stencil.
                #[test]
                fn drawn() {
                    super::sweep_picture($stencil);
                }
            }
        )*

        /// The stencils the sweeps cover: today's shipped catalogue, one line (and one family of tests) each.
        const SWEPT_STENCILS: &[&str] = &[$($stencil),*];

        #[test]
        fn the_figure_scale_sweeps_cover_every_shipped_stencil() {
            let listed: BTreeSet<&str> = SWEPT_STENCILS.iter().copied().collect();
            let shipped: BTreeSet<&str> = stencils().iter().map(|s| s.id).collect();
            let missing: Vec<&str> = shipped.difference(&listed).copied().collect();
            assert!(missing.is_empty(), "stencils with no figure_scale sweep test: {missing:?}; add each to sweep_per_stencil!");
            let stale: Vec<&str> = listed.difference(&shipped).copied().collect();
            assert!(stale.is_empty(), "the figure_scale sweep names stencils the catalogue does not ship: {stale:?}");
            // The sweeps still cover the catalogue's masters, as the whole test's `base.len() > 100` said before the split: certified by measuring each stencil's masters at 1:1, as the sweeps do.
            let walked: usize = SWEPT_STENCILS
                .iter()
                .map(|stencil| stencil_lengths(find_stencil(stencil).unwrap(), 1.0, true).0.len())
                .sum();
            assert!(walked > 100, "the figure_scale sweep measures the catalogue's masters: {walked}");
        }
    };
}

sweep_per_stencil! {
    sweep_basic => "basic",
    sweep_flowchart => "flowchart",
    sweep_decorative => "decorative",
    sweep_arrows => "arrows",
    sweep_gane_sarson => "gane-sarson",
    sweep_cross_functional => "cross-functional",
    sweep_orgchart => "orgchart",
    sweep_uml_class => "uml-class",
    sweep_uml_usecase => "uml-usecase",
    sweep_uml_sequence => "uml-sequence",
    sweep_bpmn => "bpmn",
    sweep_c4 => "c4",
    sweep_network => "network",
    sweep_computers => "computers",
    sweep_crows_foot => "crows-foot",
    sweep_chen => "chen",
    sweep_embellishments => "embellishments",
    sweep_flowchart_misc => "flowchart-misc",
    sweep_idef0 => "idef0",
    sweep_sdl => "sdl",
    sweep_pin_marking => "pin-marking",
    sweep_process_steps => "process-steps",
    sweep_workflow_departments => "workflow-departments",
    sweep_workflow_departments_3d => "workflow-departments-3d",
    sweep_workflow_objects => "workflow-objects",
    sweep_workflow_objects_3d => "workflow-objects-3d",
    sweep_workflow_steps => "workflow-steps",
    sweep_workflow_steps_3d => "workflow-steps-3d",
    sweep_workflow_actions => "workflow-actions",
    sweep_workflow_actions_classic => "workflow-actions-classic",
    sweep_workflow_conditions => "workflow-conditions",
    sweep_workflow_conditions_classic => "workflow-conditions-classic",
    sweep_workflow_stages_steps => "workflow-stages-steps",
    sweep_workflow_terminators_classic => "workflow-terminators-classic",
    sweep_connectors => "connectors",
    sweep_callouts => "callouts",
    sweep_blocks => "blocks",
    sweep_blocks_raised => "blocks-raised",
    sweep_blocks_perspective => "blocks-perspective",
    sweep_graph_math => "graph-math",
    sweep_venn => "venn",
    sweep_uml_activity => "uml-activity",
    sweep_uml_state => "uml-state",
    sweep_uml_component => "uml-component",
    sweep_compliance => "compliance",
    sweep_epc => "epc",
    sweep_fault_tree => "fault-tree",
    sweep_cause_effect => "cause-effect",
    sweep_audit => "audit",
    sweep_it_service => "it-service",
    sweep_process_improvement => "process-improvement",
    sweep_house_of_quality => "house-of-quality",
    sweep_tqm => "tqm",
    sweep_value_stream => "value-stream",
    sweep_work_flow_diagram => "work-flow-diagram",
    sweep_drill_down => "drill-down",
    sweep_com_ole => "com-ole",
    sweep_enterprise_application => "enterprise-application",
    sweep_language_level => "language-level",
    sweep_memory_objects => "memory-objects",
    sweep_conceptual_web_site => "conceptual-web-site",
    sweep_web_site_map => "web-site-map",
    sweep_uml_deployment => "uml-deployment",
    sweep_uml_communication => "uml-communication",
    sweep_uml_database => "uml-database",
    sweep_idef1x => "idef1x",
    sweep_entity_relationship => "entity-relationship",
    sweep_object_relational => "object-relational",
    sweep_data_flow => "data-flow",
    sweep_yourdon_coad => "yourdon-coad",
    sweep_brainstorming => "brainstorming",
    sweep_legend => "legend",
    sweep_business_frameworks => "business-frameworks",
    sweep_sticky_notes => "sticky-notes",
    sweep_charting => "charting",
    sweep_marketing => "marketing",
    sweep_cycle => "cycle",
    sweep_matrix => "matrix",
    sweep_pyramid => "pyramid",
    sweep_calendar => "calendar",
    sweep_gantt => "gantt",
    sweep_pert => "pert",
    sweep_timeline => "timeline",
    sweep_network_3d => "network-3d",
    sweep_computers_3d => "computers-3d",
    sweep_network_symbols => "network-symbols",
    sweep_network_symbols_3d => "network-symbols-3d",
    sweep_network_locations => "network-locations",
    sweep_network_locations_3d => "network-locations-3d",
    sweep_servers => "servers",
    sweep_servers_3d => "servers-3d",
    sweep_detailed_network => "detailed-network",
    sweep_detailed_network_3d => "detailed-network-3d",
    sweep_rack_servers => "rack-servers",
    sweep_rack_servers_3d => "rack-servers-3d",
    sweep_rack_equipment => "rack-equipment",
    sweep_free_standing_equipment => "free-standing-equipment",
    sweep_network_room => "network-room",
    sweep_ldap => "ldap",
    sweep_space_plan_resources => "space-plan-resources",
    sweep_walls_doors_windows => "walls-doors-windows",
    sweep_walls_shell_structure => "walls-shell-structure",
    sweep_building_core => "building-core",
    sweep_electrical_telecom => "electrical-telecom",
    sweep_office_furniture => "office-furniture",
    sweep_office_accessories => "office-accessories",
    sweep_office_equipment => "office-equipment",
    sweep_cubicles => "cubicles",
    sweep_furniture => "furniture",
    sweep_appliances => "appliances",
    sweep_bath_kitchen => "bath-kitchen",
    sweep_cabinets => "cabinets",
    sweep_crime_scene_evidence => "crime-scene-evidence",
    sweep_crime_scene_indoor => "crime-scene-indoor",
    sweep_crime_scene_outdoor => "crime-scene-outdoor",
    sweep_building_core_classic => "building-core-classic",
    sweep_office_furniture_classic => "office-furniture-classic",
    sweep_office_accessories_classic => "office-accessories-classic",
    sweep_office_equipment_classic => "office-equipment-classic",
    sweep_cubicles_classic => "cubicles-classic",
    sweep_furniture_classic => "furniture-classic",
    sweep_appliances_classic => "appliances-classic",
    sweep_bath_kitchen_classic => "bath-kitchen-classic",
    sweep_cabinets_classic => "cabinets-classic",
    sweep_me_fluid_power_valve_assembly => "me-fluid-power-valve-assembly",
    sweep_me_fluid_power_equipment => "me-fluid-power-equipment",
    sweep_me_fluid_power_valves => "me-fluid-power-valves",
    sweep_me_fasteners_1 => "me-fasteners-1",
    sweep_me_fasteners_2 => "me-fasteners-2",
    sweep_me_springs_bearings => "me-springs-bearings",
    sweep_me_welding_symbols => "me-welding-symbols",
    sweep_me_gdt => "me-gdt",
    sweep_pe_equipment_general => "pe-equipment-general",
    sweep_pe_heat_exchangers => "pe-heat-exchangers",
    sweep_pe_pumps => "pe-pumps",
    sweep_pe_vessels => "pe-vessels",
    sweep_pe_instruments => "pe-instruments",
    sweep_pe_pipelines => "pe-pipelines",
    sweep_pe_valves_fittings => "pe-valves-fittings",
    sweep_pe_annotations => "pe-annotations",
    sweep_ee_fundamental_items => "ee-fundamental-items",
    sweep_ee_fundamental_items_classic => "ee-fundamental-items-classic",
    sweep_ee_semiconductors => "ee-semiconductors",
    sweep_ee_semiconductors_classic => "ee-semiconductors-classic",
    sweep_ee_switches_relays => "ee-switches-relays",
    sweep_ee_switches_relays_classic => "ee-switches-relays-classic",
    sweep_ee_transmission_paths => "ee-transmission-paths",
    sweep_ee_transmission_paths_classic => "ee-transmission-paths-classic",
    sweep_ee_qualifying_symbols => "ee-qualifying-symbols",
    sweep_ee_qualifying_symbols_classic => "ee-qualifying-symbols-classic",
    sweep_ee_ic_components => "ee-ic-components",
    sweep_ee_composite_assemblies => "ee-composite-assemblies",
    sweep_ee_analog_digital_logic => "ee-analog-digital-logic",
    sweep_ee_maintenance_symbols => "ee-maintenance-symbols",
    sweep_ee_maps_charts => "ee-maps-charts",
    sweep_ee_rotating_mechanical => "ee-rotating-mechanical",
    sweep_ee_telecom => "ee-telecom",
    sweep_ee_terminals_connectors => "ee-terminals-connectors",
    sweep_ee_transformers_windings => "ee-transformers-windings",
    sweep_ee_vhf_uhf_shf => "ee-vhf-uhf-shf",
    sweep_icons_accessibility => "icons-accessibility",
    sweep_icons_body_parts => "icons-body-parts",
    sweep_icons_bugs => "icons-bugs",
    sweep_icons_holidays => "icons-holidays",
    sweep_icons_landscape => "icons-landscape",
    sweep_icons_process => "icons-process",
    sweep_icons_games => "icons-games",
    sweep_ui_dialogs => "ui-dialogs",
    sweep_ui_toolbars => "ui-toolbars",
    sweep_ui_controls => "ui-controls",
    sweep_wireframe_web_containers => "wireframe-web-containers",
    sweep_wireframe_web_controls => "wireframe-web-controls",
    sweep_wireframe_web_media => "wireframe-web-media",
    sweep_wireframe_web_navigation => "wireframe-web-navigation",
    sweep_wireframe_web_text_and_annotations => "wireframe-web-text-and-annotations",
    sweep_wireframe_mobile_cards_and_containers => "wireframe-mobile-cards-and-containers",
    sweep_wireframe_mobile_controls => "wireframe-mobile-controls",
    sweep_wireframe_mobile_media => "wireframe-mobile-media",
    sweep_wireframe_mobile_navigation => "wireframe-mobile-navigation",
    sweep_wireframe_mobile_text_and_annotations => "wireframe-mobile-text-and-annotations",
    sweep_metro_shapes => "metro-shapes",
    sweep_irrigation => "irrigation",
    sweep_road_shapes => "road-shapes",
    sweep_parking_roads => "parking-roads",
    sweep_vehicles => "vehicles",
    sweep_site_accessories => "site-accessories",
    sweep_planting => "planting",
    sweep_garden_accessories => "garden-accessories",
    sweep_sport_fields_recreation => "sport-fields-recreation",
    sweep_points_of_interest => "points-of-interest",
    sweep_landmark_shapes => "landmark-shapes",
    sweep_recreation_shapes => "recreation-shapes",
    sweep_transportation_shapes => "transportation-shapes",
    sweep_directional_map_3d => "directional-map-3d",
    sweep_parking_roads_classic => "parking-roads-classic",
    sweep_vehicles_classic => "vehicles-classic",
    sweep_site_accessories_classic => "site-accessories-classic",
    sweep_planting_classic => "planting-classic",
    sweep_garden_accessories_classic => "garden-accessories-classic",
    sweep_sport_fields_recreation_classic => "sport-fields-recreation-classic",
    sweep_points_of_interest_classic => "points-of-interest-classic",
    sweep_hvac_ductwork => "hvac-ductwork",
    sweep_hvac_equipment => "hvac-equipment",
    sweep_registers_grills_diffusers => "registers-grills-diffusers",
    sweep_hvac_controls => "hvac-controls",
    sweep_hvac_controls_equipment => "hvac-controls-equipment",
    sweep_plumbing => "plumbing",
    sweep_pipes_1 => "pipes-1",
    sweep_pipes_2 => "pipes-2",
    sweep_valves_1 => "valves-1",
    sweep_valves_2 => "valves-2",
    sweep_shop_floor_machines => "shop-floor-machines",
    sweep_warehouse_shipping => "warehouse-shipping",
    sweep_shop_floor_storage => "shop-floor-storage",
    sweep_alarm_access_control => "alarm-access-control",
    sweep_initiation_annunciation => "initiation-annunciation",
    sweep_video_surveillance => "video-surveillance",
    sweep_data_legend => "data-legend",
    sweep_cloud => "cloud",
    sweep_ui_cursors => "ui-cursors",
    sweep_ui_common_icons => "ui-common-icons",
    sweep_ui_web_media_icons => "ui-web-media-icons",
    sweep_wireframe_common_icons => "wireframe-common-icons",
    sweep_wireframe_web_media_icons => "wireframe-web-media-icons",
    sweep_wireframe_cursors_gestures => "wireframe-cursors-gestures",
    sweep_cloud_ai => "cloud-ai",
    sweep_cloud_analytics => "cloud-analytics",
    sweep_cloud_apps_media => "cloud-apps-media",
    sweep_cloud_compute => "cloud-compute",
    sweep_cloud_containers => "cloud-containers",
    sweep_cloud_databases => "cloud-databases",
    sweep_cloud_devtools => "cloud-devtools",
    sweep_cloud_groups => "cloud-groups",
    sweep_cloud_integration => "cloud-integration",
    sweep_cloud_iot => "cloud-iot",
    sweep_cloud_management => "cloud-management",
    sweep_cloud_migration => "cloud-migration",
    sweep_cloud_networking => "cloud-networking",
    sweep_cloud_security => "cloud-security",
    sweep_cloud_specialised => "cloud-specialised",
    sweep_cloud_status => "cloud-status",
    sweep_cloud_storage => "cloud-storage",
    // The Drawing Aids stencils.
    sweep_annotations => "annotations",
    sweep_banners => "banners",
    sweep_line_patterns => "line-patterns",
    sweep_fill_patterns_scaled => "fill-patterns-scaled",
    sweep_fill_patterns_unscaled => "fill-patterns-unscaled",
    sweep_dimensioning_engineering => "dimensioning-engineering",
    sweep_drawing_tools => "drawing-tools",
    sweep_icon_sets => "icon-sets",
    sweep_symbols => "symbols",
    sweep_title_blocks => "title-blocks",
    sweep_dimensioning_architectural => "dimensioning-architectural",
    // The Infographics stencils.
    sweep_pictogram => "pictogram",
    sweep_statistical_infographic => "statistical-infographic",
    sweep_step_infographic => "step-infographic",
    sweep_todo_list => "todo-list",
    // Icons for Kubernetes.
    sweep_kubernetes => "kubernetes",
    sweep_residential_equipment => "residential-equipment",
    // The org chart family stencils.
    sweep_orgchart_compact => "orgchart-compact",
    sweep_orgchart_raised => "orgchart-raised",
    sweep_orgchart_round => "orgchart-round",
    sweep_orgchart_shaded => "orgchart-shaded",
    sweep_orgchart_side_bar => "orgchart-side-bar",
    sweep_orgchart_spacious => "orgchart-spacious",
    sweep_orgchart_split => "orgchart-split",
    sweep_orgchart_stack => "orgchart-stack",
    sweep_orgchart_tab => "orgchart-tab",
    sweep_orgchart_underline => "orgchart-underline",
    sweep_garden_planning => "garden-planning",
}

// ---- the formulas ---------------------------------------------------------------------------------------------------------------------------

/// The master of the drawing that a drop of the built-in master `id` copied in (found by its name: a drawing made here holds the masters it was dropped from and no others).
fn master_of<'a>(d: &'a Document, id: &str) -> Option<&'a diacraft_doc::Master> {
    let name = diacraft_engine::stencil::synthetic::legacy::master(id).or_else(|| find_master(id))?.name;
    d.masters.iter().find(|m| m.name.as_deref() == Some(name)).map(|m| &**m)
}

/// What the formula of a cell of the master `id` says, found in the master's own shape or in the member `member` of it (`None` for the top-level shape).
fn master_formula(d: &Document, master: &str, member: Option<usize>, cell: &str) -> Option<String> {
    let m = master_of(d, master)?;
    let top = m.shapes.get(0)?;
    let shape = match member {
        None => top,
        Some(i) => top.children.get(i)?,
    };
    shape.sheet.cell(cell).and_then(|c| c.formula.text().map(str::to_owned))
}

/// The factor of a length of a master's figure, as a formula says it: a shape that holds the cell reads its own, and a member of a group the group's, since no drop writes a factor on a
/// member. A cell found nowhere reads 0, so the formula falls back to 1 where there is none.
const OWN: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";
const GROUP: &str = "IF(Sheet.5!DropOnPageScale>0,Sheet.5!DropOnPageScale,1)";

#[test]
fn a_length_of_a_member_names_the_groups_factor_and_one_of_a_single_shape_its_own() {
    let mut s = blank_session();
    // The first batch's lifeline and package are test-only legacy masters now: their members are what this test reads.
    drop_on(&mut s, "legacy.uml-sequence.lifeline");
    drop_on(&mut s, "uml-sequence.fragment");
    drop_on(&mut s, "network.comm-link");
    drop_on(&mut s, "legacy.uml-class.package");
    let d = doc(&s);
    // The head of a lifeline is 0.4 inch tall, a stem is as tall as the lifeline less the head.
    assert_eq!(
        master_formula(d, "legacy.uml-sequence.lifeline", Some(0), "Height").as_deref(),
        Some(&*format!("GUARD(MAX(0,Sheet.5!Height-0.4*{GROUP}))"))
    );
    assert_eq!(
        master_formula(d, "legacy.uml-sequence.lifeline", Some(1), "Height").as_deref(),
        Some(&*format!("GUARD(MIN(0.4*{GROUP},Sheet.5!Height))"))
    );
    // The tag of a fragment: 0.6 by 0.25 inch, its middle 0.3 inch from the left and 0.125 under the top.
    assert_eq!(master_formula(d, "uml-sequence.fragment", Some(1), "Width").as_deref(), Some(&*format!("GUARD(0.6*{GROUP})")));
    assert_eq!(master_formula(d, "uml-sequence.fragment", Some(1), "Height").as_deref(), Some(&*format!("GUARD(0.25*{GROUP})")));
    assert_eq!(master_formula(d, "uml-sequence.fragment", Some(1), "PinX").as_deref(), Some(&*format!("GUARD(0.3*{GROUP})")));
    // The guard's width is `MAX(0.1,MIN(1,Sheet.5!Width-0.7))`, each length scaled.
    assert_eq!(
        master_formula(d, "uml-sequence.fragment", Some(2), "Width").as_deref(),
        Some(&*format!("GUARD(MAX(0.1*{GROUP},MIN(1*{GROUP},Sheet.5!Width-0.7*{GROUP})))"))
    );
    // A shape of one piece holds the factor itself: the Comm-link's frame is 7 mm across its line (M5), a length times the shape's factor, and its zigzag is shares
    // of that height.
    let zig = master_of(d, "network.comm-link").unwrap();
    let height = zig.shapes.get(0).unwrap().sheet.cell("Height").and_then(|c| c.formula.text().map(str::to_owned));
    assert_eq!(height.as_deref(), Some(&*format!("0.275590551*{OWN}")), "the frame's height is 7 mm times the shape's factor");
}

// ---- drawings that are older ----------------------------------------------------------------------------------------------------------

/// A drawing made by a file whose root style has no `DropOnPageScale` (every drawing before the ruling on F40): a cell found nowhere reads 0, so a formula that multiplied by it would take
/// every fixed length away. The formula reads 1 there, and the figure is the one it was.
fn old_root_session(k: f64) -> (Session, Dir) {
    let dir = Dir::new();
    let root = r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="EnableFillProps" V="1"/><Cell N="EnableLineProps" V="1"/><Cell N="EnableTextProps" V="1"/></StyleSheet>"#;
    let sheet = format!(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="{k}"/>"#);
    let drawing = VsdxBuilder::new().styles(root).page(PageSpec::new(1, "Page-1").sheet(&sheet)).build();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("old.vsdx", &drawing)}));
    (s, dir)
}

/// The masters of a few of each kind of figure: a group with members, a lifeline with its points, a rounded box, a tab, a one-dimensional zigzag and a container.
const KINDS: [&str; 8] = [
    "uml-sequence.lifeline",
    "uml-sequence.actor-lifeline",
    "uml-sequence.fragment",
    "bpmn.task",
    "c4.key",
    "uml-class.package",
    "network.comm-link",
    "c4.software-system",
];

/// The lengths of a drop of `master` on the first page of `s`.
fn dropped_lengths(s: &mut Session, master: &str) -> BTreeMap<String, f64> {
    let id = id_of(&drop_on(s, master));
    lengths_of(doc(s), id)
}

/// The lengths of a drop of `master` in a drawing of the built-in kind, at 1:1.
fn at_one_to_one(master: &str) -> BTreeMap<String, f64> {
    let mut s = blank_session();
    let r = drop_on(&mut s, master);
    lengths_of(doc(&s), id_of(&r))
}

#[test]
fn a_drawing_whose_root_has_no_factor_keeps_the_figures_it_had() {
    let (mut old, _dir) = old_root_session(1.0);
    assert!(doc(&old).styles.iter().find(|st| st.id == 0).unwrap().sheet.cell("DropOnPageScale").is_none(), "the root has no factor");
    for master in KINDS {
        let want = at_one_to_one(master);
        let got = dropped_lengths(&mut old, master);
        assert_eq!(got.len(), want.len(), "{master}");
        for (name, n) in &got {
            assert!(near(*n, want[name]), "{master} {name}: {n} in a drawing with no factor, {} in one that has it", want[name]);
        }
    }
    // Beyond the range the drop writes the factor on the shape, so the figure follows it as in any drawing.
    let (mut old, _dir) = old_root_session(100.0);
    let mut new = page_at(100.0);
    for master in KINDS {
        let a = dropped_lengths(&mut old, master);
        let b = dropped_lengths(&mut new, master);
        assert_eq!(a.len(), b.len(), "{master}");
        for (name, n) in &a {
            assert!(near(*n, b[name]), "{master} {name}: {n} in a drawing with no factor at 1:100, {} in one that has it", b[name]);
        }
    }
}

// ---- files ----------------------------------------------------------------------------------------------------------------------------------

/// How many cells of the shape and of its members hold a formula that names the factor of the drop scale (`DropOnPageScale`): the formulas a master's fixed lengths are written in.
fn factor_formulas(shape: &diacraft_doc::Shape) -> usize {
    let named = |c: &diacraft_doc::Cell| usize::from(c.formula.text().is_some_and(|f| f.contains("DropOnPageScale")));
    let own: usize = shape.sheet.cells.values().map(named).sum();
    let rows: usize = shape
        .sheet
        .sections
        .iter()
        .map(|sec| sec.rows.iter().map(|r| r.cells.values().map(named).sum::<usize>()).sum::<usize>() + sec.cells.values().map(named).sum::<usize>())
        .sum();
    own + rows + shape.children.iter().map(|c| factor_formulas(c)).sum::<usize>()
}

/// A master of each kind dropped at 1:100, saved in `file` and read again: each length on paper is the same, the master the file holds still writes its fixed lengths by the factor (so that a
/// shape dropped from it afterwards, or resized, is worked out by it), and a second save and read changes nothing. A one-dimensional shape's text block is
/// compared too, in every file (an `.odg` gave back the master's numbers for it).
fn trip(file: &str, master: &str) {
    let dir = Dir::new();
    let mut s = page_at(100.0);
    let id = id_of(&drop_on(&mut s, master));
    let before = lengths_of(doc(&s), id);
    let held = factor_formulas(master_of(doc(&s), master).unwrap().shapes.get(0).unwrap());
    assert!(held > 0, "{file} {master}: the master writes a fixed length by the factor");
    let path = dir.path(file);
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": path}));
    let read = doc(&t).pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let after = lengths_of(doc(&t), read);
    for (name, n) in &before {
        if let Some(m) = after.get(name) {
            assert!(near(*m, *n), "{file} {master} {name}: {m} after the reopen, {n} before");
        }
    }
    assert!(after.len() >= before.len() / 2, "{file} {master}: {} lengths read of {}", after.len(), before.len());
    assert_eq!(
        factor_formulas(master_of(doc(&t), master).unwrap().shapes.get(0).unwrap()),
        held,
        "{file} {master}: the master's formulas that name the factor are kept"
    );
    // A second save of what was read, and a read of that: the same lengths, the same master.
    let again = dir.path(&format!("again-{file}"));
    run(&mut t, "file.save_as", json!({"path": again}));
    let mut u = Session::isolated();
    run(&mut u, "file.open", json!({"path": again}));
    let second = doc(&u).pages.get(0).unwrap().shapes.get(0).unwrap().id;
    for (name, n) in &lengths_of(doc(&u), second) {
        if let Some(m) = after.get(name) {
            assert!(near(*m, *n), "{file} {master} {name}: {n} after a second trip, {m} after the first");
        }
    }
    assert_eq!(
        factor_formulas(master_of(doc(&u), master).unwrap().shapes.get(0).unwrap()),
        held,
        "{file} {master}: a second trip keeps the master's formulas"
    );
    assert_eq!(check_session(&t), Ok(()), "{file} {master}");
}

#[test]
fn the_lengths_survive_a_save_and_a_reopen_in_vsdx() {
    for master in KINDS {
        trip("figure.vsdx", master);
    }
}

#[test]
fn the_lengths_survive_a_save_and_a_reopen_in_diacraft() {
    for master in KINDS {
        trip("figure.diacraft", master);
    }
}

#[test]
fn the_lengths_survive_a_save_and_a_reopen_in_odg() {
    for master in KINDS {
        trip("figure.odg", master);
    }
}

/// The first `X` of the first `Geometry` section of the shape `id`: the corner of a rounded box, which starts its outline a corner's length in from the left.
fn first_x(d: &Document, id: u32) -> f64 {
    let at = d.find_shape(Owner::Page(first_page(d)), id).unwrap();
    let rows = Resolver::new(d).effective_rows(&SheetRef::Shape(at), &diacraft_doc::SectionKey::new("Geometry", Some(0))).unwrap();
    rows.first().and_then(|row| row.cells.iter().find(|(n, _)| n.as_str() == "X")).and_then(|(_, c)| c.value.cell?.value.as_ref()?.number()).unwrap()
}

/// **A shape resized after a reopen is worked out by the formulas it holds.** A shape of one piece reads its own factor, which every format keeps on the shape, so the corner of a C4 box dropped at
/// 1:100 (0.08 inch, 8 drawing units) is still that after the file is read and the shape is made wider. (A member of a group in an `.odg` is a shape of its own that names its group by the
/// group's `ID`: `scale_follow.rs` holds that.)
#[test]
fn a_shape_resized_after_a_reopen_keeps_its_corner_by_the_factor_in_every_format() {
    for file in ["corner.vsdx", "corner.diacraft", "corner.odg"] {
        let dir = Dir::new();
        let mut s = page_at(100.0);
        let id = id_of(&drop_on(&mut s, "c4.software-system"));
        assert!(near(first_x(doc(&s), id), 8.0), "{file}: the corner is 0.08 inch, 8 drawing units at 1:100");
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let page = first_page(doc(&t));
        let read = doc(&t).page(page).unwrap().shapes.get(0).unwrap().id;
        assert!(near(first_x(doc(&t), read), 8.0), "{file}: the corner after the reopen");
        let f = diacraft_engine::draw::shape_frame(doc(&t), page, read).unwrap();
        run(
            &mut t,
            "shape.resize",
            json!({"id": read, "page": page, "x": f.x / 100.0, "y": f.y / 100.0, "width": f.width * 1.5 / 100.0, "height": f.height / 100.0}),
        );
        let wider = diacraft_engine::draw::shape_frame(doc(&t), page, read).unwrap();
        assert!(near(wider.width, f.width * 1.5), "{file}: the shape is wider ({} drawing units)", wider.width);
        assert!(near(first_x(doc(&t), read), 8.0), "{file}: the corner is still 0.08 inch on paper after the resize");
    }
}
