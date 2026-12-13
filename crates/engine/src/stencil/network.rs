//! Network and Peripherals (`network`, GUID series 17; the Network Devices, renamed and grown): the 32 masters of
//! in DiaCraft's order, then DiaCraft's own Cloud, Load Balancer, Internet and Network Link, which the reference set does not hold
//! and which stay.
//!
//! **The spec's masters** are drawn by the Network family (`family_network.rs`): their descriptors are below, with the identities the first batch gave the eight it already had (Router,
//! Switch, Firewall, Wireless access point, Modem, Ethernet, Ring network, Comm-link), so a drawing that holds one of them keeps it, and new ordinals for the rest. Server, Printer, Telephone,
//! Mobile Phone (as Smart phone) and User came here from Computers and Devices; their old ids and the old name Mobile Phone find nothing.
//!
//! **DiaCraft's own four.** Each device is a pictogram of rectangles, circles, arcs and strokes made by the functions of [`glyphs`], with the label under it ([`kit::LABEL_BELOW`]). The
//! Network Link is an ordinary connector with no ends, in a solid right-angle route.

use super::kit::{self, RING8};
use super::look::{ConnectorLook, LineEnd};
use super::{MasterSpec, More, Outline, OwnedPath, Point, Route, pt};

pub(super) mod fields;
pub(super) mod glyphs;
#[cfg(test)]
mod tests;

use fields::device;
use glyphs::Pane;

/// The series of the stencil's masters in their GUIDs (`D1AC0011-...`).
const SERIES: u16 = 17;

// The statics of DiaCraft's own devices: `cloud::MORE` and so on.
device!(cloud, "Cloud", Networked);
device!(load_balancer, "Load Balancer", Networked);
device!(internet, "Internet", Networked);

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

/// The cloud's four places: the top of its middle lobe, the base, and the outer points of its two end lobes, a third of the way up.
static CLOUD_POINTS: [Point; 4] =
    [pt(0.5, 1.0, 0.0, 1.0), pt(0.0, 0.333_333_333, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(1.0, 0.333_333_333, 1.0, 0.0)];

/// The Network Link: no ends, solid, right-angled.
const LINK_LOOK: ConnectorLook = ConnectorLook { route: Route::RightAngle, ..ConnectorLook::plain(LineEnd::None, LineEnd::None) };

/// The masters in DiaCraft's order: the spec's 32, then DiaCraft's own four.
pub(super) static MASTERS: [MasterSpec; 36] = [
    MasterSpec {
        identity: (17, 9),
        id: "network.ethernet",
        name: super::names::master("network.ethernet"),
        width: 1.57480315,
        height: 0.236220472,
        outline: super::family_network::FIGURE,
        points: &[pt(0.037, 0.5, 0.0, 0.0), pt(0.5, 0.5, 0.0, 0.0), pt(1.0, 0.5, 0.0, 0.0), pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_ETHERNET_MORE,
    },
    MasterSpec {
        identity: (17, 10),
        id: "network.ring-network",
        name: super::names::master("network.ring-network"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0), pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_RING_NETWORK_MORE,
    },
    MasterSpec {
        identity: (17, 1),
        id: "network.router",
        name: super::names::master("network.router"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_ROUTER_MORE,
    },
    MasterSpec {
        identity: (17, 2),
        id: "network.switch",
        name: super::names::master("network.switch"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_SWITCH_MORE,
    },
    MasterSpec {
        identity: (17, 3),
        id: "network.firewall",
        name: super::names::master("network.firewall"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_FIREWALL_MORE,
    },
    MasterSpec {
        identity: (17, 5),
        id: "network.wireless-access-point",
        name: super::names::master("network.wireless-access-point"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_WIRELESS_ACCESS_POINT_MORE,
    },
    MasterSpec {
        identity: (17, 13),
        id: "network.server",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.server"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_SERVER_MORE,
    },
    MasterSpec {
        identity: (17, 14),
        id: "network.mainframe",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.mainframe"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_MAINFRAME_MORE,
    },
    MasterSpec {
        identity: (17, 11),
        id: "network.comm-link",
        name: super::names::master("network.comm-link"),
        width: 1.023622047,
        height: 0.0,
        outline: Outline::Fixed1D { look: ConnectorLook::plain(LineEnd::None, LineEnd::None), paths: &[] },
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_COMM_LINK_MORE,
    },
    MasterSpec {
        identity: (17, 15),
        id: "network.dynamic-connector",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.dynamic-connector"),
        width: 1.447637795,
        height: 0.0,
        outline: Outline::Connector(super::family_network::DYNAMIC),
        points: &[],
        more: &super::family_network::tables::NETWORK_DYNAMIC_CONNECTOR_MORE,
    },
    MasterSpec {
        identity: (17, 16),
        id: "network.bridge",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.bridge"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_BRIDGE_MORE,
    },
    MasterSpec {
        identity: (17, 17),
        id: "network.hub",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.hub"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_HUB_MORE,
    },
    MasterSpec {
        identity: (17, 7),
        id: "network.modem",
        name: super::names::master("network.modem"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_MODEM_MORE,
    },
    MasterSpec {
        identity: (17, 18),
        id: "network.super-computer",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.super-computer"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_SUPER_COMPUTER_MORE,
    },
    MasterSpec {
        identity: (17, 19),
        id: "network.virtual-server",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.virtual-server"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_VIRTUAL_SERVER_MORE,
    },
    MasterSpec {
        identity: (17, 20),
        id: "network.printer",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.printer"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_PRINTER_MORE,
    },
    MasterSpec {
        identity: (17, 21),
        id: "network.plotter",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.plotter"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_PLOTTER_MORE,
    },
    MasterSpec {
        identity: (17, 22),
        id: "network.scanner",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.scanner"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_SCANNER_MORE,
    },
    MasterSpec {
        identity: (17, 23),
        id: "network.copier",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.copier"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_COPIER_MORE,
    },
    MasterSpec {
        identity: (17, 24),
        id: "network.fax",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.fax"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_FAX_MORE,
    },
    MasterSpec {
        identity: (17, 25),
        id: "network.multi-function-device",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.multi-function-device"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_MULTI_FUNCTION_DEVICE_MORE,
    },
    MasterSpec {
        identity: (17, 26),
        id: "network.projector",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.projector"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_PROJECTOR_MORE,
    },
    MasterSpec {
        identity: (17, 27),
        id: "network.projector-screen",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.projector-screen"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_PROJECTOR_SCREEN_MORE,
    },
    MasterSpec {
        identity: (17, 28),
        id: "network.external-media-drive",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.external-media-drive"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_EXTERNAL_MEDIA_DRIVE_MORE,
    },
    MasterSpec {
        identity: (17, 29),
        id: "network.telephone",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.telephone"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_TELEPHONE_MORE,
    },
    MasterSpec {
        identity: (17, 30),
        id: "network.cell-phone",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.cell-phone"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_CELL_PHONE_MORE,
    },
    MasterSpec {
        identity: (17, 31),
        id: "network.smart-phone",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.smart-phone"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_SMART_PHONE_MORE,
    },
    MasterSpec {
        identity: (17, 32),
        id: "network.video-phone",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.video-phone"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_VIDEO_PHONE_MORE,
    },
    MasterSpec {
        identity: (17, 33),
        id: "network.digital-camera",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.digital-camera"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_DIGITAL_CAMERA_MORE,
    },
    MasterSpec {
        identity: (17, 34),
        id: "network.video-camera",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.video-camera"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_VIDEO_CAMERA_MORE,
    },
    MasterSpec {
        identity: (17, 35),
        id: "network.user",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.user"),
        width: 0.984251969,
        height: 0.984251969,
        outline: super::family_network::FIGURE,
        points: &[pt(0.5, 0.5, 0.0, 0.0)],
        more: &super::family_network::tables::NETWORK_USER_MORE,
    },
    MasterSpec {
        identity: (17, 36),
        id: "network.legend",
        name: super::names::in_table(&super::family_network::tables::MASTER_NAMES, "network.legend"),
        width: 2.006299213,
        height: 1.088976378,
        outline: super::family_network::FIGURE,
        points: &[],
        more: &super::family_network::tables::NETWORK_LEGEND_MORE,
    },
    device_master(4, "network.cloud", super::names::master("network.cloud"), glyphs::CLOUD, glyphs::cloud, &CLOUD_POINTS, &cloud::MORE),
    device_master(
        6,
        "network.load-balancer",
        super::names::master("network.load-balancer"),
        glyphs::BALANCER,
        glyphs::load_balancer,
        &kit::SIDES,
        &load_balancer::MORE,
    ),
    device_master(8, "network.internet", super::names::master("network.internet"), glyphs::INTERNET, glyphs::internet, &RING8, &internet::MORE),
    MasterSpec {
        identity: (SERIES, 12),
        id: "network.link",
        name: super::names::master("network.link"),
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(LINK_LOOK),
        points: &[],
        more: &More::NONE,
    },
];

/// The search words of the master with this id, space separated, or `""`. Plain English: what the figure is called elsewhere and what it is used for, and the names of the
/// inventory's sample list that its purpose serves.
pub(super) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "network.router" => "gateway routing layer network device",
        "network.switch" => "lan layer network device hub",
        "network.firewall" => "security wall barrier filter protection",
        "network.cloud" => "internet wan remote hosted service network",
        "network.wireless-access-point" => "wifi wi fi wlan wireless ap hotspot radio antenna",
        "network.load-balancer" => "balancer traffic distribute spread",
        "network.modem" => "broadband dsl cable connection",
        "network.internet" => "web globe world wan",
        "network.ethernet" => "backbone bus segment cable wired",
        "network.ring-network" => "backbone token loop topology",
        "network.comm-link" => "wireless link radio signal communication lightning",
        "network.link" => "connection line cable wire",
        _ => "",
    }
}
