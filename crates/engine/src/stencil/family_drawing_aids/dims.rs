//! **The dimensions that measure themselves** (S-R7): Dimensioning - Engineering's 26 masters and Dimensioning -
//! Architectural's own two.
//!
//! * Our rule, on S-R7: a dimension's text is a field of a `User` row the shape computes from its own cells: the distance between its ends (along x for a horizontal one,
//!   along y for a vertical one, along the line for the others), its radius, its diameter or its angle. Moving an end or resizing the shape works it out again in the same edit, so the
//!   label follows the length and the drawing scale (the cells are in drawing units).
//! * Our rule: the Units row picks the unit; its first item, *Use Drawing Page's Units*, takes the page's default where Set As Page Default wrote one, and the page's drawing
//!   unit where none is written (a foot page shows feet with decimal inches, `12ft 0.00in`). The Precision row is the number picture (`0.00`), and Units Display adds the unit's mark.
//!   Precision & Units... opens those three rows (the Shape Data card), which leaves the text as it was when they are accepted unchanged.
//! * Our rule, on S-R7: Set As Page Default writes the shape's unit, precision and unit display into `User` rows of the page sheet of DiaCraft's own, one set for
//!   each stencil (`DimEng*` for Dimensioning - Engineering, `DimArch*` for Dimensioning - Architectural: the reference keeps them apart); Revert To Page Default writes the page's
//!   precision and unit display back into the shape's rows and never its Units row (one that takes the page's units follows the page's default by itself). A dimension with a unit of its
//!   own that is not the page's keeps every row, and so its text, through Revert.
//! * The architectural Room measure shows millimetres until the page holds a default (`2400.00mm X 2400.00mm` at 1:48), and the page's default after Set As Page
//!   Default (`12ft 0.00in X 9ft 0.00in` on the US Floor Plan), which Revert To Page Default keeps. The US engineering Room measure shows feet and inches (`8'-0" X 8'-0"`), which its
//!   explicit Units keeps through both actions. These texts are the named masters' on those pages; what other masters and other pages show is DiaCraft's rule above, graded unknown.

use super::build::Figure;
use super::looks;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{E, Facts, Path, Z, f, h, mm, w};
use crate::stencil::{MasterSpec, Units, link_frame};

pub(super) use crate::stencil::hooks::dims::{FEET_DECIMAL_INCHES, UNITS};

/// A dimension's one field: the length it measures.
pub(super) const LENGTH: [FieldText; 1] = [FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false }];
/// A radius: the mark R before the length.
pub(super) const RADIUS: [FieldText; 1] = [FieldText { formula: "\"R\"&User.LengthText", shown: "", char_row: 0, line_after: false }];
/// A diameter: its sign row, then the length.
pub(super) const DIAMETER: [FieldText; 2] = [
    FieldText { formula: "Prop.DiamSym", shown: "", char_row: 0, line_after: false },
    FieldText { formula: "User.LengthText", shown: "", char_row: 0, line_after: false },
];
/// An angle: its degrees.
pub(super) const ANGLE: [FieldText; 1] = [FieldText { formula: "User.AngleText", shown: "", char_row: 0, line_after: false }];
/// A Room measure: its label row on the first line, its width by its height on the second.
pub(super) const ROOM: [FieldText; 2] = [
    FieldText { formula: "Prop.Shp_text", shown: "Room :", char_row: 0, line_after: true },
    FieldText { formula: "User.WidthText&\" X \"&User.HeightText", shown: "", char_row: 0, line_after: false },
];

/// What a dimension measures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Measure {
    /// The distance between its ends along the page's x axis.
    Horizontal,
    /// Along the page's y axis.
    Vertical,
    /// Along its line.
    Along,
    /// The angle between its line and its handle's leg.
    Angle,
    /// A box's width and height (Room measure).
    Room,
    /// Nothing (Centerline, Special characters).
    None,
}

fn measure_of(id: &str) -> Measure {
    let short = id.split('.').nth(1).unwrap_or("");
    match short {
        "room-measure" => Measure::Room,
        "centerline" | "special-characters" => Measure::None,
        _ if short.starts_with("angle") => Measure::Angle,
        _ if short.starts_with("horizontal") || short.starts_with("ordinate-horizontal") || short == "ordinate-multi-horizontal" => {
            Measure::Horizontal
        }
        _ if short.starts_with("vertical") || short.starts_with("ordinate-vertical") || short == "ordinate-multi-vertical" => Measure::Vertical,
        _ => Measure::Along,
    }
}

/// The page rows of a stencil's defaults.
fn page_prefix(id: &str) -> &'static str {
    if id.starts_with("dimensioning-architectural.") { "DimArch" } else { "DimEng" }
}

/// The index of the page's drawing unit in the list of [`UNITS`] (a foot page's is [`FEET_DECIMAL_INCHES`]), -1 for a unit the list lacks: the formula reads the mark the page's
/// `DrawingScale` prints in its own unit (`1 mm.`, `1 ft.`).
const DRAWING_UNIT: &str = "IFERROR(LOOKUP(MID(FORMAT(ThePage!DrawingScale,\"0 u\"),FIND(\" \",FORMAT(ThePage!DrawingScale,\"0 u\"))+1,16),\
\"_;_;_;in.;_;mi.;mm.;cm.;m.;km.;ft.\"),-1)";

/// The text of the length `l` (a number of inches with no unit, a formula) in the unit `User.Unit`, at the picture of the Precision row, with the unit's mark where Units Display shows it.
pub(super) fn length_text(l: &str, picture: &str) -> String {
    let n = format!("ABS({l})");
    let whole = format!("ROUND({n},0)");
    let feet_inch = format!("INT({whole}/12)&\"'-\"&({whole}-INT({whole}/12)*12)&\"\"\"\"");
    let feet_decimal = format!("INT({n}/12)&IF(User.ShowUnit,\"ft \",\" \")&FORMAT({n}-INT({n}/12)*12,{picture})&IF(User.ShowUnit,\"in\",\"\")");
    let factor = "IF(User.Unit=2,1/12,IF(User.Unit=3,1,IF(User.Unit=4,1/12,IF(User.Unit=5,1/63360,IF(User.Unit=6,25.4,IF(User.Unit=7,2.54,\
IF(User.Unit=8,0.0254,IF(User.Unit=9,0.0000254,1))))))))";
    let mark = "IF(User.Unit=2,\"'\",IF(User.Unit=3,\"\"\"\",IF(User.Unit=4,\"ft\",IF(User.Unit=5,\"mi\",IF(User.Unit=6,\"mm\",IF(User.Unit=7,\"cm\",\
IF(User.Unit=8,\"m\",IF(User.Unit=9,\"km\",\"\"))))))))";
    let plain = format!("FORMAT({n}*{factor},{picture})&IF(User.ShowUnit,{mark},\"\")");
    format!("IF(User.Unit=1,{feet_inch},IF(User.Unit={FEET_DECIMAL_INCHES},{feet_decimal},{plain}))")
}

/// The `User` rows of a dimension.
fn user_rows(spec: &MasterSpec, fig: &mut Figure) {
    let measure = measure_of(spec.id);
    if measure == Measure::None {
        return;
    }
    let prefix = page_prefix(spec.id);
    // The architectural Room measure shows millimetres while the page holds no default of its stencil.
    let fallback = if spec.id == "dimensioning-architectural.room-measure" { "6" } else { "IF(User.DrawingUnit<0,3,User.DrawingUnit)" };
    let rows: Vec<(&'static str, String)> = vec![
        ("DrawingUnit", DRAWING_UNIT.to_owned()),
        ("UnitIndex", format!("LOOKUP(Prop.Units,\"{}\")", UNITS.replace('"', "\"\""))),
        ("PageUnit", format!("IFERROR(ThePage!User.{prefix}Units,{fallback})")),
        ("Unit", "IF(User.UnitIndex>0,User.UnitIndex,User.PageUnit)".to_owned()),
        ("ShowUnit", "IF(STRSAME(Prop.UnitsDisplay,\"Show Units\"),1,0)".to_owned()),
    ];
    for (name, text) in rows {
        fig.pen.user(name, crate::stencil::family_general::figure::UserValue::Number(f(text)));
    }
    let lengths: Vec<(&'static str, String)> = match measure {
        Measure::Horizontal => vec![("Length", "ABS(EndX-BeginX)/(1 in)".to_owned())],
        Measure::Vertical => vec![("Length", "ABS(EndY-BeginY)/(1 in)".to_owned())],
        // A master that drops in the box of its run is as long as the run's two sides give.
        Measure::Along if link_frame::drawn(spec.id) => vec![("Length", format!("{}/(1 in)", link_frame::LONG))],
        Measure::Along => vec![("Length", "Width/(1 in)".to_owned())],
        Measure::Angle => vec![("AngleValue", "ABS(ANG360(ATAN2(Controls.Row_1.Y-Height*0.5,Controls.Row_1))*180/PI())".to_owned())],
        Measure::Room => vec![("WidthLength", "Width/(1 in)".to_owned()), ("HeightLength", "Height/(1 in)".to_owned())],
        Measure::None => Vec::new(),
    };
    for (name, text) in lengths {
        fig.pen.user(name, crate::stencil::family_general::figure::UserValue::Number(f(text)));
    }
    match measure {
        Measure::Room => {
            fig.pen
                .user("WidthText", crate::stencil::family_general::figure::UserValue::Number(f(length_text("User.WidthLength", "Prop.Precision"))));
            fig.pen
                .user("HeightText", crate::stencil::family_general::figure::UserValue::Number(f(length_text("User.HeightLength", "Prop.Precision"))));
        }
        Measure::Angle => {
            fig.pen.user("AngleText", crate::stencil::family_general::figure::UserValue::Number(f("FORMAT(User.AngleValue,Prop.Precision)&\"°\"")));
        }
        _ => {
            fig.pen.user("LengthText", crate::stencil::family_general::figure::UserValue::Number(f(length_text("User.Length", "Prop.Precision"))));
        }
    }
}

/// Draws a dimension (M18 of each master): its extension lines, its dimension line with arrowheads, and its text; and gives it the rows that measure it.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, units: Units, fig: &mut Figure) {
    user_rows(spec, fig);
    // The US engineering Room measure shows feet and inches (its Precision & Units card reads feet-inch units and Show Units).
    if spec.id == "dimensioning-engineering.room-measure" && units == Units::Us {
        fig.props.push(("Units", "Feet-Inch (1'-0\")"));
    }
    let short = spec.id.split('.').nth(1).unwrap_or("");
    match measure_of(spec.id) {
        Measure::Room => {
            fig.pen.path(Path::shares(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).open());
        }
        Measure::None if short == "centerline" => {
            // The handles stand 10 mm down and left and up and right of the centre (M8: (-0.3937, -0.3937) and (0.3937, 0.3937) in), as fixed lengths.
            fig.pen.handle_at(0, f(format!("-{}", mm(10.0))), f(format!("-{}", mm(10.0))));
            fig.pen.handle_at(1, f(mm(10.0)), f(mm(10.0)));
            // Two crossing centre lines between the handles (M18).
            fig.pen.path(Path::from(f("Controls.Row_1"), h(0.0)).line(f("Controls.Row_2"), h(0.0)).open());
            fig.pen.path(Path::from(w(0.0), f("Controls.Row_1.Y")).line(w(0.0), f("Controls.Row_2.Y")).open());
        }
        Measure::None => {}
        _ if link_frame::drawn(spec.id) => looks::run_dimension_line(fig),
        _ if facts.one_d() => looks::dimension_line(fig),
        _ => {}
    }
    let _ = (Z, E::N(0.0));
}
