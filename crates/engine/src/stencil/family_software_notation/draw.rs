//! The figures of the UML, database and notation masters: **DiaCraft's own geometry**, written from the words each spec gives of the look (M18) and nothing else. The notations
//! are public (UML 2.5.1, Chen's, the crow's foot, IDEF1X, Gane and Sarson's, Yourdon and Coad's data flows); nothing is traced from, or measured on, another application's drawing.
//!
//! The finisher ([`finish`]) puts on a master's shape what the specs record and the dress does not write: its outline, its connection points and control handles (B02's builder,
//! `family_general/figure.rs`), its protection cells, its `User` rows with the value each holds, how its menu rows show (a flyout item, a divider above), its text block, its rounding and its
//! layout cells.
//!
//! * Our rule: a fixed length of a figure (a header's height, a tab, a fold, the depth of a node, a lifeline's stem) is written in millimetres on the master's paper times the
//!   factor of the page's drop scale; a share of the box follows the box.
//! * Our rule: a `User` row the specs record is written with the kind its value has: a number, a length (`mm` read as millimetres, `deg` as degrees), a boolean
//!   (`TRUE`, `FALSE`), a formula (`RGB(..)`) or a string.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Text, TextPart, Value};

use super::facts::{FACTS, LOOKS};
use super::look::{Look, Structure};
use crate::stencil::dress::TEXT_FORMAT;
use crate::stencil::family_general::figure::{self, E, Facts, Member, Path, Pen, f, h, mm, mm_member, w};
use crate::stencil::meta::Units;
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Outline, number_text};

/// The placeholder outline of a figure: the family's finisher writes the geometry.
pub(in crate::stencil) const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

/// The facts and the look of the master `id`, if the family holds it.
pub(super) fn of(id: &str) -> Option<(&'static Facts, &'static Look)> {
    let at = FACTS.iter().position(|f| f.id == id)?;
    Some((FACTS.get(at)?, LOOKS.get(at)?))
}

/// What a figure is: the outline a family of masters shares.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fig {
    /// Nothing of its own: a group whose parts draw it (UML Class's three classifiers, `uml_class`).
    Parts,
    /// A rectangle.
    Rect,
    /// A rectangle whose corners the `Rounding` cell rounds.
    Rounded,
    /// The ellipse that fills the box.
    Ellipse,
    /// A filled disc (an initial node).
    Disc,
    /// A disc inside a ring (a final node).
    Bullseye,
    /// A diamond with its corners at the middles of the sides.
    Diamond,
    /// A filled diamond (Composite).
    FilledDiamond,
    /// A filled bar (a fork or a join).
    Bar,
    /// A rectangle with its top right corner folded (a note).
    Note,
    /// A body with a tab of `mm` millimetres on the left of its top edge (a package: the expanded one keeps its name in the tab).
    Package(f64),
    /// Text alone: an unpainted box.
    Text,
    /// A line across the middle of the box (a separator of a list).
    Level,
    /// A line up the middle of the box.
    Upright,
    /// A rectangle with a band of `mm` at the top under a line (a classifier's header, an entity's).
    Header(f64),
    /// A rectangle with a band at the top under a line, as tall as the list's `User.HdrHgt` (Crow's Foot's entities).
    ListHeader,
    /// A rectangle with a heading strip of `mm` at the left under a line (a horizontal lane).
    LeftStrip(f64),
    /// An unfilled frame with a pentagon tag at its top left (a diagram frame).
    Tagged,
    /// An unfilled frame with a pentagon tag at its top left that holds the operator (the word), and the guard beside it: a group of the frame and the tag, the guard the group's own words (a
    /// loop, an optional and an other fragment).
    Operator(&'static str),
    /// The same frame and tag, with the operator `alt` typed in the tag as the shape's own words (the alternative fragment).
    Alternative,
    /// An unfilled box whose top edge is a dashed line (an interaction operand).
    Operand,
    /// A head with a dashed stem below it (a lifeline), and a stick figure when `actor` holds.
    Lifeline { actor: bool },
    /// A stick figure filling the box, its name under it.
    Stick,
    /// A rectangle with the component mark at its top right and a keyword line: a group of the box and the line.
    Component,
    /// A rectangle with a small page at its top right and a keyword line (an artifact): a group of the box and the line.
    Artifact,
    /// A rectangle with a keyword line (a deployment spec): a group of the box and the line.
    DeploymentSpec,
    /// A box drawn in depth (a node).
    Node,
    /// A stem from a square foot to a ball (provided) or a socket (required).
    Interface { ball: bool },
    /// Chen's entity: a rectangle, with a second just inside it while `User.Weak` holds and a diamond inscribed in it while `User.Composite` does.
    ChenEntity,
    /// Chen's attribute: an oval, with a second just inside it while `User.Multivalue` holds, dotted while `User.Derived` does and its name underlined while `User.PrimaryKey`
    /// does.
    ChenAttribute,
    /// Chen's relationship: a diamond, with a second just inside it while `User.Identifying` holds.
    ChenRelationship,
    /// Two ellipses, one just inside the other.
    DoubleEllipse,
    /// A circle over a bar (a category).
    Category,
    /// Lines along the top and the bottom of the box (a data store).
    TwoLines,
    /// A box open at its right end (Gane and Sarson's data store).
    OpenBox,
    /// A circle with a bar across its middle.
    CircleBar,
    /// A circle a little inside its box with a cap at its top.
    Capped,
    /// A rectangle divided by a line at a share of its height from the bottom.
    Divided(f64),
    /// A state: a rounded rectangle whose `Rounding` cell rounds it (never below 3 mm), with a line under its name compartment (`mm` tall).
    State(f64),
}

/// The figure of each two-dimensional master, by id.
fn fig_of(id: &str) -> Fig {
    let tail = id.split_once('.').map_or(id, |(_, t)| t);
    match id {
        "uml-class.class" | "uml-class.interface" | "uml-class.enumeration" => Fig::Parts,
        "uml-database.entity" => Fig::Header(11.0785),
        "crows-foot.entity" | "crows-foot.entity-with-attributes" => Fig::ListHeader,
        "idef1x.entity" => Fig::Header(10.0),
        "uml-class.member"
        | "uml-database.primary-key-attribute"
        | "uml-database.attribute"
        | "crows-foot.attribute"
        | "crows-foot.primary-key-attribute"
        | "idef1x.primary-key-attribute"
        | "idef1x.attribute"
        | "entity-relationship.watermark-title"
        | "entity-relationship.tracking-text"
        | "uml-activity.swimlane-list"
        | "uml-activity.phase-list" => Fig::Text,
        "uml-class.separator" | "uml-activity.separator-vertical" => Fig::Level,
        "uml-activity.separator" => Fig::Upright,
        "uml-class.package" | "uml-component.package" | "uml-deployment.package" => Fig::Package(7.5),
        "uml-class.package-collapsed" => Fig::Package(4.0),
        "uml-class.composite" | "uml-component.composite" | "uml-deployment.composite" => Fig::FilledDiamond,
        "uml-sequence.lifeline" => Fig::Lifeline { actor: false },
        "uml-sequence.actor-lifeline" => Fig::Lifeline { actor: true },
        "uml-sequence.loop-fragment" => Fig::Operator("loop"),
        "uml-sequence.optional-fragment" => Fig::Operator("opt"),
        "uml-sequence.other-fragment" => Fig::Operator("title"),
        "uml-sequence.alternative-fragment" => Fig::Alternative,
        "uml-deployment.diagram-overview" | "uml-communication.diagram-overview" => Fig::Tagged,
        "uml-sequence.interaction-operand" => Fig::Operand,
        "uml-usecase.actor" | "uml-communication.actor" => Fig::Stick,
        "uml-usecase.use-case"
        | "data-flow.data-process"
        | "data-flow.state"
        | "data-flow.oval-process"
        | "data-flow.oval-process-offset"
        | "yourdon-coad.data-process" => Fig::Ellipse,
        "uml-usecase.subject" | "uml-activity.cff-container" | "uml-activity.swimlane-vertical" => Fig::Header(10.0),
        "uml-activity.swimlane" => Fig::LeftStrip(10.0),
        "uml-activity.initial-node" | "uml-state.initial-state" => Fig::Disc,
        "uml-activity.final-node" | "uml-state.final-state" => Fig::Bullseye,
        "uml-activity.decision" | "uml-activity.merge-node" | "uml-state.choice" | "data-flow.entity-relationship" => Fig::Diamond,
        "uml-activity.fork-node" | "uml-activity.join-node" => Fig::Bar,
        "uml-activity.action" | "gane-sarson.process" => Fig::Rounded,
        "uml-state.state" | "uml-state.submachine-state" | "uml-state.state-with-internal-behavior" => Fig::State(7.9),
        "uml-state.composite-state" => Fig::State(8.0),
        "uml-component.component" | "uml-deployment.component" | "uml-deployment.component-instance" => Fig::Component,
        "uml-component.provided-interface" | "uml-deployment.provided-interface" => Fig::Interface { ball: true },
        "uml-component.required-interface" | "uml-deployment.required-interface" => Fig::Interface { ball: false },
        "uml-deployment.node" | "uml-deployment.node-instance" => Fig::Node,
        "uml-deployment.artifact" | "uml-deployment.artifact-instance" => Fig::Artifact,
        "uml-deployment.deployment-spec" | "uml-deployment.deployment-spec-instance" => Fig::DeploymentSpec,
        "chen.entity" | "chen.weak-entity" | "chen.associative-entity" => Fig::ChenEntity,
        "chen.attribute" | "chen.key-attribute" | "chen.multivalued-attribute" | "chen.derived-attribute" => Fig::ChenAttribute,
        "chen.relationship" | "chen.identifying-relationship" => Fig::ChenRelationship,
        "data-flow.multiple-process" | "data-flow.stop-state" | "data-flow.multi-state" | "data-flow.start-state" => Fig::DoubleEllipse,
        "entity-relationship.entity"
        | "entity-relationship.view"
        | "object-relational.entity"
        | "object-relational.view"
        | "object-relational.type" => Fig::Header(3.5),
        "entity-relationship.category" | "object-relational.category" => Fig::Category,
        "data-flow.data-store" | "yourdon-coad.data-store" => Fig::TwoLines,
        "gane-sarson.data-store" => Fig::OpenBox,
        "data-flow.stop-state-2" => Fig::CircleBar,
        "data-flow.object" => Fig::Capped,
        "data-flow.entity-2" => Fig::Divided(0.682),
        "yourdon-coad.external-entity-with-id" => Fig::Divided(0.7),
        _ if tail == "note" => Fig::Note,
        _ => Fig::Rect,
    }
}

const RECT: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// `Height` less `length` millimetres of the master's paper.
fn below_top(length: f64) -> E {
    f(format!("Height-{}", mm(length)))
}

fn rect() -> Path {
    Path::shares(&RECT)
}

/// A rectangle whose corners are quarter circles of `radius` (a formula of the shape: its `Rounding` cell), which give way to a box smaller than two of them.
fn rounded(radius: &str) -> Path {
    let r = format!("MIN({radius},MIN(Width,Height)*0.5)");
    // The middle of a quarter circle is (1 - sqrt(1/2)) radii in from its corner on each axis.
    let inset = format!("({r})*0.292893218813452");
    let at = |x: String, y: String| (f(x), f(y));
    let (x0, y0) = at(r.clone(), "0".to_owned());
    Path::from(x0, y0)
        .line(f(format!("Width-{r}")), E::N(0.0))
        .arc(at("Width".to_owned(), r.clone()), at(format!("Width-{inset}"), inset.clone()), E::N(1.0))
        .line(w(1.0), f(format!("Height-{r}")))
        .arc(at(format!("Width-{r}"), "Height".to_owned()), at(format!("Width-{inset}"), format!("Height-{inset}")), E::N(1.0))
        .line(f(r.clone()), h(1.0))
        .arc(at("0".to_owned(), format!("Height-{r}")), at(inset.clone(), format!("Height-{inset}")), E::N(1.0))
        .line(E::N(0.0), f(r.clone()))
        .arc(at(r, "0".to_owned()), at(inset.clone(), inset), E::N(1.0))
}

/// A level line from (`x0`, `y`) to (`x1`, `y`), stroked only.
fn level(x0: E, x1: E, y: E) -> Path {
    Path::from(x0, y.clone()).line(x1, y).open()
}

fn diamond(inset: f64) -> Path {
    Path::polygon(vec![(w(0.5), h(inset)), (w(1.0 - inset), h(0.5)), (w(0.5), h(1.0 - inset)), (w(inset), h(0.5))])
}

/// The ellipse inside the box, `inset` of each side in.
fn ellipse(inset: f64) -> Path {
    Path::ellipse((w(0.5), h(0.5)), w(0.5 - inset), h(0.5 - inset))
}

/// A pentagon tag at the top left of a frame: 20 mm wide and `band` millimetres tall, its right side cut at a slant over the lower 3 mm.
fn tag(band: f64) -> Path {
    let top = h(1.0);
    let foot = below_top(band);
    Path::polygon(vec![
        (E::N(0.0), top.clone()),
        (f(mm(20.0)), top),
        (f(mm(20.0)), f(format!("Height-{}", mm(band - 3.0)))),
        (f(mm(17.0)), foot.clone()),
        (E::N(0.0), foot),
    ])
    .open()
}

/// A fragment's tag outline in shares of its own box: a pentagon whose right side is cut at a slant over its lower part, stroked only.
fn pentagon() -> Path {
    Path::shares(&[(0.0, 0.0), (0.85, 0.0), (1.0, 0.375), (1.0, 1.0), (0.0, 1.0)]).open()
}

/// The members of a loop, an optional and an other fragment. A group follows no style, so its figure is a member's, as the Combined Fragment's is: `Frame`, the unfilled box, and `Tag`, a
/// 20 by 8 mm pentagon at the top left whose right side is cut at a slant over its lower 3 mm, which holds the operator in 12 pt. A member of a group takes the group's drop factor.
fn operator_members(word: &'static str) -> [Member; 2] {
    let frame = Member::new("Frame", vec![rect().open()]);
    let mut tag = Member::new("Tag", vec![pentagon()]).text_size(12.0);
    tag.frame = Some([mm_member(10.0), format!("Sheet.{MASTER_SHAPE_ID}!Height-{}", mm_member(4.0)), mm_member(20.0), mm_member(8.0)]);
    tag.text = Some(word);
    [frame, tag]
}

/// The height of an alternative fragment's header, in millimetres of the master's paper: what its height on drop, 56.21 mm, leaves over its two 25 mm operands (M5; M4 reads 0.244 in).
const ALTERNATIVE_HEADER_MM: f64 = 6.21;

/// The members of an alternative fragment: `Frame`, the unfilled box, and `Tag`, the same pentagon as the other fragments', 20 mm wide and as tall as the header
/// (`User.HdrHgt`). The operator "alt" is the fragment's own text, which stands in the tag, so that typing on the selected fragment changes it (M6); the guards are the operands'.
fn alternative_members() -> [Member; 2] {
    let frame = Member::new("Frame", vec![rect().open()]);
    let header = format!("Sheet.{MASTER_SHAPE_ID}!User.HdrHgt");
    let mut tag = Member::new("Tag", vec![pentagon()]);
    tag.frame = Some([mm_member(10.0), format!("Sheet.{MASTER_SHAPE_ID}!Height-{header}*0.5"), mm_member(20.0), header]);
    [frame, tag]
}

/// A node's lengths, in millimetres of the master's paper: how deep its top and side faces are, and how tall the keyword line and the name under it (M4: 0.125, 0.278 and 0.311 in).
const NODE_DEPTH_MM: f64 = 3.175;
const NODE_KEYWORD_MM: f64 = 7.06;
const NODE_NAME_MM: f64 = 7.9;

/// The keyword each figure's keyword line shows: DiaCraft writes guillemets where the reference's text shows double angle brackets.
/// The artifact's word is in lower case, as UML spells it (M18), though the reference's has a capital.
const NODE_KEYWORD: &str = "\u{ab}device/environment\u{bb}";
const ARTIFACT_KEYWORD: &str = "\u{ab}artifact\u{bb}";
const SPEC_KEYWORD: &str = "\u{ab}deployment spec\u{bb}";
const COMPONENT_KEYWORD: &str = "\u{ab}component\u{bb}";

/// A figure's keyword line: the member `Keyword`, a strip of the frame `frame` that holds `word` in 12 pt and hides, words and all, while Show Stereotype is off
/// (`User.Stereotype` of the group).
fn keyword_member(word: &'static str, frame: [String; 4]) -> Member {
    let hidden = format!("NOT(Sheet.{MASTER_SHAPE_ID}!User.Stereotype)");
    let no_margin = || Cell::constant(Value::from_text("0")).with_unit("PT");
    let mut keyword = Member::new("Keyword", vec![rect().open().unlined().hidden_when(hidden.clone())])
        .text_size(12.0)
        .cell("HideText", Cell::with_formula(&hidden, None).with_unit("BOOL"))
        .cell("TopMargin", no_margin())
        .cell("BottomMargin", no_margin());
    keyword.frame = Some(frame);
    keyword.text = Some(word);
    keyword
}

/// The member `Body` of a figure with a keyword line: its outline, white, `points` thick.
fn body_member(paths: Vec<Path>, points: f64) -> Member {
    Member::new("Body", paths)
        .cell("FillForegnd", Cell::with_formula("RGB(255,255,255)", None))
        .cell("LineWeight", Cell::constant(Value::from_text(&number_text(points / 72.0))).with_unit("PT"))
}

/// The members of a Node and a Node Instance: `Body`, the box drawn in depth (the front face, the top face and the side face), white as the one-shape node was, and
/// `Keyword`, a strip across the top of the front face that holds «device/environment» and hides, words and all, while Show Stereotype is off (`User.Stereotype`, M11, M12). The name is the
/// node's own text, under the keyword line ([`words_of`]).
fn node_members() -> [Member; 2] {
    let depth = mm_member(NODE_DEPTH_MM);
    let front_top = f(format!("Height-{depth}"));
    let front_right = f(format!("Width-{depth}"));
    let front = Path::polygon(vec![
        (E::N(0.0), E::N(0.0)),
        (front_right.clone(), E::N(0.0)),
        (front_right.clone(), front_top.clone()),
        (E::N(0.0), front_top.clone()),
    ]);
    let top =
        Path::polygon(vec![(E::N(0.0), front_top.clone()), (f(depth.clone()), h(1.0)), (w(1.0), h(1.0)), (front_right.clone(), front_top.clone())]);
    let side = Path::polygon(vec![(front_right.clone(), E::N(0.0)), (w(1.0), f(depth.clone())), (w(1.0), h(1.0)), (front_right, front_top)]);

    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let line = mm_member(NODE_KEYWORD_MM);
    let frame = [format!("({group}!Width-{depth})*0.5"), format!("{group}!Height-{depth}-{line}*0.5"), format!("{group}!Width-{depth}"), line];
    [body_member(vec![front, top, side], 0.5), keyword_member(NODE_KEYWORD, frame)]
}

/// The height of the keyword line and of the name under it in a boxed figure, in millimetres of the master's paper (M4: each of the two lines is 0.311 in).
const LINE_MM: f64 = 7.9;

/// The members of a boxed figure with a keyword (an artifact, a deployment spec, a component): `Body`, its outline, and `Keyword`, a strip across the box that starts the
/// shape's `User.StereotypeOffset` under its top edge. The name is the figure's own text, under the keyword line ([`words_of`]).
fn boxed_members(paths: Vec<Path>, word: &'static str) -> [Member; 2] {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let line = mm_member(LINE_MM);
    let frame = [format!("{group}!Width*0.5"), format!("{group}!Height-{group}!User.StereotypeOffset-{line}*0.5"), format!("{group}!Width"), line];
    [body_member(paths, 0.75), keyword_member(word, frame)]
}

/// `Width` less `length` millimetres of the master's paper, in a member.
fn in_from_right(length: f64) -> E {
    f(format!("Width-{}", mm_member(length)))
}

/// `Height` less `length` millimetres of the master's paper, in a member.
fn in_from_top(length: f64) -> E {
    f(format!("Height-{}", mm_member(length)))
}

/// The body of a component: its box, and DiaCraft's own component mark at its top right, a small box with two little tabs on its left side (M18).
fn component_body() -> Vec<Path> {
    let (x0, x1) = (in_from_right(9.0), in_from_right(2.0));
    let (y0, y1) = (in_from_top(9.0), in_from_top(2.0));
    let mut paths = vec![rect(), Path::polygon(vec![(x0.clone(), y0.clone()), (x1.clone(), y0), (x1, y1.clone()), (x0, y1)]).open()];
    for (lo, hi) in [(3.0, 4.5), (6.0, 7.5)] {
        let (left, right) = (in_from_right(10.5), in_from_right(7.5));
        paths.push(Path::polygon(vec![
            (left.clone(), in_from_top(hi)),
            (right.clone(), in_from_top(hi)),
            (right, in_from_top(lo)),
            (left, in_from_top(lo)),
        ]));
    }
    paths
}

/// The body of an artifact: its box, and DiaCraft's own small document mark, a page with a folded corner, at its top right (M18).
fn artifact_body() -> Vec<Path> {
    let (x0, x1, fold) = (in_from_right(8.0), in_from_right(2.0), in_from_right(4.0));
    let page = Path::from(x0.clone(), in_from_top(10.0))
        .line(x1.clone(), in_from_top(10.0))
        .line(x1.clone(), in_from_top(4.0))
        .line(fold.clone(), in_from_top(2.0))
        .line(x0.clone(), in_from_top(2.0))
        .line(x0, in_from_top(10.0))
        .open();
    let corner = Path::from(fold.clone(), in_from_top(2.0)).line(fold, in_from_top(4.0)).line(x1, in_from_top(4.0)).open();
    vec![rect(), page, corner]
}

/// How a figure's name reads on drop.
#[derive(Clone, Copy)]
enum Name {
    /// A kind's (a Node, an Artifact): its word followed by a field of the shape's `User.Label` row, so that editing the row changes the name (M4).
    Kind(&'static str),
    /// One particular thing's: UML's `name : Type`, underlined, words a person types over (M18).
    Instance(&'static str),
}

/// The name of each deployment and component figure.
fn name_of(id: &str) -> Option<Name> {
    Some(match id {
        "uml-deployment.node" => Name::Kind("Node"),
        "uml-deployment.artifact" => Name::Kind("Artifact"),
        "uml-deployment.deployment-spec" => Name::Kind("DeploymentSpec"),
        "uml-deployment.component" | "uml-component.component" => Name::Kind("Component"),
        "uml-deployment.node-instance" => Name::Instance("name : Node"),
        "uml-deployment.artifact-instance" => Name::Instance("name : Artifact"),
        "uml-deployment.deployment-spec-instance" => Name::Instance("name : DeploymentSpec"),
        "uml-deployment.component-instance" => Name::Instance("name : Component"),
        _ => return None,
    })
}

/// Writes the name of a figure as the words of the master's own shape, not of a member. A kind's name ends in a field, which has a `Field` row: a drop gives the instance's shape
/// these words as a text of its own (`stencil/instance.rs`). An instance's name is underlined, and shows from the master until a person types over it.
fn finish_name(shape: &mut Shape, name: Name) {
    let parts = match name {
        Name::Kind(word) => {
            // The value on drop is the one the `User.Label` row holds, 1 (M12).
            let row = |cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(0), cell);
            put(shape, &row("Value"), Cell::with_formula("User.Label", Some(Value::from_text("1"))).with_unit("STR"));
            put(shape, &row("Format"), Cell::constant(Value::from_text(TEXT_FORMAT)).with_unit("STR"));
            put(shape, &row("Type"), Cell::constant(Value::from_text("0")));
            vec![TextPart::Chars(Arc::from(word)), TextPart::Fld { ix: 0, text: Arc::from("1") }]
        }
        Name::Instance(words) => {
            // Bit 4 of a character row's style is the underline.
            put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), Cell::constant(Value::from_text("4")));
            vec![TextPart::Chars(Arc::from(words))]
        }
    };
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
}

/// The places of a stick man, each a formula of the shape: a round head, a torso from the head's foot to the hip, arms across the torso and two legs from the hip.
struct Man {
    /// The head: its centre and its radius (the same on both axes: a circle).
    head: ((E, E), E),
    /// The top of the torso, which is the foot of the head.
    neck: (E, E),
    /// The bottom of the torso, where the legs start.
    hip: (E, E),
    /// The two ends of the arms.
    arms: ((E, E), (E, E)),
    /// The two feet.
    feet: ((E, E), (E, E)),
}

/// The man that fills the box (an actor of the use case and communication diagrams): a head of 0.12 of the height or 0.3 of the width, whichever is less, so that it stays round in a narrow box.
fn man_in_box() -> Man {
    let r = "MIN(Height*0.12,Width*0.3)";
    let arms = format!("Height*0.45+0.7*(Height*0.55-2*{r})");
    Man {
        head: ((w(0.5), f(format!("Height-{r}"))), f(r)),
        neck: (w(0.5), f(format!("Height-2*{r}"))),
        hip: (w(0.5), h(0.45)),
        arms: ((w(0.1), f(arms.clone())), (w(0.9), f(arms))),
        feet: ((w(0.1), E::N(0.0)), (w(0.9), E::N(0.0))),
    }
}

/// The man that stands on the top edge of the box (an actor lifeline's head): 14 mm tall and 7 mm wide on the master's paper, the name below him in the box.
fn man_above_box() -> Man {
    let (tall, wide) = (format!("({})", mm(14.0)), format!("({})", mm(7.0)));
    let r = format!("MIN({tall}*0.12,{wide}*0.3)");
    let arms = format!("Height+{tall}*0.45+0.7*({tall}*0.55-2*{r})");
    let (left, right) = (format!("Width*0.5-{wide}*0.5"), format!("Width*0.5+{wide}*0.5"));
    Man {
        head: ((w(0.5), f(format!("Height+{tall}-{r}"))), f(r.clone())),
        neck: (w(0.5), f(format!("Height+{tall}-2*{r}"))),
        hip: (w(0.5), f(format!("Height+{tall}*0.45"))),
        arms: ((f(left.clone()), f(arms.clone())), (f(right.clone()), f(arms))),
        feet: ((f(left), h(1.0)), (f(right), h(1.0))),
    }
}

/// Draws a man: the head a circle, and the torso, the arms and each leg a stroke of one straight segment that begins where the one before it ends, so that no corner is left for a theme's
/// rounding to open (a legs path with a knee at the hip was rounded away from the torso's foot).
fn man(pen: &mut Pen, m: Man) {
    let (centre, radius) = m.head;
    pen.path(Path::ellipse(centre, radius.clone(), radius).open());
    pen.path(Path::from(m.neck.0, m.neck.1).line(m.hip.0.clone(), m.hip.1.clone()).open());
    pen.path(Path::from(m.arms.0.0, m.arms.0.1).line(m.arms.1.0, m.arms.1.1).open());
    for foot in [m.feet.0, m.feet.1] {
        pen.path(Path::from(m.hip.0.clone(), m.hip.1.clone()).line(foot.0, foot.1).open());
    }
}

/// Draws the figure of the two-dimensional master of `look` into the pen.
fn draw_figure(look: &Look, pen: &mut Pen) {
    match fig_of(look.id) {
        Fig::Parts => {}
        Fig::Rect => pen.path(rect()),
        Fig::Rounded => pen.path(rounded("Rounding")),
        Fig::Ellipse => pen.path(Path::full_ellipse()),
        Fig::Disc => {
            pen.path(Path::full_ellipse());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Bullseye => {
            pen.path(Path::full_ellipse().open());
            pen.path(ellipse(0.2).unlined());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Diamond => pen.path(diamond(0.0)),
        Fig::FilledDiamond => {
            pen.path(diamond(0.0).unlined());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Bar => {
            pen.path(rect());
            pen.set("FillForegnd", Cell::with_formula("RGB(0,0,0)", None));
        }
        Fig::Note => {
            let fold = mm(3.0);
            pen.path(Path::polygon(vec![
                (E::N(0.0), E::N(0.0)),
                (w(1.0), E::N(0.0)),
                (w(1.0), f(format!("Height-{fold}"))),
                (f(format!("Width-{fold}")), h(1.0)),
                (E::N(0.0), h(1.0)),
            ]));
            pen.path(
                Path::from(f(format!("Width-{fold}")), h(1.0))
                    .line(f(format!("Width-{fold}")), f(format!("Height-{fold}")))
                    .line(w(1.0), f(format!("Height-{fold}")))
                    .open(),
            );
        }
        Fig::Package(band) => {
            let tab = below_top(band);
            pen.path(Path::polygon(vec![(E::N(0.0), E::N(0.0)), (w(1.0), E::N(0.0)), (w(1.0), tab.clone()), (E::N(0.0), tab.clone())]));
            pen.path(Path::polygon(vec![(E::N(0.0), tab.clone()), (w(0.4), tab), (w(0.4), h(1.0)), (E::N(0.0), h(1.0))]));
        }
        Fig::Text => pen.path(rect().open().unlined()),
        Fig::Level => pen.path(level(E::N(0.0), w(1.0), h(0.5))),
        Fig::Upright => pen.path(Path::from(w(0.5), E::N(0.0)).line(w(0.5), h(1.0)).open()),
        Fig::Header(band) => {
            pen.path(rect());
            pen.path(level(E::N(0.0), w(1.0), below_top(band)));
        }
        Fig::ListHeader => {
            pen.path(rect());
            pen.path(level(E::N(0.0), w(1.0), f("Height-User.HdrHgt".to_owned())));
        }
        Fig::LeftStrip(band) => {
            pen.path(rect());
            pen.path(Path::from(f(mm(band)), E::N(0.0)).line(f(mm(band)), h(1.0)).open());
        }
        Fig::Tagged => {
            pen.path(rect().open());
            pen.path(tag(6.0));
        }
        Fig::Operator(word) => {
            for member in operator_members(word) {
                pen.member(member);
            }
        }
        Fig::Alternative => {
            for member in alternative_members() {
                pen.member(member);
            }
            // The Resize list handle stands on the right edge whatever the width is (M8).
            pen.handle_at(0, w(1.0), h(0.5));
        }
        Fig::Operand => {
            pen.path(rect().open().unlined());
            pen.path(level(E::N(0.0), w(1.0), h(1.0)));
        }
        Fig::Lifeline { actor } => {
            pen.path(rect().open().unlined());
            if actor {
                man(pen, man_above_box());
            } else {
                pen.path(rect());
            }
            // The stem hangs below the head: 3.646 in on the master's paper.
            pen.path(Path::from(w(0.5), E::N(0.0)).line(w(0.5), f(format!("-{}", mm(3.646 * 25.4)))).open());
        }
        Fig::Stick => {
            pen.path(rect().open().unlined());
            man(pen, man_in_box());
        }
        Fig::Component => {
            for member in boxed_members(component_body(), COMPONENT_KEYWORD) {
                pen.member(member);
            }
        }
        Fig::Artifact => {
            for member in boxed_members(artifact_body(), ARTIFACT_KEYWORD) {
                pen.member(member);
            }
        }
        Fig::DeploymentSpec => {
            for member in boxed_members(vec![rect()], SPEC_KEYWORD) {
                pen.member(member);
            }
        }
        Fig::Node => {
            for member in node_members() {
                pen.member(member);
            }
        }
        Fig::Interface { ball } => {
            pen.path(rect().open().unlined());
            let foot = mm(2.0);
            pen.path(Path::polygon(vec![
                (f(format!("Width*0.5-{foot}/2")), E::N(0.0)),
                (f(format!("Width*0.5+{foot}/2")), E::N(0.0)),
                (f(format!("Width*0.5+{foot}/2")), f(foot.clone())),
                (f(format!("Width*0.5-{foot}/2")), f(foot.clone())),
            ]));
            let head = f("Height-Width");
            pen.path(Path::from(w(0.5), f(foot)).line(w(0.5), head).open());
            if ball {
                pen.path(Path::ellipse((w(0.5), f("Height-Width*0.5")), w(0.5), w(0.5)).open());
            } else {
                pen.path(Path::from(E::N(0.0), h(1.0)).arc((w(1.0), h(1.0)), (w(0.5), f("Height-Width*0.5")), E::N(1.0)).open());
            }
        }
        Fig::ChenEntity => {
            pen.path(rect());
            pen.path(
                Path::polygon(vec![
                    (f(mm(1.5)), f(mm(1.5))),
                    (f(format!("Width-{}", mm(1.5))), f(mm(1.5))),
                    (f(format!("Width-{}", mm(1.5))), below_top(1.5)),
                    (f(mm(1.5)), below_top(1.5)),
                ])
                .open()
                .hidden_when("NOT(User.Weak)"),
            );
            pen.path(diamond(0.0).open().hidden_when("NOT(User.Composite)"));
        }
        Fig::ChenAttribute => {
            pen.path(Path::full_ellipse());
            pen.path(ellipse(0.08).open().hidden_when("NOT(User.Multivalue)"));
            pen.set("LinePattern", Cell::with_formula("IF(User.Derived,10,1)", None));
        }
        Fig::ChenRelationship => {
            pen.path(diamond(0.0));
            pen.path(diamond(0.12).open().hidden_when("NOT(User.Identifying)"));
        }
        Fig::DoubleEllipse => {
            pen.path(Path::full_ellipse());
            pen.path(ellipse(0.08).open());
        }
        Fig::Category => {
            pen.path(rect().open().unlined());
            pen.path(Path::ellipse((w(0.5), h(0.6)), w(0.2), h(0.4)));
            pen.path(level(w(0.2), w(0.8), h(0.1)));
            pen.path(level(w(0.2), w(0.8), E::N(0.0)));
        }
        Fig::TwoLines => {
            pen.path(rect().open().unlined());
            pen.path(level(E::N(0.0), w(1.0), E::N(0.0)));
            pen.path(level(E::N(0.0), w(1.0), h(1.0)));
        }
        Fig::OpenBox => pen.path(Path::from(w(1.0), h(1.0)).line(E::N(0.0), h(1.0)).line(E::N(0.0), E::N(0.0)).line(w(1.0), E::N(0.0)).open()),
        Fig::CircleBar => {
            pen.path(Path::full_ellipse());
            pen.path(level(w(0.25), w(0.75), h(0.5)));
        }
        Fig::Capped => {
            pen.path(ellipse(0.05));
            pen.path(level(w(0.35), w(0.65), h(1.0)));
        }
        Fig::Divided(at) => {
            pen.path(rect());
            pen.path(level(E::N(0.0), w(1.0), h(at)));
        }
        Fig::State(band) => {
            // A state never draws a corner tighter than 3 mm.
            pen.path(rounded(&format!("MAX(Rounding,{})", mm(3.0))));
            pen.path(level(E::N(0.0), w(1.0), below_top(band)));
        }
    }
}

/// Draws the figure of a one-dimensional master that is not routed, in its own frame (x along it, y across it, the frame's height its thickness). The Self Message's loop has a size rule
/// of its own: `own_frames.rs` draws it.
fn draw_line_figure(look: &Look, pen: &mut Pen) {
    // A bar along the line, as thick as the frame.
    if look.id == "uml-sequence.activation" {
        pen.path(rect());
    }
}

/// The cell of a `User` row's value as the spec writes it.
fn user_cell(value: &str) -> Cell {
    let text = value.trim();
    let number = |t: &str| t.parse::<f64>().ok().filter(|n| n.is_finite());
    if let Some(n) = number(text) {
        return Cell::constant(Value::from_text(&number_text(n)));
    }
    // A length on the master's paper follows the page's drop scale.
    if let Some(n) = text.strip_suffix(" mm").and_then(number) {
        return if n == 0.0 { Cell::constant(Value::from_text("0")).with_unit("MM") } else { Cell::with_formula(&mm(n), None).with_unit("MM") };
    }
    if let Some(n) = text.strip_suffix(" in").and_then(number) {
        return if n == 0.0 {
            Cell::constant(Value::from_text("0")).with_unit("IN")
        } else {
            Cell::with_formula(&mm(n * 25.4), None).with_unit("IN")
        };
    }
    if let Some(n) = text.strip_suffix(" deg").and_then(number) {
        return Cell::constant(Value::from_text(&number_text(n.to_radians()))).with_unit("DEG");
    }
    match text {
        "TRUE" => return Cell::constant(Value::from_text("1")).with_unit("BOOL"),
        "FALSE" => return Cell::constant(Value::from_text("0")).with_unit("BOOL"),
        _ => {}
    }
    if text.starts_with("RGB(") && text.ends_with(')') {
        return Cell::with_formula(&text.replace(' ', ""), None);
    }
    Cell::constant(Value::from_text(value)).with_unit("STR")
}

/// Writes a cell of the master's shape: the names are the family's own, so the model refuses none.
fn put(shape: &mut Shape, addr: &CellAddr, cell: Cell) {
    let written = Arc::make_mut(&mut shape.sheet).set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The text block as shares of the box (M6).
fn text_block(shape: &mut Shape, (px, py, bw, bh): (f64, f64, f64, f64)) {
    for (name, formula) in [
        ("TxtPinX", format!("Width*{}", number_text(px))),
        ("TxtPinY", format!("Height*{}", number_text(py))),
        ("TxtWidth", format!("Width*{}", number_text(bw))),
        ("TxtHeight", format!("Height*{}", number_text(bh))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(shape, &CellAddr::direct(name), Cell::with_formula(&formula, None).with_unit("IN"));
    }
}

/// Where the words of a master stand when the spec says a part of the figure and not a share of the box: the block's pin, its size and the place of the
/// pin in it, each a formula of the shape. A fixed length is written in millimetres on the master's paper times the drop factor.
struct Words {
    pin: (String, String),
    size: (String, String),
    local: (String, String),
}

impl Words {
    /// A block whose pin is its middle.
    fn centred(pin: (String, String), size: (String, String)) -> Words {
        Words { pin, size, local: ("TxtWidth*0.5".to_owned(), "TxtHeight*0.5".to_owned()) }
    }

    /// A strip across the top of the box, `band` millimetres tall (a heading, a name compartment).
    fn top_strip(band: f64) -> Words {
        let band = mm(band);
        Words::centred(("Width*0.5".to_owned(), format!("Height-({band})*0.5")), ("Width".to_owned(), band))
    }
}

/// The words of the masters whose block is a part of the figure (the spec rows the code cites):
/// * a stick figure's name hangs under the box, as wide as its words (M6 and M18, M6): the block's top is the box's bottom edge, and the block is 9 mm tall, one line of 12 pt
///   with its margins and a little to spare;
/// * a heading strip (the Subsystem, M18), a name compartment (the State, M18, the Submachine state, the Composite state, M18), the body under the compartment (the State
///   with internal behavior, M18), the tab of a package (M18 (a)), the top of a node's front face, under its keyword line while that shows (M18);
/// * the name of an artifact, a deployment spec and a component, a line under the keyword line at the top of the box, which takes the keyword's place while that is hidden (M18, M18,
///   M18);
/// * a fragment's guard beside its tag (M18), the alternative fragment's operator in its tag (M18), and an operand's guard inside the operand at its top left (M6, M18).
fn words_of(look: &Look) -> Option<Words> {
    Some(match look.id {
        "uml-usecase.actor" | "uml-communication.actor" => Words {
            pin: ("Width*0.5".to_owned(), "0".to_owned()),
            size: ("TEXTWIDTH(TheText)".to_owned(), mm(9.0)),
            local: ("TxtWidth*0.5".to_owned(), "TxtHeight".to_owned()),
        },
        // The actor lifeline's name stays one line in the head box, past its sides when it is longer, so that it never climbs onto the man standing on the box ((a)).
        "uml-sequence.actor-lifeline" => {
            Words::centred(("Width*0.5".to_owned(), "Height*0.5".to_owned()), ("MAX(Width,TEXTWIDTH(TheText))".to_owned(), "Height".to_owned()))
        }
        "uml-usecase.subject" => Words::top_strip(10.0),
        "uml-state.state" | "uml-state.submachine-state" => Words::top_strip(7.9),
        "uml-state.composite-state" => Words::top_strip(8.0),
        "uml-state.state-with-internal-behavior" => {
            let name = mm(7.9);
            Words::centred(("Width*0.5".to_owned(), format!("(Height-({name}))*0.5")), ("Width".to_owned(), format!("Height-({name})")))
        }
        "uml-class.package" | "uml-component.package" | "uml-deployment.package" => {
            let tab = mm(7.5);
            Words::centred(("Width*0.2".to_owned(), format!("Height-({tab})*0.5")), ("Width*0.4".to_owned(), tab))
        }
        "uml-deployment.node" | "uml-deployment.node-instance" => {
            let (depth, keyword, name) = (mm(NODE_DEPTH_MM), mm(NODE_KEYWORD_MM), mm(NODE_NAME_MM));
            Words::centred(
                (format!("(Width-({depth}))*0.5"), format!("Height-({depth})-IF(User.Stereotype,{keyword},0)-({name})*0.5")),
                (format!("Width-({depth})"), name),
            )
        }
        "uml-deployment.artifact"
        | "uml-deployment.artifact-instance"
        | "uml-deployment.deployment-spec"
        | "uml-deployment.deployment-spec-instance"
        | "uml-deployment.component"
        | "uml-deployment.component-instance"
        | "uml-component.component" => {
            let line = mm(LINE_MM);
            Words::centred(
                ("Width*0.5".to_owned(), format!("Height-User.StereotypeOffset-IF(User.Stereotype,{line},0)-({line})*0.5")),
                ("Width".to_owned(), line),
            )
        }
        "uml-sequence.loop-fragment" | "uml-sequence.optional-fragment" | "uml-sequence.other-fragment" => Words {
            pin: (mm(21.0), "Height".to_owned()),
            size: (format!("MAX({},Width-({}))", mm(10.0), mm(23.0)), mm(8.0)),
            local: ("0".to_owned(), "TxtHeight".to_owned()),
        },
        "uml-sequence.alternative-fragment" => Words::centred((mm(10.0), "Height-User.HdrHgt*0.5".to_owned()), (mm(20.0), "User.HdrHgt".to_owned())),
        // The spec's block (M6: its pin at the top left corner, 0.47 of the width by 0.248 of the height) with its local pin at its own top left, so that the guard stands inside the operand.
        "uml-sequence.interaction-operand" => Words {
            pin: ("0".to_owned(), "Height".to_owned()),
            size: ("Width*0.47".to_owned(), "Height*0.248".to_owned()),
            local: ("0".to_owned(), "TxtHeight".to_owned()),
        },
        _ => return None,
    })
}

/// The text block of a two-dimensional master: the part of the figure its spec names ([`words_of`]), else the share of the box M6 gives.
fn put_block(shape: &mut Shape, look: &Look) {
    if let Some(words) = words_of(look) {
        words_block(shape, &words);
    } else if let Some(block) = look.block {
        text_block(shape, block);
    }
}

/// Writes the block of `words`.
fn words_block(shape: &mut Shape, words: &Words) {
    for (name, formula) in [
        ("TxtPinX", &words.pin.0),
        ("TxtPinY", &words.pin.1),
        ("TxtWidth", &words.size.0),
        ("TxtHeight", &words.size.1),
        ("TxtLocPinX", &words.local.0),
        ("TxtLocPinY", &words.local.1),
    ] {
        put(shape, &CellAddr::direct(name), Cell::with_formula(formula, None).with_unit("IN"));
    }
}

/// What an alternative fragment holds to be a list DiaCraft lays out: `User.HdrHgt`, the header its operands stand under, and the tip of its Resize list handle (M8).
fn finish_alternative(shape: &mut Shape) {
    let header = Cell::with_formula(&mm(ALTERNATIVE_HEADER_MM), None).with_unit("MM");
    put(shape, &CellAddr::in_row("User", None, RowKey::name("HdrHgt"), "Value"), header);
    let tip = Cell::constant(Value::from_text("Resize list")).with_unit("STR");
    put(shape, &CellAddr::in_row("Control", None, RowKey::name("Row_1"), "Prompt"), tip);
}

/// The family's finisher: draws the master and writes what the specs record that the dress does not.
pub(super) fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((facts, look)) = of(spec.id) else { return };
    let mut pen = Pen::new(facts);
    let one_d = facts.one_d();
    if one_d {
        draw_line_figure(look, &mut pen);
    } else {
        draw_figure(look, &mut pen);
    }
    // A routed connector keeps the route the connector tool draws: no geometry of the figure's own.
    let routed = matches!(spec.outline, Outline::Connector(_));
    if routed {
        pen.paths.clear();
    }
    // The connector tool's own path of a routed master stays: the figure replaces every other section.
    let route: Vec<Arc<diacraft_doc::Section>> =
        if routed { shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").cloned().collect() } else { Vec::new() };
    figure::apply(pen, shape);
    // A rounded figure's corners are its `Rounding` cell: the look's rounding, a fixed length on the master's paper. The dress writes no rounding here.
    if look.rounding_in > 0.0 && matches!(fig_of(look.id), Fig::Rounded | Fig::State(_)) {
        put(shape, &CellAddr::direct("Rounding"), Cell::with_formula(&mm(look.rounding_in * 25.4), None).with_unit("IN"));
    }
    if !route.is_empty() {
        let sheet = Arc::make_mut(&mut shape.sheet);
        for section in route {
            sheet.push_section(section);
        }
    }
    if one_d && !routed {
        figure::frame(facts, units, shape);
    }
    for (name, value) in facts.user {
        put(shape, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), user_cell(value));
    }
    if spec.id == "uml-sequence.alternative-fragment" {
        finish_alternative(shape);
    }
    if let Some(name) = name_of(spec.id) {
        finish_name(shape, name);
    }
    for item in look.menu {
        let row = |cell: &str| CellAddr::in_row("Actions", None, RowKey::name(item.row), cell);
        if item.flyout {
            put(shape, &row("FlyoutChild"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
        if item.group {
            put(shape, &row("BeginGroup"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
        }
        if let Some(formula) = item.tick {
            put(shape, &row("Checked"), Cell::with_formula(formula, None).with_unit("BOOL"));
        }
    }
    // A primary key attribute's name is underlined while its cell holds: bit 4 of the first character row's style.
    if !one_d && fig_of(look.id) == Fig::ChenAttribute {
        put(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Style"), Cell::with_formula("IF(User.PrimaryKey,4,0)", None));
    }
    if !one_d {
        put_block(shape, look);
    }
    // The classifiers' header formulas and parts, and the Member's height: last, over the cells above.
    crate::stencil::uml_class::finish(spec.id, units, shape);
    // Crow's Foot's entities and their items as lists: last too.
    crate::stencil::crows_foot::finish(spec.id, shape);
    if look.glue_type != 0 && !routed {
        put(shape, &CellAddr::direct("GlueType"), Cell::constant(Value::from_text(&look.glue_type.to_string())));
    }
    if look.structure == Structure::Line && look.line_pt > 0.0 && routed {
        put(shape, &CellAddr::direct("LineWeight"), Cell::constant(Value::from_text(&number_text(look.line_pt / 72.0))).with_unit("PT"));
    }
    if one_d {
        // A one-dimensional shape DiaCraft makes has no fill: a hollow line end stays see-through.
        put(shape, &CellAddr::direct("FillPattern"), Cell::constant(Value::from_text("0")));
    }
    // A routed connector's master spans the vector its spec records, which a drop gives the instance (`draw::shapes::master_span`).
    if let (true, Some((dx, dy))) = (routed, facts.vector_mm) {
        for (name, value) in [("BeginX", 0.0), ("BeginY", 0.0), ("EndX", dx / 25.4), ("EndY", dy / 25.4)] {
            put(shape, &CellAddr::direct(name), crate::stencil::meta::exact_length(value));
        }
    }
}
