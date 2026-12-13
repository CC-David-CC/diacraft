//! A **bevel** tile is a cross-section of the edge, its profile the one of the bevel's type in the table of twelve (the same points the
//! renderer builds the bevel from: `diacraft_doc::bevel::profile`), every tile drawn as wide and as high as the next, so that the pictures differ by their curves alone. A **material**
//! and a **light** tile are a ball shaded with the numbers of the same table. Nothing here is read from a document.

use diacraft_engine::doc::bevel as table;
use diacraft_engine::formatting::bevel_type;
use egui::{Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use crate::theme::{Tokens, effect_art};

/// The share of a tile's width and height that a bevel's edge is drawn across.
const EDGE_ACROSS: f32 = 0.62;
const EDGE_DEEP: f32 = 0.62;

/// The points `(along, up)` of the profile of the bevel `word`, each from 0 to 1: `along` from the outer edge to the face, `up` from the foot of the edge to the face. `None` for no
/// bevel, and for a word that names no type.
fn bevel_edge(word: &str) -> Option<Vec<(f32, f32)>> {
    let kind = bevel_type(word).filter(|number| *number != 0)?;
    let points = table::profile(i64::from(kind))?;
    Some(points.into_iter().map(|(along, up)| (along as f32, up as f32)).collect())
}

/// A cross-section of a block whose upper left edge has the profile of the bevel `word`.
pub(super) fn bevel(painter: &Painter, rect: Rect, word: &str, t: &Tokens) {
    let area = rect.shrink2(vec2(6.0, 9.0));
    let edge = bevel_edge(word);
    let mut top: Vec<Pos2> = Vec::new();
    match &edge {
        Some(points) => {
            let (w, h) = (area.width() * EDGE_ACROSS, area.height() * EDGE_DEEP);
            top.extend(points.iter().map(|&(s, up)| pos2(area.left() + w * s, area.top() + h * (1.0 - up))));
        }
        None => top.push(area.left_top()),
    }
    top.push(area.right_top());
    // The body, in strips under each piece of the outline: every strip is convex.
    for pair in top.windows(2) {
        let [a, b] = pair else { continue };
        if b.x > a.x {
            painter.add(Shape::convex_polygon(vec![*a, *b, pos2(b.x, area.bottom()), pos2(a.x, area.bottom())], t.icon_fill, Stroke::NONE));
        }
    }
    let mut outline = vec![area.left_bottom()];
    outline.extend(top.iter().copied());
    outline.push(area.right_bottom());
    painter.add(Shape::closed_line(outline, Stroke::new(1.0, t.icon_ink)));
    // The edge itself stands out.
    if edge.is_some() {
        let edge: Vec<Pos2> = top.iter().copied().take(top.len().saturating_sub(1)).collect();
        painter.add(Shape::line(edge, Stroke::new(2.0, t.icon_accent)));
    }
}

/// A direction toward a light, `x` right, `y` down and `z` to the eye.
type Direction = [f32; 3];

const UPPER_LEFT: Direction = [-0.5, -0.5, 0.707];
const UPPER_RIGHT: Direction = [0.5, -0.5, 0.707];

/// How a ball is lit and what it is made of.
#[derive(Clone, Copy)]
struct Ball {
    base: [u8; 3],
    /// What the light is multiplied by.
    tint: [u8; 3],
    ambient: f32,
    keys: [(Direction, f32); 2],
    diffuse: f32,
    specular: f32,
    shininess: i32,
    /// The highlight is of the surface's own colour (metal) rather than white.
    own_highlight: bool,
    alpha: u8,
    /// The faces darken toward the outline, or fade into it.
    dark_rim: bool,
    soft_rim: bool,
}

impl Ball {
    /// The ball of a light: a grey surface, one key from the upper left.
    fn light(tint: [u8; 3], key: f32, ambient: f32) -> Ball {
        Ball {
            base: effect_art::LIT,
            tint,
            ambient,
            keys: [(UPPER_LEFT, key), (UPPER_RIGHT, 0.0)],
            diffuse: 1.0,
            specular: 0.1,
            shininess: 12,
            own_highlight: false,
            alpha: 255,
            dark_rim: false,
            soft_rim: false,
        }
    }

    /// The ball of a material under the Three Point light.
    fn material(diffuse: f32, specular: f32, shininess: i32) -> Ball {
        Ball { base: effect_art::MATERIAL, diffuse, specular, shininess, ..Ball::light(effect_art::WHITE, 0.75, 0.35) }
    }

    /// The colour at the place of the ball whose surface faces `normal`.
    fn at(&self, normal: Direction) -> Color32 {
        let dot = |a: Direction, b: Direction| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let (mut lit, mut shine) = (0.0_f32, 0.0_f32);
        for (light, strength) in self.keys {
            lit += strength * dot(normal, light).max(0.0);
            // The half-way direction between the light and the eye.
            let half = [light[0], light[1], light[2] + 1.0];
            let length = dot(half, half).sqrt().max(f32::EPSILON);
            let toward = (dot(normal, half) / length).max(0.0);
            shine += strength * toward.powi(self.shininess.max(1));
        }
        let mut shade = self.ambient + self.diffuse * lit;
        if self.dark_rim {
            shade *= 0.25 + 0.75 * normal[2];
        }
        let highlight = if self.own_highlight { self.base } else { effect_art::WHITE };
        let mut rgb = [0_u8; 3];
        for (out, ((base, tint), high)) in rgb.iter_mut().zip(self.base.into_iter().zip(self.tint).zip(highlight)) {
            let value = f32::from(base) * f32::from(tint) / 255.0 * shade + f32::from(high) * self.specular * shine * 1.4;
            *out = value.clamp(0.0, 255.0).round() as u8;
        }
        let alpha = if self.soft_rim { f32::from(self.alpha) * (normal[2] * 1.6).min(1.0) } else { f32::from(self.alpha) };
        effect_art::pixel(rgb, alpha.clamp(0.0, 255.0).round() as u8)
    }

    /// Paints the ball as a mesh of rings round its centre, closer together toward the outline.
    fn paint(&self, painter: &Painter, centre: Pos2, radius: f32) {
        const RINGS: u32 = 8;
        const SECTORS: u32 = 32;
        let mut mesh = Mesh::default();
        mesh.colored_vertex(centre, self.at([0.0, 0.0, 1.0]));
        for ring in 1..=RINGS {
            let out = (ring as f32 / RINGS as f32 * std::f32::consts::FRAC_PI_2).sin();
            for sector in 0..SECTORS {
                let angle = sector as f32 / SECTORS as f32 * std::f32::consts::TAU;
                let (x, y) = (out * angle.cos(), out * angle.sin());
                let z = (1.0 - out * out).max(0.0).sqrt();
                mesh.colored_vertex(centre + vec2(x, y) * radius, self.at([x, y, z]));
            }
        }
        let index = |ring: u32, sector: u32| 1 + (ring - 1) * SECTORS + sector % SECTORS;
        for sector in 0..SECTORS {
            mesh.add_triangle(0, index(1, sector), index(1, sector + 1));
            for ring in 2..=RINGS {
                mesh.add_triangle(index(ring - 1, sector), index(ring, sector), index(ring, sector + 1));
                mesh.add_triangle(index(ring - 1, sector), index(ring, sector + 1), index(ring - 1, sector + 1));
            }
        }
        painter.add(Shape::mesh(mesh));
    }
}

/// The picture of the material `word`: a ball under one light, shaded as the table of materials says.
pub(super) fn material(painter: &Painter, rect: Rect, word: &str, t: &Tokens) {
    let (centre, radius) = (rect.center(), rect.width().min(rect.height()) / 2.0 - 5.0);
    let ink = Stroke::new(1.0, t.icon_ink);
    let ball = match word {
        "warm_matte" => Ball { tint: effect_art::WARM, ..Ball::material(1.0, 0.0, 1) },
        "plastic" => Ball::material(0.9, 0.4, 20),
        "metal" => Ball { own_highlight: true, ..Ball::material(0.7, 0.8, 40) },
        "dark_edge" => Ball { dark_rim: true, ..Ball::material(1.0, 0.0, 1) },
        "soft_edge" => Ball { soft_rim: true, ..Ball::material(1.0, 0.0, 1) },
        "flat" => Ball { ambient: 1.0, diffuse: 0.0, ..Ball::material(0.0, 0.0, 1) },
        "powder" => Ball::material(0.95, 0.1, 5),
        "translucent_powder" => Ball { alpha: 178, ..Ball::material(0.95, 0.1, 5) },
        "clear" => Ball { alpha: 102, ..Ball::material(0.5, 0.9, 60) },
        "wireframe" => {
            // Only the edges of the faces: the outline, two meridians and the equator.
            painter.circle_stroke(centre, radius, ink);
            for across in [0.45_f32, 0.85] {
                let ring: Vec<Pos2> = (0..32)
                    .map(|i| {
                        let a = i as f32 / 32.0 * std::f32::consts::TAU;
                        centre + vec2(a.cos() * radius * across, a.sin() * radius)
                    })
                    .collect();
                painter.add(Shape::closed_line(ring, ink));
            }
            painter.line_segment([centre - vec2(radius, 0.0), centre + vec2(radius, 0.0)], ink);
            return;
        }
        _ => Ball::material(1.0, 0.0, 1),
    };
    if ball.alpha < 255 {
        // A mark behind a surface that lets it through.
        painter.rect_filled(Rect::from_center_size(centre, vec2(radius * 1.6, 3.0)), CornerRadius::ZERO, t.icon_ink);
    }
    ball.paint(painter, centre, radius);
}

/// The picture of the light `word`: a grey ball lit as the table of lights says, the warm and cool lights in shades of their own.
pub(super) fn light(painter: &Painter, rect: Rect, word: &str) {
    let white = effect_art::WHITE;
    let ball = match word {
        "balance" => Ball::light(white, 0.6, 0.45),
        "soft" => Ball::light(white, 0.5, 0.55),
        "harsh" => Ball::light(white, 0.9, 0.15),
        "flood" => Ball::light(white, 0.8, 0.3),
        "contrasting" => Ball::light(white, 0.85, 0.2),
        "morning" => Ball::light(effect_art::MORNING, 0.7, 0.35),
        "sunrise" => Ball::light(effect_art::SUNRISE, 0.7, 0.35),
        "sunset" => Ball::light(effect_art::SUNSET, 0.7, 0.35),
        "chilly" => Ball::light(effect_art::CHILLY, 0.7, 0.35),
        "freezing" => Ball::light(effect_art::FREEZING, 0.7, 0.35),
        "flat" => Ball { specular: 0.0, ..Ball::light(white, 0.0, 1.0) },
        "two_point" => Ball { keys: [(UPPER_LEFT, 0.5), (UPPER_RIGHT, 0.5)], ..Ball::light(white, 0.5, 0.3) },
        "glow" => Ball::light(white, 0.3, 0.8),
        "bright_room" => Ball::light(white, 0.4, 0.7),
        // Three Point.
        _ => Ball::light(white, 0.75, 0.35),
    };
    ball.paint(painter, rect.center(), rect.width().min(rect.height()) / 2.0 - 5.0);
}

/// The mark on one of the nudge buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Face {
    Less,
    More,
    Left,
    Right,
    Up,
    Down,
    CounterClockwise,
    Clockwise,
    Narrow,
    Widen,
}

/// A filled head of an arrow at `tip`, pointing along `toward`.
fn head(painter: &Painter, tip: Pos2, toward: egui::Vec2, size: f32, ink: Color32) {
    let across = vec2(-toward.y, toward.x);
    let back = tip - toward * size;
    painter.add(Shape::convex_polygon(vec![tip, back + across * size * 0.8, back - across * size * 0.8], ink, Stroke::NONE));
}

/// Paints the mark of `face` in the middle of a button's rectangle. `Less` and `More` have words for their face and paint nothing here.
pub(super) fn nudge(painter: &Painter, rect: Rect, face: Face, ink: Color32) {
    let c = rect.center();
    let stroke = Stroke::new(1.3, ink);
    match face {
        Face::Less | Face::More => {}
        Face::Left => head(painter, c - vec2(3.5, 0.0), vec2(-1.0, 0.0), 6.5, ink),
        Face::Right => head(painter, c + vec2(3.5, 0.0), vec2(1.0, 0.0), 6.5, ink),
        Face::Up => head(painter, c - vec2(0.0, 3.5), vec2(0.0, -1.0), 6.5, ink),
        Face::Down => head(painter, c + vec2(0.0, 3.5), vec2(0.0, 1.0), 6.5, ink),
        Face::CounterClockwise | Face::Clockwise => {
            // Three quarters of a ring with a head at one end, mirrored for the other way. Screen angles grow clockwise.
            let radius = 5.0;
            let mirror = if face == Face::Clockwise { 1.0 } else { -1.0 };
            let at = |a: f32| c + vec2(mirror * a.cos(), a.sin()) * radius;
            let arc: Vec<Pos2> = (0..=18).map(|i| at(-std::f32::consts::FRAC_PI_2 * 0.2 + i as f32 / 18.0 * std::f32::consts::PI * 1.5)).collect();
            if let Some(first) = arc.first().copied() {
                head(painter, first + vec2(0.0, -2.5), vec2(0.0, -1.0), 4.5, ink);
            }
            painter.add(Shape::line(arc, stroke));
        }
        Face::Narrow | Face::Widen => {
            // Two rays from an eye, close together or wide apart.
            let spread = if face == Face::Narrow { 2.5 } else { 6.0 };
            let eye = c - vec2(5.5, 0.0);
            painter.line_segment([eye, c + vec2(5.5, -spread)], stroke);
            painter.line_segment([eye, c + vec2(5.5, spread)], stroke);
            painter.circle_filled(eye, 1.5, ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ten bevels the pane offers each draw the profile of their own type, no two alike, and No Bevel draws none.
    #[test]
    fn each_bevel_tile_draws_the_profile_of_its_type_and_no_two_are_alike() {
        let words = ["round", "relaxed_inset", "cross", "slant", "angle", "soft_round", "convex", "divot", "riblet", "hard_edge"];
        let drawn: Vec<Vec<(f32, f32)>> = words.iter().map(|word| bevel_edge(word).expect("a profile")).collect();
        for (i, own) in drawn.iter().enumerate() {
            let number = i64::from(bevel_type(words[i]).expect("a number"));
            let table: Vec<(f32, f32)> = table::profile(number).expect("the table's").into_iter().map(|(a, u)| (a as f32, u as f32)).collect();
            assert_eq!(own, &table, "{}", words[i]);
            assert!(drawn.iter().skip(i + 1).all(|other| other != own), "{} is drawn as another type is", words[i]);
        }
        assert!(bevel_edge("none").is_none() && bevel_edge("no such bevel").is_none());
    }
}
