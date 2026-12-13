//! `shape.flip` of a one-dimensional shape. A **plain line** (a one-dimensional shape with no master that is no connector) mirrors its
//! ends and toggles its `FlipY`. Every other one-dimensional shape (a dimension, a master's, a connector) mirrors its ends and keeps its flips. The lines here are a drawing file's: the Line
//! tool of DiaCraft draws a shape with a box, which flips as any such shape.

use diacraft_doc::{CellAddr, Document, Lookup, Owner};
use diacraft_engine::Session;
use diacraft_render::{Rendered, Renderer, View};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape, shape_with};
use serde_json::{Value as Json, json};

use crate::edit::{doc, id_of};
use crate::odg_build::{self, Dir, Drawing, open_bytes_in, open_drawing};
use crate::odg_file::save;
use crate::{Snapshot, blank_session, check_session, run, snapshot};

const PAGE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// Black, two hundredths of an inch: two pixel rows at 100 pixels an inch.
const LINE: &str = r##"<Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.02"/>"##;

type P = (f64, f64);

fn mm(v: f64) -> f64 {
    v / 25.4
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

/// The cells of a one-dimensional shape from `a` to `b` (inches), of height `height`: the ends, and the frame that follows them by formulas.
fn segment_cells(a: P, b: P, height: f64) -> String {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (width, angle) = (dx.hypot(dy), dy.atan2(dx));
    format!(
        r#"<Cell N="PinX" V="{px}" F="(BeginX+EndX)/2"/><Cell N="PinY" V="{py}" F="(BeginY+EndY)/2"/>
<Cell N="Width" V="{width}" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="{height}"/>
<Cell N="LocPinX" V="{lx}" F="Width*0.5"/><Cell N="LocPinY" V="{ly}" F="Height*0.5"/>
<Cell N="Angle" V="{angle}" F="ATAN2(EndY-BeginY,EndX-BeginX)"/>
<Cell N="BeginX" V="{ax}"/><Cell N="BeginY" V="{ay}"/><Cell N="EndX" V="{bx}"/><Cell N="EndY" V="{by}"/>{LINE}"#,
        px = (a.0 + b.0) / 2.0,
        py = (a.1 + b.1) / 2.0,
        lx = width / 2.0,
        ly = height / 2.0,
        ax = a.0,
        ay = a.1,
        bx = b.0,
        by = b.1,
    )
}

/// A line with no master, as a drawing file holds one, from `a` to `b`: the straight path along its own x axis, the text `T1` in a block 1 inch by half an inch at its middle, and
/// `extra` cells after the frame's. Every cell holds its value as a saved file does.
fn line(id: u32, a: P, b: P, extra: &str) -> String {
    let width = (b.0 - a.0).hypot(b.1 - a.1);
    shape_with(
        id,
        r#" Type="Shape""#,
        &format!(
            r#"{frame}<Cell N="FlipX" V="0"/>{extra}
<Cell N="TxtPinX" V="{half}" F="Width*0.5"/><Cell N="TxtPinY" V="0" F="Height*0.5"/><Cell N="TxtWidth" V="1"/><Cell N="TxtHeight" V="0.5"/>
<Cell N="TxtLocPinX" V="0.5" F="TxtWidth*0.5"/><Cell N="TxtLocPinY" V="0.25" F="TxtHeight*0.5"/><Cell N="TxtAngle" V="0"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="{width}" F="Width"/><Cell N="Y" V="0"/></Row></Section><Text>T1</Text>"#,
            frame = segment_cells(a, b, 0.0),
            half = width / 2.0,
        ),
    )
}

fn plain_line(id: u32, a: P, b: P) -> String {
    line(id, a, b, r#"<Cell N="FlipY" V="0"/>"#)
}

fn open_builder(builder: VsdxBuilder) -> (Session, Dir) {
    let dir = Dir::new();
    let s = open_bytes_in(&dir, "in.vsdx", &builder.build());
    (s, dir)
}

fn open_shapes(shapes: &str, connects: &str) -> (Session, Dir) {
    open_builder(VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(PAGE).shapes(shapes).connects(connects)))
}

fn flip(s: &mut Session, ids: &[u32], axis: &str) -> Json {
    run(s, "shape.flip", json!({ "ids": ids, "axis": axis }))
}

/// What a cell directly under shape `id` is now, by inheritance; 0 where nothing holds it. The shape is looked for on every page (a drawing read from `.odg` has its own page ids).
fn num(d: &Document, id: u32, cell: &str) -> f64 {
    let res = diacraft_doc::Resolver::new(d);
    let sheet = diacraft_doc::SheetRef::Shape(d.find_shape(Owner::Page(page_of(d, id)), id).unwrap());
    res.resolve(&sheet, &CellAddr::direct(cell))
        .and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number))
        .unwrap_or(0.0)
}

/// A command that changed nothing: the same drawing, no undo step, no revision.
#[track_caller]
fn assert_unchanged(s: &Session, before: &Snapshot, what: &str) {
    let now = snapshot(s);
    assert_eq!(now.document, before.document, "{what}: the document");
    assert_eq!((now.undo_steps, now.redo_steps, now.revision), (before.undo_steps, before.redo_steps, before.revision), "{what}: no step");
}

fn ends(d: &Document, id: u32) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|n| num(d, id, n))
}

#[track_caller]
fn same_ends(d: &Document, id: u32, want: [P; 2], what: &str) {
    let want = [want[0].0, want[0].1, want[1].0, want[1].1];
    let got = ends(d, id);
    assert!(got.iter().zip(&want).all(|(g, w)| near(*g, *w)), "{what}: the ends are {got:?} and should be {want:?}");
}

#[track_caller]
fn angle_is(d: &Document, id: u32, degrees: f64, what: &str) {
    let got = num(d, id, "Angle").to_degrees();
    // A half turn may be held either way round.
    let off = (got - degrees).rem_euclid(360.0);
    assert!(off < 1.0e-3 || 360.0 - off < 1.0e-3, "{what}: the angle is {got} and should be {degrees}");
}

/// `FlipX` and `FlipY` as the resolver reads them, 0 where nothing holds them.
fn flips(d: &Document, id: u32) -> (f64, f64) {
    (num(d, id, "FlipX"), num(d, id, "FlipY"))
}

/// The id of the page that holds shape `id`.
fn page_of(d: &Document, id: u32) -> u32 {
    d.pages.iter().find(|p| d.find_shape(Owner::Page(p.id), id).is_some()).unwrap_or_else(|| panic!("no page holds shape {id}")).id
}

/// Whether shape `id` holds the cell itself.
fn holds(d: &Document, id: u32, cell: &str) -> bool {
    let shape = d.shape(&d.find_shape(Owner::Page(page_of(d, id)), id).unwrap()).unwrap();
    matches!(shape.sheet.lookup(&CellAddr::direct(cell)), Lookup::Found(_))
}

fn undo_label(s: &Session) -> Option<&str> {
    s.history().and_then(|h| h.next_undo_label())
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |h| h.undo_len())
}

const A: P = (50.0 / 25.4, 80.0 / 25.4);
const B: P = (150.0 / 25.4, 80.0 / 25.4);

#[test]
fn a_plain_line_flipped_left_to_right_swaps_its_ends_and_toggles_its_vertical_flip_in_one_step() {
    let (mut s, _dir) = open_shapes(&plain_line(1, A, B), "");
    let before = doc(&s).clone();
    let steps = undo_steps(&s);
    assert_eq!(flip(&mut s, &[1], "horizontal"), json!({"page": 1, "flipped": 1}));
    let d = doc(&s);
    same_ends(d, 1, [B, A], "flipped");
    angle_is(d, 1, 180.0, "flipped");
    assert_eq!(flips(d, 1), (0.0, 1.0));
    assert!(near(num(d, 1, "PinX"), mm(100.0)) && near(num(d, 1, "PinY"), mm(80.0)), "the pin stays at the middle");
    assert!(near(num(d, 1, "Width"), mm(100.0)));
    assert_eq!((undo_steps(&s), undo_label(&s)), (steps + 1, Some("Flip Shape")));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one undo gives back every cell");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_level_plain_line_flipped_top_to_bottom_keeps_its_ends_and_a_second_flip_gives_the_flag_back() {
    let (mut s, _dir) = open_shapes(&plain_line(1, A, B), "");
    let before = doc(&s).clone();
    assert_eq!(flip(&mut s, &[1], "vertical")["flipped"], 1);
    let d = doc(&s);
    same_ends(d, 1, [A, B], "a level line is its own mirror");
    angle_is(d, 1, 0.0, "flipped");
    assert_eq!(flips(d, 1), (0.0, 1.0));
    assert_eq!(undo_label(&s), Some("Flip Shape"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    run(&mut s, "edit.redo", json!({}));
    flip(&mut s, &[1], "vertical");
    assert_eq!(flips(doc(&s), 1), (0.0, 0.0), "the flag is a toggle");
    same_ends(doc(&s), 1, [A, B], "flipped twice");
}

/// Where the point (`x`, `y`) of the frame of shape `id` is on the page: its pose, it.
fn on_page(d: &Document, id: u32, x: f64, y: f64) -> P {
    let (fx, fy) = flips(d, id);
    let sign = |f: f64| if f == 0.0 { 1.0 } else { -1.0 };
    let (u, v) = ((x - num(d, id, "LocPinX")) * sign(fx), (y - num(d, id, "LocPinY")) * sign(fy));
    let (sin, cos) = num(d, id, "Angle").sin_cos();
    (num(d, id, "PinX") + u * cos - v * sin, num(d, id, "PinY") + u * sin + v * cos)
}

#[test]
fn a_slanted_plain_line_with_a_peak_is_the_mirror_image_of_itself_after_each_flip() {
    // A line from (1, 1) to (4, 2) whose path goes through a peak off its middle, as an arc drawn as a line does: the peak must mirror too.
    let peak = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0.25" F="Height*0.5"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="0.8"/><Cell N="Y" V="0.5" F="Height"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="3.1622776601684" F="Width"/><Cell N="Y" V="0.25" F="Height*0.5"/></Row></Section>"#;
    // No `Type`: a file may leave it out.
    let xml = shape(1, &format!(r#"{}{peak}"#, segment_cells((1.0, 1.0), (4.0, 2.0), 0.5)));
    let (mut s, _dir) = open_shapes(&xml, "");
    let was = on_page(doc(&s), 1, 0.8, 0.5);
    keep_for_a_look(&mut s, "peak-1-drawn.png");
    flip(&mut s, &[1], "horizontal");
    keep_for_a_look(&mut s, "peak-2-horizontal.png");
    let now = on_page(doc(&s), 1, 0.8, 0.5);
    assert!(near(now.0, 5.0 - was.0) && near(now.1, was.1), "left to right: {was:?} to {now:?}");
    assert_eq!(flips(doc(&s), 1).1, 1.0);
    flip(&mut s, &[1], "vertical");
    let then = on_page(doc(&s), 1, 0.8, 0.5);
    assert!(near(then.0, now.0) && near(then.1, 3.0 - now.1), "top to bottom: {now:?} to {then:?}");
    assert_eq!(flips(doc(&s), 1), (0.0, 0.0), "a flip that held none has it after one flip and not after two");
}

#[test]
fn a_plain_line_in_a_set_mirrors_about_the_joint_box_and_toggles_beside_the_box() {
    let square = shape(
        2,
        r#"<Cell N="PinX" V="7"/><Cell N="PinY" V="5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>
<Cell N="FlipX" V="0"/><Cell N="FlipY" V="0"/>"#,
    );
    let (mut s, _dir) = open_shapes(&format!("{}{square}", plain_line(1, (1.0, 2.0), (3.0, 2.0))), "");
    // The joint box runs from 1 to 7.5 across: its middle is 4.25.
    assert_eq!(flip(&mut s, &[1, 2], "horizontal")["flipped"], 2);
    let d = doc(&s);
    same_ends(d, 1, [(7.5, 2.0), (5.5, 2.0)], "mirrored about 4.25");
    assert_eq!(flips(d, 1), (0.0, 1.0));
    assert_eq!(flips(d, 2), (1.0, 0.0), "the box flips as it did");
}

/// A box 1 by 1 with its pin at its middle and a connection point on each side.
fn glue_box(id: u32, x: f64, y: f64) -> String {
    shape(
        id,
        &format!(
            r#"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="{y}"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>
<Section N="Connection"><Row IX="0"><Cell N="X" V="1"/><Cell N="Y" V="0.5"/></Row></Section>"#
        ),
    )
}

#[test]
fn a_plain_line_with_both_ends_glued_has_nothing_to_flip_and_one_with_one_glued_flips_its_free_end() {
    let shapes = format!("{}{}{}", glue_box(2, 1.0, 5.0), glue_box(3, 5.0, 5.0), plain_line(1, (1.5, 5.0), (4.5, 5.0)));
    let connect = |cell: &str, to: u32| format!(r#"<Connect FromSheet="1" FromCell="{cell}" ToSheet="{to}" ToCell="Connections.X1" ToPart="100"/>"#);
    let both = format!("{}{}", connect("BeginX", 2), connect("EndX", 3));
    let (mut s, _dir) = open_shapes(&shapes, &both);
    let before = snapshot(&s);
    for axis in ["horizontal", "vertical"] {
        assert_eq!(flip(&mut s, &[1], axis)["flipped"], 0, "{axis}");
        assert_unchanged(&s, &before, axis);
    }
    let (mut s, _dir) = open_shapes(&shapes, &connect("BeginX", 2));
    assert_eq!(flip(&mut s, &[1], "vertical")["flipped"], 1);
    assert_eq!(flips(doc(&s), 1), (0.0, 1.0));
}

#[test]
fn a_plain_line_whose_vertical_flip_is_guarded_keeps_it_and_still_flips_its_ends() {
    let (mut s, _dir) = open_shapes(&line(1, (1.0, 1.0), (4.0, 2.0), r#"<Cell N="FlipY" V="0" F="GUARD(0)"/>"#), "");
    assert_eq!(flip(&mut s, &[1], "horizontal")["flipped"], 1);
    same_ends(doc(&s), 1, [(4.0, 1.0), (1.0, 2.0)], "flipped");
    assert_eq!(flips(doc(&s), 1), (0.0, 0.0));
}

// ---- the one-dimensional shapes whose flips stay -----------------------------------------------------------------------------------

/// The master's `Angle` of an aligned dimension follows the ends; a horizontal dimension's stays level whichever end is first. What holds it there in a real master is not known:
/// the guard here stands for it.
const ALIGNED: &str = "ATAN2(EndY-BeginY,EndX-BeginX)";
const HORIZONTAL: &str = "GUARD(0)";

/// A drawing file holding a dimension of a master: one-dimensional, from `a` to `b` (millimetres), its line above the ends, the flips on the master, `angle` the formula of its `Angle`.
fn dimension(a: P, b: P, angle: &str) -> (Session, Dir) {
    let (a, b) = ((mm(a.0), mm(a.1)), (mm(b.0), mm(b.1)));
    let path = r#"<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="0"/><Cell N="Y" V="0.28"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="1" F="Width"/><Cell N="Y" V="0.28"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="1" F="Width"/><Cell N="Y" V="0"/></Row></Section>"#;
    let master = shape_with(
        5,
        r#" Type="Shape""#,
        &format!(r#"{}<Cell N="FlipX" V="0"/><Cell N="FlipY" V="0"/>{path}"#, segment_cells((0.0, 0.0), (1.0, 0.0), 0.0).replace(ALIGNED, angle)),
    );
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let instance = shape_with(
        1,
        r#" Type="Shape" Master="2""#,
        &format!(
            r#"<Cell N="PinX" V="{px}" F="Inh"/><Cell N="PinY" V="{py}" F="Inh"/><Cell N="Width" V="{width}" F="Inh"/><Cell N="Angle" V="{angle}" F="Inh"/>
<Cell N="LocPinX" V="{half}" F="Inh"/><Cell N="BeginX" V="{ax}"/><Cell N="BeginY" V="{ay}"/><Cell N="EndX" V="{bx}"/><Cell N="EndY" V="{by}"/>"#,
            px = (a.0 + b.0) / 2.0,
            py = (a.1 + b.1) / 2.0,
            width = dx.hypot(dy),
            angle = dy.atan2(dx),
            half = dx.hypot(dy) / 2.0,
            ax = a.0,
            ay = a.1,
            bx = b.0,
            by = b.1,
        ),
    );
    open_builder(
        VsdxBuilder::new().master(MasterSpec::new(2, "Aligned").shapes(&master)).page(PageSpec::new(1, "Page-1").sheet(PAGE).shapes(&instance)),
    )
}

#[track_caller]
fn flags_stay_untouched(d: &Document, id: u32, what: &str) {
    assert_eq!(flips(d, id), (0.0, 0.0), "{what}");
    assert!(!holds(d, id, "FlipX") && !holds(d, id, "FlipY"), "{what}: no flip cell is gained");
}

#[test]
fn a_dimension_of_a_file_flips_its_ends_and_keeps_its_flips() {
    let (a, b) = ((50.0, 120.0), (130.0, 180.0));
    let at = |p: P| (mm(p.0), mm(p.1));
    let (mut s, _dir) = dimension(a, b, ALIGNED);
    angle_is(doc(&s), 1, 36.8699, "as read");
    let before = doc(&s).clone();
    assert_eq!(flip(&mut s, &[1], "horizontal")["flipped"], 1);
    same_ends(doc(&s), 1, [at((130.0, 120.0)), at((50.0, 180.0))], "left to right");
    angle_is(doc(&s), 1, 143.1301, "left to right");
    flags_stay_untouched(doc(&s), 1, "left to right");
    assert_eq!(undo_label(&s), Some("Flip Shape"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    assert_eq!(flip(&mut s, &[1], "vertical")["flipped"], 1);
    same_ends(doc(&s), 1, [at((50.0, 180.0)), at((130.0, 120.0))], "top to bottom");
    angle_is(doc(&s), 1, -36.8699, "top to bottom");
    flags_stay_untouched(doc(&s), 1, "top to bottom");
}

#[test]
fn a_level_dimension_swaps_its_ends_left_to_right_and_changes_nothing_top_to_bottom() {
    let (mut s, _dir) = dimension((50.0, 150.0), (150.0, 150.0), HORIZONTAL);
    let before = snapshot(&s);
    assert_eq!(flip(&mut s, &[1], "vertical")["flipped"], 0);
    assert_unchanged(&s, &before, "a level dimension top to bottom");
    assert_eq!(flip(&mut s, &[1], "horizontal")["flipped"], 1);
    same_ends(doc(&s), 1, [(mm(150.0), mm(150.0)), (mm(50.0), mm(150.0))], "left to right");
    angle_is(doc(&s), 1, 0.0, "its own angle stays");
    flags_stay_untouched(doc(&s), 1, "left to right");
}

const MEASURE: &str = r#"<draw:measure draw:style-name="gr1" draw:layer="layout" draw:name="M" svg:x1="1in" svg:y1="3in" svg:x2="3in" svg:y2="2in"><text:p/></draw:measure>"#;

const CONNECTOR: &str = r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="C" svg:x1="1in" svg:y1="5in" svg:x2="3in" svg:y2="4in" draw:type="line"><text:p/></draw:connector>"#;

const ODG_LINE: &str = r#"<draw:line draw:style-name="gr1" draw:layer="layout" draw:name="L" svg:x1="1in" svg:y1="3in" svg:x2="3in" svg:y2="3in"><text:p>T1</text:p></draw:line>"#;

#[test]
fn an_odg_dimension_and_an_odg_connector_flip_their_ends_and_keep_their_flips() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!("{MEASURE}{CONNECTOR}")));
    for name in ["M", "C"] {
        for axis in ["horizontal", "vertical"] {
            let id = odg_build::id_of(doc(&s), 0, name);
            let was = ends(doc(&s), id);
            assert_eq!(flip(&mut s, &[id], axis)["flipped"], 1, "{name} {axis}");
            let now = ends(doc(&s), id);
            let (across, along) = if axis == "horizontal" { (0, 1) } else { (1, 0) };
            assert!(near(now[across] + was[across], was[across] + was[across + 2]), "{name} {axis}: the begin is mirrored: {was:?} {now:?}");
            assert!(near(now[along], was[along]) && near(now[along + 2], was[along + 2]), "{name} {axis}: {was:?} {now:?}");
            flags_stay_untouched(doc(&s), id, &format!("{name} {axis}"));
        }
    }
}

#[test]
fn a_connector_and_a_master_arrow_flip_their_ends_and_keep_their_flips() {
    let mut s = blank_session();
    let made = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 3.0}, "to": {"x": 6.0, "y": 5.0}})));
    let arrow = id_of(&run(&mut s, "shape.drop", json!({"master": "connectors.1-d-single", "page": 1, "x": 4.0, "y": 7.0})));
    for id in [made, arrow] {
        for axis in ["horizontal", "vertical"] {
            let was = (flips(doc(&s), id), holds(doc(&s), id, "FlipX"), holds(doc(&s), id, "FlipY"));
            flip(&mut s, &[id], axis);
            assert_eq!((flips(doc(&s), id), holds(doc(&s), id, "FlipX"), holds(doc(&s), id, "FlipY")), was, "{id} {axis}");
        }
    }
    // A connector of a file that holds no route of DiaCraft's: the routable flag of `ObjType` makes it one.
    let (mut t, _dir) = open_shapes(&line(1, (1.0, 1.0), (4.0, 2.0), r#"<Cell N="FlipY" V="0"/><Cell N="ObjType" V="2"/>"#), "");
    for axis in ["horizontal", "vertical"] {
        assert_eq!(flip(&mut t, &[1], axis)["flipped"], 1);
        assert_eq!(flips(doc(&t), 1), (0.0, 0.0), "{axis}");
    }
}

// ---- the text and the files --------------------------------------------------------------------------------------------------------

const PX_PER_INCH: f64 = 100.0;

fn render(s: &Session, page: u32) -> Rendered {
    let d = s.document().unwrap();
    Renderer::new().render(d, page, &View::fit_page(d, page, PX_PER_INCH).unwrap())
}

/// Writes the first page as a PNG into the folder `FLIPLINE_OUT` names, for a look by eye; nothing when it names none.
fn keep_for_a_look(s: &mut Session, name: &str) {
    if let Ok(folder) = std::env::var("FLIPLINE_OUT") {
        run(s, "file.export", json!({"path": std::path::Path::new(&folder).join(name), "dpi": 100}));
    }
}

/// The dark pixels of the 100 by 60 pixels round the point (`x`, `y`) of the page (inches), row by row from the top.
fn dark(r: &Rendered, x: f64, y: f64) -> Vec<bool> {
    let (width, height) = (r.width as usize, r.height as usize);
    let (left, top) = ((x * PX_PER_INCH).round() as usize - 50, height - (y * PX_PER_INCH).round() as usize - 30);
    (0..60)
        .flat_map(|row| (0..100).map(move |col| (row, col)))
        .map(|(row, col)| {
            let at = ((top + row) * width + left + col) * 4;
            r.rgba_premul.get(at + 3).copied().unwrap_or(0) > 128 && r.rgba_premul[at..at + 3].iter().map(|v| u32::from(*v)).sum::<u32>() < 600
        })
        .collect()
}

fn differing(a: &[bool], b: &[bool]) -> usize {
    a.iter().zip(b).filter(|(a, b)| a != b).count()
}

/// The dark pixels that are not the line's own rows (the four about its middle): the text's.
fn text_ink(mask: &[bool]) -> usize {
    mask.iter().enumerate().filter(|(i, on)| **on && !(28..32).contains(&(i / 100))).count()
}

#[test]
fn the_text_of_a_flipped_plain_line_is_turned_as_the_angle_says_and_never_mirrored() {
    let (mut s, _dir) = open_shapes(&plain_line(1, (2.0, 3.0), (6.0, 3.0)), "");
    keep_for_a_look(&mut s, "text-1-drawn.png");
    let upright = dark(&render(&s, 1), 4.0, 3.0);
    let ink = text_ink(&upright);
    assert!(ink > 30, "the word is inked: {ink}");
    let half_turned: Vec<bool> = upright.iter().rev().copied().collect();
    assert!(differing(&upright, &half_turned) > ink / 2, "the word looks different upside down");

    flip(&mut s, &[1], "vertical");
    assert_eq!(flips(doc(&s), 1), (0.0, 1.0), "the line is drawn with its vertical flip on");
    keep_for_a_look(&mut s, "text-2-vertical.png");
    let after = dark(&render(&s, 1), 4.0, 3.0);
    assert!(differing(&after, &upright) * 5 < ink, "flipped top to bottom the word is upright and where it was: {}", differing(&after, &upright));
    flip(&mut s, &[1], "vertical");

    flip(&mut s, &[1], "horizontal");
    assert_eq!(flips(doc(&s), 1), (0.0, 1.0), "the line is drawn with its vertical flip on");
    keep_for_a_look(&mut s, "text-3-horizontal.png");
    let after = dark(&render(&s, 1), 4.0, 3.0);
    assert!(
        differing(&after, &half_turned) * 5 < ink,
        "flipped left to right the word is upside down on the line and not mirrored: {} of {ink} off a half turn, {} off the upright word",
        differing(&after, &half_turned),
        differing(&after, &upright)
    );
}

/// Opens what `s` saves as `name` in a new session.
fn through(s: &mut Session, dir: &Dir, name: &str) -> Session {
    let path = dir.path(name);
    run(s, "file.save_as", json!({ "path": path }));
    let mut read = Session::isolated();
    run(&mut read, "file.open", json!({ "path": path }));
    assert_eq!(check_session(&read), Ok(()), "{name}");
    read
}

/// The one shape of the first page.
fn only(d: &Document) -> (u32, u32) {
    let page = d.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    (page.id, page.shapes.get(0).unwrap().id)
}

#[track_caller]
fn same_cells(want: &Document, got: &Document, what: &str) {
    let (a, b) = (only(want).1, only(got).1);
    for name in ["BeginX", "BeginY", "EndX", "EndY", "Width"] {
        assert!((num(want, a, name) - num(got, b, name)).abs() < 1.0e-4, "{what} {name}: {} and {}", num(want, a, name), num(got, b, name));
    }
    angle_is(got, b, num(want, a, "Angle").to_degrees(), what);
    assert_eq!(flips(got, b), flips(want, a), "{what}: the flips");
}

#[test]
fn a_flipped_plain_line_keeps_its_cells_and_its_look_through_each_format() {
    for axis in ["horizontal", "vertical"] {
        let (mut s, dir) = open_shapes(&plain_line(1, (2.0, 3.0), (6.0, 3.0)), "");
        flip(&mut s, &[1], axis);
        assert_eq!(flips(doc(&s), 1), (0.0, 1.0), "{axis}");
        let session = doc(&s).clone();
        let look = dark(&render(&s, only(&session).0), 4.0, 3.0);
        let ink = text_ink(&look);
        for name in ["out.vsdx", "out.diacraft", "out.odg"] {
            let what = format!("{axis} {name}");
            let (mut source, _d) = open_shapes(&plain_line(1, (2.0, 3.0), (6.0, 3.0)), "");
            flip(&mut source, &[1], axis);
            let read = through(&mut source, &dir, &format!("{axis}-{name}"));
            same_cells(&session, doc(&read), &what);
            let read_look = dark(&render(&read, only(doc(&read)).0), 4.0, 3.0);
            assert!(differing(&look, &read_look) * 5 < ink, "{what}: the look is the same: {} of {ink} off", differing(&look, &read_look));
        }
    }
}

#[test]
fn a_flipped_line_of_an_odg_keeps_its_flip_through_a_save_into_the_file_and_each_format() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(ODG_LINE));
    let id = odg_build::id_of(doc(&s), 0, "L");
    flip(&mut s, &[id], "horizontal");
    assert_eq!(flips(doc(&s), id), (0.0, 1.0));
    angle_is(doc(&s), id, 180.0, "flipped");
    let session = doc(&s).clone();

    save(&mut s);
    let bytes = dir.read("a.odg");
    assert!(odg_build::content_of(&bytes).contains("<draw:line "), "a line stays a line");
    let mut read = open_bytes_in(&dir, "b.odg", &bytes);
    same_cells(&session, doc(&read), "saved into the file");
    for name in ["copy.odg", "copy.diacraft", "copy.vsdx"] {
        let mut source = open_bytes_in(&dir, &format!("from-{name}.odg"), &bytes);
        same_cells(&session, doc(&through(&mut source, &dir, name)), name);
    }

    // Flipped back top to bottom and saved into the file again: the flag is off in the file too.
    let id = only(doc(&read)).1;
    flip(&mut read, &[id], "vertical");
    assert_eq!(flips(doc(&read), id), (0.0, 0.0));
    let session = doc(&read).clone();
    save(&mut read);
    same_cells(&session, doc(&open_bytes_in(&dir, "c.odg", &dir.read("b.odg"))), "flipped back");
}
