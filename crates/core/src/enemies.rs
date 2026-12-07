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
    Octopus,
    Spider,
}

/// Spider tuning (GDD section 7). Frames are 60 Hz.
pub mod spider {
    pub const SIZE: (f32, f32) = (12.0, 10.0);
    /// Triggers when the player is within this far sideways...
    pub const TRIGGER_X: f32 = 20.0;
    /// ...and between 0 and this far below it (6 tiles).
    pub const TRIGGER_DOWN: f32 = 96.0;
    pub const SHAKE: u16 = 24; // 0.4 s
    /// Speed down the thread, px/s.
    pub const DROP_SPEED: f32 = 150.0;
    pub const WINDUP: u16 = 18; // mouth opens at the bottom
    pub const COOLDOWN: u16 = 30;
    /// Speed back up the thread, px/s.
    pub const CLIMB_SPEED: f32 = 60.0;
    /// Web puff drift speed (px/s): sideways toward the player, and down.
    pub const WEB_SPEED: f32 = 40.0;
    pub const WEB_FALL: f32 = 60.0;
    /// The spider hangs this far above the player's head (never on top of them).
    pub const HOVER_GAP: f32 = 8.0;
}

/// Small octopus tuning (GDD section 7). Frames are 60 Hz.
pub mod octopus {
    pub const SIZE: (f32, f32) = (14.0, 14.0);
    /// Notices the player within 8 tiles across and 5 tiles up or down.
    pub const SIGHT_X: f32 = 128.0;
    pub const SIGHT_Y: f32 = 80.0;
    pub const WINDUP: u16 = 36; // 0.6 s, cheeks puff
    pub const RECOVER: u16 = 60; // 1 s
    /// Glob flight time in frames: farther targets take longer.
    pub fn flight_steps(dx: f32) -> u16 {
        ((dx.abs() * 0.6) as u16).clamp(30, 72)
    }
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
    /// Spider: trembling on its thread before it drops; frames left.
    Shake(u16),
    /// Spider: descending its thread.
    Dropping,
    /// Spider: climbing back to its anchor.
    Climbing,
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
    /// Where an in-progress attack is aimed (captured when the windup starts).
    aim: Vec2,
    /// Where a hanging enemy is anchored (top-left of its resting hitbox).
    home: Vec2,
}

impl Enemy {
    /// An enemy of `kind` standing on the floor of tile (`col`, `row`).
    fn standing(kind: EnemyKind, (w, h): (f32, f32), col: i32, row: i32) -> Self {
        let t = TILE as f32;
        Self {
            kind,
            pos: Vec2::new(col as f32 * t + (t - w) / 2.0, (row + 1) as f32 * t - h),
            size: Vec2::new(w, h),
            vel_y: 0.0,
            facing: -1,
            state: EnemyState::Patrol,
            aim: Vec2::default(),
            home: Vec2::default(),
        }
    }

    /// A crab standing on the floor of tile (`col`, `row`).
    pub fn crab(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Crab, crab::SIZE, col, row)
    }

    /// A spider hanging from the top of tile (`col`, `row`).
    pub fn spider(col: i32, row: i32) -> Self {
        let mut e = Self::standing(EnemyKind::Spider, spider::SIZE, col, row);
        e.pos.y = row as f32 * TILE as f32;
        e.home = e.pos;
        e
    }

    /// Where a hanging enemy is anchored.
    pub fn home(&self) -> Vec2 {
        self.home
    }

    /// A small octopus sitting on the floor of tile (`col`, `row`).
    pub fn octopus(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Octopus, octopus::SIZE, col, row)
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
            EnemyKind::Crab | EnemyKind::Octopus | EnemyKind::Spider => EnemyClass::Burpin,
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
        // Flatten onto the floor: keep the feet where they are.
        let flat = 4.0;
        self.pos.y += self.size.y - flat;
        self.size = Vec2::new(self.size.x, flat);
        self.state = EnemyState::Squashed(crab::SQUASH);
    }

    /// Advance one fixed step; may fire a projectile.
    pub fn step(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.kind {
            EnemyKind::Crab => self.step_crab(map, player),
            EnemyKind::Octopus => self.step_octopus(map, player),
            EnemyKind::Spider => self.step_spider(map, player),
        }
    }

    /// Hangs from the ceiling; when the player walks underneath it shakes, drops
    /// down its thread, burps a slowing web puff, then climbs back up.
    fn step_spider(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
        match self.state {
            EnemyState::Squashed(left) => {
                self.state = EnemyState::Squashed(left.saturating_sub(1));
                None
            }
            EnemyState::Patrol => {
                let c = self.center();
                let below = p.y - self.aabb().bottom();
                if (p.x - c.x).abs() <= spider::TRIGGER_X
                    && (0.0..=spider::TRIGGER_DOWN).contains(&below)
                {
                    // Remember the top of the player's head: the drop stops above it.
                    self.aim = Vec2::new(p.x, player.y);
                    self.state = EnemyState::Shake(spider::SHAKE);
                }
                None
            }
            EnemyState::Shake(left) => {
                self.state = if left > 1 {
                    EnemyState::Shake(left - 1)
                } else {
                    EnemyState::Dropping
                };
                None
            }
            EnemyState::Dropping => {
                // Down the thread until just above where the player's head was,
                // the floor, or the end of the thread.
                let hover = self.aim.y - spider::HOVER_GAP - self.size.y / 2.0;
                let stop_y = hover.min(self.home.y + spider::TRIGGER_DOWN + self.size.y);
                let want = (spider::DROP_SPEED * DT).min((stop_y - self.center().y).max(0.0));
                let moved = move_and_collide(map, self.aabb(), Vec2::new(0.0, want));
                self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
                if moved.hits.down || self.center().y >= stop_y - 0.001 {
                    self.face_player(player);
                    self.state = EnemyState::Windup(spider::WINDUP);
                }
                None
            }
            EnemyState::Windup(left) => {
                if left > 1 {
                    self.state = EnemyState::Windup(left - 1);
                    return None;
                }
                self.state = EnemyState::Cooldown(spider::COOLDOWN);
                Some(Projectile::new(
                    ProjKind::Web,
                    self.center(),
                    Vec2::new(spider::WEB_SPEED * f32::from(self.facing), spider::WEB_FALL),
                ))
            }
            EnemyState::Cooldown(left) => {
                self.state = if left > 1 {
                    EnemyState::Cooldown(left - 1)
                } else {
                    EnemyState::Climbing
                };
                None
            }
            EnemyState::Climbing => {
                self.pos.y = (self.pos.y - spider::CLIMB_SPEED * DT).max(self.home.y);
                if self.pos.y <= self.home.y {
                    self.state = EnemyState::Patrol;
                }
                None
            }
        }
    }

    /// Sits on its ledge; lobs an ink glob at where the player *was* when the
    /// windup began, so moving after the tell dodges it.
    fn step_octopus(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.state {
            EnemyState::Squashed(left) => {
                self.state = EnemyState::Squashed(left.saturating_sub(1));
                None
            }
            EnemyState::Patrol => {
                self.fall(map);
                let c = self.center();
                let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
                if (p.x - c.x).abs() <= octopus::SIGHT_X && (p.y - c.y).abs() <= octopus::SIGHT_Y {
                    self.face_player(player);
                    self.aim = p;
                    self.state = EnemyState::Windup(octopus::WINDUP);
                }
                None
            }
            EnemyState::Windup(left) => {
                self.fall(map);
                if left > 1 {
                    self.state = EnemyState::Windup(left - 1);
                    return None;
                }
                self.state = EnemyState::Cooldown(octopus::RECOVER);
                let c = self.center();
                let mouth = Vec2::new(c.x + f32::from(self.facing) * 4.0, self.pos.y);
                let steps = octopus::flight_steps(self.aim.x - mouth.x);
                Some(Projectile::lob(ProjKind::Ink, mouth, self.aim, steps))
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
            // Spider-only states: never entered by this enemy.
            EnemyState::Shake(_) | EnemyState::Dropping | EnemyState::Climbing => None,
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
            // Spider-only states: never entered by this enemy.
            EnemyState::Shake(_) | EnemyState::Dropping | EnemyState::Climbing => None,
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

    // ---- spider

    /// A ceiling over a floor: spider hangs at col 8; the player area is open.
    fn spider_map() -> Tilemap {
        map(&[
            "################",
            "................",
            "................",
            "................",
            "................",
            "...S............",
            "################",
        ])
    }

    fn hanging_spider() -> (Tilemap, Enemy) {
        (spider_map(), Enemy::spider(8, 1))
    }

    /// Player box centered at (cx, cy).
    fn at(cx: f32, cy: f32) -> Aabb {
        player_at(Vec2::new(cx, cy))
    }

    #[test]
    fn a_spider_hangs_from_the_top_of_its_tile() {
        let (_, e) = hanging_spider();
        assert_eq!(e.pos, Vec2::new(8.0 * 16.0 + 2.0, 16.0));
        assert_eq!(e.home(), e.pos);
        assert_eq!(e.class(), EnemyClass::Burpin);
    }

    #[test]
    fn a_spider_stays_put_unless_the_player_is_below_it() {
        let (m, mut e) = hanging_spider();
        let c = e.center();
        let below = c.y + 40.0;
        for (label, p) in [
            ("same height beside it", at(c.x + 10.0, c.y)),
            ("above it", at(c.x, c.y - 30.0)),
            ("too far sideways", at(c.x + 21.0, below)),
            ("too far down", at(c.x, c.y + 5.0 + 96.0 + 20.0)),
        ] {
            e.step(&m, p);
            assert_eq!(e.state, EnemyState::Patrol, "{label}");
        }
        e.step(&m, at(c.x + 20.0, below));
        assert!(
            matches!(e.state, EnemyState::Shake(_)),
            "20 px sideways triggers"
        );
    }

    #[test]
    fn full_cycle_shake_drop_burp_climb_back_to_the_anchor() {
        let (m, mut e) = hanging_spider();
        let c = e.center();
        let player = at(c.x, c.y + 50.0);
        let home = e.pos;
        let mut web_at = None;
        let mut states = Vec::new();
        for i in 0..600 {
            let fired = e.step(&m, player);
            if fired.is_some() {
                web_at = Some(i);
            }
            if states.last() != Some(&e.state)
                && !matches!(
                    e.state,
                    EnemyState::Windup(_) | EnemyState::Cooldown(_) | EnemyState::Shake(_)
                )
            {
                states.push(e.state);
            }
            if i > 10 && e.state == EnemyState::Patrol && web_at.is_some() {
                break;
            }
        }
        assert!(web_at.is_some(), "burped");
        assert_eq!(e.pos, home, "back exactly at its anchor");
        assert_eq!(e.state, EnemyState::Patrol);
        // It must have gone through Dropping and Climbing.
        assert!(states.contains(&EnemyState::Dropping) && states.contains(&EnemyState::Climbing));
    }

    #[test]
    fn shake_lasts_0_4_seconds_then_it_drops_at_150_px_per_second() {
        let (m, mut e) = hanging_spider();
        let c = e.center();
        let player = at(c.x, c.y + 70.0);
        e.step(&m, player); // trigger
        assert_eq!(e.state, EnemyState::Shake(spider::SHAKE));
        for _ in 0..spider::SHAKE - 1 {
            e.step(&m, player);
            assert!(matches!(e.state, EnemyState::Shake(_)));
        }
        e.step(&m, player);
        assert_eq!(e.state, EnemyState::Dropping);
        let y0 = e.pos.y;
        assert_eq!(y0, e.home().y, "no movement while shaking");
        for _ in 0..6 {
            e.step(&m, player);
        }
        assert!(
            (e.pos.y - y0 - 15.0).abs() < 0.001,
            "6 steps x 2.5 px: {}",
            e.pos.y - y0
        );
    }

    #[test]
    fn it_drops_to_just_above_the_players_head_and_no_further() {
        let (m, mut e) = hanging_spider();
        let c = e.center();
        let player = at(c.x, c.y + 48.0);
        let head = player.y;
        for _ in 0..200 {
            e.step(&m, player);
            if matches!(e.state, EnemyState::Windup(_)) {
                break;
            }
        }
        assert!(matches!(e.state, EnemyState::Windup(_)));
        assert!(
            (e.aabb().bottom() - (head - spider::HOVER_GAP)).abs() < 0.01,
            "hovers {} px over the head: bottom {} head {head}",
            spider::HOVER_GAP,
            e.aabb().bottom()
        );
        assert!(!e.aabb().overlaps(&player), "never touches the player");
    }

    #[test]
    fn the_thread_stops_the_drop_at_the_floor() {
        // Floor just under the spider: only two rows of room.
        let m = map(&[
            "################",
            "................",
            "S...............",
            "################",
        ]);
        let mut e = Enemy::spider(8, 1);
        let c = e.center();
        let player = at(c.x, c.y + 80.0); // "below" the floor in the player's eyes
        let player = Aabb::new(player.x, 16.0 + 16.0 + 4.0, 14.0, 16.0);
        for _ in 0..300 {
            e.step(&m, player);
            assert!(
                e.aabb().bottom() <= 48.0 + 0.01,
                "never through the floor: {}",
                e.aabb().bottom()
            );
        }
    }

    #[test]
    fn the_web_puff_drifts_toward_the_players_side() {
        for (dx, sign) in [(10.0f32, 1.0f32), (-10.0, -1.0)] {
            let (m, mut e) = hanging_spider();
            let c = e.center();
            let player = at(c.x + dx, c.y + 50.0);
            let web = (0..600).find_map(|_| e.step(&m, player)).expect("web");
            assert_eq!(web.kind, ProjKind::Web);
            // Drift one step and compare with the spawn point.
            let x0 = web.pos.x;
            let mut w = web.clone();
            w.step(&m);
            assert!(((w.pos.x - x0) * sign) > 0.0, "drifts {sign}");
        }
    }

    #[test]
    fn a_stomped_spider_squashes_and_goes_away() {
        let (m, mut e) = hanging_spider();
        e.defeat();
        assert_eq!(e.target().stance, Stance::Out);
        for _ in 0..crab::SQUASH {
            e.step(&m, FAR);
        }
        assert!(e.is_gone(&m));
    }

    // ---- octopus

    /// An empty `rows` x `cols` map with the single player spawn top-left.
    fn open_sky(rows: usize, cols: usize) -> String {
        let mut v = vec![".".repeat(cols); rows];
        v[0].replace_range(0..1, "S");
        v.join("\n")
    }

    const FLAT: [&str; 2] = [
        "S...............................",
        "################################",
    ];

    fn octo_world() -> (Tilemap, Enemy) {
        let m = map(&FLAT);
        let mut e = Enemy::octopus(16, 0);
        settle(&mut e, &m);
        (m, e)
    }

    fn player_at(c: Vec2) -> Aabb {
        Aabb::new(c.x - 7.0, c.y - 8.0, 14.0, 16.0)
    }

    #[test]
    fn an_octopus_sits_still_until_the_player_is_within_range() {
        let (m, mut e) = octo_world();
        let c = e.center();
        let start = e.pos;
        for _ in 0..120 {
            e.step(&m, player_at(Vec2::new(c.x + 129.0, c.y)));
        }
        assert_eq!(e.pos, start, "never moves");
        assert_eq!(e.state, EnemyState::Patrol, "just out of range");
        e.step(&m, player_at(Vec2::new(c.x - 128.0, c.y)));
        assert!(
            matches!(e.state, EnemyState::Windup(_)),
            "8 tiles away on the left counts"
        );
    }

    #[test]
    fn octopus_ignores_a_player_a_screen_above() {
        let (m, mut e) = octo_world();
        let c = e.center();
        e.step(&m, player_at(Vec2::new(c.x, c.y - 81.0)));
        assert_eq!(e.state, EnemyState::Patrol);
        e.step(&m, player_at(Vec2::new(c.x, c.y - 80.0)));
        assert!(matches!(e.state, EnemyState::Windup(_)));
    }

    #[test]
    fn octopus_burp_timing_is_windup_then_recover() {
        let (m, mut e) = octo_world();
        let p = player_at(Vec2::new(e.center().x - 60.0, e.center().y));
        let mut fired = Vec::new();
        for i in 0..400u64 {
            if e.step(&m, p).is_some() {
                fired.push(i);
            }
        }
        let first = u64::from(octopus::WINDUP);
        let gap = u64::from(octopus::WINDUP + octopus::RECOVER + 1);
        assert_eq!(&fired[..3], &[first, first + gap, first + 2 * gap]);
    }

    #[test]
    fn the_glob_is_aimed_where_the_player_was_when_the_windup_began() {
        let (m, mut e) = octo_world();
        let target = Vec2::new(e.center().x - 70.0, e.center().y + 2.0);
        e.step(&m, player_at(target)); // windup starts, aim captured
                                       // The player runs away during the tell.
        let far = player_at(Vec2::new(e.center().x - 120.0, e.center().y));
        let glob = (0..100).find_map(|_| e.step(&m, far)).expect("fires");
        // Fly it through empty space for its whole flight; it lands on `target`.
        let open = Tilemap::parse(&open_sky(24, 33)).unwrap();
        let mut g = glob.clone();
        let steps = octopus::flight_steps(target.x - (e.center().x - 4.0));
        for _ in 0..steps {
            g.step(&open);
        }
        let c = Vec2::new(g.pos.x + 4.0, g.pos.y + 4.0);
        assert!(
            (c.x - target.x).abs() < 0.05 && (c.y - target.y).abs() < 0.05,
            "landed at {c:?}, wanted {target:?}"
        );
    }

    #[test]
    fn the_glob_arcs_upward_first() {
        let (m, mut e) = octo_world();
        let p = player_at(Vec2::new(e.center().x - 100.0, e.center().y));
        let glob = (0..100).find_map(|_| e.step(&m, p)).unwrap();
        let mut g = glob.clone();
        let y0 = g.pos.y;
        let open = Tilemap::parse(&open_sky(24, 33)).unwrap();
        g.step(&open);
        assert!(g.pos.y < y0, "lobbed up before it falls");
    }

    #[test]
    fn a_stomped_octopus_squashes_with_its_feet_planted() {
        let (m, mut e) = octo_world();
        let feet = e.aabb().bottom();
        e.defeat();
        assert_eq!(e.aabb().bottom(), feet);
        assert_eq!(e.size().x, octopus::SIZE.0);
        assert!(e.is_defeated());
        for _ in 0..crab::SQUASH {
            e.step(&m, FAR);
        }
        assert!(e.is_gone(&m));
    }
}
