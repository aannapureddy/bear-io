//! Enemies. Each is a plain struct with an enum state machine; `World` steps
//! them and asks [`crate::rules`] what a contact means, so no enemy decides
//! on its own whether a stomp kills it.

use crate::{
    collide::{grounded, move_and_collide, Aabb},
    level::Tilemap,
    math::Vec2,
    projectiles::{ProjKind, Projectile},
    rules::{EnemyClass, Stance, Target},
    DT, TILE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Crab,
}

/// Crab tuning (GDD section 7). Frames are 60 Hz.
pub mod crab {
    pub const SIZE: (f32, f32) = (14.0, 12.0);
    /// Patrol speed, px/s.
    pub const SPEED: f32 = 20.0;
    /// Sees the player within this horizontal distance (5 tiles)...
    pub const SIGHT_X: f32 = 80.0;
    /// ...and this vertical distance (same level, roughly).
    pub const SIGHT_Y: f32 = 24.0;
    pub const WINDUP: u16 = 30; // 0.5 s
    pub const COOLDOWN: u16 = 120; // 2 s
    /// How long the squashed body lingers after a stomp.
    pub const SQUASH: u16 = 24;
    /// Bubble launch velocity (x is multiplied by facing), px/s.
    pub const BUBBLE_VEL: (f32, f32) = (40.0, -12.0);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyState {
    Patrol,
    /// Telegraph before the burp; frames left.
    Windup(u16),
    /// Resting after a burp; frames left.
    Cooldown(u16),
    /// Defeated and squashed; frames until it disappears.
    Squashed(u16),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Enemy {
    pub kind: EnemyKind,
    /// Top-left of the hitbox, pixels.
    pub pos: Vec2,
    size: Vec2,
    vel_y: f32,
    /// -1 facing left, 1 facing right.
    pub facing: i8,
    pub state: EnemyState,
}

impl Enemy {
    /// A crab standing on the floor of tile (`col`, `row`).
    pub fn crab(col: i32, row: i32) -> Self {
        let t = TILE as f32;
        let (w, h) = crab::SIZE;
        Self {
            kind: EnemyKind::Crab,
            pos: Vec2::new(col as f32 * t + (t - w) / 2.0, (row + 1) as f32 * t - h),
            size: Vec2::new(w, h),
            vel_y: 0.0,
            facing: -1,
            state: EnemyState::Patrol,
        }
    }

    pub fn size(&self) -> Vec2 {
        self.size
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }

    pub fn center(&self) -> Vec2 {
        Vec2::new(
            self.pos.x + self.size.x / 2.0,
            self.pos.y + self.size.y / 2.0,
        )
    }

    pub fn class(&self) -> EnemyClass {
        match self.kind {
            EnemyKind::Crab => EnemyClass::Burpin,
        }
    }

    /// What rules should treat this enemy as right now.
    pub fn target(&self) -> Target {
        let stance = match self.state {
            EnemyState::Squashed(_) => Stance::Out,
            _ => Stance::Active,
        };
        Target::new(self.class(), stance)
    }

    pub fn is_defeated(&self) -> bool {
        matches!(self.state, EnemyState::Squashed(_))
    }

    /// Gone for good (squash animation finished) or fell out of the level.
    pub fn is_gone(&self, map: &Tilemap) -> bool {
        matches!(self.state, EnemyState::Squashed(0)) || self.pos.y > map.pixel_size().y + 32.0
    }

    /// Defeat this enemy (it squashes, then disappears).
    pub fn defeat(&mut self) {
        if self.is_defeated() {
            return;
        }
        let (w, _) = crab::SIZE;
        // Flatten onto the floor: keep the feet where they are.
        let flat = 4.0;
        self.pos.y += self.size.y - flat;
        self.size = Vec2::new(w, flat);
        self.state = EnemyState::Squashed(crab::SQUASH);
    }

    /// Advance one fixed step; may fire a projectile.
    pub fn step(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.kind {
            EnemyKind::Crab => self.step_crab(map, player),
        }
    }

    fn step_crab(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.state {
            EnemyState::Squashed(left) => {
                self.state = EnemyState::Squashed(left.saturating_sub(1));
                None
            }
            EnemyState::Patrol => {
                self.walk(map);
                if self.sees(player) {
                    self.face_player(player);
                    self.state = EnemyState::Windup(crab::WINDUP);
                }
                None
            }
            EnemyState::Windup(left) => {
                self.fall(map);
                if left > 1 {
                    self.state = EnemyState::Windup(left - 1);
                    return None;
                }
                self.state = EnemyState::Cooldown(crab::COOLDOWN);
                let (vx, vy) = crab::BUBBLE_VEL;
                let c = self.center();
                let mouth = Vec2::new(
                    c.x + f32::from(self.facing) * (self.size.x / 2.0 + 2.0),
                    c.y - 2.0,
                );
                Some(Projectile::new(
                    ProjKind::Bubble,
                    mouth,
                    Vec2::new(vx * f32::from(self.facing), vy),
                ))
            }
            EnemyState::Cooldown(left) => {
                self.fall(map);
                self.state = if left > 1 {
                    EnemyState::Cooldown(left - 1)
                } else {
                    EnemyState::Patrol
                };
                None
            }
        }
    }

    fn sees(&self, player: Aabb) -> bool {
        let c = self.center();
        let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
        (p.x - c.x).abs() <= crab::SIGHT_X && (p.y - c.y).abs() <= crab::SIGHT_Y
    }

    fn face_player(&mut self, player: Aabb) {
        let px = player.x + player.w / 2.0;
        self.facing = if px < self.center().x { -1 } else { 1 };
    }

    /// Gravity only (stands still).
    fn fall(&mut self, map: &Tilemap) {
        self.vel_y = (self.vel_y + 900.0 * DT).min(300.0);
        let moved = move_and_collide(map, self.aabb(), Vec2::new(0.0, self.vel_y * DT));
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        if moved.hits.down || moved.hits.up {
            self.vel_y = 0.0;
        }
    }

    /// Walk forward; turn around at walls and ledges.
    fn walk(&mut self, map: &Tilemap) {
        let dir = f32::from(self.facing);
        self.vel_y = (self.vel_y + 900.0 * DT).min(300.0);
        let moved = move_and_collide(
            map,
            self.aabb(),
            Vec2::new(crab::SPEED * dir * DT, self.vel_y * DT),
        );
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        if moved.hits.down || moved.hits.up {
            self.vel_y = 0.0;
        }
        if moved.hits.left || moved.hits.right {
            self.facing = -self.facing;
            return;
        }
        // Ledge: nothing under the leading edge of the feet.
        if moved.hits.down {
            let front = if self.facing > 0 {
                self.pos.x + self.size.x
            } else {
                self.pos.x - 2.0
            };
            let probe = Aabb::new(front, self.pos.y, 2.0, self.size.y);
            if !grounded(map, probe) {
                self.facing = -self.facing;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(rows: &[&str]) -> Tilemap {
        Tilemap::parse(&rows.join("\n")).unwrap()
    }

    /// A player box far away (never seen).
    const FAR: Aabb = Aabb::new(10_000.0, 0.0, 14.0, 16.0);

    fn settle(e: &mut Enemy, m: &Tilemap) {
        for _ in 0..5 {
            e.step(m, FAR);
        }
    }

    #[test]
    fn a_crab_spawns_centered_on_the_floor_of_its_tile() {
        let e = Enemy::crab(2, 1);
        assert_eq!(e.pos, Vec2::new(33.0, 20.0));
        assert_eq!(e.aabb().bottom(), 32.0);
    }

    #[test]
    fn patrols_at_a_steady_speed_and_turns_at_walls() {
        let m = map(&["S....#", "######"]);
        let mut e = Enemy::crab(4, 0);
        e.facing = 1;
        settle(&mut e, &m);
        let mut turned = false;
        for _ in 0..200 {
            let before = e.facing;
            e.step(&m, FAR);
            if e.facing != before {
                turned = true;
            }
            assert!(e.aabb().right() <= 80.0 + 0.01, "never inside the wall");
        }
        assert!(turned);
    }

    #[test]
    fn patrol_speed_is_twenty_pixels_per_second() {
        let m = map(&["S..............", "###############"]);
        let mut e = Enemy::crab(2, 0);
        e.facing = 1;
        settle(&mut e, &m);
        let x0 = e.pos.x;
        for _ in 0..60 {
            e.step(&m, FAR);
        }
        assert!((e.pos.x - x0 - 20.0).abs() < 0.01, "moved {}", e.pos.x - x0);
    }

    #[test]
    fn turns_around_instead_of_walking_off_a_ledge() {
        let m = map(&["S....", "###.."]);
        let mut e = Enemy::crab(1, 0);
        e.facing = 1;
        settle(&mut e, &m);
        for _ in 0..600 {
            e.step(&m, FAR);
            assert!(!e.is_gone(&m), "fell off the ledge");
            assert!(
                e.aabb().x < 48.0 + crab::SIZE.0,
                "stays over the floor, x={}",
                e.pos.x
            );
        }
    }

    #[test]
    fn spots_the_player_inside_five_tiles_on_the_same_level_only() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::crab(8, 0);
        settle(&mut e, &m);
        let c = e.center();
        // A player box centered `dx` right of / `dy` below the crab's center.
        let at = |dx: f32, dy: f32| Aabb::new(c.x + dx - 7.0, c.y + dy - 8.0, 14.0, 16.0);
        assert!(e.sees(at(80.0, 0.0)), "exactly 5 tiles");
        assert!(!e.sees(at(80.5, 0.0)), "just beyond");
        assert!(e.sees(at(-80.0, 0.0)), "to the left too");
        assert!(e.sees(at(0.0, 24.0)), "vertical limit");
        assert!(!e.sees(at(0.0, 24.5)), "a floor away");
        assert!(!e.sees(at(0.0, -60.0)), "far above");
        // And the state machine acts on it.
        e.step(&m, at(60.0, 0.0));
        assert!(matches!(e.state, EnemyState::Windup(_)));
    }

    #[test]
    fn faces_the_player_before_burping() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::crab(8, 0);
        settle(&mut e, &m);
        e.facing = -1;
        e.step(&m, Aabb::new(170.0, 0.0, 14.0, 16.0));
        assert_eq!(e.facing, 1);
    }

    #[test]
    fn burp_timing_windup_then_bubble_then_cooldown() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::crab(8, 0);
        settle(&mut e, &m);
        let player = Aabb::new(150.0, 0.0, 14.0, 16.0);
        let mut fired = Vec::new();
        for i in 0..400 {
            if e.step(&m, player).is_some() {
                fired.push(i);
            }
        }
        // Detected on step 0 -> bubble WINDUP steps later, then every
        // WINDUP + COOLDOWN + 1 steps (the extra step is the Patrol re-detect).
        let first = u64::from(crab::WINDUP);
        let gap = u64::from(crab::WINDUP + crab::COOLDOWN + 1);
        assert_eq!(fired[0] as u64, first);
        assert_eq!(fired[1] as u64, first + gap);
        assert_eq!(fired[2] as u64, first + 2 * gap);
    }

    #[test]
    fn the_burp_is_a_slow_bubble_in_front_of_the_crab() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::crab(8, 0);
        settle(&mut e, &m);
        let player = Aabb::new(170.0, 0.0, 14.0, 16.0);
        let b = (0..100).find_map(|_| e.step(&m, player)).expect("a bubble");
        assert_eq!(b.kind, ProjKind::Bubble);
        assert!(b.aabb().x > e.center().x, "spawns on the facing side");
    }

    #[test]
    fn stands_still_during_windup_and_cooldown() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::crab(8, 0);
        settle(&mut e, &m);
        let player = Aabb::new(150.0, 0.0, 14.0, 16.0);
        e.step(&m, player);
        let x = e.pos.x;
        for _ in 0..140 {
            e.step(&m, player);
            if matches!(e.state, EnemyState::Patrol) {
                break;
            }
            assert_eq!(e.pos.x, x);
        }
    }

    #[test]
    fn defeat_squashes_then_disappears_and_is_out_of_play() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::crab(8, 0);
        settle(&mut e, &m);
        let feet = e.aabb().bottom();
        assert_eq!(e.target().stance, Stance::Active);
        e.defeat();
        assert_eq!(e.target().stance, Stance::Out);
        assert_eq!(e.aabb().bottom(), feet, "squashes onto the floor");
        assert_eq!(e.aabb().h, 4.0);
        for _ in 0..crab::SQUASH {
            assert!(!e.is_gone(&m));
            e.step(&m, FAR);
        }
        assert!(e.is_gone(&m));
        e.defeat(); // idempotent
        assert!(e.is_gone(&m));
    }

    #[test]
    fn a_crab_is_a_burpin() {
        assert_eq!(Enemy::crab(0, 0).class(), EnemyClass::Burpin);
    }
}
