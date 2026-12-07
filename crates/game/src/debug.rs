//! F1 developer overlay. Render-only: it reads the world and never changes it.

use bear_core::World;
use macroquad::prelude::*;

/// Hitbox outline, drawn inside the pixel view (call after `draw_world`).
pub fn draw_hitboxes(world: &World) {
    let p = world.player();
    let color = if p.on_ground { GREEN } else { YELLOW };
    // Four explicit 1px edges: macroquad's thin line rectangles drop edges at this size.
    let (x, y) = (p.pos.x.round(), p.pos.y.round());
    let (w, h) = (p.size.x, p.size.y);
    draw_rectangle(x, y, w, 1.0, color);
    draw_rectangle(x, y + h - 1.0, w, 1.0, color);
    draw_rectangle(x, y, 1.0, h, color);
    draw_rectangle(x + w - 1.0, y, 1.0, h, color);
}

/// Text readout in window space (call after the pixel view has been blitted).
pub fn draw_hud(world: &World) {
    let p = world.player();
    let t = world.tuning();
    let lines = [
        format!("FPS {:>3}   tick {}", get_fps(), world.tick()),
        format!("pos {:7.2} {:7.2}", p.pos.x, p.pos.y),
        format!("vel {:7.2} {:7.2}", p.vel.x, p.vel.y),
        format!(
            "ground {}  facing {}  rising {}",
            p.on_ground,
            p.facing,
            p.is_rising()
        ),
        format!(
            "tier {:?}  invuln {}  binky {}  slow {}  {}",
            p.tier,
            p.invuln_frames(),
            p.binky_frames(),
            p.slow_frames(),
            if world.is_dead() { "DEAD" } else { "alive" }
        ),
        format!(
            "enemies {}   bubbles {}   beans {}",
            world.enemies().len(),
            world.projectiles().len(),
            world.beans()
        ),
        format!(
            "coyote {}/{}   buffer {}/{}",
            p.since_grounded(),
            t.coyote_frames,
            p.since_press(),
            t.jump_buffer_frames
        ),
        "F1 hide  F2 hurt  F3 tier  F4 warp".to_owned(),
    ];
    let (size, pad) = (18.0, 8.0);
    let line_h = size * 1.2;
    // Size the panel to the widest line so long rows never spill out of it.
    let widest = lines
        .iter()
        .map(|l| measure_text(l, None, size as u16, 1.0).width)
        .fold(0.0_f32, f32::max);
    let w = widest + 8.0;
    draw_rectangle(
        pad - 4.0,
        pad - 4.0,
        w,
        line_h * lines.len() as f32 + 8.0,
        Color::new(0.0, 0.0, 0.0, 0.65),
    );
    for (i, line) in lines.iter().enumerate() {
        draw_text(line, pad, pad + size + i as f32 * line_h - 4.0, size, WHITE);
    }
}
