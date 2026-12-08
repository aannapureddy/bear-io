//! The overworld: a stylized map of Seattle with the seven levels as stops along a path.
//! Drawn in window space like the other menus, from simple shapes (no art files).

use bear_core::{format_time, Hero, LevelId, Save};
use macroquad::prelude::*;

use crate::sprites::Sprites;

const WATER: Color = Color::new(0.14, 0.26, 0.40, 1.0);
const WATER_LIGHT: Color = Color::new(0.20, 0.34, 0.50, 1.0);
const LAND: Color = Color::new(0.27, 0.40, 0.29, 1.0);
const LAND_EDGE: Color = Color::new(0.20, 0.31, 0.23, 1.0);
const GOLD: Color = Color::new(1.0, 0.85, 0.25, 1.0);
const DIM: Color = Color::new(0.65, 0.68, 0.78, 1.0);
const LOCKED: Color = Color::new(0.38, 0.40, 0.48, 1.0);
const CLEARED: Color = Color::new(0.36, 0.80, 0.46, 1.0);

/// Convex pieces of land, in map coordinates (0 to 1): the north shore, downtown, the south,
/// and the east side of the lake. Lake Washington is drawn over the gap between them.
const LAND_PIECES: [&[(f32, f32)]; 4] = [
    &[
        (0.26, 0.06),
        (0.60, 0.06),
        (0.60, 0.34),
        (0.34, 0.34),
        (0.26, 0.22),
    ],
    &[
        (0.34, 0.30),
        (0.60, 0.30),
        (0.60, 0.62),
        (0.40, 0.62),
        (0.33, 0.46),
    ],
    &[
        (0.38, 0.58),
        (0.60, 0.58),
        (0.62, 1.0),
        (0.44, 1.0),
        (0.38, 0.80),
    ],
    &[
        (0.69, 0.05),
        (1.0, 0.05),
        (1.0, 1.0),
        (0.70, 1.0),
        (0.68, 0.50),
    ],
];

fn unit() -> f32 {
    screen_height().min(screen_width() * 9.0 / 16.0)
}

fn centered(text: &str, y: f32, size: f32, color: Color) {
    let m = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (screen_width() - m.width) / 2.0, y, size, color);
}

/// The window rectangle the map is drawn in: (x, y, width, height).
fn area() -> (f32, f32, f32, f32) {
    let (w, h) = (screen_width(), screen_height());
    (w * 0.04, h * 0.13, w * 0.92, h * 0.64)
}

/// A map coordinate in window pixels.
pub fn to_window((x, y): (f32, f32)) -> (f32, f32) {
    let (ax, ay, aw, ah) = area();
    (ax + x * aw, ay + y * ah)
}

/// Fill a convex polygon (a fan from its first corner).
fn fill(points: &[(f32, f32)], color: Color) {
    let p: Vec<Vec2> = points
        .iter()
        .map(|&pt| {
            let (x, y) = to_window(pt);
            vec2(x, y)
        })
        .collect();
    for i in 1..p.len() - 1 {
        draw_triangle(p[0], p[i], p[i + 1], color);
    }
}

/// Fill an ellipse given in map coordinates.
fn fill_ellipse(cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
    let pts: Vec<(f32, f32)> = (0..32)
        .map(|i| {
            let a = i as f32 / 32.0 * std::f32::consts::TAU;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect();
    fill(&pts, color);
}

/// Is `p` inside the convex polygon `poly` (corners in either winding)?
fn inside(poly: &[(f32, f32)], p: (f32, f32)) -> bool {
    let mut sign = 0.0f32;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let cross = (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
        if cross != 0.0 {
            if sign != 0.0 && sign * cross < 0.0 {
                return false;
            }
            sign = cross;
        }
    }
    true
}

/// How a level shows on the map.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Locked,
    Open,
    Cleared,
}

fn look(save: &Save, level: LevelId, unlocked: usize) -> Look {
    if level.index() >= unlocked {
        Look::Locked
    } else if save.is_cleared(level) {
        Look::Cleared
    } else {
        Look::Open
    }
}

/// Draw the overworld. `token` is where the hero stands, in map coordinates (it glides
/// toward the highlighted level), and `unlocked` how many levels are open.
pub fn draw_map(
    selected: LevelId,
    hero: Hero,
    token: (f32, f32),
    save: &Save,
    unlocked: usize,
    can_watch: bool,
    sprites: &Sprites,
) {
    clear_background(WATER);
    let (w, h) = (screen_width(), screen_height());
    let u = unit();
    let t = get_time() as f32;
    let (ax, ay, aw, ah) = area();

    // Slow wave lines on the water.
    for row in 0..9 {
        let y = ay + ah * (row as f32 + 0.5) / 9.0;
        for k in 0..6 {
            let x = ax + aw * ((k as f32 * 0.19 + row as f32 * 0.07 + t * 0.01) % 1.0);
            draw_line(x, y, x + u * 0.05, y, 2.0, WATER_LIGHT);
        }
    }
    // Land, with a darker rim, then the lake over the gap.
    for piece in LAND_PIECES {
        fill(piece, LAND_EDGE);
    }
    for piece in LAND_PIECES {
        let c = (
            piece.iter().map(|p| p.0).sum::<f32>() / piece.len() as f32,
            piece.iter().map(|p| p.1).sum::<f32>() / piece.len() as f32,
        );
        let inner: Vec<(f32, f32)> = piece
            .iter()
            .map(|p| (c.0 + (p.0 - c.0) * 0.96, c.1 + (p.1 - c.1) * 0.96))
            .collect();
        fill(&inner, LAND);
    }
    fill_ellipse(0.645, 0.50, 0.04, 0.30, WATER_LIGHT);
    // Trees and hills, scattered the same way every frame.
    for k in 0..90u32 {
        let r1 = ((k.wrapping_mul(2654435761) >> 8) % 1000) as f32 / 1000.0;
        let r2 = ((k.wrapping_mul(40503).wrapping_add(7919) >> 4) % 1000) as f32 / 1000.0;
        let (px, py) = (0.28 + r1 * 0.72, 0.06 + r2 * 0.92);
        let on_land = LAND_PIECES.iter().any(|piece| inside(piece, (px, py)));
        let in_lake = ((px - 0.645) / 0.04).powi(2) + ((py - 0.50) / 0.30).powi(2) < 1.1;
        if on_land && !in_lake {
            let (wx, wy) = to_window((px, py));
            draw_circle(wx, wy, u * 0.011, Color::new(0.20, 0.33, 0.24, 1.0));
        }
    }
    // The Space Needle, by Pike Place.
    let (nx, ny) = to_window((0.50, 0.30));
    draw_line(
        nx,
        ny,
        nx,
        ny - u * 0.08,
        3.0,
        Color::new(0.85, 0.88, 0.92, 1.0),
    );
    draw_circle(
        nx,
        ny - u * 0.08,
        u * 0.014,
        Color::new(0.85, 0.88, 0.92, 1.0),
    );
    // Mt. Rainier, behind its stop.
    let (rx, ry) = to_window(LevelId::Rainier.map_pos());
    let (mw, mh) = (u * 0.20, u * 0.17);
    draw_triangle(
        vec2(rx - mw / 2.0, ry + u * 0.03),
        vec2(rx + mw / 2.0, ry + u * 0.03),
        vec2(rx, ry - mh),
        Color::new(0.42, 0.45, 0.58, 1.0),
    );
    draw_triangle(
        vec2(rx - mw * 0.17, ry - mh * 0.65),
        vec2(rx + mw * 0.17, ry - mh * 0.65),
        vec2(rx, ry - mh),
        WHITE,
    );

    // The path from stop to stop, as dots: gold once the next stop is open. Two legs bend
    // out over the water (a ferry from Beacon Hill to Ballard, a hop over the top to the
    // Eastside) so the path does not run through the stops in between.
    for (i, pair) in LevelId::ALL.windows(2).enumerate() {
        let a = to_window(pair[0].map_pos());
        let b = to_window(pair[1].map_pos());
        let control = match i {
            3 => to_window((0.10, 0.58)),
            4 => to_window((0.58, -0.02)),
            _ => ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0),
        };
        let open = pair[1].index() < unlocked;
        let color = if open { GOLD } else { LOCKED };
        let at = |f: f32| {
            let g = 1.0 - f;
            (
                g * g * a.0 + 2.0 * g * f * control.0 + f * f * b.0,
                g * g * a.1 + 2.0 * g * f * control.1 + f * f * b.1,
            )
        };
        // Roughly the curve's length, from a few samples.
        let len: f32 = (0..8)
            .map(|k| {
                let (p, q) = (at(k as f32 / 8.0), at((k + 1) as f32 / 8.0));
                ((q.0 - p.0).powi(2) + (q.1 - p.1).powi(2)).sqrt()
            })
            .sum();
        let dots = (len / (u * 0.032)).max(2.0) as i32;
        for k in 1..dots {
            let (x, y) = at(k as f32 / dots as f32);
            draw_circle(x, y, u * 0.0065, color);
        }
    }

    // The stops.
    let radius = u * 0.034;
    for level in LevelId::ALL {
        let (x, y) = to_window(level.map_pos());
        let state = look(save, level, unlocked);
        let fill_color = match state {
            Look::Locked => LOCKED,
            Look::Open => GOLD,
            Look::Cleared => CLEARED,
        };
        if level == selected {
            let pulse = 1.0 + 0.12 * (t * 5.0).sin();
            draw_circle(x, y, radius * 1.45 * pulse, Color::new(1.0, 1.0, 1.0, 0.35));
        }
        draw_circle(x, y, radius, Color::new(0.08, 0.08, 0.14, 1.0));
        draw_circle(x, y, radius * 0.86, fill_color);
        let n = level.number().to_string();
        let m = measure_text(&n, None, (u * 0.05) as u16, 1.0);
        draw_text(
            &n,
            x - m.width / 2.0,
            y + u * 0.0175,
            u * 0.05,
            Color::new(0.08, 0.08, 0.14, 1.0),
        );
        match state {
            // A padlock: a body and a shackle.
            Look::Locked => {
                let (lx, ly) = (x + radius * 0.8, y + radius * 0.8);
                draw_circle_lines(lx, ly - u * 0.012, u * 0.011, 3.0, DIM);
                draw_rectangle(lx - u * 0.016, ly - u * 0.008, u * 0.032, u * 0.024, DIM);
            }
            // A star over a cleared stop.
            Look::Cleared => {
                draw_poly(x + radius * 0.9, y - radius * 0.9, 5, u * 0.018, 18.0, GOLD);
                // A perfect level (gold beans and gold time) wears a golden crown ring.
                if bear_core::medals::is_perfect(save.medals_for(level)) {
                    draw_circle_lines(x, y, radius * 1.18, 4.0, GOLD);
                    draw_circle_lines(x, y, radius * 1.34, 2.0, Color::new(1.0, 0.95, 0.6, 0.8));
                }
            }
            Look::Open => {}
        }
    }

    // The hero, standing at the token with a little hop.
    let (tx, ty) = to_window(token);
    let hop = ((t * 6.0).sin().abs()) * u * 0.008;
    let ticks = (t * 60.0) as u64;
    if !sprites.draw_portrait(hero, ticks, tx, ty - radius * 0.7 - hop, u * 0.105) {
        draw_circle(
            tx,
            ty - radius - hop,
            u * 0.02,
            crate::screens::hero_color(hero),
        );
    }

    // Header and the panel about the highlighted level.
    centered("Choose a level", h * 0.09, u * 0.07, WHITE);
    // The family: all three heroes, the one who plays this level lit (Q / E to swap).
    for (i, other) in Hero::ALL.into_iter().enumerate() {
        let x = w * 0.05 + i as f32 * u * 0.11;
        let chosen = other == hero;
        let (top, bottom) = (h * 0.015, h * 0.115);
        let backing = if chosen {
            Color::new(1.0, 0.85, 0.25, 0.35)
        } else {
            Color::new(0.05, 0.06, 0.12, 0.5)
        };
        draw_rectangle(x - u * 0.045, top, u * 0.09, bottom - top, backing);
        if chosen {
            draw_rectangle_lines(x - u * 0.045, top, u * 0.09, bottom - top, 3.0, GOLD);
        }
        let ticks = if chosen { (t * 60.0) as u64 } else { 0 };
        sprites.draw_portrait(other, ticks, x, bottom - u * 0.008, u * 0.075);
    }
    // With the touch buttons along the bottom edge the panel rides a little higher.
    let touch = crate::devices::touch_mode();
    let panel_y = ay + ah + h * 0.025 - if touch { h * 0.065 } else { 0.0 };
    draw_rectangle(
        w * 0.1,
        panel_y,
        w * 0.8,
        h * 0.15,
        Color::new(0.05, 0.06, 0.12, 0.82),
    );
    let state = look(save, selected, unlocked);
    centered(
        &format!("Level {}:  {}", selected.number(), selected.name()),
        panel_y + h * 0.05,
        u * 0.055,
        if state == Look::Locked { DIM } else { GOLD },
    );
    centered(selected.tagline(), panel_y + h * 0.09, u * 0.034, WHITE);
    let status = match state {
        Look::Locked => {
            let before = LevelId::ALL[selected.index() - 1];
            format!("Locked: clear {} first", before.name())
        }
        Look::Open => "Not cleared yet".to_string(),
        Look::Cleared => {
            let best = save.best_for(selected).map_or("-".to_string(), format_time);
            format!(
                "Cleared    best {}    most beans {}",
                best,
                save.best_beans_for(selected)
            )
        }
    };
    // The selected level's medals, at the panel's right edge.
    if state == Look::Cleared {
        use bear_core::medals::{best_bean_medal, best_time_medal};
        let bits = save.medals_for(selected);
        let (mx, my) = (w * 0.9 - u * 0.2, panel_y + h * 0.075);
        crate::screens::draw_medal(mx, my, u * 0.032, best_bean_medal(bits));
        crate::screens::draw_medal(mx + u * 0.085, my, u * 0.032, best_time_medal(bits));
        draw_text(
            "beans   time",
            mx - u * 0.032,
            my + u * 0.07,
            u * 0.025,
            DIM,
        );
    }
    centered(
        &status,
        panel_y + h * 0.128,
        u * 0.034,
        if state == Look::Locked { DIM } else { CLEARED },
    );
    if !touch {
        centered(
            if can_watch && state != Look::Locked {
                "A / D or W / S: choose   Q / E: swap hero   Enter: play   B: watch the bot   Esc: back"
            } else {
                "A / D or W / S: choose    Q / E: swap hero    Enter: play    Esc: back"
            },
            h * 0.985,
            u * 0.03,
            DIM,
        );
    }
}
