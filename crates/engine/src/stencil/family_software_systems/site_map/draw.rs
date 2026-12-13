//! **Our own geometry of the 79 Web Site Map masters**, written from the words about each look in (M18): every node,
//! shown or hidden, is the same group of five members: the tile, the pictogram of its kind in the icon's square at the left (`User.IconWidth` wide), the expander (shown
//! while `User.HasSubpage`, a plus or a minus by `User.Button`), the error mark (while `User.Error`) and the duplicate mark (while `User.Duplicate`). The pictograms are DiaCraft's own
//! drawings of each kind: no format's, language's or office suite's logo; the four markers are filled with DiaCraft's own gold, purple, blue and green.

use diacraft_doc::Cell;

use super::super::kit::{cylinder, filled, group, line, oval, page, poly, rect};
use crate::stencil::family_general::figure::{E, Member, Path, Pen, h, w};
use crate::stencil::family_software_systems::look::Sys;
use crate::stencil::maths::SameMaths;

/// The tag the site map feature's menu rows carry.
pub(in crate::stencil) const TAG: &str = "WebDiagram";

/// The rows of a node's menu that carry the site map feature's tag.
const TAGGED: [&str; 5] = ["Row_3", "Row_6", "Row_8", "Row_10", "Row_12"];

/// The menu rows of master `id` that carry the tag: a node's, and none for another master.
pub(in crate::stencil) fn tagged(id: &str) -> &'static [&'static str] {
    match id.strip_prefix("web-site-map.") {
        Some(stem) if stem != "dynamic-connector" && stem != "line-curve-connector" => &TAGGED,
        _ => &[],
    }
}

/// Draws the Web Site Map master of `sys`.
pub(in crate::stencil) fn draw(sys: &Sys, p: &mut Pen) {
    let Some(stem) = sys.facts.id.strip_prefix("web-site-map.") else { return };
    if stem == "line-curve-connector" {
        super::super::web_concept::draw::line_curve(p);
        return;
    }
    let kind = stem.strip_suffix("-links").unwrap_or(stem);
    node(p, kind);
}

/// The node of `kind`.
fn node(p: &mut Pen, kind: &str) {
    let icon = group("User.IconWidth");
    let gh = group("Height");
    p.member(Member::new("Tile", vec![rect(0.0, 0.0, 1.0, 1.0)]));
    let frame = [format!("{icon}*0.5"), format!("{gh}*0.5"), icon.clone(), gh.clone()];
    let (paths, colour) = pictogram(kind);
    // Only the pictogram's first outline is filled; the details over it are lines, so that the tile and the page draw them alike.
    let paths: Vec<Path> = paths.into_iter().enumerate().map(|(at, path)| if at == 0 || colour.is_some() { path } else { path.open() }).collect();
    let picture = Member { frame: Some(frame.clone()), ..Member::new("Icon", paths) };
    p.member(match colour {
        Some(rgb) => filled(picture, rgb),
        None => picture.cell("FillPattern", Cell::with_formula("0", None)),
    });
    // The expander: a box at the bottom left of the icon, `ExpanderWidthScale` of it wide and `ExpanderOffsetScale` in.
    let side = format!("{icon}*{}", group("User.ExpanderWidthScale"));
    let off = format!("{icon}*{}", group("User.ExpanderOffsetScale"));
    let expander = [format!("{off}+{side}*0.5"), format!("{off}+{side}*0.5"), side.clone(), side];
    let shown = |cell: &str| format!("NOT({})", group(cell));
    let expand = vec![
        rect(0.0, 0.0, 1.0, 1.0).hidden_when(shown("User.HasSubpage")),
        line(&[(0.2, 0.5), (0.8, 0.5)]).hidden_when(shown("User.HasSubpage")),
        line(&[(0.5, 0.2), (0.5, 0.8)]).hidden_when(format!("OR({},{})", shown("User.HasSubpage"), group("User.Button"))),
    ];
    p.member(Member { frame: Some(expander), ..Member::new("Expander", expand) });
    // The marks of an error and of a duplicate, each shown while its row is true.
    let marks = vec![
        line(&[(0.15, 0.15), (0.85, 0.85)]).hidden_when(shown("User.Error")),
        line(&[(0.15, 0.85), (0.85, 0.15)]).hidden_when(shown("User.Error")),
        rect(0.62, 0.62, 0.9, 0.9).open().hidden_when(shown("User.Duplicate")),
        rect(0.55, 0.55, 0.83, 0.83).open().hidden_when(shown("User.Duplicate")),
    ];
    p.member(Member { frame: Some(frame), ..Member::new("Marks", marks) });
    // The fifth member is the name's, which the family's finisher adds.
}

/// A page outline in the icon's square.
fn sheet() -> Vec<Path> {
    page(0.22, 0.08, 0.78, 0.92, 0.3)
}

/// A page with more drawn on it.
fn sheet_with(more: Vec<Path>) -> Vec<Path> {
    sheet().into_iter().chain(more).collect()
}

/// An arc from `a` to `b` through `via`, in shares of the box.
fn arc(a: (f64, f64), b: (f64, f64), via: (f64, f64)) -> Path {
    Path::from(w(a.0), h(a.1)).arc((w(b.0), h(b.1)), (w(via.0), h(via.1)), E::N(1.0)).open()
}

/// A gear of eight teeth about `(cx, cy)`, `r` of the box.
fn gear(cx: f64, cy: f64, r: f64) -> Path {
    let points: Vec<(f64, f64)> = (0..16)
        .map(|k| {
            let a = std::f64::consts::TAU * f64::from(k) / 16.0;
            let rr = if k % 2 == 0 { r } else { r * 0.72 };
            (cx + rr * a.same_cos(), cy + rr * a.same_sin())
        })
        .collect();
    poly(&points)
}

/// A scroll in the box `(x0, y0)` to `(x1, y1)`.
fn scroll(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Path> {
    vec![rect(x0, y0, x1, y1), line(&[(x0 + 0.08, y1 - 0.15), (x1 - 0.08, y1 - 0.15)]), line(&[(x0 + 0.08, y1 - 0.3), (x1 - 0.08, y1 - 0.3)])]
}

/// The pictogram of a node's kind, in shares of the icon's square, and the colour that fills it (a marker's).
fn pictogram(kind: &str) -> (Vec<Path>, Option<(u8, u8, u8)>) {
    let globe = |cx: f64, cy: f64, r: f64| vec![oval(cx, cy, r, r), oval(cx, cy, r * 0.42, r).open(), line(&[(cx - r, cy), (cx + r, cy)])];
    let paths = match kind {
        "home" => vec![poly(&[(0.15, 0.1), (0.85, 0.1), (0.85, 0.55), (0.5, 0.9), (0.15, 0.55)]), rect(0.42, 0.1, 0.58, 0.38)],
        "html" => sheet_with(vec![line(&[(0.45, 0.62), (0.32, 0.48), (0.45, 0.34)]), line(&[(0.55, 0.62), (0.68, 0.48), (0.55, 0.34)])]),
        "website" => globe(0.5, 0.5, 0.38),
        "search" => vec![oval(0.42, 0.58, 0.26, 0.26), line(&[(0.6, 0.4), (0.88, 0.12)])],
        "image-map" => vec![rect(0.1, 0.15, 0.9, 0.85), rect(0.25, 0.3, 0.62, 0.65).open(), line(&[(0.62, 0.65), (0.8, 0.75)])],
        "style-sheet" => sheet_with(vec![line(&[(0.36, 0.25), (0.58, 0.55)]), poly(&[(0.58, 0.55), (0.7, 0.7), (0.65, 0.74), (0.53, 0.6)])]),
        "script-client-side" => {
            scroll(0.1, 0.2, 0.55, 0.85).into_iter().chain([rect(0.6, 0.12, 0.92, 0.42), line(&[(0.76, 0.12), (0.76, 0.05)])]).collect()
        }
        "script-server-side" => {
            scroll(0.1, 0.2, 0.55, 0.85).into_iter().chain([rect(0.64, 0.08, 0.9, 0.62), line(&[(0.69, 0.5), (0.85, 0.5)])]).collect()
        }
        "web-services" => globe(0.62, 0.62, 0.28).into_iter().chain([gear(0.34, 0.34, 0.26)]).collect(),
        "xml" => sheet_with(vec![line(&[(0.4, 0.7), (0.4, 0.28)]), line(&[(0.4, 0.55), (0.62, 0.55)]), line(&[(0.4, 0.34), (0.62, 0.34)])]),
        "rss" => vec![oval(0.25, 0.25, 0.07, 0.07), arc((0.18, 0.55), (0.55, 0.18), (0.44, 0.44)), arc((0.18, 0.82), (0.82, 0.18), (0.63, 0.63))],
        "graphic-bitmap" => {
            vec![rect(0.1, 0.15, 0.9, 0.85), poly(&[(0.15, 0.2), (0.42, 0.55), (0.6, 0.38), (0.85, 0.2)]), oval(0.7, 0.68, 0.08, 0.08)]
        }
        "graphic-vector" => vec![arc((0.18, 0.25), (0.82, 0.75), (0.3, 0.68)), rect(0.1, 0.17, 0.26, 0.33), rect(0.74, 0.67, 0.9, 0.83)],
        "audio" => notes(0.0),
        "video" => film(0.1, 0.9),
        "multimedia" => vec![rect(0.1, 0.1, 0.9, 0.9), rect(0.18, 0.2, 0.5, 0.8), oval(0.72, 0.36, 0.08, 0.06), line(&[(0.8, 0.36), (0.8, 0.72)])],
        "applet" => vec![rect(0.1, 0.15, 0.9, 0.85), line(&[(0.1, 0.72), (0.9, 0.72)]), poly(&[(0.42, 0.28), (0.42, 0.6), (0.66, 0.44)])],
        "plug-in" => vec![rect(0.3, 0.3, 0.7, 0.62), rect(0.38, 0.62, 0.45, 0.85), rect(0.55, 0.62, 0.62, 0.85), line(&[(0.5, 0.3), (0.5, 0.08)])],
        "program" => vec![rect(0.1, 0.15, 0.9, 0.85), line(&[(0.1, 0.72), (0.9, 0.72)]), gear(0.5, 0.42, 0.2)],
        "archive" => vec![
            rect(0.15, 0.15, 0.85, 0.72),
            line(&[(0.5, 0.15), (0.5, 0.72)]),
            line(&[(0.15, 0.45), (0.85, 0.45)]),
            oval(0.5, 0.78, 0.1, 0.06).open(),
        ],
        "text" => sheet_with(super::super::kit::text_lines(0.3, 0.68, 0.7, 0.25, 4)),
        "document" => {
            sheet_with(vec![rect(0.3, 0.68, 0.6, 0.76)].into_iter().chain(super::super::kit::text_lines(0.3, 0.7, 0.56, 0.24, 3)).collect())
        }
        "spreadsheet" => sheet_with(vec![
            line(&[(0.42, 0.2), (0.42, 0.72)]),
            line(&[(0.58, 0.2), (0.58, 0.72)]),
            line(&[(0.3, 0.6), (0.72, 0.6)]),
            line(&[(0.3, 0.45), (0.72, 0.45)]),
            line(&[(0.3, 0.3), (0.72, 0.3)]),
        ]),
        "presentation" => vec![
            rect(0.12, 0.35, 0.88, 0.88),
            line(&[(0.3, 0.35), (0.2, 0.06)]),
            line(&[(0.7, 0.35), (0.8, 0.06)]),
            rect(0.3, 0.45, 0.4, 0.6),
            rect(0.45, 0.45, 0.55, 0.72),
            rect(0.6, 0.45, 0.7, 0.66),
        ],
        "project" => sheet_with(vec![rect(0.3, 0.6, 0.52, 0.66), rect(0.4, 0.46, 0.62, 0.52), rect(0.5, 0.32, 0.72, 0.38)]),
        "diagram" => sheet_with(vec![
            rect(0.3, 0.58, 0.46, 0.7),
            rect(0.54, 0.4, 0.7, 0.52),
            rect(0.3, 0.2, 0.46, 0.32),
            line(&[(0.46, 0.64), (0.62, 0.64), (0.62, 0.52)]),
            line(&[(0.38, 0.58), (0.38, 0.32)]),
        ]),
        "publication" => sheet_with(vec![
            rect(0.3, 0.5, 0.48, 0.72),
            line(&[(0.3, 0.3), (0.48, 0.3)]),
            line(&[(0.56, 0.6), (0.7, 0.6)]),
            line(&[(0.56, 0.3), (0.7, 0.3)]),
        ]),
        "database" => cylinder(0.2, 0.1, 0.8, 0.9, 0.24),
        "file" => sheet(),
        "generic" => vec![rect(0.22, 0.08, 0.78, 0.92)],
        "ftp" => sheet_with(vec![
            line(&[(0.4, 0.25), (0.4, 0.65)]),
            line(&[(0.33, 0.56), (0.4, 0.65), (0.47, 0.56)]),
            line(&[(0.6, 0.65), (0.6, 0.25)]),
            line(&[(0.53, 0.34), (0.6, 0.25), (0.67, 0.34)]),
        ]),
        "mailto" => vec![rect(0.1, 0.25, 0.9, 0.75), line(&[(0.1, 0.75), (0.5, 0.45), (0.9, 0.75)])],
        "newsgroup" => vec![
            poly(&[(0.08, 0.42), (0.6, 0.42), (0.6, 0.88), (0.08, 0.88)]),
            poly(&[(0.4, 0.12), (0.92, 0.12), (0.92, 0.58), (0.4, 0.58)]),
            poly(&[(0.75, 0.12), (0.85, 0.02), (0.82, 0.12)]),
        ],
        "telnet" => vec![rect(0.1, 0.2, 0.9, 0.85), line(&[(0.2, 0.66), (0.3, 0.56), (0.2, 0.46)]), line(&[(0.36, 0.46), (0.52, 0.46)])],
        "gold-circle" => return (vec![oval(0.5, 0.5, 0.36, 0.36)], Some((212, 168, 40))),
        "purple-diamond" => return (vec![poly(&[(0.5, 0.88), (0.86, 0.5), (0.5, 0.12), (0.14, 0.5)])], Some((126, 70, 170))),
        "blue-triangle" => return (vec![poly(&[(0.14, 0.16), (0.86, 0.16), (0.5, 0.84)])], Some((44, 104, 196))),
        "green-square" => return (vec![rect(0.18, 0.18, 0.82, 0.82)], Some((60, 150, 80))),
        "off-page-connector" => vec![poly(&[(0.2, 0.86), (0.8, 0.86), (0.8, 0.42), (0.5, 0.12), (0.2, 0.42)])],
        _ => sheet(),
    };
    (paths, None)
}

/// Two musical notes, `y` above the bottom of the square.
fn notes(y: f64) -> Vec<Path> {
    vec![
        oval(0.3, 0.22 + y * 0.9, 0.1, 0.07),
        oval(0.7, 0.3 + y * 0.9, 0.1, 0.07),
        line(&[(0.4, 0.22 + y * 0.9), (0.4, (0.62 + y).min(0.92))]),
        line(&[(0.8, 0.3 + y * 0.9), (0.8, (0.7 + y).min(0.98))]),
        line(&[(0.4, (0.62 + y).min(0.92)), (0.8, (0.7 + y).min(0.98))]),
    ]
}

/// A strip of film from `y0` to `y1` of the square.
fn film(y0: f64, y1: f64) -> Vec<Path> {
    let mut out = vec![rect(0.15, y0, 0.85, y1), line(&[(0.3, y0), (0.3, y1)]), line(&[(0.7, y0), (0.7, y1)])];
    let n = 3;
    for k in 0..n {
        let y = y0 + (y1 - y0) * (f64::from(k) + 0.5) / f64::from(n);
        out.push(rect(0.19, y - 0.04, 0.26, y + 0.04));
        out.push(rect(0.74, y - 0.04, 0.81, y + 0.04));
    }
    out
}
