//! Pickups and the crates that release them.
//!
//! A crate (`?` in a level) is solid terrain until the player bumps it from
//! below; it then releases its item once. Items can also be placed directly in
//! a level (fixed placements), where they hover until collected.

use crate::{
    collide::{move_and_collide, Aabb},
    level::Tilemap,
    math::Vec2,
    DT, TILE,
};

/// What a pickup does (GDD section 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// Mushroom: Small -> Big.
    Durpin,
    /// Milk Bottle: Small -> Big, Big -> Powered.
    Milk,
    /// Baby Binky: ~10 seconds of invincibility.
    Binky,
    /// Coffee bean: the coin. Score only.
    Bean,
    /// Golden Bean: a hidden find, never needed to finish a level.
    GoldenBean,
    /// Umbrella: hold Space in the air to float down slowly; lost on a hit.
    Umbrella,
}

/// Pickup hitbox edge, pixels.
pub const ITEM_SIZE: f32 = 12.0;
const GRAVITY: f32 = 900.0;
const MAX_FALL: f32 = 300.0;
/// Horizontal speed of items that walk (px/s).
const SLIDE_SPEED: f32 = 40.0;
/// Upward pop when a crate releases its item (px/s).
const POP_SPEED: f32 = 120.0;
/// How hard a Binky hops each time it lands (px/s).
const HOP_SPEED: f32 = 150.0;

impl ItemKind {
    /// Does this item walk along the ground after leaving a crate?
    fn slides(self) -> bool {
        match self {
            ItemKind::Durpin | ItemKind::Binky => true,
            ItemKind::Milk | ItemKind::Bean | ItemKind::Umbrella | ItemKind::GoldenBean => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub kind: ItemKind,
    /// Top-left of the hitbox, pixels.
    pub pos: Vec2,
    vel: Vec2,
    /// Walking direction, -1.0 or 1.0.
    dir: f32,
    /// Released from a crate (so it obeys gravity) rather than hovering in place.
    released: bool,
}

impl Item {
    /// An item hovering in the middle of tile (`col`, `row`).
    pub fn placed(kind: ItemKind, col: i32, row: i32) -> Self {
        let t = TILE as f32;
        Self {
            kind,
            pos: Vec2::new(
                col as f32 * t + (t - ITEM_SIZE) / 2.0,
                row as f32 * t + (t - ITEM_SIZE) / 2.0,
            ),
            vel: Vec2::default(),
            dir: 1.0,
            released: false,
        }
    }

    /// An item popping out of the top of the crate at (`col`, `row`).
    pub fn from_crate(kind: ItemKind, col: i32, row: i32) -> Self {
        let t = TILE as f32;
        Self {
            kind,
            pos: Vec2::new(
                col as f32 * t + (t - ITEM_SIZE) / 2.0,
                row as f32 * t - ITEM_SIZE,
            ),
            vel: Vec2::new(0.0, -POP_SPEED),
            dir: 1.0,
            released: true,
        }
    }

    /// An item tossed up from `center` (a bonked pedestrian's pockets), `spread`
    /// pixels to the side of it. It falls and rests where it lands.
    pub fn dropped(kind: ItemKind, center: Vec2, spread: f32) -> Self {
        Self {
            kind,
            pos: Vec2::new(
                center.x + spread - ITEM_SIZE / 2.0,
                center.y - ITEM_SIZE / 2.0,
            ),
            vel: Vec2::new(0.0, -POP_SPEED),
            dir: 1.0,
            released: true,
        }
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.pos.x, self.pos.y, ITEM_SIZE, ITEM_SIZE)
    }

    /// Fell out of the bottom of the level.
    pub fn is_lost(&self, map: &Tilemap) -> bool {
        self.pos.y > map.pixel_size().y + 32.0
    }

    /// Advance one fixed step.
    pub fn step(&mut self, map: &Tilemap) {
        if !self.released {
            return;
        }
        self.vel.x = if self.kind.slides() {
            SLIDE_SPEED * self.dir
        } else {
            0.0
        };
        self.vel.y = (self.vel.y + GRAVITY * DT).min(MAX_FALL);
        let moved = move_and_collide(
            map,
            self.aabb(),
            Vec2::new(self.vel.x * DT, self.vel.y * DT),
        );
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        if moved.hits.left || moved.hits.right {
            self.dir = -self.dir;
        }
        if moved.hits.down || moved.hits.up {
            self.vel.y = 0.0;
        }
        // The Binky never settles: it hops along.
        if moved.hits.down && self.kind == ItemKind::Binky {
            self.vel.y = -HOP_SPEED;
        }
    }
}

/// A crate in the level and whether it has been used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateState {
    pub col: i32,
    pub row: i32,
    pub content: ItemKind,
    pub opened: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[&str]) -> Tilemap {
        Tilemap::parse(&rows.join("\n")).unwrap()
    }

    #[test]
    fn placed_items_hover_forever() {
        let m = map(&["S.....", "######"]);
        let mut it = Item::placed(ItemKind::Durpin, 3, 0);
        let start = it.pos;
        for _ in 0..120 {
            it.step(&m);
        }
        assert_eq!(it.pos, start);
        assert_eq!(it.aabb().w, ITEM_SIZE);
    }

    #[test]
    fn milk_stays_where_it_lands_instead_of_walking() {
        let m = map(&["S.....", "......", "######"]);
        let mut it = Item::from_crate(ItemKind::Milk, 2, 1);
        for _ in 0..120 {
            it.step(&m);
        }
        let landed = it.pos;
        assert_eq!(landed.y + ITEM_SIZE, 32.0, "resting on the floor");
        for _ in 0..120 {
            it.step(&m);
        }
        assert_eq!(it.pos, landed);
        assert!(
            (landed.x - (2.0 * 16.0 + 2.0)).abs() < 0.01,
            "did not drift sideways"
        );
    }

    #[test]
    fn binky_hops_along_instead_of_sliding_flat() {
        let m = map(&[
            "S.....................",
            "......................",
            "######################",
        ]);
        let mut it = Item::from_crate(ItemKind::Binky, 1, 1);
        let rest_y = 2.0 * 16.0 - ITEM_SIZE;
        let mut hops = 0;
        let mut airborne = false;
        let x0 = it.pos.x;
        for _ in 0..90 {
            it.step(&m);
            let up = it.pos.y < rest_y - 1.0;
            if up && !airborne {
                hops += 1;
            }
            airborne = up;
        }
        assert!(hops >= 2, "should keep hopping, saw {hops}");
        assert!(it.pos.x > x0 + 30.0, "and keep moving right");
    }

    #[test]
    fn placed_item_is_centered_in_its_tile() {
        let it = Item::placed(ItemKind::Durpin, 2, 1);
        assert_eq!(it.pos, Vec2::new(34.0, 18.0));
    }

    #[test]
    fn crate_item_pops_up_lands_on_the_crate_and_slides_right() {
        // Crate at col 1, row 2 on a long floor; nothing else around.
        let m = map(&[
            "S.............",
            "..............",
            ".?............",
            "##############",
        ]);
        let mut it = Item::from_crate(ItemKind::Durpin, 1, 2);
        let rest_y = 2.0 * 16.0 - ITEM_SIZE;
        it.step(&m);
        assert!(it.pos.y < rest_y, "pops upward first");
        let mut min_y = it.pos.y;
        for _ in 0..30 {
            it.step(&m);
            min_y = min_y.min(it.pos.y);
        }
        assert!(min_y > rest_y - 12.0, "pop is small: {min_y}");
        // It lands on the crate top and keeps walking right until it drops off the crate.
        let x0 = it.pos.x;
        for _ in 0..120 {
            it.step(&m);
        }
        assert!(it.pos.x > x0 + 20.0, "slides right: {} vs {}", it.pos.x, x0);
        assert_eq!(
            it.pos.y + ITEM_SIZE,
            48.0,
            "ends on the floor (top at y=48)"
        );
    }

    #[test]
    fn turns_around_at_walls() {
        let m = map(&["S.....#", "#######"]);
        let mut it = Item::from_crate(ItemKind::Durpin, 1, 1); // sits on the floor row
        it.pos.y = 16.0 - ITEM_SIZE;
        it.vel.y = 0.0;
        let mut max_x = 0.0f32;
        let mut turned = false;
        for _ in 0..400 {
            let before = it.pos.x;
            it.step(&m);
            max_x = max_x.max(it.pos.x);
            if it.pos.x < before - 0.001 {
                turned = true;
            }
        }
        assert!(turned, "should reverse after hitting the wall at x=96");
        assert!(
            max_x + ITEM_SIZE <= 96.0 + 0.01,
            "never enters the wall: {max_x}"
        );
    }

    #[test]
    fn walks_off_ledges_and_is_lost_below_the_level() {
        let m = map(&["S..", "##."]);
        let mut it = Item::from_crate(ItemKind::Durpin, 1, 1);
        it.pos.y = 16.0 - ITEM_SIZE;
        it.vel.y = 0.0;
        for _ in 0..600 {
            it.step(&m);
            if it.is_lost(&m) {
                return;
            }
        }
        panic!("item should have walked off and fallen out of the level");
    }
}
