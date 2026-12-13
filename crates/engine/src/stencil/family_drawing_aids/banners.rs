//! The drawings of the Banners masters (M18 of each, our own): ribbons, banners and text blocks for posters and slides. A banner is one shape whose words stand in its band.

use super::build::Figure;
use super::looks;
use super::spec::Extra;
use crate::stencil::dress::FieldText;
use crate::stencil::family_general::figure::Facts;
use crate::stencil::{MasterSpec, Units};

/// A date block's field: today's date (M18).
/// The master holds an empty text, which a build without a clock can work out; the drop writes the date's formula (`hooks::fields`).
pub(super) const DATE: [FieldText; 1] = [FieldText { formula: "\"\"", shown: "", char_row: 0, line_after: false }];

/// The figures, in drawing words (shares of the box, y up).
const WORDS: [(&str, &str); 26] = [
    ("banners.rolled-ribbon", "G 0.1 0.2 0.9 0.2 0.9 0.8 0.1 0.8; ~C 0.06 0.32 0.05; ~C 0.94 0.68 0.05; M 0.1 0.8 L 0.06 0.8; M 0.9 0.2 L 0.94 0.2"),
    (
        "banners.double-folded-ribbon",
        "G 0 0.15 0.18 0.15 0.12 0.35 0.18 0.55 0 0.55 0.06 0.35; G 1 0.15 0.82 0.15 0.88 0.35 0.82 0.55 1 0.55 0.94 0.35; G 0.12 0.3 0.88 0.3 0.88 0.85 0.12 0.85",
    ),
    ("banners.single-folded-ribbon", "G 0.7 0.1 1 0.1 0.94 0.35 1 0.6 0.7 0.6; G 0 0.3 0.82 0.3 0.82 0.9 0 0.9"),
    (
        "banners.up-ribbon",
        "G 0 0.1 0.2 0.1 0.15 0.3 0.2 0.5 0 0.5 0.05 0.3; G 1 0.1 0.8 0.1 0.85 0.3 0.8 0.5 1 0.5 0.95 0.3; G 0.15 0.35 0.85 0.35 0.85 0.95 0.15 0.95",
    ),
    ("banners.badge-ribbon", "G 0.3 0 0.42 0.12 0.5 0 0.48 0.5 0.32 0.5; G 0.7 0 0.58 0.12 0.5 0 0.52 0.5 0.68 0.5; C 0.5 0.6 0.2"),
    ("banners.circular-banner-1", "C 0.5 0.5 0.5; G 0 0.35 1 0.35 1 0.65 0 0.65"),
    ("banners.circular-banner-2", "C 0.5 0.5 0.5; ~C 0.5 0.5 0.4"),
    ("banners.vertical-banner", "M 0 0.97 L 1 0.97; G 0.1 0.95 0.9 0.95 0.9 0.05 0.5 0.18 0.1 0.05"),
    ("banners.rounded-rectangle-banner-1", "G 0.05 0 0.95 0 1 0.15 1 0.85 0.95 1 0.05 1 0 0.85 0 0.15; ~R 0.04 0.3 0.96 0.7"),
    ("banners.rounded-rectangle-banner-2", "G 0.05 0 0.9 0 0.94 0.15 0.94 0.85 0.9 1 0.05 1 0 0.85 0 0.15; ~R 0.94 0.35 1 0.65"),
    ("banners.company-name", "R 0 0 1 0.85; S 0 0.88 1 0.88 1 1 0 1"),
    ("banners.quoted-text", "R 0 0 1 1; ~M 0.03 0.6 L 0.05 0.85 M 0.07 0.6 L 0.09 0.85"),
    ("banners.paragraph-text-1", "^R 0 0 1 1; M 0 0.75 L 1 0.75; M 0.01 0 L 0.01 0.7"),
    ("banners.paragraph-text-2", "^R 0 0 1 1; ~R 0 0.55 0.22 1; M 0.25 0.6 L 1 0.6"),
    (
        "banners.bulleted-text",
        "^R 0 0 1 1; M 0 0.8 L 1 0.8; ~C 0.04 0.6 0.012; ~C 0.04 0.4 0.012; ~C 0.04 0.2 0.012; M 0.08 0.6 L 0.9 0.6; M 0.08 0.4 L 0.9 0.4; M 0.08 0.2 L 0.9 0.2",
    ),
    (
        "banners.numbered-text",
        "^R 0 0 1 1; M 0 0.8 L 1 0.8; M 0.03 0.55 L 0.03 0.65; M 0.03 0.35 L 0.03 0.45; M 0.03 0.15 L 0.03 0.25; M 0.08 0.6 L 0.9 0.6; M 0.08 0.4 L 0.9 0.4; M 0.08 0.2 L 0.9 0.2",
    ),
    ("banners.title-block", "~R 0 0 1 1; ~R 0.02 0.05 0.98 0.95"),
    ("banners.title-and-description-block", "S 0 0 0.03 0 0.03 1 0 1; ~R 0.03 0 1 1; M 0.06 0.45 L 0.97 0.45"),
    ("banners.title-and-sub-title-block-1", "^R 0 0 1 1; S 0 0.47 0.3 0.47 0.3 0.53 0 0.53"),
    ("banners.title-and-sub-title-block-2", "R 0 0.5 1 1; S 0 0 1 0 1 0.4 0 0.4"),
    ("banners.title-and-sub-title-block-3", "^R 0 0 1 1; ~R 0 0.8 0.3 1; M 0 0.35 L 1 0.35"),
    ("banners.title-and-sub-title-block-4", "S 0 0 0.12 0 0.12 1 0 1; ~R 0.12 0 1 1"),
    ("banners.title-and-sub-title-block-5", "~R 0 0 1 1; ~R 0.03 0.06 0.97 0.94"),
    ("banners.date-block-1", "R 0 0 0.35 1; ~R 0.35 0 1 1"),
    ("banners.date-block-2", "R 0 0 1 1; S 0 0 0.04 0 0.04 1 0 1"),
    ("banners.signature-block", "^R 0 0 1 1; M 0 0.5 L 1 0.5"),
];

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    match looks::find(&WORDS, spec.id) {
        Some(text) => looks::words(fig, text),
        None => looks::plain(facts, fig),
    }
    // A date block shows today's date on a member of its own, which typing reaches (the clock is read where it lands).
    if spec.id.starts_with("banners.date-block") {
        fig.field_member(super::build::words_member("Date"), &DATE);
    }
}
