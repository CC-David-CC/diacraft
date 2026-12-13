//! **Raised bed gardens**: the rules that follow an edit of a plant or a
//! bed, and `garden.repeat`. The plants and the bed are synthetic masters made here as describe them, in a stencil file that a session opens as it opens any other.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellName, Cells, Document, Master, RawAttrs, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value as Held};
use diacraft_engine::Session;
use diacraft_engine::draw::{self, garden};
use proptest::prelude::*;
use serde_json::{Value, json};

use crate::{blank_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------------------------------------ the masters of a test

/// A scratch folder under `TMPDIR`, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-garden-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn number(n: f64) -> Cell {
    Cell::constant(Held::from_text(&format!("{n}")))
}

fn inches(n: f64) -> Cell {
    number(n).with_unit("IN")
}

fn string(text: &str) -> Cell {
    Cell::constant(Held::from_text(text)).with_unit("STR")
}

fn formula(source: &str, value: f64) -> Cell {
    Cell::with_formula(source, Some(Held::from_text(&format!("{value}")))).with_unit("IN")
}

fn cells(list: Vec<(&str, Cell)>) -> Cells {
    list.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect()
}

fn named_row(name: &str, list: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { name: Some(Arc::from(name)), cells: cells(list), ..Row::default() })
}

fn indexed_row(ix: u32, row_type: Option<&str>, list: Vec<(&str, Cell)>) -> Arc<Row> {
    Arc::new(Row { ix: Some(ix), row_type: row_type.map(Arc::from), cells: cells(list), ..Row::default() })
}

fn section(name: &str, ix: Option<u32>, flags: Vec<(&str, Cell)>, rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut s = Section { cells: cells(flags), ..Section::new(name, ix) };
    for row in rows {
        s.append_row(row);
    }
    Arc::new(s)
}

/// A rectangle of the member's box, drawn with relative rows, as writes one.
fn rectangle(flags: Vec<(&str, Cell)>) -> Arc<Section> {
    let corner = |ix: u32, kind: &str, x: f64, y: f64| indexed_row(ix, Some(kind), vec![("X", number(x)), ("Y", number(y))]);
    section(
        "Geometry",
        Some(0),
        flags,
        vec![
            corner(1, "RelMoveTo", 0.0, 0.0),
            corner(2, "RelLineTo", 1.0, 0.0),
            corner(3, "RelLineTo", 1.0, 1.0),
            corner(4, "RelLineTo", 0.0, 1.0),
            corner(5, "RelLineTo", 0.0, 0.0),
        ],
    )
}

/// A member of a plant's master: its frame is the formulas of the group's size, each protected.
fn member(id: u32, name: &str, frame: [&str; 4], sections: Vec<Arc<Section>>, extra: Vec<(&str, Cell)>) -> Arc<Shape> {
    let [px, py, w, h] = frame;
    let mut list = vec![
        ("PinX", formula(&format!("GUARD({px})"), 0.5)),
        ("PinY", formula(&format!("GUARD({py})"), 0.5)),
        ("Width", formula(&format!("GUARD({w})"), 1.0)),
        ("Height", formula(&format!("GUARD({h})"), 1.0)),
        ("LocPinX", formula("Width*0.5", 0.5)),
        ("LocPinY", formula("Height*0.5", 0.5)),
    ];
    list.extend(extra);
    let mut sheet = Sheet { cells: cells(list), ..Sheet::default() };
    for s in sections {
        sheet.push_section(s);
    }
    Arc::new(Shape { name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), sheet: Arc::new(sheet), ..Shape::new(id) })
}

/// The data of one of the four crops of a plant's master: spacing in inches (0 for none), germination from and to.
#[derive(Clone, Copy)]
struct Crop {
    name: &'static str,
    spacing: f64,
    germ: (u32, u32),
}

const RADISH: Crop = Crop { name: "Cherry Bell Radish", spacing: 6.0, germ: (4, 7) };
const LETTUCE: Crop = Crop { name: "Bibb Lettuce", spacing: 12.0, germ: (7, 10) };
const CARROT: Crop = Crop { name: "Carrot", spacing: 6.0, germ: (10, 18) };
const BEET: Crop = Crop { name: "Beet", spacing: 8.0, germ: (5, 10) };
/// A crop of the complete collection: it has no spacing, dates or days.
const BARE: Crop = Crop { name: "Sweet Corn", spacing: 0.0, germ: (0, 0) };
const CROPS: [Crop; 5] = [RADISH, LETTUCE, CARROT, BEET, BARE];

fn data_row(name: &str, kind: f64, value: Cell, format: &str, key: &str) -> Arc<Row> {
    named_row(
        name,
        vec![
            ("Label", string(name)),
            ("Type", number(kind)),
            ("Value", value),
            ("Format", string(format)),
            ("SortKey", string(key)),
            ("Invisible", number(0.0)),
            ("Verify", number(1.0)),
        ],
    )
}

/// The plant's group: the group 5, the footprint 6, one art member 7 and the dates 8.
fn plant_shape(crop: Crop) -> Shape {
    let size = "GUARD(IF(Prop.Spacing>0,Prop.Spacing,1*IF(DropOnPageScale>0,DropOnPageScale,1)))";
    let mut sheet = Sheet {
        cells: cells(vec![
            ("PinX", inches(1.0)),
            ("PinY", inches(1.0)),
            ("Width", formula(size, 1.0)),
            ("Height", formula("GUARD(Width)", 1.0)),
            ("LocPinX", formula("Width*0.5", 0.5)),
            ("LocPinY", formula("Height*0.5", 0.5)),
            ("FillPattern", number(0.0)),
            ("LinePattern", number(0.0)),
            ("LockAspect", number(1.0)),
            ("LockRotate", number(1.0)),
            ("SelectMode", number(1.0)),
            ("IsTextEditTarget", number(0.0)),
            ("ObjType", number(4.0)),
        ]),
        ..Sheet::default()
    };
    let tint = Cell::with_formula("RGB(112,146,86)", Some(Held::from_text("#709256")));
    let user = section(
        "User",
        None,
        vec![],
        vec![
            named_row("DiaCraftPart", vec![("Value", string("plant"))]),
            named_row("Block", vec![("Value", number(0.0))]),
            named_row("BlockRow", vec![("Value", number(0.0))]),
            named_row("BlockColumn", vec![("Value", number(0.0))]),
            named_row("Tint", vec![("Value", tint)]),
        ],
    );
    let spacing = if crop.spacing > 0.0 { inches(crop.spacing) } else { number(0.0).with_unit("IN") };
    let data = section(
        "Property",
        None,
        vec![],
        vec![
            data_row("Variety", 0.0, string(crop.name), "", "0001"),
            data_row("Spacing", 2.0, spacing, "0.## u", "0002"),
            data_row("Sown", 5.0, number(0.0), "yyyy-MM-dd", "0003"),
            data_row("GermMin", 2.0, number(f64::from(crop.germ.0)), "0", "0004"),
            data_row("GermMax", 2.0, number(f64::from(crop.germ.1)), "0", "0005"),
        ],
    );
    let actions = section("Actions", None, vec![], vec![named_row("RepeatPlants", vec![("Menu", string("Repeat Plants..."))])]);
    for s in [user, data, actions] {
        sheet.push_section(s);
    }
    let footprint = member(
        6,
        "Footprint",
        ["Sheet.5!Width*0.5", "Sheet.5!Height*0.5", "Sheet.5!Width", "Sheet.5!Height"],
        vec![section(
            "Geometry",
            Some(0),
            vec![("NoShow", Cell::with_formula("Sheet.5!Prop.Spacing<=0", Some(Held::from_text("0"))))],
            vec![indexed_row(
                1,
                Some("Ellipse"),
                vec![
                    ("X", formula("Width*0.5", 0.5)),
                    ("Y", formula("Height*0.5", 0.5)),
                    ("A", formula("Width*1", 1.0)),
                    ("B", formula("Height*0.5", 0.5)),
                    ("C", formula("Width*0.5", 0.5)),
                    ("D", formula("Height*1", 1.0)),
                ],
            )],
        )],
        vec![
            ("FillPattern", number(0.0)),
            ("LinePattern", number(2.0)),
            ("LineColor", Cell::with_formula("Sheet.5!User.Tint", Some(Held::from_text("#709256")))),
        ],
    );
    let art = member(
        7,
        "Art 1",
        [
            "Sheet.5!Width*0.5",
            "Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.7,0.5)",
            "Sheet.5!Width*IF(Sheet.5!Prop.Spacing>0,0.6,1)",
            "Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.6,1)",
        ],
        vec![rectangle(vec![("NoFill", number(0.0)), ("NoLine", number(1.0))])],
        vec![("LinePattern", number(0.0)), ("FillPattern", number(1.0)), ("FillForegnd", Cell::constant(Held::from_text("#3a7a2f")))],
    );
    let mut dates = member(
        8,
        "Dates",
        ["Sheet.5!Width*0.5", "Sheet.5!Height*0.2", "Sheet.5!Width", "Sheet.5!Height*0.4"],
        vec![
            rectangle(vec![("NoFill", number(1.0)), ("NoLine", number(1.0))]),
            section(
                "Character",
                None,
                vec![],
                vec![indexed_row(0, None, vec![("Size", number(6.0 / 72.0).with_unit("PT")), ("Color", Cell::constant(Held::from_text("#1f3a2d")))])],
            ),
            section("Paragraph", None, vec![], vec![indexed_row(0, None, vec![("HorzAlign", number(1.0))])]),
        ],
        vec![
            ("LeftMargin", inches(0.0)),
            ("RightMargin", inches(0.0)),
            ("TopMargin", inches(0.0)),
            ("BottomMargin", inches(0.0)),
            ("VerticalAlign", number(1.0)),
            ("LockTextEdit", number(1.0)),
        ],
    );
    Arc::make_mut(&mut dates).kind = ShapeType::Shape;
    Shape {
        kind: ShapeType::Group,
        name: Some(Arc::from(crop.name)),
        name_u: Some(Arc::from(crop.name)),
        sheet: Arc::new(sheet),
        children: ShapeList::from_vec(vec![footprint, art, dates]),
        ..Shape::new(5)
    }
}

/// The bed: a rectangle whose size is its two Shape Data rows.
fn bed_shape() -> Shape {
    let mut sheet = Sheet {
        cells: cells(vec![
            ("PinX", inches(1.0)),
            ("PinY", inches(1.0)),
            ("Width", formula("GUARD(Prop.BedLength)", 72.0)),
            ("Height", formula("GUARD(Prop.BedWidth)", 36.0)),
            ("LocPinX", formula("Width*0.5", 36.0)),
            ("LocPinY", formula("Height*0.5", 18.0)),
        ]),
        ..Sheet::default()
    };
    sheet.push_section(section("User", None, vec![], vec![named_row("DiaCraftPart", vec![("Value", string("bed"))])]));
    sheet.push_section(section(
        "Property",
        None,
        vec![],
        vec![data_row("BedLength", 2.0, inches(72.0), "0.## u", "0001"), data_row("BedWidth", 2.0, inches(36.0), "0.## u", "0002")],
    ));
    sheet.push_section(rectangle(vec![]));
    Shape { name: Some(Arc::from("Raised Bed")), name_u: Some(Arc::from("Raised Bed")), sheet: Arc::new(sheet), ..Shape::new(5) }
}

/// The bytes of a stencil of the plants of [`CROPS`] (by their names) and the bed.
fn stencil_bytes() -> Vec<u8> {
    let mut doc = Document::new_blank();
    doc.title = "Garden Test".into();
    let mut shapes: Vec<(&str, Shape)> = CROPS.iter().map(|crop| (crop.name, plant_shape(*crop))).collect();
    shapes.push(("Raised Bed", bed_shape()));
    for (k, (name, shape)) in shapes.into_iter().enumerate() {
        let id = u32::try_from(k).unwrap() + 1;
        let guid = format!("{{0D0BAAAA-0000-4000-8000-{id:012X}}}");
        let mut raw = RawAttrs::default();
        raw.push("BaseID", &guid);
        let page_sheet = Sheet { cells: cells(vec![("PageScale", inches(1.0)), ("DrawingScale", inches(1.0))]), ..Sheet::default() };
        doc.add_master(Master {
            id,
            name: Some(Arc::from(name)),
            name_u: Some(Arc::from(name)),
            unique_id: Some(Arc::from(guid.as_str())),
            sheet: Arc::new(page_sheet),
            shapes: ShapeList::from_vec(vec![Arc::new(shape)]),
            raw,
            ..Master::default()
        })
        .unwrap();
    }
    let options =
        diacraft_native::WriteOptions { kind: diacraft_native::Kind::Stencil, written_by: "DiaCraft garden test".to_owned(), ..Default::default() };
    diacraft_native::write(&doc, &diacraft_native::State::default(), None, &options).unwrap().bytes
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the drawing of a test

/// A drawing at the template's scale (1 inch to 1 foot), with the test stencil open.
struct Plot {
    s: Session,
    stencil: String,
    _dir: Dir,
}

impl Plot {
    fn new() -> Plot {
        let dir = Dir::new();
        let path = dir.0.join("garden-test.diacraft-stencil");
        std::fs::write(&path, stencil_bytes()).unwrap();
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 1, "drawing_unit": "ft"}));
        let opened = run(&mut s, "stencil.open", json!({ "path": path.to_str().unwrap() }));
        let stencil = opened["id"].as_str().unwrap().to_owned();
        Plot { s, stencil, _dir: dir }
    }

    fn drop(&mut self, master: &str, x: f64, y: f64) -> u32 {
        let dropped = run(&mut self.s, "shape.drop", json!({"stencil": self.stencil, "master": master, "page": 1, "x": x, "y": y}));
        u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
    }

    /// A plant of `crop` whose centre is (`x`, `y`) paper inches.
    fn plant(&mut self, crop: Crop, x: f64, y: f64) -> u32 {
        self.drop(crop.name, x, y)
    }

    /// The centre of a shape, in drawing inches.
    fn pin(&self, id: u32) -> (f64, f64) {
        let f = draw::shape_frame(self.s.document().unwrap(), 1, id).unwrap();
        (f.pin_x, f.pin_y)
    }

    fn width(&self, id: u32) -> f64 {
        draw::shape_frame(self.s.document().unwrap(), 1, id).unwrap().width
    }

    fn set(&mut self, id: u32, values: &[(&str, &str)]) -> Value {
        let values: Vec<Value> = values.iter().map(|(row, value)| json!({"row": row, "value": value})).collect();
        run(&mut self.s, "shapedata.set", json!({"id": id, "values": values}))
    }

    /// The member of `plant` whose master shape is called `name`, as `(shape ID, shape)`.
    fn member(&self, plant: u32, name: &str) -> Arc<Shape> {
        let doc = self.s.document().unwrap();
        let group = doc.page(1).unwrap().shapes.iter().find(|sh| sh.id == plant).unwrap();
        let master = doc.master(group.master.unwrap()).unwrap();
        let top = master.shapes.iter().next().unwrap();
        let wanted = top.children.iter().find(|m| m.name_u.as_deref() == Some(name)).unwrap().id;
        Arc::clone(group.children.iter().find(|c| c.master_shape == Some(wanted)).unwrap())
    }

    fn dates(&self, plant: u32) -> String {
        let id = self.member(plant, "Dates").id;
        draw::shown_text_view(self.s.document().unwrap(), 1, id).unwrap().chars
    }

    /// The value of a cell as text: a number as Rust writes it.
    fn cell(&mut self, id: u32, name: &str) -> String {
        let answer = run(&mut self.s, "sheet.cell", json!({"id": id, "page": 1, "cell": name}));
        let value = &answer["value"];
        value.as_str().map_or_else(|| value.as_f64().map_or_else(String::new, |n| n.to_string()), str::to_owned)
    }

    fn whole(&mut self, id: u32, name: &str) -> u32 {
        self.cell(id, name).parse::<f64>().unwrap_or(0.0) as u32
    }

    fn block(&mut self, id: u32) -> (u32, u32, u32) {
        (self.whole(id, "User.Block"), self.whole(id, "User.BlockRow"), self.whole(id, "User.BlockColumn"))
    }

    fn repeat(&mut self, id: u32, rows: u32, columns: u32) -> Value {
        run(&mut self.s, "garden.repeat", json!({"id": id, "rows": rows, "columns": columns}))
    }

    /// The copies of a repeat, in the block's order.
    fn ids_of(answer: &Value) -> Vec<u32> {
        answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
    }

    fn count(&self) -> usize {
        self.s.document().unwrap().page(1).unwrap().shapes.len()
    }

    /// Moves shapes by `(dx, dy)` paper inches.
    fn move_by(&mut self, ids: &[u32], dx: f64, dy: f64) -> Value {
        run(&mut self.s, "shape.move", json!({"ids": ids, "dx": dx, "dy": dy}))
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

fn notes(answer: &Value) -> Vec<&str> {
    answer["follow_notes"].as_array().map_or_else(Vec::new, |a| a.iter().map(|v| v.as_str().unwrap()).collect())
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ repeat

#[test]
fn repeat_places_centers_one_spacing_apart() {
    for spacing in [6.0, 12.0] {
        let mut g = Plot::new();
        let first = g.plant(Crop { spacing, ..RADISH }, 2.0, 6.0);
        let crop = if spacing == 6.0 { RADISH } else { LETTUCE };
        let first = if spacing == 6.0 { first } else { g.plant(crop, 5.0, 3.0) };
        let origin = g.pin(first);
        let done = g.repeat(first, 3, 4);
        assert_eq!((done["rows"].as_u64(), done["columns"].as_u64(), done["page"].as_u64()), (Some(3), Some(4), Some(1)), "{done}");
        assert!(near(done["spacing"].as_f64().unwrap(), spacing), "{done}");
        let ids = Plot::ids_of(&done);
        assert_eq!(ids.len(), 11, "the plant itself is the first, so the copies are one fewer");
        let block = u32::try_from(done["block"].as_u64().unwrap()).unwrap();
        assert!(block >= 1);
        let mut all = vec![first];
        all.extend(&ids);
        for (k, id) in all.iter().enumerate() {
            let (row, column) = (u32::try_from(k).unwrap() / 4, u32::try_from(k).unwrap() % 4);
            assert_eq!(g.block(*id), (block, row, column), "plant {k}");
            let (x, y) = g.pin(*id);
            assert!(near(x, origin.0 + f64::from(column) * spacing), "{spacing}: x of {k}: {x} from {}", origin.0);
            assert!(near(y, origin.1 - f64::from(row) * spacing), "{spacing}: y of {k}: {y} from {}", origin.1);
            assert!(near(g.width(*id), spacing), "{spacing}: {}", g.width(*id));
        }
    }
}

#[test]
fn repeat_copies_hold_the_plants_variety_and_data() {
    let mut g = Plot::new();
    let first = g.plant(CARROT, 2.0, 6.0);
    g.set(first, &[("Sown", "2027-05-01")]);
    let ids = Plot::ids_of(&g.repeat(first, 1, 3));
    for id in &ids {
        assert_eq!(g.cell(*id, "Prop.Variety"), "Carrot");
        assert_eq!(g.cell(*id, "Prop.Sown"), g.cell(first, "Prop.Sown"));
        assert_eq!(g.cell(*id, "User.Tint"), g.cell(first, "User.Tint"));
        assert_eq!(g.dates(*id), g.dates(first));
    }
}

#[test]
fn a_refused_repeat_says_why_and_changes_nothing() {
    let mut g = Plot::new();
    let bare = g.plant(BARE, 2.0, 6.0);
    let rect = {
        let dropped = run(&mut g.s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6, "y": 2}));
        u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
    };
    let before = snapshot(&g.s);
    for (id, words) in [(rect, "no plant"), (999, "no plant"), (bare, "spacing")] {
        let refused = g.s.execute("garden.repeat", &json!({"id": id, "rows": 2, "columns": 2})).unwrap_err();
        assert!(refused.to_string().to_lowercase().contains(words), "{id}: {refused}");
        assert_eq!(snapshot(&g.s), before, "{id}");
    }
}

#[test]
fn repeating_a_plant_of_a_block_makes_a_new_block_and_leaves_the_old_one_with_a_gap() {
    let mut g = Plot::new();
    let first = g.plant(CARROT, 2.0, 6.0);
    let one = g.repeat(first, 1, 3);
    let old = u32::try_from(one["block"].as_u64().unwrap()).unwrap();
    let middle = Plot::ids_of(&one)[0];
    let two = g.repeat(middle, 2, 1);
    let new = u32::try_from(two["block"].as_u64().unwrap()).unwrap();
    assert_ne!(old, new);
    assert_eq!(g.block(middle), (new, 0, 0));
    assert_eq!(g.block(first), (old, 0, 0));
    assert_eq!(g.block(Plot::ids_of(&one)[1]), (old, 0, 2));
}

#[test]
fn a_block_holds_at_most_what_the_page_can() {
    let mut g = Plot::new();
    let first = g.plant(CARROT, 0.5, 8.0);
    let done = g.repeat(first, 20, 20);
    assert_eq!(Plot::ids_of(&done).len(), 399);
    let ids = Plot::ids_of(&done);
    assert!(near(g.pin(ids[398]).0, g.pin(first).0 + 19.0 * 6.0));
    run(&mut g.s, "edit.undo", json!({}));
    assert_eq!(g.count(), 1, "one undo takes the whole block back");
}

#[test]
fn a_changed_spacing_moves_only_the_blocks_of_its_variety() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let radish = g.plant(RADISH, 1.0, 3.0);
    let loose = g.plant(CARROT, 8.0, 6.0);
    let carrots: Vec<u32> = [vec![carrot], Plot::ids_of(&g.repeat(carrot, 2, 3))].concat();
    let radishes: Vec<u32> = [vec![radish], Plot::ids_of(&g.repeat(radish, 1, 3))].concat();
    let was_radish: Vec<_> = radishes.iter().map(|id| g.pin(*id)).collect();
    let was_loose = g.pin(loose);
    let origin = g.pin(carrot);

    let answer = g.set(carrot, &[("Spacing", "9 in")]);
    assert!(notes(&answer).is_empty(), "{answer}");
    for (k, id) in carrots.iter().enumerate() {
        let (row, column) = (u32::try_from(k).unwrap() / 3, u32::try_from(k).unwrap() % 3);
        let (x, y) = g.pin(*id);
        assert!(near(x, origin.0 + 9.0 * f64::from(column)) && near(y, origin.1 - 9.0 * f64::from(row)), "carrot {k}: {x} {y}");
        assert!(near(g.width(*id), 9.0), "carrot {k}");
    }
    assert_eq!(radishes.iter().map(|id| g.pin(*id)).collect::<Vec<_>>(), was_radish, "the other variety does not move");
    assert!(radishes.iter().all(|id| near(g.width(*id), 6.0)));
    assert_eq!(g.pin(loose), was_loose, "a plant placed by hand stays");
    assert!(near(g.width(loose), 9.0), "but it takes the variety's spacing");
}

#[test]
fn the_spacing_of_a_block_that_was_typed_on_a_plant_of_the_middle_is_the_blocks_spacing() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 2.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 3));
    let origin = g.pin(carrot);
    g.set(ids[1], &[("Spacing", "10 in")]);
    assert!(near(g.pin(carrot).0, origin.0));
    assert!(near(g.pin(ids[0]).0, origin.0 + 10.0));
    assert!(near(g.pin(ids[1]).0, origin.0 + 20.0));
}

#[test]
fn a_plant_moved_by_hand_leaves_the_block() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 4));
    let (block, ..) = g.block(carrot);
    let moved = ids[1];
    g.move_by(&[moved], 0.0, -2.0);
    assert_eq!(g.block(moved), (0, 0, 0));
    assert_eq!(g.block(carrot), (block, 0, 0));
    assert_eq!(g.block(ids[2]), (block, 0, 3), "the others keep their places");
    let stayed = g.pin(moved);
    let origin = g.pin(carrot);
    g.set(carrot, &[("Spacing", "12 in")]);
    assert_eq!(g.pin(moved), stayed, "a plant placed by hand stays");
    assert!(near(g.pin(ids[2]).0, origin.0 + 36.0), "the block keeps the gap");

    // The first plant too: the block is laid out from the next one's origin.
    let second = ids[0];
    g.move_by(&[carrot], -0.2, 0.0);
    let second_at = g.pin(second);
    g.set(second, &[("Spacing", "6 in")]);
    assert!(near(g.pin(second).0, second_at.0 - 6.0), "the block's origin is that of row 0, column 0: {:?} {:?}", g.pin(second), second_at);
}

#[test]
fn a_moved_block_keeps_its_block() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let mut all = vec![carrot];
    all.extend(Plot::ids_of(&g.repeat(carrot, 2, 2)));
    let (block, ..) = g.block(carrot);
    g.move_by(&all, 3.0, -1.0);
    for id in &all {
        assert_eq!(g.block(*id).0, block, "{id}");
    }
    let origin = g.pin(carrot);
    g.set(carrot, &[("Spacing", "10 in")]);
    assert!(near(g.pin(all[3]).0, origin.0 + 10.0) && near(g.pin(all[3]).1, origin.1 - 10.0), "the moved block is laid out where it is");

    // Some plants of a block moved: those leave it.
    g.move_by(&all[..2], 0.5, 0.0);
    assert_eq!(g.block(all[0]), (0, 0, 0));
    assert_eq!(g.block(all[1]), (0, 0, 0));
    assert_eq!(g.block(all[2]).0, block);
}

#[test]
fn a_block_that_does_not_fit_its_bed_stays() {
    let mut g = Plot::new();
    // A bed of 8 ft by 4 ft, whose centre is at (4, 5) paper inches: it spans 0..8 ft wide at 1 inch to 1 foot.
    let bed = g.drop("Raised Bed", 4.0, 5.0);
    g.set(bed, &[("BedLength", "8 ft"), ("BedWidth", "4 ft")]);
    assert!(near(g.width(bed), 96.0));
    let carrot = g.plant(CARROT, 0.75, 6.75);
    let ids = Plot::ids_of(&g.repeat(carrot, 3, 6));
    let mut all = vec![carrot];
    all.extend(&ids);
    let places: Vec<_> = all.iter().map(|id| g.pin(*id)).collect();

    let answer = g.set(carrot, &[("Spacing", "24 in")]);
    assert_eq!(notes(&answer), ["The block of Carrot at 24 in does not fit the bed. Its plants stay where they are."], "{answer}");
    assert_eq!(all.iter().map(|id| g.pin(*id)).collect::<Vec<_>>(), places, "nothing moves");
    assert!(all.iter().all(|id| near(g.width(*id), 24.0)), "the spacing and the footprints change");
    for id in &all {
        assert_ne!(g.block(*id).0, 0, "{id}: they stay a block");
    }

    // A spacing that fits again lays the block out from where it is, with no notice.
    let answer = g.set(carrot, &[("Spacing", "6 in")]);
    assert!(notes(&answer).is_empty(), "{answer}");
}

/// Writes a bed's frame as numbers, as a drawing read from `.odg` holds it: the master's formulas of its size are hidden.
fn frame_as_numbers(g: &mut Plot, bed: u32, length: f64, width: f64) {
    crate::hyperlinks::edit_shape(&mut g.s, bed, |shape| {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, value) in [("Width", length), ("Height", width), ("LocPinX", length / 2.0), ("LocPinY", width / 2.0)] {
            sheet.set_cell(&diacraft_doc::CellAddr::direct(name), inches(value)).unwrap();
        }
    });
}

/// One edit that changes a variety's spacing and a bed's length together.
fn spacing_and_bed_length(g: &mut Plot, plant: u32, spacing: &str, bed: u32, length: &str) -> Value {
    run(
        &mut g.s,
        "sheet.set_cells",
        json!({"writes": [
            {"id": plant, "page": 1, "cell": "Prop.Spacing", "formula": spacing},
            {"id": bed, "page": 1, "cell": "Prop.BedLength", "formula": length},
        ]}),
    )
}

/// A bed of 8 ft by 4 ft at (4, 5) paper inches whose frame is held as numbers, cut to `length` inches, and a block of two radishes 6 inches apart: the first 3 inches left of the bed's
/// centre, the second 3 inches right.
fn numbered_bed_with_a_block(length: f64) -> (Plot, u32, u32, u32, (f64, f64)) {
    let mut g = Plot::new();
    let bed = g.drop("Raised Bed", 4.0, 5.0);
    g.set(bed, &[("BedLength", &format!("{length} in")), ("BedWidth", "4 ft")]);
    frame_as_numbers(&mut g, bed, length, 48.0);
    let first = g.plant(RADISH, 3.75, 5.0);
    let second = Plot::ids_of(&g.repeat(first, 1, 2))[0];
    let origin = g.pin(first);
    assert!(near(g.pin(second).0, origin.0 + 6.0));
    (g, bed, first, second, origin)
}

/// CodeRabbit s4-09 #2: a block is laid out against the bed as the edit leaves it. One edit that makes the spacing wider and the bed shorter refuses a layout the new bed
/// does not hold, though the old one did.
#[test]
fn a_spacing_changed_with_a_bed_shortened_is_held_to_the_new_bed() {
    let (mut g, bed, first, second, origin) = numbered_bed_with_a_block(20.0);
    let answer = spacing_and_bed_length(&mut g, first, "12 in", bed, "12 in");
    assert_eq!(notes(&answer), ["The block of Cherry Bell Radish at 12 in does not fit the bed. Its plants stay where they are."], "{answer}");
    assert!(near(g.width(bed), 12.0), "the bed is the new length: {}", g.width(bed));
    assert!(near(g.pin(first).0, origin.0) && near(g.pin(second).0, origin.0 + 6.0), "nothing moves: {:?}", g.pin(second));
}

/// CodeRabbit s4-09 #2: and one edit that makes the bed long enough for the new spacing lays the block out.
#[test]
fn a_spacing_changed_with_a_bed_lengthened_is_laid_out_in_the_new_bed() {
    let (mut g, bed, first, second, origin) = numbered_bed_with_a_block(12.0);
    let answer = spacing_and_bed_length(&mut g, first, "12 in", bed, "20 in");
    assert!(notes(&answer).is_empty(), "{answer}");
    assert!(near(g.width(bed), 20.0), "the bed is the new length: {}", g.width(bed));
    assert!(near(g.pin(second).0, origin.0 + 12.0), "{:?} from {origin:?}", g.pin(second));
}

/// CodeRabbit s4-09 #4: the block's origin comes from where its plants stand, not from the spacing cell: after a spacing that was refused, a spacing that fits lays the
/// block out from where it is, even when the plant of row 0, column 0 is gone.
#[test]
fn a_block_refused_once_keeps_its_origin_for_the_next_spacing() {
    let mut g = Plot::new();
    // A bed 20 inches long about 48 inches across. The block's origin is at 39: columns at 39, 45 and 51, all inside it.
    let bed = g.drop("Raised Bed", 4.0, 5.0);
    g.set(bed, &[("BedLength", "20 in"), ("BedWidth", "4 ft")]);
    let carrot = g.plant(RADISH, 3.25, 5.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 3));
    let origin = g.pin(carrot);
    run(&mut g.s, "shape.delete", json!({"ids": [carrot]}));
    let (second, third) = (ids[0], ids[1]);
    assert!(near(g.pin(second).0, origin.0 + 6.0) && near(g.pin(third).0, origin.0 + 12.0), "{:?} {:?}", g.pin(second), g.pin(third));

    // 15 inches: the third plant would stand at 69, outside the bed's 38 to 58.
    let answer = g.set(second, &[("Spacing", "15 in")]);
    assert_eq!(notes(&answer), ["The block of Cherry Bell Radish at 15 in does not fit the bed. Its plants stay where they are."], "{answer}");
    assert!(near(g.pin(second).0, origin.0 + 6.0), "refused: nothing moves");

    // 5 inches fits, from the origin the block still has.
    let answer = g.set(second, &[("Spacing", "5 in")]);
    assert!(notes(&answer).is_empty(), "{answer}");
    assert!(near(g.pin(second).0, origin.0 + 5.0), "{:?} from {origin:?}", g.pin(second));
    assert!(near(g.pin(third).0, origin.0 + 10.0), "{:?} from {origin:?}", g.pin(third));
}

#[test]
fn a_turned_bed_holds_a_block_by_its_own_frame() {
    let mut g = Plot::new();
    // The bed's centre is at (48, 60) drawing inches and it is 96 by 48, turned by 30 degrees. A block of three at 80 inches up, 20 above the centre, is inside it.
    let bed = g.drop("Raised Bed", 4.0, 5.0);
    g.set(bed, &[("BedLength", "8 ft"), ("BedWidth", "4 ft")]);
    run(&mut g.s, "sheet.set_cell", json!({"id": bed, "cell": "Angle", "formula": "30 deg"}));
    let carrot = g.plant(CARROT, 4.0, 80.0 / 12.0);
    let all: Vec<u32> = [vec![carrot], Plot::ids_of(&g.repeat(carrot, 1, 3))].concat();
    let places: Vec<_> = all.iter().map(|id| g.pin(*id)).collect();
    // At 23 inches the third centre is at 94 across: inside the box of the bed on the page's axes (0 to 96), and outside the turned bed.
    let answer = g.set(carrot, &[("Spacing", "23 in")]);
    assert_eq!(notes(&answer), ["The block of Carrot at 23 in does not fit the bed. Its plants stay where they are."], "{answer}");
    assert_eq!(all.iter().map(|id| g.pin(*id)).collect::<Vec<_>>(), places);
    // A narrower spacing keeps every centre inside the turned bed: the block is laid out again, on the page's own axes.
    let answer = g.set(carrot, &[("Spacing", "12 in")]);
    assert!(notes(&answer).is_empty(), "{answer}");
    assert!(near(g.pin(all[2]).0, places[0].0 + 24.0) && near(g.pin(all[2]).1, places[0].1), "{:?}", g.pin(all[2]));
}

#[test]
fn a_bed_with_no_size_holds_no_plant() {
    let mut g = Plot::new();
    let bed = g.drop("Raised Bed", 4.0, 5.0);
    g.set(bed, &[("BedLength", "0 in"), ("BedWidth", "0 in")]);
    let carrot = g.plant(CARROT, 4.0, 5.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 2));
    let answer = g.set(carrot, &[("Spacing", "200 in")]);
    assert!(notes(&answer).is_empty(), "{answer}");
    assert!(near(g.pin(ids[0]).0, g.pin(carrot).0 + 200.0));
}

#[test]
fn a_block_with_no_bed_under_it_has_no_limit() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 3));
    let answer = g.set(carrot, &[("Spacing", "200 in")]);
    assert!(notes(&answer).is_empty(), "{answer}");
    assert!(near(g.pin(ids[1]).0, g.pin(carrot).0 + 400.0));
}

#[test]
fn a_deleted_plant_leaves_a_gap() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 4));
    let origin = g.pin(carrot);
    run(&mut g.s, "shape.delete", json!({"ids": [ids[0]]}));
    assert_eq!(g.block(ids[1]).2, 2, "the others keep their column");
    g.set(carrot, &[("Spacing", "9 in")]);
    assert!(near(g.pin(ids[1]).0, origin.0 + 18.0), "the gap stays");
    assert!(near(g.pin(ids[2]).0, origin.0 + 27.0));

    // The first plant deleted: the block's origin is worked out from the next that it has.
    run(&mut g.s, "shape.delete", json!({"ids": [carrot]}));
    let third = g.pin(ids[1]);
    g.set(ids[1], &[("Spacing", "6 in")]);
    assert!(near(g.pin(ids[1]).0, third.0 - 2.0 * 3.0), "{:?} {third:?}", g.pin(ids[1]));
}

#[test]
fn a_blocks_only_plant_stays_where_it_is() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 3));
    run(&mut g.s, "shape.delete", json!({"ids": [carrot, ids[0]]}));
    let last = g.pin(ids[1]);
    let (block, ..) = g.block(ids[1]);
    g.set(ids[1], &[("Spacing", "20 in")]);
    assert_eq!(g.pin(ids[1]), last, "a block's only plant stays");
    assert_eq!(g.block(ids[1]).0, block, "and keeps its number");
    assert!(near(g.width(ids[1]), 20.0));
}

#[test]
fn a_copied_block_is_a_block_of_its_own() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let mut all = vec![carrot];
    all.extend(Plot::ids_of(&g.repeat(carrot, 1, 3)));
    let (block, ..) = g.block(carrot);
    let copied = run(&mut g.s, "shape.duplicate", json!({"ids": all, "dx": 0, "dy": -2}));
    let copies: Vec<u32> = copied["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    let (new, ..) = g.block(copies[0]);
    assert!(new != block && new != 0, "{new} {block}");
    for (k, id) in copies.iter().enumerate() {
        assert_eq!(g.block(*id), (new, 0, u32::try_from(k).unwrap()), "{id}");
    }
    for id in &all {
        assert_eq!(g.block(*id).0, block, "{id}: the originals keep theirs");
    }

    // A single plant copied by itself is no block.
    let one = run(&mut g.s, "shape.duplicate", json!({"ids": [all[1]]}));
    let id = u32::try_from(one["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!(g.block(id), (0, 0, 0));

    // A copy of a whole block pasted where nothing holds the number keeps it.
    run(&mut g.s, "edit.cut", json!({"ids": all}));
    let pasted = run(&mut g.s, "edit.paste", json!({}));
    let pasted: Vec<u32> = pasted["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect();
    assert!(pasted.iter().all(|id| g.block(*id).0 == block), "a cut and a paste moves the block");
}

#[test]
fn a_renamed_plant_leaves_its_block() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 3));
    let (block, ..) = g.block(carrot);
    // A change of case or of spaces is no new name.
    g.set(ids[0], &[("Variety", "  carrot ")]);
    assert_eq!(g.block(ids[0]).0, block);
    g.set(ids[0], &[("Variety", "Parsnip")]);
    assert_eq!(g.block(ids[0]), (0, 0, 0));
    assert_eq!(g.block(carrot).0, block);
    assert_eq!(g.block(ids[1]), (block, 0, 2));
}

#[test]
fn a_block_renamed_in_one_edit_stays_a_block() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let ids = Plot::ids_of(&g.repeat(carrot, 1, 3));
    let (block, ..) = g.block(carrot);
    let all = [carrot, ids[0], ids[1]];
    g.s.edit("test: rename the block", |doc| {
        for id in all {
            let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
            let addr = diacraft_doc::CellAddr::in_row("Property", None, diacraft_doc::RowKey::name("Variety"), "Value");
            doc.write_batch(vec![(
                diacraft_doc::SheetRef::Shape(at),
                diacraft_doc::CellWrite {
                    addr,
                    edit: diacraft_doc::CellEdit::Cell(string("Nantes")),
                    origin: diacraft_doc::WriteOrigin::AutomationForce,
                },
            )])
            .unwrap();
        }
        Ok(())
    })
    .unwrap();
    for id in all {
        assert_eq!(g.block(id).0, block, "{id}");
    }
}

#[test]
fn two_blocks_of_one_variety_move_apart() {
    let mut g = Plot::new();
    let a = g.plant(CARROT, 1.0, 6.0);
    let b = g.plant(CARROT, 6.0, 3.0);
    let ids_a = Plot::ids_of(&g.repeat(a, 1, 2));
    let ids_b = Plot::ids_of(&g.repeat(b, 2, 1));
    let (oa, ob) = (g.pin(a), g.pin(b));
    assert_ne!(g.block(a).0, g.block(b).0);
    g.set(a, &[("Spacing", "18 in")]);
    assert!(near(g.pin(a).0, oa.0) && near(g.pin(ids_a[0]).0, oa.0 + 18.0));
    assert!(near(g.pin(b).0, ob.0) && near(g.pin(ids_b[0]).1, ob.1 - 18.0));
}

#[test]
fn the_footprint_follows_the_spacing() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 3.0, 6.0);
    for (typed, spacing) in [("6 in", 6.0), ("12 in", 12.0), ("30 cm", 30.0 / 2.54), ("9 in", 9.0)] {
        g.set(carrot, &[("Spacing", typed)]);
        let footprint = g.member(carrot, "Footprint");
        let doc = g.s.document().unwrap();
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), footprint.id).unwrap();
        let sheet = diacraft_doc::SheetRef::Shape(at);
        let read = |cell: &str| {
            let resolver = diacraft_doc::Resolver::new(doc);
            let found = resolver.resolve(&sheet, &diacraft_doc::CellAddr::direct(cell)).unwrap();
            found.value.cell.and_then(|c| c.value.as_ref()?.number()).unwrap()
        };
        assert!(near(read("Width"), spacing) && near(read("Height"), spacing), "{typed}: {} {}", read("Width"), read("Height"));
        assert!(near(g.width(carrot), spacing), "{typed}");
    }
    // With no spacing there is no ring and no dates, and the plant is 1 inch on paper.
    g.set(carrot, &[("Spacing", "0 in")]);
    assert!(near(g.width(carrot), 12.0), "{}", g.width(carrot));
    assert_eq!(g.dates(carrot), "");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ varieties

#[test]
fn a_new_plant_takes_the_values_of_its_variety() {
    let mut g = Plot::new();
    let first = g.plant(CARROT, 1.0, 6.0);
    g.set(first, &[("Spacing", "9 in"), ("Sown", "2027-04-01"), ("GermMin", "6"), ("GermMax", "9")]);
    let second = g.plant(CARROT, 4.0, 6.0);
    for row in ["Prop.Spacing", "Prop.Sown", "Prop.GermMin", "Prop.GermMax", "User.Tint"] {
        assert_eq!(g.cell(second, row), g.cell(first, row), "{row}");
    }
    assert!(near(g.width(second), 9.0));
}

#[test]
fn a_changed_row_of_one_plant_is_the_whole_varietys() {
    let mut g = Plot::new();
    let first = g.plant(CARROT, 1.0, 6.0);
    let second = g.plant(CARROT, 4.0, 6.0);
    let other = g.plant(RADISH, 7.0, 6.0);
    g.set(second, &[("Spacing", "10 in"), ("Sown", "2027-05-20")]);
    assert!(near(g.width(first), 10.0));
    assert_eq!(g.cell(first, "Prop.Sown"), g.cell(second, "Prop.Sown"));
    assert!(near(g.width(other), 6.0), "another variety keeps its values");
    assert_eq!(g.cell(other, "Prop.Sown"), "0");
}

#[test]
fn a_renamed_plant_takes_the_values_of_the_variety_it_joins() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let radish = g.plant(RADISH, 4.0, 6.0);
    g.set(radish, &[("Variety", " CARROT ")]);
    assert_eq!(g.cell(radish, "Prop.Spacing"), g.cell(carrot, "Prop.Spacing"));
    assert_eq!(g.cell(radish, "Prop.GermMax"), "18");
    assert_eq!(g.cell(radish, "User.Tint"), g.cell(carrot, "User.Tint"));
}

#[test]
fn each_variety_gets_a_tint_of_its_own_and_its_plants_share_it() {
    let mut g = Plot::new();
    let a = g.plant(CARROT, 1.0, 6.0);
    let b = g.plant(RADISH, 3.0, 6.0);
    let c = g.plant(LETTUCE, 5.0, 6.0);
    let d = g.plant(CARROT, 7.0, 6.0);
    let tints: Vec<String> = [a, b, c, d].iter().map(|id| g.cell(*id, "User.Tint")).collect();
    assert!(tints.iter().all(|t| !t.eq_ignore_ascii_case("#709256")), "{tints:?}: the files' default is replaced");
    assert_eq!(tints[0], tints[3]);
    assert_ne!(tints[0], tints[1]);
    assert_ne!(tints[0], tints[2]);
    assert_ne!(tints[1], tints[2]);
}

#[test]
fn plants_with_no_name_are_varieties_of_their_own() {
    let mut g = Plot::new();
    let a = g.plant(CARROT, 1.0, 6.0);
    let b = g.plant(CARROT, 4.0, 6.0);
    g.set(a, &[("Variety", "")]);
    g.set(b, &[("Variety", "")]);
    g.set(a, &[("Spacing", "10 in")]);
    assert!(near(g.width(b), 6.0), "one plant with no name does not change another");
    let doc = g.s.document().unwrap();
    let found = garden::varieties_of(doc, 1);
    assert_eq!(found.list.len(), 2);
    assert!(found.list.iter().all(|v| v.name.is_empty() && v.plants == 1));
}

#[test]
fn the_varieties_of_a_page_are_in_the_pages_order() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    g.plant(RADISH, 3.0, 6.0);
    g.plant(CARROT, 5.0, 6.0);
    g.set(carrot, &[("Sown", "2027-05-01"), ("GermMin", "7"), ("GermMax", "10")]);
    let found = garden::varieties_of(g.s.document().unwrap(), 1);
    assert_eq!((found.more, found.cut), (0, false));
    let names: Vec<&str> = found.list.iter().map(|v| v.name.as_str()).collect();
    assert_eq!(names, ["Carrot", "Cherry Bell Radish"]);
    let first = &found.list[0];
    assert_eq!((first.first_plant, first.plants), (carrot, 2));
    assert_eq!(first.spacing, Some(6.0));
    assert_eq!(first.spacing_unit.map(|u| u.code()), Some("IN"));
    assert_eq!(first.sown, Some(jiff::civil::date(2027, 5, 1)));
    assert_eq!(first.germination, Some((7, 10)));
    assert_eq!(first.window, Some((jiff::civil::date(2027, 5, 8), jiff::civil::date(2027, 5, 11))));
    assert_ne!(first.tint, found.list[1].tint);
    let none = &found.list[1];
    assert_eq!((none.sown, none.germination, none.window), (None, Some((4, 7)), None));
    assert!(garden::varieties_of(g.s.document().unwrap(), 99).list.is_empty(), "no such page");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ dates

fn sown(g: &mut Plot, id: u32, day: &str, from: &str, to: &str) {
    g.set(id, &[("Sown", day), ("GermMin", from), ("GermMax", to)]);
}

#[test]
fn the_key_shows_may_8_to_11_then_may_11_to_14() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    let window = |g: &Plot| garden::varieties_of(g.s.document().unwrap(), 1).list[0].window.unwrap();
    assert_eq!(window(&g), (jiff::civil::date(2027, 5, 8), jiff::civil::date(2027, 5, 11)));
    assert_eq!(g.dates(carrot), "May 8\u{2013}11");
    g.set(carrot, &[("Sown", "5/4/2027")]);
    assert_eq!(window(&g), (jiff::civil::date(2027, 5, 11), jiff::civil::date(2027, 5, 14)));
    assert_eq!(g.dates(carrot), "May 11\u{2013}14");
}

#[test]
fn the_other_variety_keeps_its_window() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let radish = g.plant(RADISH, 4.0, 6.0);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    sown(&mut g, radish, "2027-06-10", "4", "7");
    assert_eq!(g.dates(radish), "Jun 14\u{2013}17");
    g.set(carrot, &[("Sown", "2027-05-04")]);
    assert_eq!(g.dates(radish), "Jun 14\u{2013}17");
    assert_eq!(g.dates(carrot), "May 11\u{2013}14");
}

#[test]
fn ranges_over_a_month_and_a_year_are_two_lines() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    sown(&mut g, carrot, "2027-04-21", "7", "14");
    assert_eq!(g.dates(carrot), "Apr 28\u{2013}\nMay 5");
    sown(&mut g, carrot, "2027-12-21", "7", "14");
    assert_eq!(g.dates(carrot), "Dec 28\u{2013}\nJan 4");
    sown(&mut g, carrot, "2027-05-01", "7", "7");
    assert_eq!(g.dates(carrot), "May 8", "a window of one day is one day");
}

#[test]
fn the_months_of_a_key_in_another_language_are_that_languages_and_the_day_comes_first() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    assert_eq!(g.dates(carrot), "May 8\u{2013}11");
    let key = run(&mut g.s, "shape.drop", json!({"master": "garden-planning.planting-key", "page": 1, "x": 8, "y": 3}));
    assert_eq!(key["built"], "planting-key", "the drop builds the key, which holds the `Language` Shape Data row");
    let key = u32::try_from(key["id"].as_u64().unwrap()).unwrap();
    run(&mut g.s, "sheet.set_cell", json!({"id": key, "cell": "Prop.Language.Value", "formula": "\"Deutsch\""}));
    assert_eq!(g.dates(carrot), "8\u{2013}11 Mai");
    g.set(carrot, &[("Sown", "2027-04-21"), ("GermMin", "7"), ("GermMax", "14")]);
    assert_eq!(g.dates(carrot), "28 Apr\u{2013}\n5 Mai");
}

#[test]
fn the_dates_stand_under_each_plant_and_fit_at_6_inches() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let mut all = vec![carrot];
    all.extend(Plot::ids_of(&g.repeat(carrot, 2, 3)));
    for (day, want) in [
        ("2027-05-01", "May 8\u{2013}11"),
        ("2027-05-04", "May 11\u{2013}14"),
        ("2027-09-18", "Sep 28\u{2013}30"),
        ("2027-04-21", "Apr 28\u{2013}\nMay 5"),
    ] {
        let (from, to) = match day {
            "2027-04-21" => ("7", "14"),
            "2027-09-18" => ("10", "12"),
            _ => ("7", "10"),
        };
        sown(&mut g, carrot, day, from, to);
        for id in &all {
            assert_eq!(g.dates(*id), want, "{day}: every plant of the variety");
            let member = g.member(*id, "Dates").id;
            assert_eq!(g.cell(member, "Char.Size"), "6", "{id}: a plant of 36 pt takes 6 pt");
        }
        // The widest line of the text, in the program's own faces, on paper: less than the 36 pt of the box.
        let member = g.member(carrot, "Dates").id;
        // The plant may hold the section and the row already (the tint is its own, and this loop asks again): a refusal of either is fine.
        let _ = g.s.execute("sheet.add_section", &json!({"id": carrot, "section": "User"}));
        let _ = g.s.execute("sheet.add_row", &json!({"id": carrot, "section": "User", "name": "Measured"}));
        run(&mut g.s, "sheet.set_cell", json!({"id": carrot, "cell": "User.Measured", "formula": format!("TEXTWIDTH(Sheet.{member}!TheText)")}));
        let width: f64 = g.cell(carrot, "User.Measured").parse().unwrap();
        // The measure is in the drawing's inches: on paper it is that over the 12 of the scale.
        let points = width / 12.0 * 72.0;
        assert!(points > 10.0 && points < 36.0, "{day}: {points} pt");
        println!("MEASURE {day}: {points:.1} pt");
    }
    // At 12 inches the box is 72 pt and the text 8 pt.
    g.set(carrot, &[("Spacing", "12 in")]);
    let member = g.member(carrot, "Dates").id;
    assert_eq!(g.cell(member, "Char.Size"), "8");
}

#[test]
fn a_narrow_plant_has_no_dates_under_it() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    // 36 pt on paper is 6 inches at the template's scale: the dates stay, whatever the last digit of the width.
    assert_eq!(g.dates(carrot), "May 8\u{2013}11");
    for (spacing, shown) in [("5.9 in", false), ("4 in", false), ("3 in", false), ("6 in", true), ("15.24 cm", true), ("15.2 cm", false)] {
        g.set(carrot, &[("Spacing", spacing)]);
        assert_eq!(!g.dates(carrot).is_empty(), shown, "{spacing}: {:?}", g.dates(carrot));
    }
    // A larger drawing scale brings them back: at 1 inch to 6 inches a plant of 4 inches is 48 pt on paper.
    g.set(carrot, &[("Spacing", "4 in")]);
    assert_eq!(g.dates(carrot), "");
    run(&mut g.s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 6, "drawing_unit": "in"}));
    assert_eq!(g.dates(carrot), "May 8\u{2013}11");
}

#[test]
fn a_day_first_date_is_refused_with_the_two_forms() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    let before = snapshot(&g.s);
    let refused = g.s.execute("shapedata.set", &json!({"id": carrot, "row": "Sown", "value": "13/5/2027"})).unwrap_err();
    let words = refused.to_string();
    assert!(words.contains("2026-03-04") && words.contains("3/4/2026"), "{words}: the refusal names the two forms");
    assert_eq!(snapshot(&g.s), before);
    // A day first that is a real month-first date is that date: January, not May.
    g.set(carrot, &[("Sown", "1/5/2027")]);
    assert_eq!(g.dates(carrot), "Jan 12\u{2013}15");
}

#[test]
fn an_unset_or_wrong_packet_says_so_and_saves() {
    let dir = Dir::new();
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let bare = g.plant(BARE, 4.0, 6.0);
    assert_eq!(g.dates(carrot), "", "never sown");
    assert_eq!(g.dates(bare), "");
    let one = |g: &Plot, name: &str| garden::varieties_of(g.s.document().unwrap(), 1).list.into_iter().find(|v| v.name == name).unwrap();
    assert_eq!((one(&g, "Carrot").sown, one(&g, "Carrot").window), (None, None));
    // Days that are wrong: no window, and the key says to check them (the germination of the variety is none).
    for (from, to) in [("-1", "5"), ("1.5", "5"), ("8", "3"), ("0", "4000"), ("5", "0")] {
        sown(&mut g, carrot, "2027-05-01", from, to);
        assert_eq!(g.dates(carrot), "", "{from} {to}");
        let v = one(&g, "Carrot");
        assert_eq!((v.germination, v.window, v.sown.is_some()), (None, None, true), "{from} {to}");
    }
    // A date near the end of what a date holds overflows: said by no window, and nothing is refused.
    sown(&mut g, carrot, "9999-12-30", "100", "200");
    assert_eq!(g.dates(carrot), "");
    assert_eq!(one(&g, "Carrot").window, None);
    let path = dir.0.join("garden.diacraft");
    run(&mut g.s, "file.save_as", json!({ "path": path.to_str().unwrap() }));
}

#[test]
fn days_of_zero_and_zero_are_days_that_were_never_set() {
    let mut g = Plot::new();
    let bare = g.plant(BARE, 4.0, 6.0);
    // A crop of the complete collection with a spacing and a sowing date, and no packet's days (both rows hold 0).
    g.set(bare, &[("Spacing", "9 in"), ("Sown", "2027-05-01")]);
    assert_eq!(g.dates(bare), "", "no expected window is shown under it");
    let found = garden::varieties_of(g.s.document().unwrap(), 1);
    let v = &found.list[0];
    // Zero and zero is kept apart from days that are wrong, so that the key can say which: not set, or to be checked.
    assert_eq!((v.germination, v.window), (Some((0, 0)), None));
    // A zero with a number above it is a range.
    g.set(bare, &[("GermMax", "10")]);
    assert_eq!(g.dates(bare), "May 1\u{2013}11");
    assert_eq!(garden::varieties_of(g.s.document().unwrap(), 1).list[0].germination, Some((0, 10)));
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ frames

/// Gives a plant constant frames, as an `.odg` reopen leaves them: the group's size and its members' frames as numbers.
fn freeze_frames(g: &mut Plot, plant: u32, size: f64) {
    let doc = g.s.document().unwrap();
    let group = doc.page(1).unwrap().shapes.iter().find(|s| s.id == plant).unwrap();
    let mut targets: Vec<(u32, Vec<(&str, f64)>)> = vec![(plant, vec![("Width", size), ("Height", size)])];
    for member in group.children.iter() {
        targets.push((
            member.id,
            vec![("Width", size), ("Height", size), ("PinX", size / 2.0), ("PinY", size / 2.0), ("LocPinX", size / 2.0), ("LocPinY", size / 2.0)],
        ));
    }
    g.s.edit("test: frames as constants", |doc| {
        for (id, list) in &targets {
            let at = doc.find_shape(diacraft_doc::Owner::Page(1), *id).unwrap();
            for (name, n) in list {
                doc.write_batch(vec![(
                    diacraft_doc::SheetRef::Shape(at.clone()),
                    diacraft_doc::CellWrite {
                        addr: diacraft_doc::CellAddr::direct(name),
                        edit: diacraft_doc::CellEdit::Value(Held::from_number(*n).unwrap()),
                        origin: diacraft_doc::WriteOrigin::AutomationForce,
                    },
                )])
                .unwrap();
            }
        }
        Ok(())
    })
    .unwrap();
}

#[test]
fn a_spacing_change_clears_local_frame_cells() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 3.0, 6.0);
    freeze_frames(&mut g, carrot, 6.0);
    assert!(near(g.width(carrot), 6.0));
    g.set(carrot, &[("Spacing", "9 in")]);
    assert!(near(g.width(carrot), 9.0), "the size follows again: {}", g.width(carrot));
    let art = g.member(carrot, "Art 1");
    let width: f64 = g.cell(art.id, "Width").parse().unwrap();
    assert!(near(width, 9.0 * 0.6), "the art is in its place: {width}");
    let dates = g.member(carrot, "Dates");
    let py: f64 = g.cell(dates.id, "PinY").parse().unwrap();
    assert!(near(py, 9.0 * 0.2), "{py}");
    // A plant that is formula-driven already is left alone, and nothing else of its sheet is touched.
    let before = g.s.document().unwrap().page(1).unwrap().shapes.iter().find(|s| s.id == carrot).cloned().unwrap();
    g.set(carrot, &[("Spacing", "9 in")]);
    let after = g.s.document().unwrap().page(1).unwrap().shapes.iter().find(|s| s.id == carrot).cloned().unwrap();
    assert!(Arc::ptr_eq(&before, &after), "no value changed, so nothing is written");
}

#[test]
fn a_spacing_change_keeps_a_local_frame_formula() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 3.0, 6.0);
    freeze_frames(&mut g, carrot, 6.0);
    g.s.edit("test: a local Height formula", |doc| {
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), carrot).unwrap();
        doc.write_batch(vec![(
            diacraft_doc::SheetRef::Shape(at),
            diacraft_doc::CellWrite {
                addr: diacraft_doc::CellAddr::direct("Height"),
                edit: diacraft_doc::CellEdit::Cell(Cell::with_formula("Width*2", Some(Held::from_text("12.0")))),
                origin: diacraft_doc::WriteOrigin::AutomationForce,
            },
        )])
        .unwrap();
        Ok(())
    })
    .unwrap();
    g.set(carrot, &[("Spacing", "9 in")]);
    assert!(near(g.width(carrot), 9.0), "the width follows: {}", g.width(carrot));
    let doc = g.s.document().unwrap();
    let group = doc.page(1).unwrap().shapes.iter().find(|s| s.id == carrot).unwrap();
    let height = group.sheet.cell("Height").unwrap();
    assert!(
        matches!(&height.formula, diacraft_doc::FormulaSlot::Local(source) if &*source.source == "Width*2"),
        "a person's local Height formula is kept: {:?}",
        height.formula
    );
}

#[test]
fn a_bed_length_change_clears_local_frame_cells() {
    let mut g = Plot::new();
    let bed = g.drop("Raised Bed", 4.0, 5.0);
    g.s.edit("test: a bed with constant frames", |doc| {
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), bed).unwrap();
        for (name, n) in [("Width", 72.0), ("Height", 36.0)] {
            doc.write_batch(vec![(
                diacraft_doc::SheetRef::Shape(at.clone()),
                diacraft_doc::CellWrite {
                    addr: diacraft_doc::CellAddr::direct(name),
                    edit: diacraft_doc::CellEdit::Value(Held::from_number(n).unwrap()),
                    origin: diacraft_doc::WriteOrigin::AutomationForce,
                },
            )])
            .unwrap();
        }
        Ok(())
    })
    .unwrap();
    g.set(bed, &[("BedLength", "8 ft")]);
    assert!(near(g.width(bed), 96.0), "{}", g.width(bed));
}

#[test]
fn a_plant_whose_master_is_missing_keeps_constants_that_follow_the_spacing() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 3.0, 6.0);
    freeze_frames(&mut g, carrot, 6.0);
    g.s.edit("test: the master goes", |doc| {
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), carrot).unwrap();
        let path = at.path[0];
        let page = doc.pages.iter().position(|p| p.id == 1).unwrap();
        let page = Arc::make_mut(doc.pages.get_mut(page).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(path as usize).unwrap());
        shape.master = None;
        let mut sheet = (*shape.sheet).clone();
        sheet.sections.retain(|s| !matches!(s.name.as_str(), "Property" | "User"));
        sheet.push_section(section(
            "Property",
            None,
            vec![],
            vec![data_row("Variety", 0.0, string("Carrot"), "", "0001"), data_row("Spacing", 2.0, inches(6.0), "0.## u", "0002")],
        ));
        sheet.push_section(section("User", None, vec![], vec![named_row("DiaCraftPart", vec![("Value", string("plant"))])]));
        shape.sheet = Arc::new(sheet);
        Ok(())
    })
    .unwrap();
    g.set(carrot, &[("Spacing", "9 in")]);
    assert!(near(g.width(carrot), 9.0), "{}", g.width(carrot));
    let first = g.s.document().unwrap().page(1).unwrap().shapes.iter().find(|s| s.id == carrot).unwrap().children.iter().next().unwrap().id;
    let member: f64 = g.cell(first, "Width").parse().unwrap();
    assert!(near(member, 9.0), "the members take their shares: {member}");
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the step and the hostile

#[test]
fn undo_takes_back_the_edit_and_its_writes_in_one_step() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    let before_repeat = snapshot(&g.s);
    g.repeat(carrot, 2, 3);
    let after_repeat = snapshot(&g.s);
    assert_eq!(after_repeat.undo_steps, before_repeat.undo_steps + 1);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    let after_data = snapshot(&g.s);
    assert_eq!(after_data.undo_steps, after_repeat.undo_steps + 1);
    g.set(carrot, &[("Spacing", "18 in")]);
    let after_spacing = snapshot(&g.s);
    assert_eq!(after_spacing.undo_steps, after_data.undo_steps + 1);
    run(&mut g.s, "edit.undo", json!({}));
    assert_eq!(snapshot(&g.s).document, after_data.document, "the spacing, the moves, the sizes and the dates at once");
    run(&mut g.s, "edit.undo", json!({}));
    assert_eq!(snapshot(&g.s).document, after_repeat.document);
    run(&mut g.s, "edit.undo", json!({}));
    assert_eq!(snapshot(&g.s).document, before_repeat.document, "the whole block");
    run(&mut g.s, "edit.redo", json!({}));
    assert_eq!(snapshot(&g.s).document, after_repeat.document);
}

/// Writes a text of the shape's own into the row of the data `row`, as a file may hold it.
fn write_row(g: &mut Plot, id: u32, row: &str, text: &str) {
    g.s.edit("test: a value as a file holds it", |doc| {
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
        let addr = diacraft_doc::CellAddr::in_row("Property", None, diacraft_doc::RowKey::name(row), "Value");
        doc.write_batch(vec![(
            diacraft_doc::SheetRef::Shape(at),
            diacraft_doc::CellWrite { addr, edit: diacraft_doc::CellEdit::Cell(string(text)), origin: diacraft_doc::WriteOrigin::AutomationForce },
        )])
        .unwrap();
        Ok(())
    })
    .unwrap();
}

/// A security-scan finding: a row's text of any length was copied for every plant that read it. A long value is not read, so it is never shared, and a long name is cut.
#[test]
fn a_value_longer_than_a_row_holds_is_not_read_or_shared() {
    let mut g = Plot::new();
    let a = g.plant(CARROT, 1.0, 6.0);
    let b = g.plant(CARROT, 4.0, 6.0);
    let long = "9".repeat(100_000);
    write_row(&mut g, a, "Sown", &long);
    g.move_by(&[a], 0.5, 0.0);
    assert_eq!(g.cell(b, "Prop.Sown"), "0", "the long value of one plant is not the variety's");
    assert_eq!(garden::varieties_of(g.s.document().unwrap(), 1).list[0].sown, None);

    write_row(&mut g, a, "Variety", &format!("   {}", "n".repeat(100_000)));
    let found = garden::varieties_of(g.s.document().unwrap(), 1);
    assert!(found.list.iter().all(|v| v.name.chars().count() <= 120), "{:?}", found.list.iter().map(|v| v.name.len()).collect::<Vec<_>>());
    assert!(found.list.iter().any(|v| v.name == "n".repeat(120)));
}

/// A security-scan finding: a unit of any length was copied into every plant that took the value, and compared by making copies of it. A row with such a unit is not read.
#[test]
fn a_unit_longer_than_a_row_holds_is_not_read_or_shared() {
    let mut g = Plot::new();
    let a = g.plant(CARROT, 1.0, 6.0);
    let b = g.plant(CARROT, 4.0, 6.0);
    let unit = "U".repeat(100_000);
    g.s.edit("test: a unit as a file holds it", |doc| {
        let at = doc.find_shape(diacraft_doc::Owner::Page(1), a).unwrap();
        let addr = diacraft_doc::CellAddr::in_row("Property", None, diacraft_doc::RowKey::name("Spacing"), "Value");
        doc.write_batch(vec![(
            diacraft_doc::SheetRef::Shape(at),
            diacraft_doc::CellWrite {
                addr,
                edit: diacraft_doc::CellEdit::Cell(number(9.0).with_unit(&unit)),
                origin: diacraft_doc::WriteOrigin::AutomationForce,
            },
        )])
        .unwrap();
        Ok(())
    })
    .unwrap();
    g.move_by(&[a], 0.5, 0.0);
    assert_eq!(g.cell(b, "Prop.Spacing"), "6", "the value with the long unit is not the variety's");
    let doc = g.s.document().unwrap();
    assert_eq!(garden::varieties_of(doc, 1).list[0].spacing, None, "the first plant's spacing is not read");
}

/// The texts a hostile row may hold, beside a name of a hundred thousand characters.
const LIES: [&str; 22] = [
    "",
    "plant",
    "Carrot",
    "carrot ",
    "NaN",
    "1.#INF",
    "-1.#INF",
    "1e308",
    "-5",
    "0",
    "1.5",
    "7",
    "1201",
    "1000000",
    "1000001",
    "2027-05-01",
    "9999-12-31",
    "99999-99-99",
    "abc",
    "#zzzzzz",
    "#123456",
    "Deutsch",
];

fn lie(k: usize) -> String {
    match LIES.get(k % (LIES.len() + 1)) {
        Some(text) => (*text).to_owned(),
        None => "x".repeat(100_000),
    }
}

/// A plant, bed or key with no master, whose rows hold what `picks` says: values of every kind, formulas that name itself or nothing, and a member that is locked as the dates are.
fn liar(id: u32, picks: &[usize]) -> Shape {
    let pick = |k: usize| picks.get(k).copied().unwrap_or(0);
    let word = ["plant", "plant", "plant", "bed", "planting-key", " plant ", "none"][pick(0) % 7];
    let text = |k: usize| Cell::constant(Held::from_text(&lie(pick(k))));
    let user = section(
        "User",
        None,
        vec![],
        vec![
            named_row("DiaCraftPart", vec![("Value", string(word))]),
            named_row("Block", vec![("Value", text(1))]),
            named_row("BlockRow", vec![("Value", text(2))]),
            named_row("BlockColumn", vec![("Value", text(3))]),
            named_row("Tint", vec![("Value", text(4))]),
        ],
    );
    let rows = ["Variety", "Spacing", "Sown", "GermMin", "GermMax", "BedLength", "BedWidth", "Language"];
    let data = section("Property", None, vec![], rows.iter().enumerate().map(|(k, name)| named_row(name, vec![("Value", text(5 + k))])).collect());
    let width = match pick(13) % 5 {
        0 => formula("Width*2", 1.0),
        1 => formula("Sheet.999999!Width", 1.0),
        2 => formula(&format!("Sheet.{id}!Prop.Spacing"), 1.0),
        3 => text(14),
        _ => inches(6.0),
    };
    let mut sheet = Sheet {
        cells: cells(vec![("PinX", text(15)), ("PinY", inches(f64::from(id % 100))), ("Width", width), ("Height", inches(6.0))]),
        ..Sheet::default()
    };
    sheet.push_section(user);
    sheet.push_section(data);
    let member = member(id + 100_000, "Dates", ["Sheet.5!Width*0.5", "0", "Sheet.5!Width", "1"], vec![], vec![("LockTextEdit", number(1.0))]);
    Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children: ShapeList::from_vec(vec![member]), ..Shape::new(id) }
}

/// A plant that tells no lie, with no master and no member: one of two varieties, in a block of a hundred.
fn filler(id: u32) -> Shape {
    let mut sheet = Sheet {
        cells: cells(vec![
            ("PinX", inches(f64::from(id % 100))),
            ("PinY", inches(f64::from(id / 100))),
            ("Width", inches(6.0)),
            ("Height", inches(6.0)),
        ]),
        ..Sheet::default()
    };
    sheet.push_section(section(
        "User",
        None,
        vec![],
        vec![
            named_row("DiaCraftPart", vec![("Value", string("plant"))]),
            named_row("Block", vec![("Value", number(f64::from(1 + id / 400)))]),
            named_row("BlockRow", vec![("Value", number(f64::from((id % 400) / 20)))]),
            named_row("BlockColumn", vec![("Value", number(f64::from(id % 20)))]),
        ],
    ));
    sheet.push_section(section(
        "Property",
        None,
        vec![],
        vec![
            named_row("Variety", vec![("Value", string(if id.is_multiple_of(2) { "Carrot" } else { "Radish" }))]),
            named_row("Spacing", vec![("Value", inches(6.0))]),
            named_row("Sown", vec![("Value", number(0.0))]),
        ],
    ));
    Shape { sheet: Arc::new(sheet), ..Shape::new(id) }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 6, ..ProptestConfig::default() })]

    #[test]
    fn a_part_that_lies_about_itself_never_panics(picks in proptest::collection::vec(proptest::collection::vec(0_usize..1000, 16), 24), moved in 1_u32..4_990) {
        let mut s = blank_session();
        let fillers = 5_000 - u32::try_from(picks.len()).unwrap();
        let shapes: Vec<Arc<Shape>> = (1..=fillers)
            .map(|id| Arc::new(filler(id)))
            .chain(picks.iter().enumerate().map(|(k, p)| Arc::new(liar(fillers + 1 + u32::try_from(k).unwrap(), p))))
            .collect();
        s.edit("test: a garden of liars", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            for shape in &shapes {
                page.push_shape(Arc::clone(shape));
            }
            Ok(())
        })
        .unwrap();
        let liar_id = fillers + 1;
        let calls = [
            ("shape.move", json!({"ids": [moved], "dx": 0.25, "dy": 0.25})),
            ("shapedata.set", json!({"id": 2, "values": [{"row": "Spacing", "value": "9 in"}, {"row": "Variety", "value": "Carrot"}]})),
            ("shape.move", json!({"ids": [liar_id, liar_id + 1, liar_id + 2], "dx": 1, "dy": 0})),
            ("shape.duplicate", json!({"ids": [liar_id, liar_id + 3, 2]})),
            ("shape.delete", json!({"ids": [liar_id + 4, 4]})),
            ("garden.repeat", json!({"id": 2, "rows": 2, "columns": 2})),
        ];
        for (command, params) in calls {
            // A call may be refused (a shape limit, a plant with no spacing); it must not panic, and the engine must not report that it caught one.
            if let Err(refused) = s.execute(command, &params) {
                prop_assert!(!matches!(refused, diacraft_engine::EngineError::Internal { .. }), "{command} {params}: {refused}");
            }
            prop_assert!(s.document().unwrap().page(1).unwrap().shapes.len() <= 5_010, "{command}");
            let found = garden::varieties_of(s.document().unwrap(), 1);
            prop_assert!(found.list.len() <= garden::MAX_VARIETIES);
            prop_assert!(found.list.iter().all(|v| v.name.chars().count() <= 120));
        }
        s.execute("edit.undo", &json!({})).ok();
        prop_assert!(s.document().unwrap().validate().is_ok());
    }
}

#[test]
fn a_rule_that_puts_the_drawing_back_leaves_no_undo_step() {
    let mut g = Plot::new();
    let carrot = g.plant(CARROT, 1.0, 6.0);
    sown(&mut g, carrot, "2027-05-01", "7", "10");
    let member = g.member(carrot, "Dates").id;
    let before = snapshot(&g.s);
    // Words typed over the dates are the rule's to put back: the drawing is what it was, and no step stays.
    run(&mut g.s, "shape.set_text", json!({"id": member, "text": "typed over"}));
    assert_eq!(g.dates(carrot), "May 8\u{2013}11");
    let after = snapshot(&g.s);
    assert_eq!((after.document, after.undo_steps), (before.document, before.undo_steps));
}

#[test]
fn a_drawing_with_no_part_of_a_garden_is_left_alone() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    let moved = run(&mut s, "shape.move", json!({"ids": [1], "dx": 1, "dy": 0}));
    assert!(moved.get("follow_notes").is_none());
}
