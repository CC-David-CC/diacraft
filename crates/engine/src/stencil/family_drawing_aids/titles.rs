//! **Title Blocks** (S-R7, S-R8): fields that fill themselves, and the page-sized masters.
//!
//! * Our rule, on S-R7: a field master is a group of a label member and a field member, the field member last (typing reaches it): Date shows today's date, Revised the
//!   drawing's last edit, Drawn by its creator, Title and Description its own properties, Scale the page's scale, Page# the page number and the page count, Filename and File/path the
//!   file. The fields are worked out where the master lands and by Update Fields (`text.update_fields`); a person types over a field to give the member words of their own.
//! * Our rule: Label At Left and Label Above write the group's `User.LabelLeft`, which the members' frames read: the label beside the field or above it.
//! * S-R8: Zones - 4, Zones - 8 and Frame take the page's size and stand on its middle (`GUARD` formulas of the page's cells), with their size and place locked; their
//!   handles set the margins and, on the zones, the band's thickness.
//! * Our rule: Open For Editing... turns the group's `User.Editing` over; while it is on, a click selects the members first (`SelectMode` 2), so their words can be typed.

use super::build::{Figure, formula, number};
use super::looks;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::{Facts, Member, Path, f, mm};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units};

/// The SI symbol's field: its Metric row.
pub(super) const SI: [FieldText; 1] = [FieldText { formula: "Prop.Metric", shown: "", char_row: 0, line_after: false }];

const fn one(formula: &'static str) -> [FieldText; 1] {
    [FieldText { formula, shown: "", char_row: 0, line_after: false }]
}

// A field that reads the clock or the file holds an empty text in the master, which no build can work out (there is no clock): the drop writes its formula (
// `hooks::fields`).
const TITLE: [FieldText; 1] = one("TITLE()");
const DESCRIPTION: [FieldText; 1] = one("DESCRIPTION()");
const LATER: [FieldText; 1] = one("\"\"");
const DATE: [FieldText; 1] = LATER;
const DRAWN_BY: [FieldText; 1] = one("CREATOR()");
const REVISED: [FieldText; 1] = LATER;
const SCALE: [FieldText; 1] = one("FORMAT(ThePage!PageScale,\"0.## u\")&\" = \"&FORMAT(ThePage!DrawingScale,\"0.## u\")");
const PAGE: [FieldText; 2] = [
    FieldText { formula: "\"\"&PAGENUMBER()", shown: "1", char_row: 0, line_after: false },
    FieldText { formula: "\" of \"&PAGECOUNT()", shown: " of 1", char_row: 0, line_after: false },
];
const FILENAME: [FieldText; 1] = LATER;
const FILE_PATH: [FieldText; 2] = [
    FieldText { formula: "\"\"", shown: "", char_row: 0, line_after: false },
    FieldText { formula: "\"\"", shown: "", char_row: 0, line_after: false },
];

/// The label and the fields of each field master.
fn field_of(short: &str) -> Option<(&'static str, &'static [FieldText])> {
    Some(match short {
        "title" => ("TITLE", &TITLE),
        "description" => ("DESCRIPTION", &DESCRIPTION),
        "date" => ("DATE", &DATE),
        "drawn-by" => ("DRAWN BY", &DRAWN_BY),
        "revised" => ("REVISED", &REVISED),
        "scale" => ("SCALE", &SCALE),
        "page-number" => ("PAGE", &PAGE),
        "filename" => ("FILENAME", &FILENAME),
        "file-path" => ("FILE", &FILE_PATH),
        _ => return None,
    })
}

/// The group's sheet in a member's formula.
fn group(cell: &str) -> String {
    format!("Sheet.{MASTER_SHAPE_ID}!{cell}")
}

/// The frames of a label and its field: beside or above, as `User.LabelLeft` says.
fn frames() -> ([String; 4], [String; 4]) {
    let left = group("User.LabelLeft");
    let (w, h) = (group("Width"), group("Height"));
    let label = [
        format!("IF({left},{w}*0.15,{w}*0.5)"),
        format!("IF({left},{h}*0.5,{h}*0.78)"),
        format!("IF({left},{w}*0.3,{w})"),
        format!("IF({left},{h},{h}*0.44)"),
    ];
    let field = [
        format!("IF({left},{w}*0.65,{w}*0.5)"),
        format!("IF({left},{h}*0.5,{h}*0.28)"),
        format!("IF({left},{w}*0.7,{w})"),
        format!("IF({left},{h},{h}*0.56)"),
    ];
    (label, field)
}

/// A label member that shows `words` in small capitals.
fn label_member(words: &'static str, frame: [String; 4]) -> Member {
    let mut member = super::build::words_member("Label");
    member.frame = Some(frame);
    member.text = Some(words);
    member.text_size(5.0)
}

/// A field member: a line under the field.
fn field_member(frame: [String; 4]) -> Member {
    let mut member = Member::new("Field", vec![Path::from(f("0"), f("0")).line(f("Width"), f("0")).open()]);
    member.frame = Some(frame);
    member
}

/// Grids in drawing words.
const WORDS: [(&str, &str); 14] = [
    (
        "title-blocks.title-block-large",
        "~R 0 0 1 1; M 0.45 0 L 0.45 1; M 0.45 0.72 L 1 0.72; M 0.45 0.36 L 1 0.36; M 0.45 0.18 L 1 0.18; M 0.6 0 L 0.6 0.36; M 0.8 0 L 0.8 0.36; M 0 0.5 L 0.45 0.5",
    ),
    (
        "title-blocks.title-block-small",
        "~R 0 0 1 1; M 0.45 0 L 0.45 1; M 0.45 0.72 L 1 0.72; M 0.45 0.36 L 1 0.36; M 0.45 0.18 L 1 0.18; M 0.6 0 L 0.6 0.36; M 0.8 0 L 0.8 0.36; M 0 0.5 L 0.45 0.5",
    ),
    ("title-blocks.continuation-sheet-large", "~R 0 0 1 1; M 0.15 0 L 0.15 1; M 0.4 0 L 0.4 1; M 0.75 0 L 0.75 1; M 0.88 0 L 0.88 1"),
    ("title-blocks.continuation-sheet-small", "~R 0 0 1 1; M 0.15 0 L 0.15 1; M 0.4 0 L 0.4 1; M 0.75 0 L 0.75 1; M 0.88 0 L 0.88 1"),
    ("title-blocks.revision-zone-large", "~R 0 0 1 1; M 0 0.5 L 1 0.5; M 0.1 0 L 0.1 0.5; M 0.2 0 L 0.2 0.5; M 0.7 0 L 0.7 0.5; M 0.85 0 L 0.85 0.5"),
    ("title-blocks.revision-zone-small", "~R 0 0 1 1; M 0 0.5 L 1 0.5; M 0.1 0 L 0.1 0.5; M 0.2 0 L 0.2 0.5; M 0.7 0 L 0.7 0.5; M 0.85 0 L 0.85 0.5"),
    ("title-blocks.revision-large", "~R 0 0 1 1; M 0 0.5 L 1 0.5; M 0.1 0 L 0.1 0.5; M 0.65 0 L 0.65 0.5; M 0.82 0 L 0.82 0.5"),
    ("title-blocks.revision-small", "~R 0 0 1 1; M 0 0.5 L 1 0.5; M 0.1 0 L 0.1 0.5; M 0.65 0 L 0.65 0.5; M 0.82 0 L 0.82 0.5"),
    ("title-blocks.section-header", "~R 0 0 1 1"),
    (
        // A truncated cone seen from the side, small end to the left, and its view from that end: first angle puts that view on the far side of the cone (the right), third angle on the near
        // side (the left), the usual drawing-sheet symbols. The first four paths show at first angle and the last four at third.
        "title-blocks.projection-symbol",
        "{User.Projection=3}~G 0.05 0.25 0.4 0.1 0.4 0.9 0.05 0.75; {User.Projection=3}M 0 0.5 L 0.45 0.5; {User.Projection=3}~C 0.72 0.5 0.15; {User.Projection=3}~C 0.72 0.5 0.07; {User.Projection<>3}~G 0.6 0.25 0.95 0.1 0.95 0.9 0.6 0.75; {User.Projection<>3}M 0.55 0.5 L 1 0.5; {User.Projection<>3}~C 0.28 0.5 0.15; {User.Projection<>3}~C 0.28 0.5 0.07",
    ),
    ("title-blocks.si-symbol", "{User.Hollow=1}C 0.5 0.5 0.48; {User.Hollow=0}~C 0.5 0.5 0.48"),
    ("title-blocks.block-side-label", ""),
    ("title-blocks.block-top-label", ""),
    ("title-blocks.none", ""),
];

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    if let Some((label, fields)) = field_of(short) {
        let (label_frame, field_frame) = frames();
        fig.pen.member(label_member(label, label_frame));
        fig.field_member(field_member(field_frame), fields);
        return;
    }
    match short {
        "block-side-label" | "block-top-label" => {
            // A label and a framed field: the field member holds the words typed.
            let (label_frame, field_frame) = frames();
            fig.pen.member(label_member("LABEL", label_frame));
            let mut field = Member::new(
                "Field",
                vec![
                    Path::from(f("0"), f("0"))
                        .line(f("Width"), f("0"))
                        .line(f("Width"), f("Height"))
                        .line(f("0"), f("Height"))
                        .line(f("0"), f("0"))
                        .open(),
                ],
            );
            field.frame = Some(field_frame);
            fig.text_member(field);
        }
        "zones-4" | "zones-8" | "frame" => page_sized(short, fig),
        "5-ruled-column" | "15-ruled-column" => {
            let rules = if short == "5-ruled-column" { 5 } else { 15 };
            let mut path = Path::from(f("0"), f("Height"));
            for k in 0..rules {
                let y = format!("Height-(Height-Controls.Row_1.Y)*{}", k + 1);
                path = path.line(f("0"), f(y.clone())).line(f("Width"), f(y.clone())).line(f("0"), f(y));
            }
            fig.pen.path(path.open());
        }
        "revisions-block" | "parts-list-block" => {
            fig.pen.path(
                Path::from(f("0"), f("0"))
                    .line(f("Width"), f("0"))
                    .line(f("Width"), f("Height"))
                    .line(f("0"), f("Height"))
                    .line(f("0"), f("0"))
                    .open(),
            );
            for row in ["Controls.Row_1", "Controls.Row_2", "Controls.Row_3"] {
                fig.pen.path(Path::from(f(row), f("0")).line(f(row), f("Height")).open());
            }
        }
        _ => match looks::find(&WORDS, spec.id) {
            Some(text) if !text.is_empty() => looks::words(fig, text),
            _ => looks::plain(facts, fig),
        },
    }
    if matches!(short, "title-block-large" | "title-block-small" | "continuation-sheet-large" | "continuation-sheet-small") {
        title_block(short, fig);
    }
}

/// A title block's members: its fields where the value is known, and Open For Editing.
fn title_block(short: &str, fig: &mut Figure) {
    let (w, h) = (group("Width"), group("Height"));
    let frame = |x: f64, y: f64, fw: f64, fh: f64| [format!("{w}*{x}"), format!("{h}*{y}"), format!("{w}*{fw}"), format!("{h}*{fh}")];
    let tall = short.starts_with("title-block");
    let (scale_at, page_at, title_at) = if tall {
        (frame(0.525, 0.09, 0.15, 0.18), frame(0.9, 0.09, 0.2, 0.18), frame(0.725, 0.86, 0.55, 0.28))
    } else {
        (frame(0.275, 0.5, 0.25, 1.0), frame(0.94, 0.5, 0.12, 1.0), frame(0.575, 0.5, 0.35, 1.0))
    };
    let field = |at: [String; 4]| {
        let mut member = super::build::words_member("Field");
        member.frame = Some(at);
        member.text_size(7.0)
    };
    fig.field_member_beside(field(scale_at), &SCALE);
    fig.field_member_beside(field(page_at), &PAGE);
    fig.field_member(field(title_at), &TITLE);
    fig.cell("SelectMode", formula("IF(User.Editing,2,1)"));
}

/// Zones and Frame: the page's size and middle, the frame between the margin handles, the zones' band inside it.
fn page_sized(short: &str, fig: &mut Figure) {
    // A drop stands a master that holds these on the page (`draw/page_sized.rs`).
    for (cell, text) in crate::draw::page_sized::CELLS {
        fig.cell(cell, formula(text).with_unit("IN"));
    }
    let (x0, y0, x1, y1) = ("Controls.Row_1", "Controls.Row_1.Y", "Controls.Row_2", "Controls.Row_2.Y");
    let rect = |a: String, b: String, c: String, d: String| {
        Path::from(f(a.clone()), f(b.clone()))
            .line(f(c.clone()), f(b.clone()))
            .line(f(c.clone()), f(d.clone()))
            .line(f(a.clone()), f(d))
            .line(f(a), f(b))
            .open()
    };
    fig.pen.path(rect(x0.to_owned(), y0.to_owned(), x1.to_owned(), y1.to_owned()));
    if short != "frame" {
        // The band's thickness is the third handle's distance from the frame's left side.
        fig.pen.handle_at(2, f(format!("Controls.Row_1+{}", mm(5.0))), f("0"));
        let t = "ABS(Controls.Row_3-Controls.Row_1)";
        fig.pen.path(rect(format!("{x0}+{t}"), format!("{y0}+{t}"), format!("{x1}-{t}"), format!("{y1}-{t}")));
        let n = if short == "zones-4" { 4 } else { 8 };
        let mut ticks = Path::from(f(x0), f(y0));
        for k in 1..n {
            let x = format!("{x0}+({x1}-{x0})*{}", k as f64 / n as f64);
            ticks = ticks.line(f(x.clone()), f(y0)).line(f(x.clone()), f(format!("{y0}+{t}"))).line(f(x.clone()), f(y0));
        }
        fig.pen.path(ticks.open());
    }
    let _ = number(0.0);
}
