//! Computers and Monitors (`computers`, GUID series 18; the Computers and Devices, renamed): the 12 masters of
//! in DiaCraft's order, drawn by the Network family (`family_network.rs`), and DiaCraft's own Storage, which stays.
//!
//! Laptop keeps the identity the first batch gave it. Desktop, Tablet, the servers, the phones, the printer and the user moved to the stencils where the reference has them: their masters
//! are gone from here, and neither their old ids nor their old names find a replacement.
//!
//! **Original figures.** Storage is a pictogram made by the functions of `network::glyphs` (the glyph kit Network Devices shares), with the label under it.

use super::kit;
use super::network::fields::device;
use super::network::glyphs::{self, Pane};
use super::{MasterSpec, More, Outline, OwnedPath, Point, SIDES, pt};

/// The series of the stencil's masters in their GUIDs (`D1AC0012-...`).
const SERIES: u16 = 18;

// The statics of Storage, which holds no computer group.
device!(storage, "Storage", Networked);

/// A device: a glyph in its icon box with its label under it.
const fn device_master(
    at: u16,
    id: &'static str,
    name: &'static str,
    pane: Pane,
    build: fn() -> Vec<OwnedPath>,
    points: &'static [Point],
    more: &'static More,
) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        id,
        name,
        width: pane.w,
        height: pane.h,
        outline: Outline::Code { build, text: kit::LABEL_BELOW },
        points,
        more,
    }
}

/// The masters: the spec's 12 in DiaCraft's order and DiaCraft's own Storage. The ordinals 1, 2, 4 to 14 and 16 of the series, and their renewed ones 28 to 40 and 42, were those of the
/// masters that moved to other stencils and are not to be used again.
pub(super) static MASTERS: [MasterSpec; 13] = [
    MasterSpec {
        identity: (18, 17),
        id: "computers.pc",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.pc"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_PC_MORE,
    },
    MasterSpec {
        identity: (18, 18),
        id: "computers.virtual-pc",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.virtual-pc"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_VIRTUAL_PC_MORE,
    },
    MasterSpec {
        identity: (18, 3),
        id: "computers.laptop",
        name: super::names::master("computers.laptop"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_LAPTOP_MORE,
    },
    MasterSpec {
        identity: (18, 19),
        id: "computers.terminal",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.terminal"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_TERMINAL_MORE,
    },
    MasterSpec {
        identity: (18, 20),
        id: "computers.slate-device",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.slate-device"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_SLATE_DEVICE_MORE,
    },
    MasterSpec {
        identity: (18, 21),
        id: "computers.tablet-device",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.tablet-device"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_TABLET_DEVICE_MORE,
    },
    MasterSpec {
        identity: (18, 22),
        id: "computers.pda",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.pda"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_PDA_MORE,
    },
    MasterSpec {
        identity: (18, 23),
        id: "computers.crt-monitor",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.crt-monitor"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_CRT_MONITOR_MORE,
    },
    MasterSpec {
        identity: (18, 24),
        id: "computers.lcd-monitor",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.lcd-monitor"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_LCD_MONITOR_MORE,
    },
    MasterSpec {
        identity: (18, 25),
        id: "computers.wdm",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.wdm"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_WDM_MORE,
    },
    MasterSpec {
        identity: (18, 26),
        id: "computers.data-pipe",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.data-pipe"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::COMPUTERS_DATA_PIPE_MORE,
    },
    MasterSpec {
        identity: (18, 27),
        id: "computers.dynamic-connector",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "computers.dynamic-connector"),
        width: 1.447637795,
        height: 0.0,
        outline: Outline::Connector(super::family_network::DYNAMIC),
        points: &[],
        more: &super::family_network::tables::COMPUTERS_DYNAMIC_CONNECTOR_MORE,
    },
    device_master(15, "computers.storage", super::names::master("computers.storage"), glyphs::STORAGE, glyphs::storage, &SIDES, &storage::MORE),
];

/// The search words of the master with this id, space separated, or `""`. Plain English: what the figure is called elsewhere and what it is used for.
pub(super) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "computers.laptop" => "notebook portable computer",
        "computers.storage" => "disk array drives san nas",
        _ => "",
    }
}
