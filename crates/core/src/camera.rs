//! Side-scrolling camera: follows the player with a dead-zone and never shows
//! beyond the level edges. Pure and deterministic, so it lives in the simulation.

use crate::{math::Vec2, VIEW_H, VIEW_W};

/// Half-width of the horizontal dead-zone: the player can drift this far from
/// the view center before the camera moves.
pub const DEAD_X: f32 = 24.0;
/// Half-height of the vertical dead-zone.
pub const DEAD_Y: f32 = 32.0;

/// Top-left of the visible 320x180 window, in level pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Camera {
    pub x: f32,
    pub y: f32,
}

impl Camera {
    /// Start centered on `target` (clamped to the level, `world` = level size in px).
    pub fn centered_on(target: Vec2, world: Vec2) -> Self {
        let mut c = Self {
            x: target.x - VIEW_W as f32 / 2.0,
            y: target.y - VIEW_H as f32 / 2.0,
        };
        c.clamp(world);
        c
    }

    /// Follow `target` (the player's center): move only enough to keep it inside
    /// the dead-zone, then clamp to the level.
    pub fn follow(&mut self, target: Vec2, world: Vec2) {
        self.x += overshoot(target.x - (self.x + VIEW_W as f32 / 2.0), DEAD_X);
        self.y += overshoot(target.y - (self.y + VIEW_H as f32 / 2.0), DEAD_Y);
        self.clamp(world);
    }

    fn clamp(&mut self, world: Vec2) {
        self.x = self.x.clamp(0.0, (world.x - VIEW_W as f32).max(0.0));
        self.y = self.y.clamp(0.0, (world.y - VIEW_H as f32).max(0.0));
    }
}

/// How far `offset` is beyond `+-dead` (0 inside the dead-zone).
fn overshoot(offset: f32, dead: f32) -> f32 {
    if offset > dead {
        offset - dead
    } else if offset < -dead {
        offset + dead
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A level 1000 x 192 px, like the greybox (12 rows).
    const WORLD: Vec2 = Vec2::new(1000.0, 192.0);

    #[test]
    fn centers_on_the_target_when_there_is_room() {
        let c = Camera::centered_on(Vec2::new(500.0, 100.0), WORLD);
        assert_eq!(c.x, 500.0 - 160.0);
    }

    #[test]
    fn clamps_at_the_left_and_right_edges() {
        let left = Camera::centered_on(Vec2::new(10.0, 100.0), WORLD);
        assert_eq!(left.x, 0.0);
        let right = Camera::centered_on(Vec2::new(990.0, 100.0), WORLD);
        assert_eq!(right.x, 1000.0 - 320.0);
    }

    #[test]
    fn short_level_is_bottom_aligned_with_a_little_vertical_scroll() {
        // 192 px tall vs a 180 px view: only 12 px of vertical range.
        let low = Camera::centered_on(Vec2::new(500.0, 180.0), WORLD);
        assert_eq!(low.y, 12.0);
        let high = Camera::centered_on(Vec2::new(500.0, 20.0), WORLD);
        assert_eq!(high.y, 0.0);
    }

    #[test]
    fn level_narrower_than_the_view_pins_x_to_zero() {
        let c = Camera::centered_on(Vec2::new(100.0, 100.0), Vec2::new(200.0, 192.0));
        assert_eq!(c.x, 0.0);
    }

    #[test]
    fn target_inside_the_dead_zone_does_not_move_the_camera() {
        let mut c = Camera::centered_on(Vec2::new(500.0, 100.0), WORLD);
        let before = c;
        for dx in [-24.0, -10.0, 0.0, 10.0, 24.0] {
            c.follow(Vec2::new(500.0 + dx, 100.0), WORLD);
            assert_eq!(c, before, "dx = {dx}");
        }
    }

    #[test]
    fn leaving_the_dead_zone_drags_the_camera_just_enough() {
        let mut c = Camera::centered_on(Vec2::new(500.0, 100.0), WORLD);
        let x0 = c.x;
        c.follow(Vec2::new(500.0 + 40.0, 100.0), WORLD);
        assert_eq!(c.x, x0 + 16.0); // 40 - 24
        c.follow(Vec2::new(500.0 - 100.0, 100.0), WORLD);
        // target now 100+ left of view center => camera follows it to the dead-zone edge
        let center = c.x + 160.0;
        assert_eq!(center - 24.0, 400.0);
    }

    #[test]
    fn following_never_leaves_the_level() {
        let mut c = Camera::centered_on(Vec2::new(500.0, 100.0), WORLD);
        c.follow(Vec2::new(5000.0, 100.0), WORLD);
        assert_eq!(c.x, 1000.0 - 320.0);
        c.follow(Vec2::new(-5000.0, 100.0), WORLD);
        assert_eq!(c.x, 0.0);
    }

    #[test]
    fn a_steady_run_scrolls_smoothly_without_jumps() {
        let mut c = Camera::centered_on(Vec2::new(200.0, 100.0), WORLD);
        let mut last = c.x;
        for i in 0..200 {
            c.follow(Vec2::new(200.0 + i as f32 * 1.7, 100.0), WORLD); // 102 px/s
            assert!(c.x - last <= 1.7 + 1e-3, "camera jumped at step {i}");
            last = c.x;
        }
        assert!(c.x > 200.0 - 160.0);
    }
}
