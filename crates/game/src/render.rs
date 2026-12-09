//! Greybox drawing: colored rectangles for tiles, markers and the player.
//! Replaced by sprites in M4 (issue #35 onward).

use bear_core::{
    EnemyKind, EnemyState, ItemKind, ProjKind, SpawnKind, Theme, Tier, Tile, World, TILE, VIEW_H,
    VIEW_W,
};
use macroquad::prelude::*;

use bear_core::{boss_pose_key, enemy_pose, gull, PIG_COLS};

use crate::screens::hero_color;
use crate::sprites::{Sprites, WorldArt};

/// Per-frame drawing inputs that are not part of the world: the hero's clip and
/// how far into it (from the animator).
#[derive(Clone, Copy)]
pub struct HeroLook {
    pub clip: Option<usize>,
    pub ticks: u64,
}

/// Cheap variant picker so neighbouring tiles do not repeat.
fn variant(col: i32, row: i32) -> u64 {
    ((col.wrapping_mul(7) ^ row.wrapping_mul(13)) & 1) as u64
}

/// Two parallax layers, glued to the ground line: slow far sky, faster market.
fn draw_parallax(art: WorldArt, sprites: &Sprites, cam_x: f32, ground_row: i32) {
    for (clip, factor) in [(art.bg_far, 0.12), (art.bg_mid, 0.4)] {
        let Some(clip) = clip else { continue };
        let Some((w, h)) = sprites.frame_size(clip) else {
            continue;
        };
        let y = ground_row as f32 * TILE as f32 - h;
        let mut x = cam_x - (cam_x * factor).rem_euclid(w);
        while x < cam_x + VIEW_W as f32 {
            sprites.draw_tl(clip, 0, x.round(), y);
            x += w;
        }
    }
}

/// Particles from [`bear_core::Juice`], in world space (call inside the world view).
pub fn draw_particles(juice: &bear_core::Juice) {
    use bear_core::Spark;
    for p in juice.particles() {
        let (rgb, size) = match p.kind {
            Spark::Dust => ((0.78, 0.72, 0.64), 3.0),
            Spark::Star => ((1.0, 0.86, 0.25), 3.0),
            Spark::Glint => ((1.0, 0.95, 0.55), 2.0),
            Spark::Ouch => ((1.0, 0.38, 0.27), 3.0),
            Spark::Burp => ((0.55, 0.85, 0.45), 4.0),
        };
        let fade = p.fade();
        // Shrink as they fade so a dying particle is a speck, not a smear.
        let s = (size * (0.5 + 0.5 * fade)).max(1.0).round();
        draw_rectangle(
            p.pos.x.round(),
            p.pos.y.round(),
            s,
            s,
            Color::new(rgb.0, rgb.1, rgb.2, fade.min(1.0)),
        );
    }
}

/// Seattle gags that do nothing but look good: the bronze pigs and the gull.
fn draw_gags(world: &World, sprites: &Sprites, theme: Theme) {
    // The bronze pigs and the fish-stall gull belong to Pike Place; the other places have
    // their own backdrops and no gags of this kind yet.
    if theme != Theme::Market {
        return;
    }
    let t = TILE as f32;
    let cam = world.camera();
    if let Some(pig) = sprites.pig {
        for col in PIG_COLS {
            let x = col as f32 * t + t / 2.0;
            if x > cam.x - 32.0 && x < cam.x + VIEW_W as f32 + 32.0 {
                // Sparkles twice a second, like a well-petted nose.
                sprites.draw(
                    pig,
                    60 * ((world.tick() / 30) % 2),
                    x,
                    10.0 * t,
                    false,
                    WHITE,
                );
            }
        }
    }
    if let Some(g) = gull(world.tick(), cam.x) {
        let clip = if g.fish {
            sprites.gull_fish
        } else {
            sprites.gull
        };
        if let Some(clip) = clip {
            sprites.draw(clip, world.tick(), g.x.round(), g.y.round(), false, WHITE);
        }
    }
}

/// Rain streaks, computed from the tick alone (no state, no allocation), in front
/// of everything. Toggled with R.
pub fn draw_rain(cam: &bear_core::Camera, tick: u64, theme: Theme) {
    const DROPS: u64 = 56;
    let [r, g, b, a] = theme.rain();
    let col = Color::new(r, g, b, a);
    for i in 0..DROPS {
        let x = (i * 37 + tick / 2) % (VIEW_W as u64 + 12);
        let y = (tick * (4 + i % 3) + i * 53) % (VIEW_H as u64 + 12);
        let (x, y) = (cam.x + x as f32 - 6.0, cam.y + y as f32 - 6.0);
        draw_line(x, y, x - 1.0, y + 4.0, 1.0, col);
    }
}

const SOLID: Color = Color::new(0.36, 0.33, 0.40, 1.0);
const SOLID_EDGE: Color = Color::new(0.48, 0.45, 0.54, 1.0);
const AWNING: Color = Color::new(0.85, 0.35, 0.30, 1.0);
const PIT: Color = Color::new(0.10, 0.30, 0.65, 1.0);
const CRATE: Color = Color::new(0.90, 0.72, 0.20, 1.0);
const CRATE_USED: Color = Color::new(0.38, 0.30, 0.18, 1.0);

/// Draw the level and player. The caller has already set the world camera.
/// Draw the level and player, then (in a level with an underground) the darkness over it.
/// The caller has already set the world camera.
/// How a variant's art is dyed (the base clip multiplied by this): the jogger runs teal, the
/// caffeinated Sleepy is a hot orange, pajamas are baby blue, and a crow is near-black.
fn variant_dye(v: bear_core::Variant) -> (f32, f32, f32) {
    use bear_core::Variant;
    match v {
        Variant::Standard => (1.0, 1.0, 1.0),
        Variant::Jogger => (0.55, 1.0, 0.95),
        Variant::Caffeinated => (1.0, 0.65, 0.35),
        Variant::Pajama => (0.7, 0.8, 1.0),
        Variant::Crow => (0.35, 0.35, 0.5),
        Variant::Drone => (0.7, 0.9, 1.0),
        Variant::Marmot => (1.0, 0.72, 0.5),
        Variant::Goat => (0.95, 0.95, 1.0),
        Variant::Vent => (0.7, 0.85, 1.0),
        Variant::Consultant => (0.62, 0.7, 0.85),
    }
}

/// The avalanche: a rolling wall of white snow from the left edge of the view to its front,
/// with a ragged churning lip and spindrift ahead of it.
fn draw_avalanche(world: &World) {
    let Some(front) = world.avalanche().and_then(|a| a.front()) else {
        return;
    };
    let cam = world.camera();
    let tick = world.tick() as f32;
    let left = cam.x - 4.0;
    if front <= left {
        return;
    }
    let (top, h) = (cam.y - 4.0, VIEW_H as f32 + 8.0);
    draw_rectangle(
        left,
        top,
        front - left,
        h,
        Color::new(0.92, 0.96, 1.0, 0.92),
    );
    // The lip: ragged billows that churn, in two shades.
    let mut y = top;
    let mut k = 0;
    while y < top + h {
        let bulge = 6.0 + 7.0 * ((tick * 0.12 + k as f32 * 1.7).sin() * 0.5 + 0.5);
        draw_rectangle(
            front - 1.0,
            y,
            bulge,
            10.0,
            Color::new(0.88, 0.94, 1.0, 0.92),
        );
        draw_rectangle(
            front + bulge - 3.0,
            y + 2.0,
            3.0,
            6.0,
            Color::new(0.78, 0.88, 0.98, 0.7),
        );
        y += 10.0;
        k += 1;
    }
    for i in 0..14 {
        let sx = front + 6.0 + ((tick * 1.6 + i as f32 * 23.0) % 40.0);
        let sy = top + ((i as f32 * 37.0 + tick * 0.7) % h);
        draw_rectangle(sx, sy, 2.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.6));
    }
}

pub fn draw_world(world: &World, sprites: &Sprites, look: HeroLook, theme: Theme) {
    draw_world_lit(world, sprites, look, theme);
    draw_water(world);
    draw_avalanche(world);
    if let Some(u) = theme.underground_row() {
        draw_darkness(world, u);
    }
}

/// A leaping salmon: a silver-pink body with a darker back, a tail and an eye, tilting with
/// its arc (nose up on the way out, nose down on the way back).
fn draw_salmon(m: &bear_core::movers::Mover, tick: u64) {
    let r = m.aabb(tick);
    let (a, b) = m.ends();
    let dir = if b.x >= a.x { 1.0 } else { -1.0 };
    let next = m.pos(tick + 1);
    let rising = next.y < m.pos(tick).y;
    let (x, y) = (r.x.round(), r.y.round());
    let body = Color::new(0.93, 0.62, 0.58, 1.0);
    let back = Color::new(0.36, 0.45, 0.55, 1.0);
    let belly = Color::new(0.98, 0.86, 0.82, 1.0);
    // The thin deck you stand on, then the fish hanging a little below it.
    draw_rectangle(x, y, r.w, 2.0, back);
    draw_rectangle(x + 1.0, y + 2.0, r.w - 2.0, 3.0, body);
    draw_rectangle(x + 2.0, y + 4.0, r.w - 6.0, 2.0, belly);
    let (tail_x, nose_x) = if dir > 0.0 {
        (x - 4.0, x + r.w)
    } else {
        (x + r.w, x - 3.0)
    };
    let tilt = if rising { -1.0 } else { 1.0 };
    draw_rectangle(tail_x, y + 1.0 - tilt, 4.0, 2.0, back);
    draw_rectangle(tail_x, y + 4.0 - tilt, 4.0, 2.0, back);
    draw_rectangle(nose_x, y + 2.0 + tilt * 0.0, 3.0, 3.0, body);
    let eye_x = if dir > 0.0 { x + r.w - 5.0 } else { x + 4.0 };
    draw_rectangle(eye_x, y + 2.0, 1.0, 1.0, Color::new(0.05, 0.05, 0.08, 1.0));
}

/// Swimmable water, drawn over everything so the hero is seen through it: a translucent blue
/// body, a bright wavy surface line and a few shimmering flecks.
fn draw_water(world: &World) {
    let cam = world.camera();
    let (map, t, tick) = (world.map(), TILE as f32, world.tick());
    let c0 = ((cam.x / t).floor() as i32 - 1).max(0);
    let c1 = (((cam.x + VIEW_W as f32) / t).ceil() as i32 + 1).min(map.width() as i32);
    let r0 = ((cam.y / t).floor() as i32 - 1).max(0);
    let r1 = (((cam.y + VIEW_H as f32) / t).ceil() as i32 + 1).min(map.height() as i32);
    let body = Color::new(0.16, 0.50, 0.68, 0.42);
    let deep = Color::new(0.08, 0.26, 0.45, 0.20);
    let foam = Color::new(0.80, 0.94, 1.0, 0.85);
    for row in r0..r1 {
        for col in c0..c1 {
            if !map.is_water(col, row) {
                continue;
            }
            let (x, y) = (col as f32 * t, row as f32 * t);
            draw_rectangle(x, y, t, t, body);
            if map.is_water(col, row + 1) {
                draw_rectangle(x, y + t - 4.0, t, 4.0, deep);
            }
            if !map.is_water(col, row - 1) {
                // The surface: a line that bobs a pixel either way along its length.
                for i in 0..16 {
                    let phase = ((tick / 8) as i32 + col * 16 + i) / 4;
                    let dy = if phase % 2 == 0 { 0.0 } else { 1.0 };
                    draw_rectangle(x + i as f32, y + dy, 1.0, 2.0, foam);
                }
            } else if (col * 7 + row * 13 + (tick / 20) as i32) % 9 == 0 {
                draw_rectangle(x + 5.0, y + 6.0, 2.0, 1.0, foam);
            }
        }
    }
}

/// The underground's back wall: dark old brick, fixed to the world (no parallax: you are
/// inside it), from the first underground row down.
fn draw_underground_wall(cam: &bear_core::Camera, first_row: i32) {
    let top = first_row as f32 * TILE as f32;
    let y0 = cam.y.max(top);
    let y1 = cam.y + VIEW_H as f32;
    if y1 <= y0 {
        return;
    }
    let (brick, mortar) = (
        Color::new(0.16, 0.12, 0.15, 1.0),
        Color::new(0.10, 0.08, 0.10, 1.0),
    );
    draw_rectangle(cam.x, y0, VIEW_W as f32, y1 - y0, brick);
    let first = (y0 / 8.0).floor() as i32;
    let last = (y1 / 8.0).ceil() as i32;
    for r in first..last {
        let y = r as f32 * 8.0;
        draw_rectangle(cam.x, y, VIEW_W as f32, 1.0, mortar);
        // Staggered vertical joints, 16 px apart.
        let shift = if r % 2 == 0 { 0.0 } else { 8.0 };
        let mut x = (cam.x / 16.0).floor() * 16.0 + shift;
        while x < cam.x + VIEW_W as f32 {
            draw_rectangle(x, y, 1.0, 8.0, mortar);
            x += 16.0;
        }
    }
}

/// How dark the underground is, 0 to 1.
const UNDERGROUND_DARK: f32 = 0.80;
/// The hero's lantern, and a hanging lamp: radius in px (full light inside 40% of it).
const LANTERN: f32 = 88.0;
const LAMP: f32 = 60.0;
/// The boss's glow and the glow around a thrown or racing hazard, radius in px.
const BOSS_GLOW: f32 = 110.0;
const SHOT_GLOW: f32 = 36.0;

/// Darkness over everything below the street: a coarse grid of black cells whose opacity
/// falls off around the player's lantern and the level's hanging lamps. Quantised to a few
/// steps so it looks dithered rather than smooth. It fades in over the first 24 px under the
/// street, so you can see the shaft light up as you go down.
fn draw_darkness(world: &World, first_row: i32) {
    const CELL: f32 = 4.0;
    let cam = world.camera();
    let top = first_row as f32 * TILE as f32;
    if cam.y + (VIEW_H as f32) <= top {
        return;
    }
    let me = world.player().center();
    let lights: Vec<((f32, f32), f32)> = std::iter::once(((me.x, me.y), LANTERN))
        .chain(
            world
                .map()
                .spawns()
                .iter()
                .filter(|s| s.kind == SpawnKind::Lamp)
                .map(|s| {
                    let t = TILE as f32;
                    (((s.col as f32 + 0.5) * t, (s.row as f32 + 0.5) * t), LAMP)
                }),
        )
        .collect();
    // What can hurt you glows enough to be read: the boss (its eyes and crown catch the
    // light) and everything it or the enemies throw. Ordinary enemies stay in the shadows.
    let mut lights = lights;
    if let Some(boss) = world.boss().filter(|b| b.is_started() && !b.is_defeated()) {
        let c = boss.center();
        lights.push(((c.x, c.y), BOSS_GLOW));
    }
    for p in world.projectiles() {
        let b = p.aabb();
        lights.push(((b.x + b.w / 2.0, b.y + b.h / 2.0), SHOT_GLOW));
    }
    let falloff = |d: f32, radius: f32| 1.0 - ((d - radius * 0.4) / (radius * 0.6)).clamp(0.0, 1.0);
    for cy in 0..(VIEW_H as f32 / CELL) as i32 {
        let wy = cam.y + cy as f32 * CELL + CELL / 2.0;
        let depth = ((wy - top) / 24.0).clamp(0.0, 1.0);
        if depth <= 0.0 {
            continue;
        }
        for cx in 0..(VIEW_W as f32 / CELL) as i32 {
            let wx = cam.x + cx as f32 * CELL + CELL / 2.0;
            let mut light = 0.0f32;
            for (at, radius) in &lights {
                let (dx, dy) = (wx - at.0, wy - at.1);
                if dx.abs() < *radius && dy.abs() < *radius {
                    light = light.max(falloff((dx * dx + dy * dy).sqrt(), *radius));
                }
            }
            let a = depth * UNDERGROUND_DARK * (1.0 - light);
            let a = (a * 6.0).round() / 6.0;
            if a > 0.0 {
                draw_rectangle(
                    cam.x + cx as f32 * CELL,
                    cam.y + cy as f32 * CELL,
                    CELL,
                    CELL,
                    Color::new(0.02, 0.01, 0.04, a),
                );
            }
        }
    }
}

fn draw_world_lit(world: &World, sprites: &Sprites, look: HeroLook, theme: Theme) {
    let [r, g, b] = theme.sky();
    clear_background(Color::new(r, g, b, 1.0));
    let cam = world.camera();
    let t = TILE as f32;
    let map = world.map();
    let art = sprites.art(theme);
    draw_parallax(art, sprites, cam.x, theme.ground_row());
    if let Some(u) = theme.underground_row() {
        draw_underground_wall(cam, u);
    }
    // A tile from art if present (variant picks a static frame), else the greybox rect.
    let tile = |clip: Option<usize>, ticks: u64, x: f32, y: f32| {
        clip.is_some_and(|c| sprites.draw_tl(c, ticks, x, y))
    };

    // Only the columns that can be on screen.
    let c0 = ((cam.x / t).floor() as i32 - 1).max(0);
    let c1 = (((cam.x + VIEW_W as f32) / t).ceil() as i32 + 1).min(map.width() as i32);
    let rows = ((cam.y + VIEW_H as f32) / t).ceil() as i32 + 1;

    let r0 = ((cam.y / t).floor() as i32 - 1).max(0);
    let under = theme.underground_row().unwrap_or(i32::MAX);
    for row in r0..rows.min(map.height() as i32) {
        for col in c0..c1 {
            let (x, y) = (col as f32 * t, row as f32 * t);
            match map.tile_at(col, row) {
                // Swimmable water is drawn over everything, by `draw_water`.
                Tile::Empty | Tile::Water => {}
                Tile::Solid | Tile::Secret => {
                    let open_above = !map.is_solid(col, row - 1);
                    let clip = match (open_above, row >= under) {
                        (true, true) => art.under_top.or(art.solid_top),
                        (false, true) => art.under_mid.or(art.solid_mid),
                        (true, false) => art.solid_top,
                        (false, false) => art.solid_mid,
                    };
                    if !tile(clip, 60 * variant(col, row), x, y) {
                        draw_rectangle(x, y, t, t, SOLID);
                        // 1px top highlight when open above, so single tiles read as blocks.
                        if open_above {
                            draw_rectangle(x, y, t, 1.0, SOLID_EDGE);
                        }
                    }
                    // A secret wall: the faintest hairline cracks, for the sharp-eyed.
                    if map.tile_at(col, row) == Tile::Secret {
                        let crack = Color::new(0.0, 0.0, 0.0, 0.22);
                        draw_rectangle(x + 5.0, y + 3.0, 1.0, 5.0, crack);
                        draw_rectangle(x + 6.0, y + 8.0, 3.0, 1.0, crack);
                        draw_rectangle(x + 9.0, y + 9.0, 1.0, 4.0, crack);
                    }
                }
                Tile::Gate | Tile::GateOpen => {
                    let closed = map.tile_at(col, row) == Tile::Gate;
                    let warn = bear_core::lockworks::gate_warning(col, world.tick());
                    let blink = warn && (world.tick() / 6) % 2 == 0;
                    let steel = Color::new(0.30, 0.38, 0.46, 1.0);
                    let steel_hi = Color::new(0.47, 0.58, 0.68, 1.0);
                    let hazard = Color::new(0.88, 0.69, 0.19, 1.0);
                    if closed {
                        let a = if blink && !crate::options::reduce_flash() {
                            0.45
                        } else {
                            1.0
                        };
                        draw_rectangle(x, y, t, t, Color::new(0.30, 0.38, 0.46, a));
                        draw_rectangle(x, y, 2.0, t, Color::new(0.47, 0.58, 0.68, a));
                        draw_rectangle(x + t - 2.0, y, 2.0, t, Color::new(0.17, 0.22, 0.28, a));
                        for k in 0..4 {
                            let yy = y + 1.0 + k as f32 * 4.0;
                            draw_rectangle(
                                x + 4.0,
                                yy,
                                8.0,
                                2.0,
                                Color::new(0.88, 0.69, 0.19, a * 0.9),
                            );
                        }
                    } else {
                        // Open: just the two posts it slides between, blinking if about to shut.
                        let a = if blink && !crate::options::reduce_flash() {
                            1.0
                        } else {
                            0.55
                        };
                        draw_rectangle(
                            x,
                            y,
                            2.0,
                            t,
                            Color::new(steel_hi.r, steel_hi.g, steel_hi.b, a),
                        );
                        draw_rectangle(
                            x + t - 2.0,
                            y,
                            2.0,
                            t,
                            Color::new(steel.r, steel.g, steel.b, a),
                        );
                        if warn {
                            draw_rectangle(
                                x + 5.0,
                                y + 6.0,
                                6.0,
                                2.0,
                                Color::new(hazard.r, hazard.g, hazard.b, 0.8),
                            );
                        }
                    }
                }
                Tile::OneWay => {
                    let plank = if row >= under {
                        art.under_awning.or(art.awning)
                    } else {
                        art.awning
                    };
                    if !tile(plank, 60 * (col & 1) as u64, x, y) {
                        draw_rectangle(x, y, t, 4.0, AWNING);
                    }
                }
                Tile::Pit => {
                    let surface = map.tile_at(col, row - 1) != Tile::Pit;
                    let drawn = if surface {
                        tile(art.water_top, world.tick(), x, y)
                    } else {
                        tile(art.water_deep, 60 * variant(col, row), x, y)
                    };
                    if !drawn {
                        draw_rectangle(x, y, t, t, PIT);
                    }
                }
                Tile::Fragile if tile(art.fragile, 0, x, y) => {}
                Tile::Fragile => {
                    // Cracked planks: breakable by a powered dash.
                    draw_rectangle(x, y, t, t, Color::new(0.62, 0.45, 0.25, 1.0));
                    draw_rectangle(x, y + 5.0, t, 1.0, Color::new(0.30, 0.20, 0.10, 1.0));
                    draw_rectangle(x, y + 10.0, t, 1.0, Color::new(0.30, 0.20, 0.10, 1.0));
                    draw_rectangle(
                        x + 7.0,
                        y + 2.0,
                        1.0,
                        12.0,
                        Color::new(0.30, 0.20, 0.10, 1.0),
                    );
                }
                Tile::Crate => {
                    let opened = world.crate_opened(col, row);
                    let clip = if opened {
                        art.crate_used
                    } else {
                        art.crate_full
                    };
                    if tile(clip, 0, x, y) {
                    } else if opened {
                        draw_rectangle(x, y, t, t, CRATE_USED);
                    } else {
                        draw_rectangle(x, y, t, t, CRATE);
                        draw_rectangle(x + 6.0, y + 4.0, 4.0, 8.0, SOLID);
                    }
                }
            }
        }
    }

    // Static markers: the "press X" keycaps. Everything else placed by the level
    // (enemies, items, flags, the door) is drawn from live world state below.
    for s in map.spawns().iter().filter(|s| s.kind.is_hint()) {
        // A keycap bobbing gently: "press this here".
        let bob = ((world.tick() / 20) % 2) as f32;
        let (x, y) = (s.col as f32 * t + 1.0, s.row as f32 * t + 1.0 - bob);
        draw_rectangle(x, y, 14.0, 14.0, Color::new(0.93, 0.91, 0.85, 1.0));
        draw_rectangle(x, y + 12.0, 14.0, 2.0, Color::new(0.60, 0.55, 0.50, 1.0));
        let px =
            |dx: f32, dy: f32, w: f32, h: f32, c: Color| draw_rectangle(x + dx, y + dy, w, h, c);
        match s.kind {
            // An S over a down arrow: hold it to crouch.
            SpawnKind::HintDuck => {
                for (dx, dy) in [
                    (2.0, 1.0),
                    (3.0, 1.0),
                    (1.0, 2.0),
                    (2.0, 3.0),
                    (3.0, 4.0),
                    (1.0, 5.0),
                    (2.0, 5.0),
                ] {
                    px(dx + 4.0, dy, 1.0, 1.0, BLACK);
                }
                px(6.0, 7.0, 2.0, 3.0, BLACK);
                px(4.0, 9.0, 6.0, 1.0, BLACK);
                px(5.0, 10.0, 4.0, 1.0, BLACK);
                px(6.0, 11.0, 2.0, 1.0, BLACK);
            }
            // A big down arrow over a bar: S and Space together, falling.
            SpawnKind::HintPound => {
                px(6.0, 1.0, 2.0, 5.0, BLACK);
                px(3.0, 5.0, 8.0, 1.0, BLACK);
                px(4.0, 6.0, 6.0, 1.0, BLACK);
                px(5.0, 7.0, 4.0, 1.0, BLACK);
                px(6.0, 8.0, 2.0, 1.0, BLACK);
                px(2.0, 10.0, 10.0, 2.0, Color::new(0.30, 0.28, 0.26, 1.0));
            }
            // A little umbrella: hold Space while falling.
            SpawnKind::HintGlide => {
                let teal = Color::new(0.18, 0.66, 0.72, 1.0);
                px(3.0, 2.0, 8.0, 2.0, teal);
                px(2.0, 4.0, 10.0, 2.0, teal);
                px(1.0, 6.0, 12.0, 1.0, Color::new(0.11, 0.50, 0.56, 1.0));
                px(6.0, 7.0, 2.0, 4.0, BLACK);
                px(4.0, 10.0, 3.0, 1.0, BLACK);
            }
            _ => {
                for k in 0..8 {
                    let k = k as f32;
                    px(3.0 + k, 2.0 + k, 1.0, 1.0, BLACK);
                    px(10.0 - k, 2.0 + k, 1.0, 1.0, BLACK);
                }
            }
        }
    }

    // Loose boulders: a rock perched on a cliff lip that shakes before it lets go.
    for s in map
        .spawns()
        .iter()
        .filter(|s| s.kind == SpawnKind::Rockfall)
    {
        let (x, y) = (s.col as f32 * t, s.row as f32 * t);
        let shake = match world.rock_tell(s.col, s.row) {
            Some(p) => ((world.tick() % 4) as f32 - 1.5) * (0.5 + p),
            None => 0.0,
        };
        draw_rectangle(x + 1.0, y, 14.0, 3.0, Color::new(0.42, 0.40, 0.48, 1.0));
        if world.rock_tell(s.col, s.row).is_some() {
            draw_rectangle(
                x + 4.0 + shake,
                y + 3.0,
                8.0,
                8.0,
                Color::new(0.50, 0.48, 0.56, 1.0),
            );
            draw_rectangle(
                x + 5.0 + shake,
                y + 4.0,
                3.0,
                2.0,
                Color::new(0.68, 0.66, 0.74, 1.0),
            );
        }
    }

    // Ice: a glossy blue-white sheen over the floor tile under the marker.
    for s in map.spawns().iter().filter(|s| s.kind == SpawnKind::Ice) {
        let (x, y) = (s.col as f32 * t, (s.row + 1) as f32 * t);
        draw_rectangle(x, y, t, 3.0, Color::new(0.70, 0.88, 0.98, 0.85));
        draw_rectangle(x, y, t, 1.0, Color::new(1.0, 1.0, 1.0, 0.9));
        let glint = ((world.tick() / 10 + s.col as u64 * 3) % 4) as f32;
        draw_rectangle(x + 3.0 + glint * 3.0, y + 1.0, 2.0, 1.0, WHITE);
    }

    // Wind gusts: pale streaks racing the way it blows.
    for s in map
        .spawns()
        .iter()
        .filter(|s| matches!(s.kind, SpawnKind::GustLeft | SpawnKind::GustRight))
    {
        let dir = if s.kind == SpawnKind::GustRight {
            1.0
        } else {
            -1.0
        };
        let (x, y) = (s.col as f32 * t, s.row as f32 * t);
        let phase = ((world.tick() as f32 * 0.8 * dir) + s.col as f32 * 5.0 + s.row as f32 * 3.0)
            .rem_euclid(t);
        for k in 0..2 {
            let yy = y + 3.0 + k as f32 * 7.0;
            let sx = x + (phase + k as f32 * 6.0).rem_euclid(t);
            draw_rectangle(sx, yy, 5.0, 1.0, Color::new(0.95, 0.98, 1.0, 0.35));
        }
    }

    // Conveyor belts: a dark band over the floor with chevrons sliding along it.
    for s in map
        .spawns()
        .iter()
        .filter(|s| matches!(s.kind, SpawnKind::BeltRight | SpawnKind::BeltLeft))
    {
        let (x, y) = (s.col as f32 * t, (s.row + 1) as f32 * t);
        let dir = if s.kind == SpawnKind::BeltRight {
            1.0
        } else {
            -1.0
        };
        draw_rectangle(x, y - 3.0, t, 3.0, Color::new(0.16, 0.18, 0.22, 1.0));
        let slide = ((world.tick() / 4) % 8) as f32;
        for k in 0..2 {
            let cx = x + ((k as f32 * 8.0 + dir * slide).rem_euclid(t));
            draw_rectangle(cx, y - 2.0, 2.0, 1.0, Color::new(0.95, 0.80, 0.30, 1.0));
        }
    }

    // Standing desks: a bright top on a spring, a little taller than a floor tile's lip.
    for s in map.spawns().iter().filter(|s| s.kind == SpawnKind::Spring) {
        let (x, y) = (s.col as f32 * t, (s.row + 1) as f32 * t);
        let top = Color::new(0.95, 0.80, 0.45, 1.0);
        draw_rectangle(
            x + 1.0,
            y - 9.0,
            14.0,
            3.0,
            Color::new(0.15, 0.20, 0.30, 1.0),
        );
        draw_rectangle(x + 1.0, y - 8.0, 14.0, 1.0, top);
        draw_rectangle(
            x + 4.0,
            y - 6.0,
            1.0,
            6.0,
            Color::new(0.35, 0.40, 0.48, 1.0),
        );
        draw_rectangle(
            x + 11.0,
            y - 6.0,
            1.0,
            6.0,
            Color::new(0.35, 0.40, 0.48, 1.0),
        );
        for k in 0..3 {
            draw_rectangle(
                x + 6.0,
                y - 5.0 + k as f32 * 2.0,
                4.0,
                1.0,
                Color::new(0.75, 0.78, 0.82, 1.0),
            );
        }
    }

    // Hanging lamps: a chain and a lantern (the darkness pass makes them glow).
    for s in map.spawns().iter().filter(|s| s.kind == SpawnKind::Lamp) {
        let (x, y) = (s.col as f32 * t, s.row as f32 * t);
        let sway = ((world.tick() / 40 + s.col as u64) % 2) as f32;
        draw_rectangle(x + 8.0, y, 1.0, 6.0, Color::new(0.30, 0.28, 0.32, 1.0));
        draw_rectangle(
            x + 5.0 + sway,
            y + 6.0,
            7.0,
            7.0,
            Color::new(0.45, 0.35, 0.18, 1.0),
        );
        draw_rectangle(
            x + 6.0 + sway,
            y + 7.0,
            5.0,
            5.0,
            Color::new(1.0, 0.86, 0.45, 1.0),
        );
        draw_rectangle(
            x + 7.0 + sway,
            y + 8.0,
            2.0,
            2.0,
            Color::new(1.0, 0.98, 0.85, 1.0),
        );
    }

    // Moving platforms: a faint track line, then the deck (greybox until the theme draws it).
    for m in world.movers() {
        if m.is_salmon() {
            if m.is_active(world.tick()) {
                draw_salmon(m, world.tick());
            }
            continue;
        }
        let (a, b) = m.ends();
        let w = m.size().x;
        let (ax, ay) = (a.x + w / 2.0, a.y + 3.0);
        let (bx, by) = (b.x + w / 2.0, b.y + 3.0);
        draw_line(ax, ay, bx, by, 1.0, Color::new(0.85, 0.9, 0.95, 0.18));
        let r = m.aabb(world.tick());
        if let Some(clip) = art.mover {
            if sprites.draw_tl(clip, 0, r.x.round(), r.y.round()) {
                continue;
            }
        }
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.45, 0.30, 0.18, 1.0));
        draw_rectangle(r.x, r.y, r.w, 2.0, Color::new(0.70, 0.52, 0.32, 1.0));
        draw_rectangle(r.x, r.y + r.h - 1.0, r.w, 1.0, BLACK);
    }

    // Checkpoint flags: a pole with a pennant that turns green once reached.
    for f in world.flags() {
        let (x, y) = (f.col as f32 * t, (f.row - 1) as f32 * t);
        let clip = if f.reached { art.flag_on } else { art.flag_off };
        if tile(clip, world.tick(), x, y) {
            continue;
        }
        draw_rectangle(x + 4.0, y, 2.0, 2.0 * t, Color::new(0.85, 0.85, 0.9, 1.0));
        let pennant = if f.reached {
            GREEN
        } else {
            Color::new(0.55, 0.55, 0.62, 1.0)
        };
        draw_rectangle(x + 6.0, y + 1.0, 8.0, 5.0, pennant);
        draw_rectangle(x + 6.0, y + 6.0, 5.0, 2.0, pennant);
    }

    // The boss door: a shimmering gate until it closes behind you.
    if let Some(door) = world.door() {
        if !door.crossed {
            let x = door.col as f32 * t;
            let shimmer = ((world.tick() / 6) % 2) as f32 * 4.0;
            for k in 0..(map.height() as i32 - 2) * 2 {
                let y = k as f32 * 8.0 + shimmer;
                draw_rectangle(x, y, 2.0, 4.0, Color::new(1.0, 0.85, 0.2, 0.7));
            }
        }
    }

    // Enemies (live state).
    draw_gags(world, sprites, theme);

    for (i, e) in world.enemies().iter().enumerate() {
        let (x, y) = (e.pos.x.round(), e.pos.y.round());
        let (w, h) = (e.size().x, e.size().y);
        // Sprite art when available; the rectangle drawing below is the fallback.
        if let Some(clip) = sprites.enemy_clip(e.kind, enemy_pose(&e.state)) {
            if e.kind == EnemyKind::Spider {
                let thread_x = (e.home().x + w / 2.0).round();
                let top = e.home().y.round();
                if y > top {
                    draw_rectangle(
                        thread_x,
                        top,
                        1.0,
                        y - top,
                        Color::new(0.85, 0.85, 0.9, 1.0),
                    );
                }
            }
            let alpha = if matches!(e.state, EnemyState::Shuffle(_)) {
                0.55
            } else {
                1.0
            };
            // Each flavour of Sleepy (and the crow) is the base art dyed to tell it apart.
            let (r, g, b) = variant_dye(e.variant);
            let tint = Color::new(r, g, b, alpha);
            let ticks = world.tick() + i as u64 * 11;
            if sprites.draw(clip, ticks, x + w / 2.0, y + h, e.facing < 0, tint) {
                continue;
            }
        }
        match e.kind {
            EnemyKind::Barista | EnemyKind::Fishmonger | EnemyKind::Sailor => {
                let tick = world.tick();
                let shuffling = matches!(e.state, EnemyState::Shuffle(_));
                let alpha = if shuffling { 0.55 } else { 1.0 };
                let barista = e.kind == EnemyKind::Barista;
                let face = f32::from(e.facing);
                // Apron / waders over a shirt, head, and a hat.
                let (apron, hat) = if e.kind == EnemyKind::Sailor {
                    (
                        Color::new(0.14, 0.25, 0.42, alpha),
                        Color::new(0.95, 0.95, 0.95, alpha),
                    )
                } else if barista {
                    (
                        Color::new(0.20, 0.45, 0.30, alpha),
                        Color::new(0.25, 0.18, 0.12, alpha),
                    )
                } else {
                    (
                        Color::new(0.90, 0.80, 0.20, alpha),
                        Color::new(0.95, 0.85, 0.25, alpha),
                    )
                };
                draw_rectangle(x + 1.0, y + 6.0, w - 2.0, h - 6.0, apron);
                draw_rectangle(
                    x + 3.0,
                    y + 1.0,
                    8.0,
                    6.0,
                    Color::new(0.90, 0.74, 0.60, alpha),
                );
                draw_rectangle(x + 2.0, y, 10.0, 2.0, hat);
                draw_rectangle(x + 5.0 + face * 2.0, y + 4.0, 2.0, 1.0, BLACK);
                // Windup: arm cocked back with the thing about to be thrown.
                let winding = matches!(e.state, EnemyState::Windup(_));
                let hand_y = if winding { y - 3.0 } else { y + 8.0 };
                let hand_x = x + w / 2.0 + face * 7.0;
                if barista {
                    draw_rectangle(hand_x - 2.0, hand_y, 5.0, 5.0, WHITE);
                    draw_rectangle(
                        hand_x - 2.0,
                        hand_y,
                        5.0,
                        1.0,
                        Color::new(0.45, 0.28, 0.15, 1.0),
                    );
                } else {
                    draw_rectangle(
                        hand_x - 4.0,
                        hand_y + 1.0,
                        9.0,
                        4.0,
                        Color::new(0.55, 0.70, 0.85, 1.0),
                    );
                    draw_rectangle(
                        hand_x + 4.0 * face,
                        hand_y,
                        2.0,
                        6.0,
                        Color::new(0.55, 0.70, 0.85, 1.0),
                    );
                }
                if let EnemyState::Bonked(_) = e.state {
                    for k in 0..3 {
                        let a = (tick as f32 * 0.25) + k as f32 * 2.1;
                        draw_rectangle(
                            x + 6.0 + a.cos() * 7.0,
                            y - 3.0 + a.sin() * 2.0,
                            2.0,
                            2.0,
                            YELLOW,
                        );
                    }
                }
            }
            EnemyKind::TechBro => {
                let tick = world.tick();
                let shuffling = matches!(e.state, EnemyState::Shuffle(_));
                let alpha = if shuffling { 0.55 } else { 1.0 };
                let riding = !e.is_bonked();
                let face = f32::from(e.facing);
                let steel = Color::new(0.75, 0.75, 0.80, 1.0);
                // Scooter deck and wheels, only while he still has it.
                if riding {
                    draw_rectangle(x - 1.0, y + h - 3.0, w + 2.0, 2.0, steel);
                    draw_rectangle(x - 1.0, y + h - 2.0, 3.0, 2.0, BLACK);
                    draw_rectangle(x + w - 2.0, y + h - 2.0, 3.0, 2.0, BLACK);
                    // Handlebar post on the facing side.
                    let post = if face > 0.0 { x + w - 2.0 } else { x + 1.0 };
                    draw_rectangle(post, y + 8.0, 1.0, h - 11.0, steel);
                }
                // Vest, shirt, gelled hair.
                draw_rectangle(
                    x + 2.0,
                    y + 6.0,
                    w - 4.0,
                    8.0,
                    Color::new(0.20, 0.30, 0.45, alpha),
                );
                draw_rectangle(
                    x + 4.0,
                    y + 6.0,
                    w - 8.0,
                    4.0,
                    Color::new(0.85, 0.88, 0.92, alpha),
                );
                draw_rectangle(x + 3.0, y, 8.0, 6.0, Color::new(0.90, 0.74, 0.60, alpha));
                draw_rectangle(
                    x + 3.0,
                    y - 1.0,
                    8.0,
                    2.0,
                    Color::new(0.15, 0.10, 0.05, alpha),
                );
                draw_rectangle(x + 5.0 + face * 2.0, y + 3.0, 2.0, 1.0, BLACK);
                if let EnemyState::Skid(_) = e.state {
                    // Sparks off the wheels.
                    let s = (tick / 2 % 3) as f32;
                    draw_rectangle(
                        x + w / 2.0 - face * (w / 2.0 + 2.0 + s),
                        y + h - 4.0 - s,
                        2.0,
                        2.0,
                        YELLOW,
                    );
                    draw_rectangle(
                        x + w / 2.0 - face * (w / 2.0 + 5.0 + s),
                        y + h - 2.0,
                        2.0,
                        1.0,
                        WHITE,
                    );
                }
                if let EnemyState::Bonked(_) = e.state {
                    for k in 0..3 {
                        let a = (tick as f32 * 0.25) + k as f32 * 2.1;
                        draw_rectangle(
                            x + 6.0 + a.cos() * 7.0,
                            y - 4.0 + a.sin() * 2.0,
                            2.0,
                            2.0,
                            YELLOW,
                        );
                    }
                }
            }
            EnemyKind::Junkie => {
                let tick = world.tick();
                let (nod, wake, shuffling) = (
                    matches!(e.state, EnemyState::Nod(_)),
                    matches!(e.state, EnemyState::Wake(_)),
                    matches!(e.state, EnemyState::Shuffle(_)),
                );
                let alpha = if shuffling { 0.55 } else { 1.0 };
                let coat = Color::new(0.50, 0.42, 0.30, alpha);
                let skin = Color::new(0.90, 0.74, 0.60, alpha);
                // Slumped when nodding: shorter, head tipped forward.
                let slump = if nod { 3.0 } else { 0.0 };
                draw_rectangle(x, y + 6.0 + slump, w, h - 6.0 - slump, coat);
                draw_rectangle(x + 2.0 + slump, y + slump, 8.0, 6.0, skin);
                draw_rectangle(x + 4.0 + slump, y + 2.0 + slump, 2.0, 1.0, BLACK);
                if nod {
                    // zzz drifting up from his head.
                    let z = (tick / 12 % 3) as f32 * 4.0;
                    draw_rectangle(x + 9.0, y - 4.0 - z, 4.0, 1.0, WHITE);
                    draw_rectangle(x + 11.0, y - 3.0 - z, 1.0, 1.0, WHITE);
                    draw_rectangle(x + 9.0, y - 2.0 - z, 4.0, 1.0, WHITE);
                }
                if wake {
                    // "!" jolt.
                    draw_rectangle(x + 5.0, y - 9.0, 2.0, 5.0, YELLOW);
                    draw_rectangle(x + 5.0, y - 3.0, 2.0, 2.0, YELLOW);
                }
                if let EnemyState::Bonked(_) = e.state {
                    // Stars circling the head.
                    for k in 0..3 {
                        let a = (tick as f32 * 0.25) + k as f32 * 2.1;
                        draw_rectangle(
                            x + 5.0 + a.cos() * 7.0,
                            y - 3.0 + a.sin() * 2.0,
                            2.0,
                            2.0,
                            YELLOW,
                        );
                    }
                }
            }
            EnemyKind::Spider => {
                // Thread from the anchor to the body, shaking before the drop.
                let shake = match e.state {
                    EnemyState::Shake(n) => (n as i32 % 2) as f32 * 2.0 - 1.0,
                    _ => 0.0,
                };
                let x = x + shake;
                let thread_x = (e.home().x + w / 2.0).round();
                let top = e.home().y.round();
                if y > top {
                    draw_rectangle(
                        thread_x,
                        top,
                        1.0,
                        y - top,
                        Color::new(0.85, 0.85, 0.9, 1.0),
                    );
                }
                let winding = matches!(e.state, EnemyState::Windup(n) if (n / 3) % 2 == 0);
                let body = if winding {
                    Color::new(0.65, 0.65, 0.75, 1.0)
                } else {
                    Color::new(0.22, 0.20, 0.28, 1.0)
                };
                draw_rectangle(x + 2.0, y + 1.0, w - 4.0, h - 2.0, body);
                if !e.is_defeated() {
                    for k in 0..3 {
                        let ly = y + 2.0 + k as f32 * 3.0;
                        draw_rectangle(x, ly, 3.0, 1.0, body);
                        draw_rectangle(x + w - 3.0, ly, 3.0, 1.0, body);
                    }
                    draw_rectangle(x + 4.0, y + 3.0, 2.0, 2.0, Color::new(0.9, 0.2, 0.2, 1.0));
                    draw_rectangle(
                        x + w - 6.0,
                        y + 3.0,
                        2.0,
                        2.0,
                        Color::new(0.9, 0.2, 0.2, 1.0),
                    );
                    if winding {
                        draw_rectangle(x + 4.0, y + 6.0, w - 8.0, 2.0, WHITE);
                    }
                }
            }
            EnemyKind::Octopus | EnemyKind::Puffer => {
                let winding = matches!(e.state, EnemyState::Windup(n) if (n / 4) % 2 == 0);
                let body = if winding {
                    Color::new(0.85, 0.55, 1.0, 1.0)
                } else {
                    Color::new(0.55, 0.30, 0.75, 1.0)
                };
                if e.is_defeated() {
                    draw_rectangle(x, y, w, h, body);
                } else {
                    // Head dome, then tentacle stubs; cheeks puff out during the windup.
                    draw_rectangle(x + 1.0, y, w - 2.0, 9.0, body);
                    for k in 0..4 {
                        draw_rectangle(x + 1.0 + k as f32 * 3.5, y + 9.0, 2.0, h - 9.0, body);
                    }
                    if winding {
                        draw_rectangle(x - 1.0, y + 3.0, 3.0, 5.0, body);
                        draw_rectangle(x + w - 2.0, y + 3.0, 3.0, 5.0, body);
                    }
                    draw_rectangle(x + 3.0, y + 3.0, 3.0, 3.0, WHITE);
                    draw_rectangle(x + w - 6.0, y + 3.0, 3.0, 3.0, WHITE);
                    draw_rectangle(x + 4.0, y + 4.0, 1.0, 2.0, BLACK);
                    draw_rectangle(x + w - 5.0, y + 4.0, 1.0, 2.0, BLACK);
                }
            }
            EnemyKind::Rat | EnemyKind::Seal => {
                // Greybox rat: a brown loaf with ears that stand up for the squeak.
                let up = matches!(e.state, EnemyState::Windup(_));
                draw_rectangle(x, y + 2.0, w, h - 2.0, Color::new(0.49, 0.42, 0.38, 1.0));
                let nose = if e.facing > 0 { x + w - 1.0 } else { x - 1.0 };
                draw_rectangle(nose, y + 3.0, 2.0, 2.0, Color::new(0.91, 0.56, 0.60, 1.0));
                if up {
                    draw_rectangle(x + w / 2.0 - 1.0, y - 3.0, 2.0, 5.0, WHITE);
                }
            }
            EnemyKind::Seagull => {
                let flap = (world.tick() / 8) % 2 == 0;
                let beak = if e.facing > 0 { x + w - 1.0 } else { x - 2.0 };
                draw_rectangle(x + 2.0, y + 3.0, w - 4.0, h - 4.0, WHITE);
                draw_rectangle(x, y + if flap { 0.0 } else { 3.0 }, w, 2.0, LIGHTGRAY);
                draw_rectangle(beak, y + 4.0, 3.0, 2.0, ORANGE);
            }
            EnemyKind::Crab | EnemyKind::Barnacle => {
                let winding = matches!(e.state, EnemyState::Windup(n) if (n / 3) % 2 == 0);
                let body = if winding {
                    Color::new(1.0, 0.85, 0.3, 1.0)
                } else {
                    Color::new(0.90, 0.25, 0.20, 1.0)
                };
                draw_rectangle(x, y, w, h, body);
                if !e.is_defeated() {
                    // Claws on the sides, eyes on top, mouth puffs during the windup.
                    draw_rectangle(x - 2.0, y + 2.0, 3.0, 4.0, body);
                    draw_rectangle(x + w - 1.0, y + 2.0, 3.0, 4.0, body);
                    draw_rectangle(x + 3.0, y + 2.0, 2.0, 2.0, WHITE);
                    draw_rectangle(x + w - 5.0, y + 2.0, 2.0, 2.0, WHITE);
                    if winding {
                        draw_rectangle(
                            x + 4.0,
                            y + 7.0,
                            w - 8.0,
                            3.0,
                            Color::new(0.5, 0.1, 0.1, 1.0),
                        );
                    }
                }
            }
        }
    }
    for p in world.projectiles() {
        let b = p.aabb();
        let (x, y) = (b.x.round(), b.y.round());
        if let Some(clip) = sprites.fx_clip(p.kind) {
            let mut tint = WHITE;
            if p.kind == ProjKind::WebPuddle {
                // Fades as it dries.
                tint.a = (f32::from(p.ttl()) / 60.0).min(1.0);
            }
            let flip = p.velocity().x < 0.0;
            if sprites.draw(clip, world.tick(), b.x + b.w / 2.0, b.y + b.h, flip, tint) {
                continue;
            }
        }
        let brown = Color::new(0.45, 0.28, 0.15, 1.0);
        let fishy = Color::new(0.55, 0.70, 0.85, 1.0);
        if p.kind == ProjKind::Latte {
            draw_rectangle(x, y + 1.0, b.w, b.h - 1.0, WHITE);
            draw_rectangle(x, y, b.w, 2.0, brown);
            draw_rectangle(x + 2.0, y - 3.0, 1.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.6));
        } else if p.kind == ProjKind::Spout {
            draw_rectangle(x, y, b.w, b.h, Color::new(0.45, 0.75, 0.92, 0.9));
            draw_rectangle(x + 8.0, y, 2.0, b.h, Color::new(0.9, 0.97, 1.0, 0.9));
        } else if p.kind == ProjKind::Anchor {
            let steel = Color::new(0.30, 0.34, 0.40, 1.0);
            draw_rectangle(x + 4.0, y, 2.0, b.h, steel);
            draw_rectangle(x + 1.0, y + 2.0, 8.0, 2.0, steel);
            draw_rectangle(x, y + b.h - 3.0, b.w, 2.0, steel);
        } else if p.kind == ProjKind::Puddle {
            draw_rectangle(x, y, b.w, b.h, Color::new(0.45, 0.28, 0.15, 0.9));
            draw_rectangle(x + 3.0, y, 4.0, 1.0, Color::new(0.75, 0.60, 0.45, 0.9));
        } else if p.kind == ProjKind::Fish || p.kind == ProjKind::FishFlop {
            // A flopping fish arches its body and wiggles its tail.
            let flop = if p.kind == ProjKind::FishFlop {
                (world.tick() / 5 % 2) as f32
            } else {
                0.0
            };
            draw_rectangle(x, y - flop, b.w - 3.0, b.h, fishy);
            draw_rectangle(x + b.w - 4.0, y - 2.0 + flop * 2.0, 4.0, b.h + 2.0, fishy);
            draw_rectangle(x + 2.0, y + 1.0 - flop, 1.0, 1.0, BLACK);
            draw_rectangle(
                x + 4.0,
                y + b.h - 2.0 - flop,
                b.w - 8.0,
                1.0,
                Color::new(0.85, 0.92, 0.98, 1.0),
            );
        } else if p.kind == ProjKind::Scooter {
            let steel = Color::new(0.75, 0.75, 0.80, 1.0);
            draw_rectangle(x, y + 2.0, b.w, 2.0, steel);
            draw_rectangle(x, y + 3.0, 3.0, 3.0, BLACK);
            draw_rectangle(x + b.w - 3.0, y + 3.0, 3.0, 3.0, BLACK);
            draw_rectangle(x + 6.0, y - 4.0, 1.0, 6.0, steel);
        } else if p.kind == ProjKind::Web {
            let c = Color::new(0.95, 0.95, 1.0, 0.8);
            draw_rectangle(x, y + 7.0, b.w, 2.0, c);
            draw_rectangle(x + 7.0, y, 2.0, b.h, c);
            draw_rectangle(
                x + 3.0,
                y + 3.0,
                10.0,
                10.0,
                Color::new(0.95, 0.95, 1.0, 0.35),
            );
        } else if p.kind == ProjKind::WebGlob {
            draw_rectangle(x, y, b.w, b.h, Color::new(0.95, 0.95, 1.0, 0.9));
            draw_rectangle(
                x + 2.0,
                y + 2.0,
                3.0,
                3.0,
                Color::new(0.65, 0.70, 0.95, 1.0),
            );
        } else if p.kind == ProjKind::WebPuddle {
            // A sticky net on the floor, fading as it dries.
            let fade = (f32::from(p.ttl()) / 60.0).min(1.0);
            let c = Color::new(0.90, 0.92, 1.0, 0.85 * fade);
            draw_rectangle(x, y, b.w, b.h, c);
            for k in 0..4 {
                draw_rectangle(x + 2.0 + k as f32 * 6.0, y - 2.0, 1.0, 2.0, c);
            }
        } else if p.kind == ProjKind::Ink {
            draw_rectangle(x, y, b.w, b.h, Color::new(0.12, 0.05, 0.22, 1.0));
            draw_rectangle(
                x + 1.0,
                y + 1.0,
                2.0,
                2.0,
                Color::new(0.55, 0.30, 0.75, 1.0),
            );
        } else {
            draw_rectangle(x, y, b.w, b.h, Color::new(0.60, 0.85, 1.0, 0.85));
            draw_rectangle(x + 2.0, y + 2.0, 3.0, 3.0, WHITE);
        }
    }

    // Pickups.
    for item in world.items() {
        let (x, y) = (item.pos.x.round(), item.pos.y.round());
        if let Some(clip) = sprites.item_clip(item.kind) {
            let size = bear_core::items::ITEM_SIZE;
            let ticks = world.tick() + item.pos.x as u64;
            if sprites.draw(clip, ticks, x + size / 2.0, y + size, false, WHITE) {
                continue;
            }
        }
        match item.kind {
            ItemKind::Durpin => {
                draw_rectangle(
                    x + 2.0,
                    y + 6.0,
                    8.0,
                    6.0,
                    Color::new(0.95, 0.90, 0.80, 1.0),
                );
                draw_rectangle(x, y, 12.0, 7.0, Color::new(0.85, 0.25, 0.30, 1.0));
                draw_rectangle(x + 2.0, y + 2.0, 2.0, 2.0, WHITE);
                draw_rectangle(x + 7.0, y + 3.0, 2.0, 2.0, WHITE);
            }
            ItemKind::GoldenBean => {
                draw_rectangle(
                    x + 3.0,
                    y + 1.0,
                    6.0,
                    10.0,
                    Color::new(0.95, 0.72, 0.10, 1.0),
                );
                draw_rectangle(x + 5.0, y + 2.0, 1.0, 8.0, Color::new(1.0, 0.92, 0.55, 1.0));
            }
            ItemKind::Umbrella => {
                draw_rectangle(x, y + 1.0, 12.0, 4.0, Color::new(0.18, 0.66, 0.72, 1.0));
                draw_rectangle(x + 5.0, y + 5.0, 1.0, 6.0, Color::new(0.9, 0.88, 0.8, 1.0));
            }
            ItemKind::Bean => {
                // Coffee bean: brown oval with a light seam.
                draw_rectangle(
                    x + 3.0,
                    y + 1.0,
                    6.0,
                    10.0,
                    Color::new(0.42, 0.26, 0.14, 1.0),
                );
                draw_rectangle(
                    x + 5.0,
                    y + 2.0,
                    1.0,
                    8.0,
                    Color::new(0.80, 0.62, 0.40, 1.0),
                );
            }
            ItemKind::Binky => {
                // Pacifier: pink shield, yellow ring, tiny nub.
                draw_rectangle(
                    x + 1.0,
                    y + 2.0,
                    10.0,
                    6.0,
                    Color::new(0.98, 0.65, 0.80, 1.0),
                );
                draw_rectangle(
                    x + 4.0,
                    y + 8.0,
                    4.0,
                    4.0,
                    Color::new(0.98, 0.85, 0.30, 1.0),
                );
                draw_rectangle(x + 5.0, y, 2.0, 3.0, Color::new(0.98, 0.85, 0.30, 1.0));
            }
            ItemKind::Milk => {
                // Bottle: blue cap, white body.
                draw_rectangle(x + 4.0, y, 4.0, 3.0, Color::new(0.25, 0.45, 0.90, 1.0));
                draw_rectangle(x + 2.0, y + 3.0, 8.0, 9.0, Color::new(0.97, 0.97, 1.0, 1.0));
            }
        }
    }

    // Spawn's thrown binkies: pink shield with a yellow ring, spinning.
    for s in world.shots() {
        let (x, y) = (s.pos.x.round(), s.pos.y.round());
        let spin = (world.tick() / 3 % 2) as f32;
        draw_rectangle(x, y + spin, 6.0, 4.0, Color::new(0.98, 0.65, 0.80, 1.0));
        draw_rectangle(
            x + 2.0,
            y + 4.0 - spin,
            2.0,
            2.0,
            Color::new(0.98, 0.85, 0.30, 1.0),
        );
    }

    // The boss.
    if let Some(boss) = world.boss() {
        draw_boss(boss, world.tick(), sprites);
    }

    // Murpin's probe beam: bright core with a glow, fading as it expires.
    if let Some(beam) = world.beam() {
        let r = beam.rect();
        let fade = f32::from(beam.ttl) / f32::from(bear_core::abilities::BEAM_FRAMES);
        let glow = if beam.powered {
            Color::new(1.0, 0.85, 0.2, 0.55 * fade)
        } else {
            Color::new(0.95, 0.45, 0.75, 0.55 * fade)
        };
        draw_rectangle(
            r.x.round(),
            (r.y - 1.0).round(),
            r.w.round(),
            r.h + 2.0,
            glow,
        );
        draw_rectangle(
            r.x.round(),
            (r.y + 1.0).round(),
            r.w.round(),
            r.h - 2.0,
            WHITE,
        );
    }

    // Player: pixel-snapped hitbox plus a 2px "eye" on the facing side.
    // Hidden while dead; blinks while invulnerable after a hit.
    let p = world.player();
    let calm = crate::options::reduce_flash();
    let blink_off = !calm && p.invuln_frames() > 0 && (world.tick() / 4) % 2 == 0;
    if world.is_dead() || blink_off {
        return;
    }
    let (px, py) = (p.pos.x.round(), p.pos.y.round());
    if calm && p.invuln_frames() > 0 {
        // No blinking when calm: a steady ring around the hero says "you can't be hurt now".
        let a = p.aabb();
        draw_rectangle_lines(
            px - 1.0,
            py - 1.0,
            a.w + 2.0,
            a.h + 2.0,
            1.0,
            Color::new(0.55, 0.9, 1.0, 0.9),
        );
    }
    if p.is_dashing() {
        // Afterimages trailing behind the dash.
        let back = -f32::from(p.facing);
        let (w, h) = (p.aabb().w, p.aabb().h);
        for k in 1..=3 {
            let a = 0.45 - 0.12 * k as f32;
            draw_rectangle(
                px + back * 6.0 * k as f32,
                py,
                w,
                h,
                Color::new(0.85, 0.65, 0.40, a),
            );
        }
    }
    let webbed = p.slow_frames() > 0;
    let body = if p.is_starred() && (calm || (world.tick() / 3) % 2 == 0) {
        // Binky flash: rainbow-ish cycle between white and gold (steady gold when calm).
        if !calm && (world.tick() / 6) % 2 == 0 {
            WHITE
        } else {
            GOLD
        }
    } else {
        hero_color(world.hero())
    };
    // Sprite art when available (tinted for the Binky flash and webs); otherwise
    // the greybox rectangle below keeps the game playable.
    let tint = if webbed {
        Color::new(0.75, 0.85, 1.0, 1.0)
    } else if p.is_starred() && (world.tick() / 4) % 2 == 0 {
        GOLD
    } else {
        WHITE
    };
    let drew_sprite = look.clip.is_some_and(|clip| {
        let (cx, bottom) = (px + p.size.x / 2.0, py + p.size.y);
        sprites.draw(clip, look.ticks, cx, bottom, p.facing < 0, tint)
    });
    draw_umbrella(p, px, py);
    if drew_sprite {
        return;
    }
    draw_rectangle(px, py, p.size.x, p.size.y, body);
    if webbed {
        // Sticky white cross-hatch while slowed.
        let c = Color::new(0.95, 0.95, 1.0, 0.8);
        draw_rectangle(px, py + p.size.y / 2.0, p.size.x, 1.0, c);
        draw_rectangle(px + p.size.x / 2.0, py, 1.0, p.size.y, c);
    }
    let powered = p.tier == Tier::Powered;
    if powered {
        // Milk-powered: a gold band across the top.
        draw_rectangle(px, py, p.size.x, 3.0, GOLD);
    }
    let eye_x = if p.facing >= 0 {
        px + p.size.x - 5.0
    } else {
        px + 3.0
    };
    let eye_y = py + 3.0 + if powered { 2.0 } else { 0.0 };
    draw_rectangle(eye_x, eye_y, 2.0, 2.0, WHITE);
}

/// The Umbrella: open over the hero's head while gliding, otherwise folded against their back.
fn draw_umbrella(p: &bear_core::Player, px: f32, py: f32) {
    if !p.has_umbrella() {
        return;
    }
    let teal = Color::new(0.18, 0.66, 0.72, 1.0);
    let deep = Color::new(0.11, 0.50, 0.56, 1.0);
    let cx = px + p.size.x / 2.0;
    if p.is_gliding() {
        let (base, r) = (py - 4.0, 12.0);
        // A half-disc canopy built from a fan in two shades, and the shaft down to the hands.
        let n = 8;
        for i in 0..n {
            let a0 = std::f32::consts::PI * (1.0 + i as f32 / n as f32);
            let a1 = std::f32::consts::PI * (1.0 + (i + 1) as f32 / n as f32);
            let col = if i % 2 == 0 { teal } else { deep };
            draw_triangle(
                vec2(cx, base),
                vec2(cx + r * a0.cos(), base + r * 0.7 * a0.sin()),
                vec2(cx + r * a1.cos(), base + r * 0.7 * a1.sin()),
                col,
            );
        }
        draw_rectangle(cx - 0.5, base, 1.0, 6.0, Color::new(0.9, 0.88, 0.8, 1.0));
    } else {
        let back = -f32::from(p.facing);
        let x = cx + back * (p.size.x / 2.0 + 1.0);
        draw_line(x, py + 2.0, x - back, py + p.size.y - 3.0, 2.0, teal);
    }
}

/// Heads-up display, in 320x180 screen space.
pub fn draw_hud(world: &World) {
    // X ability meter: a keycap with a bar that fills as the cooldown ends.
    let hero = world.hero();
    let ability = world.ability();
    let ready = ability.is_ready();
    let (x, y) = (6.0, 6.0);
    let accent = hero_color(hero);
    draw_rectangle(x, y, 14.0, 14.0, Color::new(0.05, 0.06, 0.12, 0.85));
    draw_rectangle(x, y, 14.0, 1.0, accent);
    draw_rectangle(x, y + 13.0, 14.0, 1.0, accent);
    draw_rectangle(x, y, 1.0, 14.0, accent);
    draw_rectangle(x + 13.0, y, 1.0, 14.0, accent);
    // Boss health: red pips in the middle while the fight is on.
    if let Some(boss) = world.boss() {
        if boss.is_started() && !boss.is_defeated() {
            let left = bear_core::boss::MAX_HITS - boss.hits;
            for i in 0..bear_core::boss::MAX_HITS {
                let c = if i < left {
                    Color::new(0.90, 0.25, 0.35, 1.0)
                } else {
                    Color::new(0.25, 0.27, 0.35, 1.0)
                };
                draw_rectangle(150.0 + f32::from(i) * 8.0, y + 4.0, 6.0, 6.0, c);
            }
        }
    }
    // Wave finale: a pip per wave in the middle (cleared ones lit gold, the one in play
    // pulsing), as the boss's health does.
    if let (Some((now, total)), Some(phase)) = (world.wave(), world.wave_phase()) {
        use bear_core::waves::Phase;
        for i in 0..total {
            let n = i + 1;
            let c = if phase == Phase::Done || n < now {
                GOLD
            } else if n == now && matches!(phase, Phase::Fighting(_)) {
                if (world.tick() / 12) % 2 == 0 || crate::options::reduce_flash() {
                    Color::new(0.90, 0.25, 0.35, 1.0)
                } else {
                    Color::new(1.0, 0.6, 0.6, 1.0)
                }
            } else {
                Color::new(0.25, 0.27, 0.35, 1.0)
            };
            draw_rectangle(140.0 + f32::from(i) * 10.0, y + 4.0, 8.0, 6.0, c);
        }
    }
    // Power tier: three pips (Small, Big, Powered).
    let tier = world.player().tier;
    for (i, lit) in [true, tier != Tier::Small, tier == Tier::Powered]
        .into_iter()
        .enumerate()
    {
        let c = if !lit {
            Color::new(0.25, 0.27, 0.35, 1.0)
        } else if tier == Tier::Powered {
            GOLD
        } else {
            GREEN
        };
        draw_rectangle(x + 62.0 + i as f32 * 6.0, y + 4.0, 4.0, 6.0, c);
    }
    // The Umbrella, while carried: a little teal canopy beside the tier pips.
    if world.player().has_umbrella() {
        let ux = x + 84.0;
        let teal = Color::new(0.18, 0.66, 0.72, 1.0);
        draw_rectangle(ux + 1.0, y + 3.0, 6.0, 2.0, teal);
        draw_rectangle(ux, y + 5.0, 8.0, 1.0, Color::new(0.11, 0.50, 0.56, 1.0));
        draw_rectangle(ux + 4.0, y + 6.0, 1.0, 4.0, Color::new(0.9, 0.88, 0.8, 1.0));
    }
    // Beans: icon and count, top right.
    let text = world.beans().to_string();
    let width = text.len() as f32 * 4.0 - 1.0;
    let right = 320.0 - 8.0;
    draw_digits(&text, right - width, y + 3.0, WHITE);
    let icon_x = right - width - 9.0;
    // Golden finds, when the level hides any: a gold bean and found/total.
    let (found, total) = world.finds();
    if total > 0 {
        let (n, m) = (found.count_ones().to_string(), total.to_string());
        let lw = 8.0 + (n.len() + m.len()) as f32 * 4.0 + 4.0;
        let gx = icon_x - 6.0 - lw;
        draw_rectangle(gx, y + 1.0, 6.0, 9.0, Color::new(0.95, 0.72, 0.10, 1.0));
        draw_rectangle(
            gx + 2.0,
            y + 2.0,
            1.0,
            7.0,
            Color::new(1.0, 0.92, 0.55, 1.0),
        );
        let nx = gx + 8.0;
        draw_digits(&n, nx, y + 3.0, GOLD);
        let sx = nx + n.len() as f32 * 4.0;
        draw_line(sx + 2.5, y + 2.5, sx + 0.5, y + 8.5, 1.0, GOLD);
        draw_digits(&m, sx + 4.0, y + 3.0, GOLD);
    }
    draw_rectangle(icon_x, y + 1.0, 6.0, 9.0, Color::new(0.42, 0.26, 0.14, 1.0));
    draw_rectangle(
        icon_x + 2.0,
        y + 2.0,
        1.0,
        7.0,
        Color::new(0.80, 0.62, 0.40, 1.0),
    );
    // An "X" built from two diagonals of 2px dots.
    let ink = if ready {
        WHITE
    } else {
        Color::new(0.5, 0.5, 0.6, 1.0)
    };
    for k in 0..8 {
        let k = k as f32;
        draw_rectangle(x + 3.0 + k, y + 3.0 + k, 1.0, 1.0, ink);
        draw_rectangle(x + 10.0 - k, y + 3.0 + k, 1.0, 1.0, ink);
    }
    let bar_w = 40.0;
    draw_rectangle(
        x + 17.0,
        y + 5.0,
        bar_w,
        4.0,
        Color::new(0.05, 0.06, 0.12, 0.85),
    );
    let fill = if ready {
        if world.player().is_powered() {
            GOLD
        } else {
            GREEN
        }
    } else {
        Color::new(0.55, 0.55, 0.65, 1.0)
    };
    draw_rectangle(
        x + 18.0,
        y + 6.0,
        (bar_w - 2.0) * ability.charge(hero),
        2.0,
        fill,
    );
}

/// 3x5 pixel digits (crisp at 320x180, unlike the default font). Each row of a
/// glyph is three bits, most significant on the left.
const DIGITS: [[u8; 5]; 10] = [
    [0b111, 0b101, 0b101, 0b101, 0b111],
    [0b010, 0b110, 0b010, 0b010, 0b111],
    [0b111, 0b001, 0b111, 0b100, 0b111],
    [0b111, 0b001, 0b111, 0b001, 0b111],
    [0b101, 0b101, 0b111, 0b001, 0b001],
    [0b111, 0b100, 0b111, 0b001, 0b111],
    [0b111, 0b100, 0b111, 0b101, 0b111],
    [0b111, 0b001, 0b010, 0b010, 0b010],
    [0b111, 0b101, 0b111, 0b101, 0b111],
    [0b111, 0b101, 0b111, 0b001, 0b111],
];

/// Draw a string of digits with its top-left at (x, y); 4 px per digit.
fn draw_digits(text: &str, x: f32, y: f32, color: Color) {
    for (i, ch) in text.chars().filter_map(|c| c.to_digit(10)).enumerate() {
        for (row, bits) in DIGITS[ch as usize].iter().enumerate() {
            for col in 0..3 {
                if bits >> (2 - col) & 1 == 1 {
                    draw_rectangle(
                        x + i as f32 * 4.0 + col as f32,
                        y + row as f32,
                        1.0,
                        1.0,
                        color,
                    );
                }
            }
        }
    }
}

/// The Giant Burping Octopus, greybox style.
fn draw_boss(boss: &bear_core::Boss, tick: u64, sprites: &Sprites) {
    use bear_core::BossState;
    let calm = crate::options::reduce_flash();
    let b = boss.aabb();
    // Sprite art when available: it carries the windup puff and the slumped, starry
    // "stomp me" pose itself.
    if let Some((clip, own)) = sprites.boss_clip(boss.kind(), boss_pose_key(&boss.state)) {
        let fade = if let BossState::Defeated(left) = boss.state {
            (f32::from(left) / 60.0).min(1.0)
        } else {
            1.0
        };
        // Until a boss has its own art it wears the octopus's, dyed to tell them apart.
        let (r, g, bl) = match (own, boss.kind()) {
            (false, bear_core::BossKind::Geoduck) => (0.75, 0.95, 0.7),
            (false, bear_core::BossKind::RatKing) => (0.8, 0.7, 0.6),
            _ => (1.0, 1.0, 1.0),
        };
        let tint = Color::new(r, g, bl, fade);
        if sprites.draw(
            clip,
            tick,
            (b.x + b.w / 2.0).round(),
            (b.y + b.h).round(),
            false,
            tint,
        ) {
            return;
        }
    }
    // Dormant behind the door: a dim silhouette. Windup inflates it.
    let swell = boss.windup_progress() * 6.0;
    let (x, y) = ((b.x - swell / 2.0).round(), (b.y - swell).round());
    let (w, h) = (b.w + swell, b.h + swell);
    let mut body = Color::new(0.62, 0.22, 0.60, 1.0);
    if matches!(boss.state, BossState::Dormant) {
        body = Color::new(0.30, 0.14, 0.32, 1.0);
    } else if boss.is_low() && !matches!(boss.state, BossState::Hurt(_)) {
        // Slumped and tired: a paler, vulnerable look.
        body = Color::new(0.80, 0.50, 0.78, 1.0);
    } else if boss.windup_progress() > 0.0 && (calm || (tick / 4) % 2 == 0) {
        body = Color::new(0.85, 0.35, 0.50, 1.0);
    }
    // Hurt: a white strobe, or (calm) one steady pale tint for the whole stun.
    if calm {
        if matches!(boss.state, BossState::Hurt(_)) {
            body = Color::new(1.0, 0.85, 0.85, 1.0);
        }
    } else if boss.is_flashing(tick) {
        body = WHITE;
    }
    let fade = if let BossState::Defeated(left) = boss.state {
        (f32::from(left) / 60.0).min(1.0)
    } else {
        1.0
    };
    body.a = fade;
    // Tentacles along the floor, then the head.
    for k in 0..4 {
        let tx = x + 2.0 + k as f32 * (w - 8.0) / 3.0;
        draw_rectangle(tx.round(), y + h - 8.0, 6.0, 8.0, body);
    }
    draw_rectangle(x, y, w, h - 6.0, body);
    draw_rectangle(x + 4.0, y - 3.0, w - 8.0, 4.0, body);
    // Eyes: wide while attacking, droopy while slumped.
    let eye = Color::new(1.0, 1.0, 1.0, fade);
    let pupil = Color::new(0.1, 0.0, 0.15, fade);
    let eye_y = y + if boss.is_low() { 8.0 } else { 12.0 };
    let look = f32::from(boss.facing) * 2.0;
    for ex in [x + 10.0, x + w - 20.0] {
        draw_rectangle(ex, eye_y, 10.0, if boss.is_low() { 5.0 } else { 10.0 }, eye);
        draw_rectangle(ex + 4.0 + look, eye_y + 2.0, 3.0, 3.0, pupil);
    }
    // Mouth: opens as the burp builds.
    let mouth = 3.0 + boss.windup_progress() * 9.0;
    draw_rectangle(
        x + w / 2.0 - 8.0,
        y + h - 6.0 - mouth - 3.0,
        16.0,
        mouth,
        Color::new(0.20, 0.02, 0.15, fade),
    );
    // Stars over its head while it is hurt-able: the "stomp me" cue.
    if matches!(boss.state, BossState::Recover(_)) {
        for k in 0..3 {
            let a = (tick as f32 / 8.0) + k as f32 * 2.1;
            draw_rectangle(
                (x + w / 2.0 + a.cos() * 14.0).round(),
                (y - 8.0 + a.sin() * 3.0).round(),
                3.0,
                3.0,
                GOLD,
            );
        }
    }
}
