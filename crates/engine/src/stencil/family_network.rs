//! The family of the classic Network stencils (`/`): Network and Peripherals (the `network` stencil of the first batches, renamed and grown),
//! Computers and Monitors (`computers`, the same), their 3-D files, Network Symbols, Network Locations, Servers, Detailed Network Diagram and Rack Mounted Servers with their 3-D files,
//! Rack-mounted Equipment, Free-standing Rack Equipment, Network Room Elements and LDAP Objects: 299 masters in 18 stencils, the new ones in series 500 to 515.
//!
//! Every figure is DiaCraft's own geometry, written in code from the words of its spec (M18) and drawn by this family's finisher on B02's figure pen
//! (`family_general::figure`). The observed facts are generated into [`facts`], the descriptors into [`masters`] and the catalogue's tables into [`tables`]; the pictures are
//! [`pictures`], drawn with the kit of [`kit`]; the rack is [`rack`], the directory entries [`ldap`] and the backbones' arms [`arms`].
//!
//! * Our rule: a picture master the specs record as a group of members whose sizes they leave out (M4) is **one shape of several `Geometry` sections**: the body takes
//!   the fill, the details are strokes. One shape keeps its text its own (a group's text is refused by the `.odg` writer), keeps the theme on every part, and is one selection. The legend,
//!   whose members hold words, is a group.
//! * **NET-3D-1** (ours): a master of a 3-D file is the 2-D picture of the same subject on the front face of one shared isometric block, drawn by code ([`kit::block`]).
//! * Our rule: a text that sits below the picture keeps the place the spec records for its block, at least twice the picture's width (the recorded block, eight points wide,
//!   holds no word) and, below a small picture, two inches wide and two lines high at the master's own size; its words start at the block's top and run down, so that a label never
//!   covers the picture. Every length of the block is a share of the box.
//! * Our rule: a master has a US and a metric variant where its spec records both sizes; elsewhere one identity drops at the metric size on every page.
//! * Our rule: a master of Computers and Devices that the specs move to another stencil is gone from there, and neither its old id nor its old
//!   name finds a replacement (no compatibility with older DiaCraft before 1.0.0). A drawing that holds it has its own copy.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Sheet, Value};

use super::family::{Alias, Family};
use super::family_general::figure::{self, Facts, Pen};
use super::look::{ConnectorLook, LineEnd, Route};
use super::meta::{self, Units};
use super::{MasterSpec, Outline, StencilSpec, names, number_text, tree};

mod arms;
pub(super) mod facts;
mod kit;
mod ldap;
pub(super) mod masters;
mod pictures;
mod rack;
pub(super) mod tables;
#[cfg(test)]
mod tests;

/// The placeholder outline of a figure: the finisher writes the geometry.
pub(in crate::stencil) const FIGURE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
/// The Dynamic connector of every file: no ends, a solid line, the page's route (M12 `ShapeRouteStyle` 0).
pub(in crate::stencil) const DYNAMIC: ConnectorLook = ConnectorLook::plain(LineEnd::None, LineEnd::None);
/// The Directory connector of LDAP Objects: no ends, in a right-angle route (LD M18).
pub(in crate::stencil) const RIGHT_ANGLE: ConnectorLook =
    ConnectorLook { route: Route::RightAngle, ..ConnectorLook::plain(LineEnd::None, LineEnd::None) };

/// A `User` value the specs record (M12): a number, a length in millimetres on the master's paper, a truth value, a text, or a GUID (written as DiaCraft's own).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) enum UserKind {
    Number(f64),
    Mm(f64),
    Flag(bool),
    Text(&'static str),
    Guid,
}

/// The text a master's spec records (M6): the size, the alignment (0 left, 1 centre, 2 right), the block's pin and size as shares of the box, the margins in points (left, right, top,
/// bottom) and the words a drop shows.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct TextFacts {
    pub pt: f64,
    pub halign: u8,
    pub pin: Option<(f64, f64)>,
    pub block: Option<(f64, f64)>,
    pub margins: [f64; 4],
    pub words: Option<&'static str>,
}

/// The look a master's spec records (M13).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Style {
    pub line_pt: f64,
    pub line_pattern: u8,
    pub fill_pattern: u8,
    /// A colour the spec gives as `#RRGGBB`; a colour index follows the theme and is not written.
    pub fill_fore: Option<&'static str>,
    pub fill_back: Option<&'static str>,
    /// The `Rounding` the spec records (the dimension lines'), which the family does not write: a constant length would not follow the drop scale, and the lines are straight.
    #[allow(dead_code, reason = "a transcription of the spec")]
    pub rounding_in: f64,
}

/// A one-dimensional master's line (M5): its length, its angle from the x axis and the height its `Height` cell reads, in inches.
#[allow(dead_code, reason = "a transcription of the spec, which the family's tests hold the built lines to")]
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Line {
    pub len_mm: f64,
    pub angle: f64,
    pub height_in: f64,
}

/// What the family draws besides the facts of B02's form: the stencil, the text, the Shape Data's hidden rows, sort keys and formats, the `User` rows, the look and the line.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Extra {
    pub stencil: &'static str,
    pub three_d: bool,
    pub connector: bool,
    pub text: TextFacts,
    pub hidden_rows: &'static [&'static str],
    /// The sort keys M10 records, which does not write.
    #[allow(dead_code, reason = "a transcription of the spec, kept beside the rows it names")]
    pub sort_keys: &'static [(&'static str, &'static str)],
    pub formats: &'static [(&'static str, &'static str)],
    pub user: &'static [(&'static str, UserKind)],
    pub style: Style,
    /// `ObjType` (M12), which the dress writes (`tables.rs`); the family's tests read it here.
    #[allow(dead_code, reason = "the dress writes it; the tests read it")]
    pub obj_type: Option<u8>,
    pub glue_type: Option<u8>,
    pub line: Option<Line>,
    /// The backbone's arms: the first handles of the `Control` section.
    pub arms: u8,
}

const STENCIL_NAMES: [(&str, &str); 16] = [
    ("network-3d", "Network and Peripherals - 3D"),
    ("computers-3d", "Computers and Monitors - 3D"),
    ("network-symbols", "Network Symbols"),
    ("network-symbols-3d", "Network Symbols - 3D"),
    ("network-locations", "Network Locations"),
    ("network-locations-3d", "Network Locations - 3D"),
    ("servers", "Servers"),
    ("servers-3d", "Servers - 3D"),
    ("detailed-network", "Detailed Network Diagram"),
    ("detailed-network-3d", "Detailed Network Diagram - 3D"),
    ("rack-servers", "Rack Mounted Servers"),
    ("rack-servers-3d", "Rack Mounted Servers - 3D"),
    ("rack-equipment", "Rack-mounted Equipment"),
    ("free-standing-equipment", "Free-standing Rack Equipment"),
    ("network-room", "Network Room Elements"),
    ("ldap", "LDAP Objects"),
];

/// The stencils of the family, each directly under Network (each spec's R1), in the order of their specs: a 2-D file, then its 3-D file. The default Quick Shapes are the masters each
/// spec's R1 names above the reference's divider, in that order.
static STENCILS: [StencilSpec; 16] = [
    StencilSpec::closed("network-3d", names::in_table(&STENCIL_NAMES, "network-3d"), &tree::NETWORK, &masters::NETWORK_3D).quick(&[
        "network-3d.ring-network",
        "network-3d.ethernet",
        "network-3d.server",
        "network-3d.mainframe",
        "network-3d.router",
        "network-3d.switch",
        "network-3d.firewall",
        "network-3d.comm-link",
    ]),
    StencilSpec::closed("computers-3d", names::in_table(&STENCIL_NAMES, "computers-3d"), &tree::NETWORK, &masters::COMPUTERS_3D).quick(&[
        "computers-3d.pc",
        "computers-3d.laptop-computer",
        "computers-3d.lcd-monitor",
        "computers-3d.terminal",
    ]),
    StencilSpec::closed("network-symbols", names::in_table(&STENCIL_NAMES, "network-symbols"), &tree::NETWORK, &masters::NETWORK_SYMBOLS).quick(&[
        "network-symbols.comm-server",
        "network-symbols.key",
        "network-symbols.workgroup-switch",
        "network-symbols.lock",
    ]),
    StencilSpec::closed("network-symbols-3d", names::in_table(&STENCIL_NAMES, "network-symbols-3d"), &tree::NETWORK, &masters::NETWORK_SYMBOLS_3D)
        .quick(&["network-symbols-3d.router", "network-symbols-3d.atm-router", "network-symbols-3d.isdn-switch", "network-symbols-3d.atm-switch"]),
    StencilSpec::closed("network-locations", names::in_table(&STENCIL_NAMES, "network-locations"), &tree::NETWORK, &masters::NETWORK_LOCATIONS)
        .quick(&["network-locations.data-center", "network-locations.cloud", "network-locations.government-building", "network-locations.building"]),
    StencilSpec::closed(
        "network-locations-3d",
        names::in_table(&STENCIL_NAMES, "network-locations-3d"),
        &tree::NETWORK,
        &masters::NETWORK_LOCATIONS_3D,
    )
    .quick(&["network-locations-3d.cloud", "network-locations-3d.city", "network-locations-3d.building", "network-locations-3d.house"]),
    StencilSpec::closed("servers", names::in_table(&STENCIL_NAMES, "servers"), &tree::NETWORK, &masters::SERVERS).quick(&[
        "servers.web-server",
        "servers.file-server",
        "servers.application-server",
        "servers.certificate-server",
        "servers.e-commerce-server",
        "servers.mobile-information-server",
    ]),
    StencilSpec::closed("servers-3d", names::in_table(&STENCIL_NAMES, "servers-3d"), &tree::NETWORK, &masters::SERVERS_3D).quick(&[
        "servers-3d.server",
        "servers-3d.file-server",
        "servers-3d.email-server",
        "servers-3d.web-server",
        "servers-3d.proxy-server",
        "servers-3d.real-time-communications-server",
    ]),
    StencilSpec::closed("detailed-network", names::in_table(&STENCIL_NAMES, "detailed-network"), &tree::NETWORK, &masters::DETAILED_NETWORK).quick(
        &["detailed-network.a-b-switch", "detailed-network.repeater", "detailed-network.diagnostic-device", "detailed-network.smart-card-reader"],
    ),
    StencilSpec::closed("detailed-network-3d", names::in_table(&STENCIL_NAMES, "detailed-network-3d"), &tree::NETWORK, &masters::DETAILED_NETWORK_3D)
        .quick(&[
            "detailed-network-3d.a-b-switchbox",
            "detailed-network-3d.biometric-reader",
            "detailed-network-3d.data",
            "detailed-network-3d.diagnostic-device",
        ]),
    StencilSpec::closed("rack-servers", names::in_table(&STENCIL_NAMES, "rack-servers"), &tree::NETWORK, &masters::RACK_SERVERS).quick(&[
        "rack-servers.web-server",
        "rack-servers.file-server",
        "rack-servers.application-server",
        "rack-servers.certificate-server",
        "rack-servers.e-commerce-server",
        "rack-servers.mobile-information-server",
    ]),
    StencilSpec::closed("rack-servers-3d", names::in_table(&STENCIL_NAMES, "rack-servers-3d"), &tree::NETWORK, &masters::RACK_SERVERS_3D).quick(&[
        "rack-servers-3d.application-server",
        "rack-servers-3d.content-management-server",
        "rack-servers-3d.database-server",
        "rack-servers-3d.directory-server",
        "rack-servers-3d.e-commerce-server",
        "rack-servers-3d.email-server",
    ]),
    StencilSpec::closed("rack-equipment", names::in_table(&STENCIL_NAMES, "rack-equipment"), &tree::NETWORK, &masters::RACK_EQUIPMENT).quick(&[
        "rack-equipment.rack",
        "rack-equipment.cabinet",
        "rack-equipment.server",
        "rack-equipment.raid-array",
        "rack-equipment.router-1",
        "rack-equipment.switch",
    ]),
    StencilSpec::closed(
        "free-standing-equipment",
        names::in_table(&STENCIL_NAMES, "free-standing-equipment"),
        &tree::NETWORK,
        &masters::FREE_STANDING_EQUIPMENT,
    )
    .quick(&[
        "free-standing-equipment.server",
        "free-standing-equipment.monitor",
        "free-standing-equipment.laptop",
        "free-standing-equipment.printer",
    ]),
    StencilSpec::closed("network-room", names::in_table(&STENCIL_NAMES, "network-room"), &tree::NETWORK, &masters::NETWORK_ROOM),
    StencilSpec::closed("ldap", names::in_table(&STENCIL_NAMES, "ldap"), &tree::NETWORK, &masters::LDAP).quick(&[
        "ldap.country-region",
        "ldap.organization",
        "ldap.organizational-unit",
        "ldap.locality",
        "ldap.alias",
        "ldap.person",
    ]),
];

/// The reference names of the two all-in-one computers of the 3-D file, which differ from DiaCraft's: import keys only, since an id-alias resolves a drawing's master and is no search word.
static ALIASES: [Alias; 2] = [Alias::id("iMac", "computers-3d.all-in-one-computer"), Alias::id("New iMac", "computers-3d.all-in-one-computer-2")];

/// A length cell of `inches` with every digit, showing `unit`.
#[allow(dead_code, reason = "the rack's rows use it")]
fn length_cell(inches: f64, unit: &str) -> Cell {
    let value = Value::from_number(inches).unwrap_or_else(|| Value::from_text(&number_text(inches)));
    Cell::constant(value).with_unit(unit)
}

/// Whether a fresh drop of `spec` keeps a solid fill of its own: a piece of the rack's equipment, a front panel whose ends are its lower corners.
pub(in crate::stencil) fn drops_filled(spec: &MasterSpec) -> bool {
    spec.id.starts_with("rack-equipment.") && !spec.id.contains("dimensioning") && spec.is_fixed_1d()
}

/// The facts and the extra facts of the master `id`, if the family draws it.
pub(in crate::stencil) fn facts_of(id: &str) -> Option<(&'static Facts, &'static Extra)> {
    let at = facts::FACTS.iter().position(|f| f.id == id)?;
    Some((facts::FACTS.get(at)?, facts::EXTRA.get(at)?))
}

/// The places (from 0) of the handles of the master `id` that are arms, as the family's tables have them: for the test that holds the hooks' table to them.
#[cfg(test)]
pub(in crate::stencil) fn arm_places(id: &str) -> Vec<usize> {
    let Some((facts, extra)) = facts_of(id) else { return Vec::new() };
    if extra.arms == 0 {
        return Vec::new();
    }
    facts.handles.iter().enumerate().filter(|(_, handle)| handle.glue && handle.name.is_none()).map(|(at, _)| at).collect()
}

/// The ids of the family's spec masters, in each stencil's order.
#[cfg(test)]
pub(super) fn own_ids() -> impl Iterator<Item = &'static str> {
    facts::FACTS.iter().map(|f| f.id)
}

/// Writes a cell of a master being built. The names are the builder's own, so the model refuses none.
fn put(sheet: &mut Sheet, addr: &CellAddr, cell: Cell) {
    let written = sheet.set_cell(addr, cell);
    debug_assert!(written.is_ok(), "{written:?}");
}

/// The least width of a label below the picture, in inches at the master's own size.
const LABEL_WIDTH_IN: f64 = 2.0;

/// The text a master shows and where (M6): the size, the alignment, the margins, and the block, which follows the text handle where the master has one.
fn text_cells(facts: &Facts, extra: &Extra, pen: &mut Pen) {
    let text = extra.text;
    pen.text_points(text.pt);
    let [left, right, top, bottom] = text.margins;
    for (name, points) in [("LeftMargin", left), ("RightMargin", right), ("TopMargin", top), ("BottomMargin", bottom)] {
        pen.length(name, number_text(points / 72.0));
    }
    // The text handle is the last row of the section: the backbones' arms come before it, and a master of arms alone has none.
    let handle = facts.handles.len().checked_sub(1).filter(|_| facts.handles.len() > usize::from(extra.arms));
    // The master's own size in inches, and a length in inches as a share of a side of it.
    let (width_in, height_in) = (facts.metric_mm.0 / 25.4, facts.metric_mm.1 / 25.4);
    let least = |inches: f64, of: f64| if of > 0.0 { kit::share(inches / of) } else { 0.0 };
    let Some((pin_x, pin_y)) = text.pin else {
        if let Some(at) = handle {
            // No block is recorded: the block stands at the handle, the shape's height tall; beside a rack's panel it is at least half the panel's width and two inches wide and its
            // words start at its left, and on a line it is the line's length.
            pen.length("TxtPinX", pen.hx(at));
            pen.length("TxtPinY", pen.hy(at));
            let wide = if extra.stencil == "rack-equipment" {
                format!("Width*{}", number_text(least(LABEL_WIDTH_IN, width_in).max(0.5)))
            } else {
                "Width".to_owned()
            };
            pen.length("TxtWidth", wide);
            pen.length("TxtHeight", "Height");
            pen.length("TxtLocPinX", if text.halign == 0 { "0" } else { "TxtWidth*0.5" });
            pen.length("TxtLocPinY", "TxtHeight*0.5");
        }
        return;
    };
    let (share_w, share_h) = text.block.unwrap_or((1.0, 1.0));
    let (x, y) = match handle {
        Some(at) => (pen.hx(at), pen.hy(at)),
        None => (format!("Width*{}", number_text(pin_x)), format!("Height*{}", number_text(pin_y))),
    };
    pen.length("TxtPinX", x);
    pen.length("TxtPinY", y);
    // A label below the picture is at least twice the picture's width (the recorded block, eight points wide, holds no word) and its words start at its top and run down, so that a
    // longer label never climbs onto the picture. Every length is a share of the box, which a drop scale keeps.
    let below = pin_y < 0.0;
    // A block inside the picture is at least as wide as the picture (the 3-D files record blocks of a few points, which hold no word). A label below a small picture is at least
    // two inches wide and two lines high at the master's own size, so that a name of two or three words breaks between its words and not within them.
    let lines = (2.0 * text.pt * 1.2 + top + bottom) / 72.0;
    let wide = if below { share_w.max(2.0).max(least(LABEL_WIDTH_IN, width_in)) } else { share_w.max(1.0) };
    let high = if below { share_h.max(least(lines, height_in)) } else { share_h };
    pen.length("TxtWidth", format!("Width*{}", number_text(wide)));
    pen.length("TxtHeight", format!("Height*{}", number_text(high)));
    // A block beside the picture (a rack's, past its right side) starts at its pin and runs away from the picture.
    pen.length("TxtLocPinX", if pin_x > 1.0 { "0" } else { "TxtWidth*0.5" });
    pen.length("TxtLocPinY", "TxtHeight*0.5");
    if below {
        pen.number("VerticalAlign", 0.0);
    }
}

/// The look of the master (M13): its line, its fill pattern and the colours of a patterned fill (a solid fill follows the theme).
fn style_cells(extra: &Extra, pen: &mut Pen) {
    let style = extra.style;
    pen.line_points(style.line_pt);
    pen.number("LinePattern", f64::from(style.line_pattern));
    // A line master has no fill, but the rack's equipment, whose front panel is a filled body. Our rule: a recorded fill of the shaded patterns (25
    // to 40, a shading the renderer only approximates) is solid: the rack's panels the grey between their white and silver, the others the theme's fill.
    let shaded = (25..=40).contains(&style.fill_pattern);
    if extra.stencil == "rack-equipment" && shaded {
        pen.number("FillPattern", 1.0);
        pen.set("FillForegnd", Cell::with_formula("RGB(224,224,224)", None));
    } else if extra.line.is_none() || extra.stencil == "rack-equipment" {
        pen.number("FillPattern", if shaded { 1.0 } else { f64::from(style.fill_pattern) });
        if style.fill_pattern > 1 && !shaded {
            for (name, colour) in [("FillForegnd", style.fill_fore), ("FillBkgnd", style.fill_back)] {
                if let Some(colour) = colour.and_then(rgb) {
                    pen.set(name, Cell::with_formula(&colour, None));
                }
            }
        }
    }
    if let Some(kind) = extra.glue_type {
        pen.number("GlueType", f64::from(kind));
    }
}

/// `RGB(r,g,b)` of a `#RRGGBB` text.
fn rgb(hex: &str) -> Option<String> {
    let digits = hex.strip_prefix('#')?;
    let byte = |at: usize| digits.get(at..at + 2).and_then(|d| u8::from_str_radix(d, 16).ok());
    Some(format!("RGB({},{},{})", byte(0)?, byte(2)?, byte(4)?))
}

/// Marks the Shape Data rows the spec records as hidden, and gives them their formats (M10). Our rule: the rows keep the sort keys of their order (`0001` on), so that
/// the Shape Data window lists them in the order each spec's vectors give (M20); the sort keys M10 records (Equipment, Asset, Network) would list them by group name instead.
fn data_cells(extra: &Extra, sheet: &mut Sheet) {
    for name in extra.hidden_rows {
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(name), "Invisible"), Cell::constant(Value::from_text("1")).with_unit("BOOL"));
    }
    for (name, format) in extra.formats {
        put(sheet, &CellAddr::in_row("Property", None, RowKey::name(name), "Format"), Cell::constant(Value::from_text(format)).with_unit("STR"));
    }
}

/// The `User` rows the spec records (M12), as constants: a length on the master's paper is a length of its drawing (times its scale) that follows the drop scale
/// A GUID is DiaCraft's own for the master.
fn user_cells(spec: &MasterSpec, units: Units, extra: &Extra, sheet: &mut Sheet) {
    for (name, kind) in extra.user {
        let cell = match kind {
            UserKind::Number(n) => Cell::constant(Value::from_number(*n).unwrap_or_else(|| Value::from_text("0"))),
            UserKind::Mm(mm) => {
                let inches = spec.master_scale(units).drawing_of(mm / 25.4);
                Cell::with_formula(&format!("{}*{}", number_text(inches), super::group_master::drop_factor(super::group_master::Factor::Shape)), None)
                    .with_unit("MM")
            }
            UserKind::Flag(on) => Cell::with_formula(if *on { "TRUE" } else { "FALSE" }, None).with_unit("BOOL"),
            UserKind::Text(text) => Cell::constant(Value::from_text(text)).with_unit("STR"),
            UserKind::Guid => Cell::constant(Value::from_text(&spec.guid())).with_unit("STR"),
        };
        put(sheet, &CellAddr::in_row("User", None, RowKey::name(name), "Value"), cell);
    }
}

/// The alignment of the text: the `Paragraph` row's and the vertical one (middle).
fn paragraph_cells(extra: &Extra, sheet: &mut Sheet) {
    let below = extra.text.pin.is_some_and(|(_, y)| y < 0.0);
    put(sheet, &CellAddr::direct("VerticalAlign"), Cell::constant(Value::from_text(if below { "0" } else { "1" })));
    put(sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"), Cell::constant(Value::from_text(&extra.text.halign.to_string())));
}

/// A connector master keeps the geometry the connector path made: the family adds its text handle (M8), its text size and its locks.
fn finish_connector(facts: &Facts, extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for lock in facts.locks {
        put(sheet, &CellAddr::direct(lock), Cell::constant(Value::from_text("1")));
    }
    if let Some(kind) = extra.glue_type {
        put(sheet, &CellAddr::direct("GlueType"), Cell::constant(Value::from_text(&kind.to_string())));
    }
    let size = Cell::constant(Value::from_text(&number_text(extra.text.pt / 72.0))).with_unit("PT");
    put(sheet, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), size);
    for handle in facts.handles {
        let name = handle.name.unwrap_or("Row_1");
        let at = |cell: &str| CellAddr::in_row("Control", None, RowKey::name(name), cell);
        let number = |n: u8| Cell::constant(Value::from_text(&n.to_string()));
        put(sheet, &at("X"), Cell::with_formula("Width*0.5", None).with_unit("IN"));
        put(sheet, &at("Y"), Cell::with_formula("Height*0.5", None).with_unit("IN"));
        put(sheet, &at("XDyn"), Cell::with_formula(&format!("Controls.{name}"), None).with_unit("IN"));
        put(sheet, &at("YDyn"), Cell::with_formula(&format!("Controls.{name}.Y"), None).with_unit("IN"));
        put(sheet, &at("XCon"), number(handle.xcon));
        put(sheet, &at("YCon"), number(handle.ycon));
        put(sheet, &at("CanGlue"), number(u8::from(handle.glue)).with_unit("BOOL"));
        put(sheet, &at("Prompt"), Cell::constant(Value::from_text("Reposition Text")).with_unit("STR"));
    }
}

/// Draws a master of the family over its descriptor's placeholder (the finisher, `family.rs`).
fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((facts, extra)) = facts_of(spec.id) else { return };
    if extra.connector {
        finish_connector(facts, extra, shape);
        return;
    }
    let mut pen = Pen::new(facts);
    style_cells(extra, &mut pen);
    text_cells(facts, extra, &mut pen);
    pictures::draw(spec, facts, extra, units, &mut pen);
    pen.paths = kit::merged(std::mem::take(&mut pen.paths));
    if let Some(words) = extra.text.words {
        pen.words(words);
    }
    figure::apply(pen, shape);
    if extra.stencil == "rack-equipment" {
        rack::finish(spec, facts, units, shape);
    } else if facts.one_d() {
        figure::frame(facts, units, shape);
    }
    {
        let sheet = Arc::make_mut(&mut shape.sheet);
        paragraph_cells(extra, sheet);
        data_cells(extra, sheet);
        user_cells(spec, units, extra, sheet);
        if extra.stencil == "ldap" {
            ldap::finish(spec, sheet);
        }
        if extra.stencil == "rack-equipment" {
            rack::rows(spec, units, sheet);
        }
    }
    if units == Units::Metric && spec.has_unit_sizes() {
        meta::show_in_millimetres(Arc::make_mut(&mut shape.sheet));
    }
}

pub(super) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &tables::MASTER_NAMES,
    stencil_aliases: &[("Network Devices", "network"), ("Computers and Devices", "computers")],
    series: &[
        ("network-3d", 500),
        ("computers-3d", 501),
        ("network-symbols", 502),
        ("network-symbols-3d", 503),
        ("network-locations", 504),
        ("network-locations-3d", 505),
        ("servers", 506),
        ("servers-3d", 507),
        ("detailed-network", 508),
        ("detailed-network-3d", 509),
        ("rack-servers", 510),
        ("rack-servers-3d", 511),
        ("rack-equipment", 512),
        ("free-standing-equipment", 513),
        ("network-room", 514),
        ("ldap", 515),
    ],
    catalog: &tables::CATALOG,
    aliases: &ALIASES,
    keywords: tables::words,
    finish: Some(finish),
    ..Family::EMPTY
};
