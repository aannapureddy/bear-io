//! Swept AABB-vs-tile collision.
//!
//! Movement is resolved one axis at a time (X, then Y). Each axis scans the
//! tile columns/rows between the old and new edge, so the box stops at the first
//! blocking tile however large the delta (no tunneling).

use crate::{
    level::{Tile, Tilemap},
    math::Vec2,
    TILE,
};

const T: f32 = TILE as f32;
/// Tolerance so a box resting exactly on a tile edge does not count as overlapping it.
const EPS: f32 = 1e-3;

/// Axis-aligned box: top-left corner plus size, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Aabb {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    pub fn overlaps(&self, o: &Aabb) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
}

/// Which sides were blocked during a move.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Hits {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

/// Result of [`move_and_collide`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moved {
    pub aabb: Aabb,
    pub hits: Hits,
}

/// Tiles overlapped by the open interval `(a, b)` along one axis, as an inclusive range.
fn span(a: f32, b: f32) -> std::ops::RangeInclusive<i32> {
    (((a + EPS) / T).floor() as i32)..=(((b - EPS) / T).floor() as i32)
}

/// Move `b` by `delta`, stopping at solid tiles (and landing on one-way platforms).
pub fn move_and_collide(map: &Tilemap, mut b: Aabb, delta: Vec2) -> Moved {
    let mut hits = Hits::default();

    // --- X axis: only solid tiles block; one-way platforms never do.
    if delta.x != 0.0 {
        let rows = span(b.y, b.bottom());
        let blocked = |c: i32| rows.clone().any(|r| map.is_solid(c, r));
        if delta.x > 0.0 {
            let first = ((b.right() - EPS) / T).floor() as i32 + 1;
            let last = ((b.right() + delta.x - EPS) / T).floor() as i32;
            b.x += delta.x;
            if let Some(c) = (first..=last).find(|&c| blocked(c)) {
                b.x = c as f32 * T - b.w;
                hits.right = true;
            }
        } else {
            let first = ((b.x + EPS) / T).floor() as i32 - 1;
            let last = ((b.x + delta.x + EPS) / T).floor() as i32;
            b.x += delta.x;
            if let Some(c) = (last..=first).rev().find(|&c| blocked(c)) {
                b.x = (c + 1) as f32 * T;
                hits.left = true;
            }
        }
    }

    // --- Y axis (uses the already-resolved X position).
    if delta.y != 0.0 {
        let cols = span(b.x, b.right());
        if delta.y > 0.0 {
            let was_bottom = b.bottom();
            let first = ((was_bottom - EPS) / T).floor() as i32 + 1;
            let last = ((was_bottom + delta.y - EPS) / T).floor() as i32;
            b.y += delta.y;
            let lands = |r: i32| {
                let top = r as f32 * T;
                cols.clone().any(|c| match map.tile_at(c, r) {
                    Tile::Solid | Tile::Crate | Tile::Fragile | Tile::Secret => true,
                    // One-way: only if we were at or above its top before the move.
                    Tile::OneWay => was_bottom <= top + EPS,
                    _ => false,
                })
            };
            if let Some(r) = (first..=last).find(|&r| lands(r)) {
                b.y = r as f32 * T - b.h;
                hits.down = true;
            }
        } else {
            let first = ((b.y + EPS) / T).floor() as i32 - 1;
            let last = ((b.y + delta.y + EPS) / T).floor() as i32;
            b.y += delta.y;
            if let Some(r) = (last..=first)
                .rev()
                .find(|&r| cols.clone().any(|c| map.is_solid(c, r)))
            {
                b.y = (r + 1) as f32 * T;
                hits.up = true;
            }
        }
    }

    Moved { aabb: b, hits }
}

/// True if the box is resting on something (solid tile or one-way platform).
pub fn grounded(map: &Tilemap, b: Aabb) -> bool {
    move_and_collide(map, b, Vec2::new(0.0, 0.01)).hits.down
}

/// True if the box overlaps any fully solid tile (terrain or crate).
pub fn overlaps_solid(map: &Tilemap, b: Aabb) -> bool {
    let cols = span(b.x, b.right());
    let rows = span(b.y, b.bottom());
    rows.into_iter()
        .any(|r| cols.clone().any(|c| map.is_solid(c, r)))
}

/// True if the box overlaps any pit tile.
pub fn touches_pit(map: &Tilemap, b: Aabb) -> bool {
    let cols = span(b.x, b.right());
    let rows = span(b.y, b.bottom());
    rows.into_iter()
        .any(|r| cols.clone().any(|c| map.tile_at(c, r) == Tile::Pit))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[&str]) -> Tilemap {
        Tilemap::parse(&rows.join("\n")).expect("test map")
    }

    fn mv(m: &Tilemap, b: Aabb, dx: f32, dy: f32) -> Moved {
        move_and_collide(m, b, Vec2::new(dx, dy))
    }

    // 10x5 tiles, floor top at y = 64.
    fn floor_map() -> Tilemap {
        map(&[
            "..........",
            "..........",
            "..........",
            "S.........",
            "##########",
        ])
    }

    #[test]
    fn falling_lands_flush_on_the_floor() {
        let r = mv(&floor_map(), Aabb::new(32.0, 0.0, 10.0, 14.0), 0.0, 100.0);
        assert_eq!(r.aabb.y, 50.0);
        assert!(r.hits.down);
        assert!(!r.hits.up && !r.hits.left && !r.hits.right);
    }

    #[test]
    fn huge_fall_does_not_tunnel_through_a_thin_floor() {
        let r = mv(&floor_map(), Aabb::new(32.0, 0.0, 10.0, 14.0), 0.0, 5000.0);
        assert_eq!(r.aabb.y, 50.0);
        assert!(r.hits.down);
    }

    #[test]
    fn resting_box_stays_put_and_keeps_reporting_ground() {
        let m = floor_map();
        let mut b = Aabb::new(32.0, 50.0, 10.0, 14.0);
        for _ in 0..120 {
            let r = mv(&m, b, 0.0, 5.0);
            assert!(r.hits.down);
            assert_eq!(r.aabb.y, 50.0, "must not sink or jitter");
            b = r.aabb;
        }
        assert!(grounded(&m, b));
    }

    #[test]
    fn grounded_is_false_in_the_air() {
        assert!(!grounded(&floor_map(), Aabb::new(32.0, 40.0, 10.0, 14.0)));
    }

    // Wall at col 4 (x 64..80), rows 1-2 (y 16..48).
    fn wall_map() -> Tilemap {
        map(&["..........", "....#.....", "S...#.....", "##########"])
    }

    #[test]
    fn walking_into_a_wall_stops_flush_from_both_sides() {
        let m = wall_map();
        let r = mv(&m, Aabb::new(20.0, 24.0, 8.0, 8.0), 100.0, 0.0);
        assert_eq!(r.aabb.x, 56.0);
        assert!(r.hits.right);
        let r = mv(&m, Aabb::new(100.0, 24.0, 8.0, 8.0), -100.0, 0.0);
        assert_eq!(r.aabb.x, 80.0);
        assert!(r.hits.left);
    }

    #[test]
    fn huge_horizontal_move_does_not_tunnel_through_a_wall() {
        let r = mv(&wall_map(), Aabb::new(0.0, 24.0, 8.0, 8.0), 10_000.0, 0.0);
        assert_eq!(r.aabb.x, 56.0);
    }

    #[test]
    fn pressing_into_a_wall_is_stable() {
        let m = wall_map();
        let mut b = Aabb::new(56.0, 24.0, 8.0, 8.0);
        for _ in 0..60 {
            let r = mv(&m, b, 1.5, 0.0);
            assert!(r.hits.right);
            assert_eq!(r.aabb.x, 56.0);
            b = r.aabb;
        }
    }

    #[test]
    fn jumping_into_a_ceiling_stops_below_it() {
        let m = map(&[
            "..........",
            "..####....",
            "..........",
            "S.........",
            "##########",
        ]);
        let r = mv(&m, Aabb::new(40.0, 48.0, 8.0, 8.0), 0.0, -100.0);
        assert_eq!(r.aabb.y, 32.0);
        assert!(r.hits.up);
    }

    #[test]
    fn diagonal_into_an_inside_corner_clamps_both_axes() {
        let m = map(&[".........#", ".........#", "S........#", "##########"]);
        let r = mv(&m, Aabb::new(100.0, 30.0, 8.0, 8.0), 50.0, 50.0);
        assert_eq!((r.aabb.x, r.aabb.y), (136.0, 40.0));
        assert!(r.hits.right && r.hits.down);
    }

    #[test]
    fn sliding_along_a_wall_still_falls() {
        let m = wall_map();
        // Pressing into the wall while falling: X blocked, Y free.
        let r = mv(&m, Aabb::new(56.0, 20.0, 8.0, 8.0), 5.0, 3.0);
        assert!(r.hits.right && !r.hits.down);
        assert_eq!((r.aabb.x, r.aabb.y), (56.0, 23.0));
    }

    // One-way row at y 32..48, cols 2-5 (x 32..96); floor at y = 80.
    fn oneway_map() -> Tilemap {
        map(&[
            "..........",
            "..........",
            "..====....",
            "..........",
            "S.........",
            "##########",
        ])
    }

    #[test]
    fn one_way_platform_lands_from_above() {
        let m = oneway_map();
        let r = mv(&m, Aabb::new(48.0, 0.0, 8.0, 8.0), 0.0, 100.0);
        assert_eq!(r.aabb.y, 24.0);
        assert!(r.hits.down);
        assert!(grounded(&m, r.aabb));
    }

    #[test]
    fn one_way_platform_lets_you_jump_up_through_it() {
        let r = mv(&oneway_map(), Aabb::new(48.0, 64.0, 8.0, 8.0), 0.0, -60.0);
        assert_eq!(r.aabb.y, 4.0);
        assert!(!r.hits.up);
    }

    #[test]
    fn one_way_platform_never_blocks_sideways() {
        let r = mv(&oneway_map(), Aabb::new(0.0, 32.0, 8.0, 8.0), 100.0, 0.0);
        assert_eq!(r.aabb.x, 100.0);
        assert!(!r.hits.right);
    }

    #[test]
    fn one_way_platform_ignored_when_bottom_is_already_inside_it() {
        // Bottom edge at y=36 is inside the platform row (32..48): fall through to the floor.
        let r = mv(&oneway_map(), Aabb::new(48.0, 28.0, 8.0, 8.0), 0.0, 100.0);
        assert_eq!(r.aabb.y, 72.0);
    }

    #[test]
    fn pits_do_not_block_but_are_detected() {
        let m = map(&["S...", "#~~#"]);
        let in_pit = Aabb::new(20.0, 16.0, 8.0, 8.0);
        assert!(touches_pit(&m, in_pit));
        assert!(!touches_pit(&m, Aabb::new(0.0, 0.0, 8.0, 8.0)));
        let r = mv(&m, Aabb::new(20.0, 0.0, 8.0, 8.0), 0.0, 100.0);
        assert!(!r.hits.down, "pits are not floor");
    }

    #[test]
    fn side_walls_are_solid_and_sky_is_open() {
        let m = map(&["S.", "##"]);
        let r = mv(&m, Aabb::new(2.0, 0.0, 8.0, 8.0), -50.0, 0.0);
        assert_eq!(r.aabb.x, 0.0);
        assert!(r.hits.left);
        let r = mv(&m, Aabb::new(2.0, 0.0, 8.0, 8.0), 0.0, -500.0);
        assert!(!r.hits.up);
    }

    #[test]
    fn crates_block_like_solid() {
        let m = map(&["S?..", "####"]);
        let r = mv(&m, Aabb::new(0.0, 0.0, 8.0, 8.0), 100.0, 0.0);
        assert_eq!(r.aabb.x, 8.0);
        assert!(r.hits.right);
    }

    #[test]
    fn overlap_helper() {
        let a = Aabb::new(0.0, 0.0, 10.0, 10.0);
        assert!(a.overlaps(&Aabb::new(9.0, 9.0, 5.0, 5.0)));
        assert!(
            !a.overlaps(&Aabb::new(10.0, 0.0, 5.0, 5.0)),
            "touching is not overlapping"
        );
    }
}
