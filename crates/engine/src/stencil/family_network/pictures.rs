//! **Our own pictures of the classic Network stencils**, written from the words of each master's look in its spec (M18) and nothing else: no reference picture is traced,
//! measured or followed, no maker's faceplate or logo is drawn, and no network vendor's icon style is imitated. Where a spec says "as DiaCraft's Router glyph" the glyph
//! of the first batches is placed as it is (`network::glyphs`). A subject is drawn in a frame of the box ([`Fr`]); a 3-D file's master is the same subject on the front face of the
//! shared block (**NET-3D-1**).

use super::super::family_general::figure::{Facts, Path, Pen};
use super::kit::{self, Fr, WHOLE, arc, dashed, oval, poly, rect, run, strokes};
use super::{Extra, arms, ldap, rack};
use crate::stencil::MasterSpec;
use crate::stencil::maths::SameMaths;
use crate::stencil::meta::Units;
use crate::stencil::network::glyphs;

/// Draws the master's picture: the rack's and the directory's by their own modules, the backbones with their arms, and every other one in its frame.
pub(super) fn draw(spec: &MasterSpec, facts: &Facts, extra: &Extra, units: Units, p: &mut Pen) {
    let (stencil, local) = spec.id.split_once('.').unwrap_or(("", spec.id));
    if stencil == "rack-equipment" {
        rack::draw(spec, local, units, p);
        return;
    }
    if stencil == "ldap" {
        ldap::draw(local, p);
        return;
    }
    if extra.arms > 0 {
        arms::draw(local, facts, usize::from(extra.arms), p);
        return;
    }
    if facts.one_d() {
        one_d(local, p);
        // The points of a line are shares of its frame (M7), as a box's are, and so is its text handle, at its middle (no place is recorded).
        for (at, mark) in facts.points.iter().enumerate() {
            p.point_at(at, super::super::family_general::figure::w(mark.x), super::super::family_general::figure::h(mark.y));
        }
        if let Some(last) = facts.handles.len().checked_sub(1) {
            p.handle_at(last, super::super::family_general::figure::w(0.5), super::super::family_general::figure::h(0.5));
        }
        return;
    }
    let size = facts.metric_inches();
    let fr = if extra.three_d { kit::block(p) } else { Fr::new(0.04, 0.04, 0.96, 0.96) };
    let size = (size.0 * (fr.x1 - fr.x0), size.1 * (fr.y1 - fr.y0));
    let whole = Fr::new(fr.x0, fr.y0, fr.x1, fr.y1);
    if stencil.starts_with("rack-servers") {
        rack_server(p, whole, size, badge_of(local));
        return;
    }
    if stencil.starts_with("servers") || matches!(local, "comm-server" | "terminal-server" | "certificate-server" | "public-private-key-server") {
        if local == "server" {
            kit::glyph(p, glyphs::server(), glyphs::SERVER, whole, size);
        } else {
            tower_with_badge(p, whole, badge_of(local));
        }
        return;
    }
    subject(local, p, whole, size);
}

/// A one-dimensional picture: the Comm-link's zigzag and the dimension lines' line, drawn along the master's own frame.
fn one_d(local: &str, p: &mut Pen) {
    match local {
        // DiaCraft's zigzag of five legs, 0.1 inch to each side of the line in the 7 mm frame the spec records (0.363 of it).
        "comm-link" => p.path(run(WHOLE, &[(0.0, 0.5), (0.2, 0.863), (0.4, 0.137), (0.6, 0.863), (0.8, 0.137), (1.0, 0.5)])),
        _ => p.path(run(WHOLE, &[(0.0, 0.5), (1.0, 0.5)])),
    }
}

/// The badge a server of a role carries (its spec's M18), by the master's local id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    None,
    Globe,
    Window,
    Trolley,
    Page,
    Phone,
    Play,
    Bubbles,
    Folder,
    UpDown,
    Cylinder,
    Printer,
    Envelope,
    Tree,
    Certificate,
    Shield,
    Proxy,
    Gear,
    Handset,
    Screen,
    Key,
}

fn badge_of(local: &str) -> Mark {
    match local {
        "web-server" => Mark::Globe,
        "application-server" => Mark::Window,
        "e-commerce-server" => Mark::Trolley,
        "cms-server" | "content-management-server" => Mark::Page,
        "mobile-information-server" => Mark::Phone,
        "streaming-media-server" => Mark::Play,
        "real-time-communication-server" | "real-time-communications-server" => Mark::Bubbles,
        "file-server" => Mark::Folder,
        "ftp-server" => Mark::UpDown,
        "database-server" => Mark::Cylinder,
        "print-server" => Mark::Printer,
        "mail-server" | "email-server" => Mark::Envelope,
        "directory-server" => Mark::Tree,
        "certificate-server" => Mark::Certificate,
        "public-private-access-server" => Mark::Shield,
        "proxy-server" => Mark::Proxy,
        "management-server" => Mark::Gear,
        "comm-server" => Mark::Handset,
        "terminal-server" => Mark::Screen,
        "public-private-key-server" => Mark::Key,
        _ => Mark::None,
    }
}

/// A server tower with drive bays and a power dot, and the badge of its role on a plate at its lower right.
fn tower_with_badge(p: &mut Pen, fr: Fr, mark: Mark) {
    let t = fr.sub(0.18, 0.0, 0.72, 1.0);
    if mark == Mark::None {
        p.path(rect(t, 0.0, 0.0, 1.0, 1.0));
    } else {
        // The tower and the badge's plate are one filled outline: a shape's fills are one even-odd path, which cut a hole where the plate lay on the tower. The plate's edge inside the tower
        // is a stroke of its own.
        p.path(poly(fr, &[(0.18, 0.0), (0.72, 0.0), (0.72, 0.06), (0.92, 0.06), (0.92, 0.50), (0.72, 0.50), (0.72, 1.0), (0.18, 1.0)]));
        p.path(run(fr, &[(0.72, 0.06), (0.46, 0.06), (0.46, 0.50), (0.72, 0.50)]));
    }
    for y in [0.84, 0.72, 0.60] {
        p.path(rect(t, 0.12, y, 0.88, y + 0.08).open());
    }
    p.path(oval(t, 0.25, 0.16, 0.06, 0.035).open());
    if mark != Mark::None {
        let plate = fr.sub(0.46, 0.06, 0.92, 0.50);
        badge(p, plate.sub(0.12, 0.12, 0.88, 0.88), mark);
    }
}

/// A two-unit rack server front (DiaCraft's Rack Server glyph) with the badge of its role at its right end.
fn rack_server(p: &mut Pen, fr: Fr, size: (f64, f64), mark: Mark) {
    if mark == Mark::None {
        kit::glyph(p, glyphs::rack_server(), glyphs::RACK, fr, size);
        return;
    }
    // `glyph` takes the frame's share of the size itself: the share is given once.
    kit::glyph(p, glyphs::rack_server(), glyphs::RACK, fr.sub(0.0, 0.0, 0.74, 1.0), size);
    let plate = fr.sub(0.76, 0.36, 1.0, 0.64);
    p.path(rect(plate, 0.0, 0.0, 1.0, 1.0));
    badge(p, plate.sub(0.12, 0.12, 0.88, 0.88), mark);
}

/// The strokes of a badge inside its frame.
pub(super) fn badge(p: &mut Pen, f: Fr, mark: Mark) {
    match mark {
        Mark::None => {}
        Mark::Globe => {
            p.path(oval(f, 0.5, 0.5, 0.45, 0.45).open());
            p.path(oval(f, 0.5, 0.5, 0.2, 0.45).open());
            p.path(strokes(f, &[((0.05, 0.5), (0.95, 0.5))]));
        }
        Mark::Window => {
            p.path(rect(f, 0.05, 0.1, 0.95, 0.9).open());
            p.path(strokes(f, &[((0.05, 0.7), (0.95, 0.7))]));
        }
        Mark::Trolley => {
            p.path(run(f, &[(0.02, 0.9), (0.18, 0.9), (0.3, 0.35), (0.85, 0.35), (0.95, 0.75), (0.22, 0.75)]));
            p.path(oval(f, 0.35, 0.15, 0.08, 0.08).open());
            p.path(oval(f, 0.78, 0.15, 0.08, 0.08).open());
        }
        Mark::Page => {
            p.path(poly(f, &[(0.15, 0.05), (0.85, 0.05), (0.85, 0.75), (0.65, 0.95), (0.15, 0.95)]).open());
            p.path(rect(f, 0.25, 0.55, 0.55, 0.8).open());
            p.path(strokes(f, &[((0.25, 0.4), (0.75, 0.4)), ((0.25, 0.25), (0.75, 0.25))]));
        }
        Mark::Phone => {
            p.path(rect(f, 0.3, 0.05, 0.7, 0.95).open());
            p.path(rect(f, 0.36, 0.22, 0.64, 0.82).open());
        }
        Mark::Play => {
            p.path(rect(f, 0.05, 0.15, 0.95, 0.85).open());
            p.path(poly(f, &[(0.4, 0.3), (0.7, 0.5), (0.4, 0.7)]).open());
        }
        Mark::Bubbles => {
            p.path(poly(f, &[(0.05, 0.45), (0.6, 0.45), (0.6, 0.95), (0.05, 0.95)]).open());
            p.path(poly(f, &[(0.4, 0.05), (0.95, 0.05), (0.95, 0.5), (0.4, 0.5)]).open());
            p.path(strokes(f, &[((0.15, 0.45), (0.1, 0.32)), ((0.85, 0.05), (0.9, -0.05))]));
        }
        Mark::Folder => p.path(poly(f, &[(0.05, 0.1), (0.95, 0.1), (0.95, 0.75), (0.55, 0.75), (0.45, 0.92), (0.05, 0.92)]).open()),
        Mark::UpDown => {
            p.path(run(f, &[(0.3, 0.1), (0.3, 0.9)]));
            p.path(run(f, &[(0.15, 0.7), (0.3, 0.9), (0.45, 0.7)]));
            p.path(run(f, &[(0.7, 0.9), (0.7, 0.1)]));
            p.path(run(f, &[(0.55, 0.3), (0.7, 0.1), (0.85, 0.3)]));
        }
        Mark::Cylinder => cylinder(p, f, false),
        Mark::Printer => {
            p.path(rect(f, 0.05, 0.12, 0.95, 0.55).open());
            p.path(rect(f, 0.25, 0.55, 0.75, 0.92).open());
            p.path(strokes(f, &[((0.12, 0.3), (0.88, 0.3))]));
        }
        Mark::Envelope => {
            p.path(rect(f, 0.05, 0.15, 0.95, 0.85).open());
            p.path(run(f, &[(0.05, 0.85), (0.5, 0.45), (0.95, 0.85)]));
        }
        Mark::Tree => {
            p.path(rect(f, 0.38, 0.7, 0.62, 0.95).open());
            p.path(rect(f, 0.05, 0.05, 0.3, 0.3).open());
            p.path(rect(f, 0.7, 0.05, 0.95, 0.3).open());
            p.path(run(f, &[(0.5, 0.7), (0.5, 0.5)]));
            p.path(run(f, &[(0.18, 0.3), (0.18, 0.5), (0.82, 0.5), (0.82, 0.3)]));
        }
        Mark::Certificate => {
            p.path(rect(f, 0.05, 0.3, 0.95, 0.95).open());
            p.path(strokes(f, &[((0.15, 0.8), (0.85, 0.8)), ((0.15, 0.65), (0.6, 0.65))]));
            p.path(oval(f, 0.72, 0.38, 0.13, 0.13).open());
            p.path(run(f, &[(0.64, 0.28), (0.6, 0.02), (0.72, 0.12), (0.84, 0.02), (0.8, 0.28)]));
        }
        Mark::Shield => p.path(poly(f, &[(0.5, 0.95), (0.92, 0.8), (0.85, 0.35), (0.5, 0.05), (0.15, 0.35), (0.08, 0.8)]).open()),
        Mark::Proxy => {
            p.path(rect(f, 0.35, 0.3, 0.65, 0.7).open());
            p.path(run(f, &[(0.05, 0.5), (0.2, 0.5), (0.2, 0.85), (0.8, 0.85), (0.8, 0.5), (0.95, 0.5)]));
            p.path(run(f, &[(0.88, 0.58), (0.95, 0.5), (0.88, 0.42)]));
        }
        Mark::Gear => gear(p, f),
        Mark::Handset => handset(p, f),
        Mark::Screen => {
            p.path(rect(f, 0.05, 0.3, 0.95, 0.95).open());
            p.path(strokes(f, &[((0.5, 0.3), (0.5, 0.12)), ((0.25, 0.05), (0.75, 0.05))]));
        }
        Mark::Key => key(p, f),
    }
}

/// A cylinder, the usual database symbol: filled where `body`, else strokes in a badge.
fn cylinder(p: &mut Pen, f: Fr, body: bool) {
    let side = Path::from(f.at((0.1, 0.85)).0, f.at((0.1, 0.85)).1)
        .line(f.at((0.1, 0.15)).0, f.at((0.1, 0.15)).1)
        .arc(f.at((0.9, 0.15)), f.at((0.5, 0.02)), super::super::family_general::figure::E::N(1.0))
        .line(f.at((0.9, 0.85)).0, f.at((0.9, 0.85)).1);
    if body {
        p.path(side.line(f.at((0.1, 0.85)).0, f.at((0.1, 0.85)).1));
        p.path(oval(f, 0.5, 0.85, 0.4, 0.12));
    } else {
        p.path(side.open());
        p.path(oval(f, 0.5, 0.85, 0.4, 0.12).open());
    }
}

/// A gear: a ring of eight teeth round a hole.
fn gear(p: &mut Pen, f: Fr) {
    let mut points = Vec::with_capacity(32);
    for k in 0..8 {
        let a = f64::from(k) * std::f64::consts::TAU / 8.0;
        for (da, r) in [(-0.2, 0.32), (-0.12, 0.45), (0.12, 0.45), (0.2, 0.32)] {
            points.push((0.5 + r * (a + da).same_cos(), 0.5 + r * (a + da).same_sin()));
        }
    }
    p.path(poly(f, &points).open());
    p.path(oval(f, 0.5, 0.5, 0.13, 0.13).open());
}

/// A handset: a curved grip with an ear and a mouth piece.
fn handset(p: &mut Pen, f: Fr) {
    p.path(poly(f, &[(0.05, 0.25), (0.3, 0.25), (0.35, 0.45), (0.65, 0.45), (0.7, 0.25), (0.95, 0.25), (0.9, 0.65), (0.1, 0.65)]).open());
}

/// A key: a ring bow and a toothed shaft.
fn key(p: &mut Pen, f: Fr) {
    p.path(oval(f, 0.25, 0.5, 0.2, 0.25).open());
    p.path(run(f, &[(0.45, 0.5), (0.95, 0.5), (0.95, 0.35)]));
    p.path(strokes(f, &[((0.78, 0.5), (0.78, 0.38))]));
}

/// A padlock.
fn padlock(p: &mut Pen, f: Fr) {
    p.path(arc(f, (0.25, 0.5), (0.5, 0.95), (0.75, 0.5)));
    p.path(rect(f, 0.12, 0.05, 0.88, 0.5));
    p.path(oval(f, 0.5, 0.28, 0.06, 0.06).open());
}

/// A low box with a row of ports along its face.
fn low_box(p: &mut Pen, f: Fr, ports: usize) {
    p.path(rect(f, 0.0, 0.3, 1.0, 0.7));
    port_row(p, f, 0.42, ports);
}

/// A row of small square ports at the height `v` of the frame.
fn port_row(p: &mut Pen, f: Fr, v: f64, ports: usize) {
    let n = ports.max(1);
    let pitch = 0.8 / n as f64;
    let mut segs = Vec::with_capacity(n);
    for k in 0..n {
        let u = 0.1 + pitch * k as f64;
        segs.push(rect(f, u, v, u + pitch * 0.6, v + 0.1).open());
    }
    for s in segs {
        p.path(s);
    }
}

/// A grid of small cells (ATM's) in the frame.
fn cells(p: &mut Pen, f: Fr, cols: usize, rows: usize) {
    let mut pairs = Vec::new();
    for c in 0..=cols {
        let u = c as f64 / cols as f64;
        pairs.push(((u, 0.0), (u, 1.0)));
    }
    for r in 0..=rows {
        let v = r as f64 / rows as f64;
        pairs.push(((0.0, v), (1.0, v)));
    }
    p.path(strokes(f, &pairs));
}

/// A building: a block with rows of windows and a door.
fn building(p: &mut Pen, f: Fr, rows: usize, cols: usize) {
    p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
    let mut windows = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            let u = 0.12 + (0.76 / cols as f64) * c as f64;
            let v = 0.3 + (0.62 / rows as f64) * r as f64;
            windows.push(rect(f, u, v, u + 0.5 * 0.76 / cols as f64, v + 0.5 * 0.62 / rows as f64).open());
        }
    }
    for w in windows {
        p.path(w);
    }
    p.path(rect(f, 0.4, 0.0, 0.6, 0.2).open());
}

/// A screen on a neck and a base.
fn monitor(p: &mut Pen, f: Fr, deep: bool) {
    p.path(rect(f, 0.4, 0.08, 0.6, 0.28));
    p.path(rect(f, 0.22, 0.0, 0.78, 0.08));
    if deep {
        p.path(poly(f, &[(0.12, 0.3), (0.88, 0.3), (0.95, 0.4), (0.95, 0.9), (0.88, 1.0), (0.12, 1.0), (0.05, 0.9), (0.05, 0.4)]));
    } else {
        p.path(rect(f, 0.0, 0.3, 1.0, 1.0));
    }
    p.path(rect(f, 0.1, 0.38, 0.9, 0.92).open());
}

/// The picture of a subject in its frame.
fn subject(local: &str, p: &mut Pen, f: Fr, size: (f64, f64)) {
    match local {
        // ---- the glyphs of the first batches ----
        "router" => kit::glyph(p, glyphs::router(), glyphs::ROUTER, f, size),
        "switch" => kit::glyph(p, glyphs::switch(), glyphs::SWITCH, f, size),
        "firewall" => kit::glyph(p, glyphs::firewall(), glyphs::FIREWALL, f, size),
        "wireless-access-point" => kit::glyph(p, glyphs::access_point(), glyphs::ACCESS_POINT, f, size),
        "modem" => kit::glyph(p, glyphs::modem(), glyphs::MODEM, f, size),
        "load-balancer" => kit::glyph(p, glyphs::load_balancer(), glyphs::BALANCER, f, size),
        "cloud" => kit::glyph(p, glyphs::cloud(), glyphs::CLOUD, f, size),
        "printer" => kit::glyph(p, glyphs::printer(), glyphs::PRINTER, f, size),
        "telephone" => kit::glyph(p, glyphs::telephone(), glyphs::TELEPHONE, f, size),
        "smart-phone" => kit::glyph(p, glyphs::mobile_phone(), glyphs::PHONE, f, size),
        "user" => kit::glyph(p, glyphs::user(), glyphs::USER, f, size),
        "server" => kit::glyph(p, glyphs::server(), glyphs::SERVER, f, size),
        "laptop" | "laptop-computer" => kit::glyph(p, glyphs::laptop(), glyphs::LAPTOP, f, size),
        "tablet-device" | "tablet-computer" => kit::glyph(p, glyphs::tablet(), glyphs::TABLET, f, size),
        "pc" => {
            kit::glyph(p, glyphs::desktop(), glyphs::DESKTOP, f.sub(0.0, 0.05, 0.72, 0.85), (size.0 * 0.72, size.1 * 0.8));
            let t = f.sub(0.76, 0.0, 1.0, 0.6);
            p.path(rect(t, 0.0, 0.0, 1.0, 1.0));
            p.path(strokes(t, &[((0.2, 0.8), (0.8, 0.8)), ((0.2, 0.68), (0.8, 0.68))]));
        }
        "virtual-pc" => {
            p.path(dashed(f, 0.18, 0.18, 1.0, 1.0));
            kit::glyph(p, glyphs::desktop(), glyphs::DESKTOP, f.sub(0.0, 0.0, 0.8, 0.8), (size.0 * 0.8, size.1 * 0.8));
        }
        "virtual-server" => {
            p.path(dashed(f, 0.32, 0.12, 0.82, 1.0));
            let t = f.sub(0.18, 0.0, 0.62, 0.88);
            p.path(rect(t, 0.0, 0.0, 1.0, 1.0));
            for y in [0.84, 0.72, 0.6] {
                p.path(rect(t, 0.12, y, 0.88, y + 0.08).open());
            }
        }
        // ---- network devices ----
        "mainframe" => {
            p.path(rect(f, 0.05, 0.0, 0.95, 0.08));
            p.path(rect(f, 0.08, 0.08, 0.92, 1.0));
            p.path(strokes(f, &[((0.5, 0.08), (0.5, 1.0))]));
            p.path(rect(f, 0.24, 0.5, 0.34, 0.9).open());
            p.path(rect(f, 0.66, 0.5, 0.76, 0.9).open());
        }
        "super-computer" => {
            for k in 0..3 {
                let u = 0.02 + 0.33 * f64::from(k);
                p.path(rect(f, u, 0.0, u + 0.3, 1.0));
                p.path(rect(f, u + 0.12, 0.15, u + 0.18, 0.85).open());
            }
        }
        "bridge" => {
            p.path(rect(f, 0.0, 0.3, 0.3, 0.55));
            p.path(rect(f, 0.7, 0.3, 1.0, 0.55));
            p.path(arc(f, (0.15, 0.55), (0.5, 0.85), (0.85, 0.55)));
            port_row(p, f.sub(0.0, 0.0, 0.3, 1.0), 0.38, 2);
            port_row(p, f.sub(0.7, 0.0, 1.0, 1.0), 0.38, 2);
        }
        "hub" => {
            low_box(p, f, 4);
            p.path(strokes(f, &[((0.18, 0.7), (0.18, 0.85)), ((0.38, 0.7), (0.38, 0.85)), ((0.58, 0.7), (0.58, 0.85)), ((0.78, 0.7), (0.78, 0.85))]));
        }
        "plotter" => {
            p.path(rect(f, 0.0, 0.45, 1.0, 0.75));
            p.path(strokes(f, &[((0.12, 0.45), (0.12, 0.0)), ((0.88, 0.45), (0.88, 0.0))]));
            p.path(poly(f, &[(0.15, 0.45), (0.85, 0.45), (0.8, 0.2), (0.2, 0.2)]));
        }
        "scanner" => {
            p.path(rect(f, 0.0, 0.25, 1.0, 0.5));
            p.path(poly(f, &[(0.0, 0.5), (1.0, 0.5), (0.95, 0.65), (0.05, 0.65)]));
            p.path(strokes(f, &[((0.1, 0.38), (0.9, 0.38))]));
        }
        "copier" => {
            p.path(rect(f, 0.1, 0.0, 0.9, 0.7));
            p.path(poly(f, &[(0.05, 0.7), (0.95, 0.7), (0.9, 0.85), (0.1, 0.85)]));
            p.path(rect(f, 0.2, 0.12, 0.8, 0.28).open());
            p.path(rect(f, 0.2, 0.36, 0.8, 0.52).open());
        }
        "fax" => {
            p.path(rect(f, 0.0, 0.2, 1.0, 0.55));
            p.path(rect(f, 0.3, 0.55, 0.7, 0.85));
            handset(p, f.sub(0.0, 0.5, 0.3, 0.75));
            p.path(strokes(f, &[((0.38, 0.65), (0.62, 0.65)), ((0.38, 0.73), (0.62, 0.73))]));
        }
        "multi-function-device" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 0.6));
            p.path(rect(f, 0.0, 0.6, 1.0, 0.75));
            p.path(rect(f, 0.65, 0.1, 0.92, 0.3).open());
            p.path(strokes(f, &[((0.1, 0.4), (0.55, 0.4))]));
        }
        "projector" | "crt-projector" => {
            p.path(rect(f, 0.0, 0.25, 1.0, 0.6));
            for u in [0.22, 0.5, 0.78] {
                p.path(oval(f, u, 0.425, 0.09, 0.12).open());
            }
        }
        "projector-screen" | "screen" => {
            p.path(rect(f, 0.0, 0.92, 1.0, 1.0));
            p.path(rect(f, 0.05, 0.4, 0.95, 0.92));
            p.path(strokes(f, &[((0.5, 0.4), (0.5, 0.15)), ((0.5, 0.15), (0.2, 0.0)), ((0.5, 0.15), (0.8, 0.0)), ((0.5, 0.15), (0.5, 0.0))]));
        }
        "external-media-drive" => {
            p.path(rect(f, 0.1, 0.3, 0.8, 0.6));
            p.path(strokes(f, &[((0.2, 0.45), (0.6, 0.45))]));
            p.path(run(f, &[(0.8, 0.45), (0.92, 0.45), (0.95, 0.2)]));
        }
        "cell-phone" => {
            p.path(rect(f, 0.3, 0.0, 0.7, 0.85));
            p.path(rect(f, 0.36, 0.5, 0.64, 0.78).open());
            p.path(strokes(f, &[((0.62, 0.85), (0.62, 1.0))]));
            port_row(p, f.sub(0.3, 0.0, 0.7, 1.0), 0.2, 3);
        }
        "video-phone" | "voip-phone" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 0.35));
            handset(p, f.sub(0.0, 0.3, 0.45, 0.6));
            p.path(rect(f, 0.5, 0.35, 0.95, 0.85));
            if local == "video-phone" {
                p.path(oval(f, 0.725, 0.92, 0.04, 0.04).open());
            } else {
                p.path(rect(f, 0.8, 0.05, 0.92, 0.2).open());
            }
        }
        "digital-camera" => {
            p.path(rect(f, 0.0, 0.2, 1.0, 0.75));
            p.path(rect(f, 0.35, 0.75, 0.6, 0.88));
            p.path(oval(f, 0.5, 0.47, 0.2, 0.22).open());
        }
        "video-camera" => {
            p.path(rect(f, 0.15, 0.25, 0.75, 0.7));
            p.path(rect(f, 0.75, 0.35, 1.0, 0.6));
            p.path(rect(f, 0.0, 0.4, 0.15, 0.65).open());
        }
        // ---- computers and monitors ----
        "terminal" => {
            monitor(p, f.sub(0.0, 0.25, 1.0, 1.0), true);
            p.path(rect(f, 0.05, 0.0, 0.95, 0.15));
            p.path(strokes(f, &[((0.25, 0.75), (0.4, 0.75))]));
        }
        "slate-device" => {
            p.path(rect(f, 0.15, 0.0, 0.75, 1.0));
            p.path(rect(f, 0.2, 0.05, 0.7, 0.95).open());
            p.path(strokes(f, &[((0.88, 0.1), (0.88, 0.9))]));
        }
        "pda" => {
            p.path(rect(f, 0.25, 0.0, 0.75, 1.0));
            p.path(rect(f, 0.3, 0.35, 0.7, 0.92).open());
            for u in [0.36, 0.5, 0.64] {
                p.path(oval(f, u, 0.18, 0.04, 0.04).open());
            }
            p.path(strokes(f, &[((0.85, 0.1), (0.85, 0.85))]));
        }
        "crt-monitor" => monitor(p, f, true),
        "lcd-monitor" | "monitor" => monitor(p, f, false),
        "all-in-one-computer" => {
            p.path(run(f, &[(0.5, 0.25), (0.62, 0.0), (0.3, 0.0)]));
            p.path(rect(f, 0.0, 0.25, 1.0, 1.0));
            p.path(rect(f, 0.06, 0.42, 0.94, 0.94).open());
        }
        "all-in-one-computer-2" => {
            p.path(run(f, &[(0.5, 0.35), (0.5, 0.0)]));
            p.path(rect(f, 0.3, 0.0, 0.7, 0.04));
            p.path(rect(f, 0.0, 0.35, 1.0, 1.0));
            p.path(rect(f, 0.04, 0.39, 0.96, 0.96).open());
        }
        "wdm" => {
            p.path(rect(f, 0.3, 0.3, 0.7, 0.7));
            p.path(strokes(f, &[((0.0, 0.4), (0.3, 0.45)), ((0.0, 0.5), (0.3, 0.5)), ((0.0, 0.6), (0.3, 0.55)), ((0.7, 0.5), (1.0, 0.5))]));
        }
        "data-pipe" => {
            p.path(rect(f, 0.1, 0.35, 0.9, 0.65));
            p.path(oval(f, 0.9, 0.5, 0.05, 0.15));
            p.path(run(f, &[(0.2, 0.5), (0.7, 0.5)]));
            p.path(run(f, &[(0.62, 0.56), (0.7, 0.5), (0.62, 0.44)]));
        }
        // ---- network symbols ----
        "atm-switch" => {
            low_box(p, f, 0);
            cells(p, f.sub(0.2, 0.36, 0.8, 0.64), 4, 2);
        }
        "atm-fastgb-etherswitch" => {
            p.path(rect(f, 0.0, 0.3, 1.0, 0.7));
            cells(p, f.sub(0.06, 0.36, 0.4, 0.64), 2, 2);
            port_row(p, f.sub(0.45, 0.0, 1.0, 1.0), 0.45, 3);
        }
        "isdn-switch" => {
            low_box(p, f, 2);
            handset(p, f.sub(0.55, 0.4, 0.95, 0.62));
        }
        "workgroup-switch" => {
            p.path(rect(f, 0.0, 0.38, 1.0, 0.62));
            port_row(p, f, 0.45, 5);
        }
        "100baset-hub" => {
            low_box(p, f, 3);
            p.path(strokes(f, &[((0.72, 0.4), (0.72, 0.6)), ((0.78, 0.4), (0.84, 0.6)), ((0.84, 0.4), (0.9, 0.6))]));
        }
        "small-hub" => {
            p.path(rect(f, 0.15, 0.35, 0.85, 0.65));
            port_row(p, f.sub(0.15, 0.0, 0.85, 1.0), 0.45, 4);
        }
        "cddi-fddi-concentrator" => {
            p.path(rect(f, 0.0, 0.3, 1.0, 0.7));
            p.path(oval(f, 0.5, 0.5, 0.12, 0.14).open());
            p.path(oval(f, 0.5, 0.5, 0.07, 0.08).open());
        }
        "atm-router" => {
            kit::glyph(p, glyphs::router(), glyphs::ROUTER, f, size);
            cells(p, f.sub(0.38, 0.12, 0.62, 0.2), 3, 1);
        }
        "gateway" => {
            p.path(poly(f, &[(0.15, 0.0), (0.15, 0.6), (0.5, 0.95), (0.85, 0.6), (0.85, 0.0), (0.65, 0.0), (0.65, 0.5), (0.35, 0.5), (0.35, 0.0)]));
            p.path(run(f, &[(0.0, 0.3), (1.0, 0.3)]));
            p.path(run(f, &[(0.9, 0.38), (1.0, 0.3), (0.9, 0.22)]));
        }
        "wan" => {
            p.path(oval(f, 0.12, 0.5, 0.11, 0.11));
            p.path(oval(f, 0.88, 0.5, 0.11, 0.11));
            p.path(run(f, &[(0.23, 0.5), (0.4, 0.75), (0.55, 0.25), (0.77, 0.5)]));
        }
        "dsu-csu" => {
            low_box(p, f, 0);
            p.path(rect(f, 0.08, 0.4, 0.22, 0.6).open());
            p.path(run(f, &[(0.3, 0.42), (0.4, 0.42), (0.4, 0.58), (0.55, 0.58), (0.55, 0.42), (0.7, 0.42), (0.7, 0.58), (0.85, 0.58)]));
        }
        "probe" => {
            p.path(rect(f, 0.1, 0.0, 0.6, 0.4));
            p.path(oval(f, 0.6, 0.65, 0.2, 0.2).open());
            p.path(strokes(f, &[((0.45, 0.5), (0.3, 0.35))]));
        }
        "host" => {
            p.path(rect(f, 0.25, 0.0, 0.75, 1.0));
            p.path(strokes(f, &[((0.32, 0.85), (0.68, 0.85))]));
        }
        "data" => {
            for k in 0..3 {
                let d = 0.08 * f64::from(k);
                p.path(rect(f, 0.15 + d, 0.2 - d + 0.16, 0.75 + d, 0.9 - d + 0.08));
            }
            p.path(strokes(f, &[((0.4, 0.5), (0.85, 0.5)), ((0.4, 0.4), (0.85, 0.4)), ((0.4, 0.3), (0.75, 0.3))]));
        }
        "database" => cylinder(p, f.sub(0.15, 0.0, 0.85, 1.0), true),
        "relational-database" => {
            cylinder(p, f.sub(0.15, 0.0, 0.85, 1.0), true);
            cells(p, f.sub(0.35, 0.25, 0.65, 0.55), 2, 2);
        }
        "olap-database" => {
            cylinder(p, f.sub(0.1, 0.0, 0.9, 0.55), true);
            p.path(poly(f, &[(0.3, 0.55), (0.7, 0.55), (0.7, 0.9), (0.3, 0.9)]));
            cells(p, f.sub(0.3, 0.55, 0.7, 0.9), 2, 2);
        }
        "key" => key(p, f.sub(0.0, 0.25, 1.0, 0.75)),
        "lock" => padlock(p, f.sub(0.2, 0.0, 0.8, 1.0)),
        "lock-and-key" => {
            padlock(p, f.sub(0.0, 0.0, 0.55, 1.0));
            key(p, f.sub(0.58, 0.2, 1.0, 0.55));
        }
        // ---- locations ----
        "data-center" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 0.6));
            cells(p, f.sub(0.1, 0.1, 0.9, 0.5), 5, 3);
        }
        "building" => building(p, f.sub(0.2, 0.0, 0.8, 1.0), 4, 3),
        "government-building" => {
            p.path(poly(f, &[(0.0, 0.7), (0.5, 1.0), (1.0, 0.7)]));
            p.path(rect(f, 0.05, 0.0, 0.95, 0.1));
            p.path(strokes(f, &[((0.15, 0.1), (0.15, 0.7)), ((0.38, 0.1), (0.38, 0.7)), ((0.62, 0.1), (0.62, 0.7)), ((0.85, 0.1), (0.85, 0.7))]));
        }
        "university-building" => {
            p.path(rect(f, 0.0, 0.0, 0.35, 0.55));
            p.path(rect(f, 0.65, 0.0, 1.0, 0.55));
            p.path(rect(f, 0.35, 0.0, 0.65, 0.9));
            p.path(oval(f, 0.5, 0.7, 0.08, 0.08).open());
            p.path(rect(f, 0.44, 0.0, 0.56, 0.2).open());
        }
        "house" => {
            p.path(poly(f, &[(0.1, 0.0), (0.9, 0.0), (0.9, 0.55), (0.5, 0.9), (0.1, 0.55)]));
            p.path(rect(f, 0.2, 0.0, 0.38, 0.35).open());
            p.path(rect(f, 0.55, 0.25, 0.78, 0.45).open());
        }
        "town" => {
            building(p, f.sub(0.0, 0.0, 0.3, 0.6), 2, 1);
            building(p, f.sub(0.35, 0.0, 0.65, 0.9), 3, 1);
            building(p, f.sub(0.7, 0.0, 1.0, 0.45), 1, 1);
        }
        "city" => {
            for (k, top) in [0.55, 0.85, 1.0, 0.7, 0.45].iter().enumerate() {
                let u = 0.2 * k as f64;
                p.path(rect(f, u, 0.0, u + 0.18, *top));
            }
        }
        // ---- detailed network ----
        "a-b-switch" | "a-b-switchbox" => {
            p.path(rect(f, 0.1, 0.25, 0.9, 0.75));
            p.path(oval(f, 0.5, 0.5, 0.12, 0.15).open());
            p.path(strokes(f, &[((0.5, 0.5), (0.6, 0.62)), ((0.25, 0.62), (0.3, 0.68)), ((0.7, 0.62), (0.75, 0.68))]));
        }
        "repeater" => {
            p.path(rect(f, 0.3, 0.3, 0.7, 0.7));
            p.path(run(f, &[(0.0, 0.5), (0.1, 0.55), (0.2, 0.45), (0.3, 0.5)]));
            p.path(run(f, &[(0.7, 0.5), (0.8, 0.7), (0.9, 0.3), (1.0, 0.5)]));
        }
        "patch-panel" => {
            p.path(rect(f, 0.0, 0.35, 1.0, 0.65));
            port_row(p, f, 0.4, 6);
            port_row(p, f, 0.52, 6);
        }
        "fiber-optic" | "fiber-optic-transmitter" => {
            p.path(rect(f, 0.0, 0.3, 0.4, 0.6));
            p.path(arc(f, (0.4, 0.45), (0.7, 0.8), (0.85, 0.4)));
            p.path(oval(f, 0.88, 0.38, 0.04, 0.04));
        }
        "mpls" => {
            low_box(p, f, 0);
            p.path(run(f, &[(0.1, 0.5), (0.9, 0.5)]));
            p.path(poly(f, &[(0.35, 0.45), (0.55, 0.45), (0.62, 0.52), (0.55, 0.59), (0.35, 0.59)]).open());
        }
        "diagnostic-device" => {
            p.path(rect(f, 0.2, 0.0, 0.65, 0.85));
            p.path(rect(f, 0.27, 0.45, 0.58, 0.75).open());
            p.path(run(f, &[(0.65, 0.2), (0.85, 0.25), (0.95, 0.6)]));
        }
        "biometric-reader" => {
            p.path(rect(f, 0.2, 0.0, 0.8, 1.0));
            for r in [0.08, 0.15, 0.22] {
                p.path(oval(f, 0.5, 0.5, r, r * 1.3).open());
            }
        }
        "smart-card-reader" | "smartcard-reader" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 0.45));
            p.path(rect(f, 0.25, 0.3, 0.75, 0.95));
            p.path(rect(f, 0.35, 0.65, 0.5, 0.8).open());
        }
        "pbx" => {
            p.path(rect(f, 0.15, 0.0, 0.85, 1.0));
            for v in [0.15, 0.4, 0.65] {
                handset(p, f.sub(0.25, v, 0.75, v + 0.2));
            }
        }
        "radio-tower" => {
            p.path(run(f, &[(0.2, 0.0), (0.5, 0.75), (0.8, 0.0)]));
            p.path(strokes(f, &[((0.3, 0.25), (0.7, 0.25)), ((0.37, 0.45), (0.63, 0.45)), ((0.3, 0.25), (0.63, 0.45)), ((0.7, 0.25), (0.37, 0.45))]));
            p.path(arc(f, (0.35, 0.85), (0.5, 0.92), (0.65, 0.85)));
            p.path(arc(f, (0.25, 0.9), (0.5, 1.0), (0.75, 0.9)));
        }
        "satellite" => {
            p.path(rect(f, 0.4, 0.35, 0.6, 0.65));
            p.path(rect(f, 0.0, 0.42, 0.35, 0.58));
            p.path(rect(f, 0.65, 0.42, 1.0, 0.58));
        }
        "satellite-dish" => {
            p.path(poly(f, &[(0.1, 0.8), (0.3, 0.45), (0.6, 0.3), (0.85, 0.35)]));
            p.path(strokes(f, &[((0.45, 0.45), (0.75, 0.75)), ((0.45, 0.38), (0.45, 0.0)), ((0.25, 0.0), (0.65, 0.0))]));
        }
        "external-hard-drive" | "hard-drive" | "optical-drive" => {
            p.path(rect(f, 0.15, 0.25, 0.85, 0.7));
            if local == "optical-drive" {
                p.path(strokes(f, &[((0.25, 0.45), (0.65, 0.45))]));
            }
            p.path(oval(f, 0.75, 0.35, 0.03, 0.03).open());
            if local == "external-hard-drive" {
                p.path(run(f, &[(0.85, 0.5), (0.95, 0.5), (0.98, 0.15)]));
            }
        }
        "xml-web-service" => {
            p.path(oval(f, 0.7, 0.6, 0.25, 0.25));
            p.path(rect(f, 0.05, 0.05, 0.6, 0.85));
            p.path(run(f, &[(0.25, 0.6), (0.15, 0.45), (0.25, 0.3)]));
            p.path(run(f, &[(0.4, 0.6), (0.5, 0.45), (0.4, 0.3)]));
        }
        // ---- free-standing equipment and the room ----
        "door" => {
            p.path(rect(f, 0.15, 0.0, 0.85, 1.0));
            p.path(rect(f, 0.22, 0.0, 0.78, 0.94).open());
            p.path(oval(f, 0.7, 0.48, 0.03, 0.03).open());
        }
        "window" => {
            p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
            p.path(strokes(f, &[((0.5, 0.0), (0.5, 1.0)), ((0.0, 0.5), (1.0, 0.5))]));
        }
        "chair" => {
            p.path(rect(f, 0.2, 0.55, 0.8, 1.0));
            p.path(rect(f, 0.15, 0.45, 0.85, 0.55));
            p.path(strokes(f, &[((0.2, 0.45), (0.2, 0.0)), ((0.4, 0.45), (0.4, 0.05)), ((0.6, 0.45), (0.6, 0.05)), ((0.8, 0.45), (0.8, 0.0))]));
        }
        "table" => {
            p.path(rect(f, 0.0, 0.8, 1.0, 1.0));
            p.path(strokes(f, &[((0.08, 0.8), (0.08, 0.0)), ((0.92, 0.8), (0.92, 0.0))]));
        }
        "legend" => legend(p, f),
        _ => {
            // A subject with no picture of its own: a plain box, which a test names.
            p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
        }
    }
}

/// The legend: a framed table with a title row and the column headings, a row of the symbols the page holds (M18). It counts nothing yet (a gap of `docs/gaps.md`).
fn legend(p: &mut Pen, f: Fr) {
    // The words stand in the title row.
    for (name, formula) in [("TxtPinX", "Width*0.5"), ("TxtPinY", "Height*0.875"), ("TxtWidth", "Width"), ("TxtHeight", "Height*0.25")] {
        p.length(name, formula);
    }
    p.path(rect(f, 0.0, 0.0, 1.0, 1.0));
    p.path(strokes(f, &[((0.0, 0.75), (1.0, 0.75)), ((0.0, 0.55), (1.0, 0.55)), ((0.3, 0.0), (0.3, 0.55)), ((0.5, 0.0), (0.5, 0.55))]));
}
