//! Our own drawing of Sticky Notes (M18): a square note of one colour of DiaCraft's own palette, a soft shadow under its lower
//! edge and a lower-right corner lifted a little.
//!
//! * STK M12, ours: the note keeps its own colour in `User.Color`; its sheet of paper fills with that colour. Restore Default Color (`hooks::sticky`) gives the paper back
//!   the note's own colour after a recolour, in one undo step; a note whose paper already has it changes nothing.

use diacraft_doc::Cell;

use super::build::Figure;
use super::kit::{filled, part, poly};
use super::spec::Extra;
use crate::stencil::family_general::figure::{E, Facts, UserValue};

/// The colours of the twelve notes, DiaCraft's own palette (M18 names each hue), and the text colour that reads on each.
const PALETTE: [(&str, &str, bool); 12] = [
    ("sticky-notes.yellow", "RGB(255,232,140)", false),
    ("sticky-notes.peach", "RGB(253,204,170)", false),
    ("sticky-notes.cherry", "RGB(196,40,64)", true),
    ("sticky-notes.pink", "RGB(250,190,210)", false),
    ("sticky-notes.purple", "RGB(214,190,240)", false),
    ("sticky-notes.indigo", "RGB(72,64,170)", true),
    ("sticky-notes.blue", "RGB(170,210,250)", false),
    ("sticky-notes.lime", "RGB(214,240,140)", false),
    ("sticky-notes.pistachio", "RGB(200,232,190)", false),
    ("sticky-notes.green", "RGB(120,200,120)", false),
    ("sticky-notes.grey", "RGB(214,214,214)", false),
    ("sticky-notes.charcoal", "RGB(80,80,84)", true),
];

/// The name of the member that is the paper of the note.
const PAPER: &str = "Paper";

pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let (colour, light_text) =
        PALETTE.iter().find(|(id, ..)| *id == facts.id).map_or(("RGB(255,232,140)", false), |(_, colour, light)| (*colour, *light));
    fig.pen.user("Color", UserValue::Number(E::F(colour.to_owned())));
    fig.pen.user("ThemeColor", UserValue::Number(E::F(colour.to_owned())));
    // A soft shadow under the lower edge, then the paper with its lower-right corner lifted.
    let shadow = filled(part("Shadow", (0.03, 0.0, 1.0, 0.94), vec![poly(&[(0.0, 0.02), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)])]), "RGB(160,160,160)")
        .cell("FillForegndTrans", Cell::with_formula("50%", None))
        .cell("LinePattern", Cell::with_formula("0", None));
    fig.pen.member(shadow);
    let paper =
        filled(part(PAPER, (0.0, 0.04, 0.97, 1.0), vec![poly(&[(0.0, 0.0), (0.9, 0.0), (1.0, 0.08), (1.0, 1.0), (0.0, 1.0)])]), "Sheet.5!User.Color")
            .cell("LinePattern", Cell::with_formula("0", None));
    fig.text_member(paper);
    fig.text_colour = Some(if light_text { "RGB(255,255,255)" } else { "RGB(51,51,51)" });
}
