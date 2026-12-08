//! The X ability: shared plumbing (GDD section 5).
//!
//! Every hero has one move on X, with its own cooldown. This module owns the
//! cooldown clock; the move itself (beam, thrown binky, dash) lives with the
//! hero and receives `powered` (Milk) when it fires. `World` calls
//! [`AbilityState::tick`] once per step, then [`AbilityState::try_start`] when
//! X goes down.

use crate::{
    collide::{move_and_collide, Aabb},
    enemies::Enemy,
    hero::Hero,
    level::Tilemap,
    math::Vec2,
    rules::{self, Attack, TargetEffect},
    DT, TILE,
};

/// Cooldown after using the ability, in 60 Hz frames.
pub fn cooldown_frames(hero: Hero) -> u16 {
    match hero {
        Hero::Murpin => 72, // 1.2 s
        Hero::Spawn => 48,  // 0.8 s
        Hero::Bear => 60,   // 1.0 s
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbilityState {
    /// Frames until the ability can be used again (0 = ready).
    cooldown: u16,
}

impl AbilityState {
    /// A fresh state: ready to use.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_ready(&self) -> bool {
        self.cooldown == 0
    }

    /// Frames left on the cooldown.
    pub fn remaining(&self) -> u16 {
        self.cooldown
    }

    /// 0.0 just after use, 1.0 when ready (for the HUD meter).
    pub fn charge(&self, hero: Hero) -> f32 {
        let total = f32::from(cooldown_frames(hero));
        1.0 - f32::from(self.cooldown) / total
    }

    /// One step of cooldown.
    pub fn tick(&mut self) {
        self.cooldown = self.cooldown.saturating_sub(1);
    }

    /// Use the ability if it is ready; returns whether it fired.
    pub fn try_start(&mut self, hero: Hero) -> bool {
        if !self.is_ready() {
            return false;
        }
        self.cooldown = cooldown_frames(hero);
        true
    }

    /// Back to ready (a respawn starts fresh).
    pub fn reset(&mut self) {
        self.cooldown = 0;
    }
}

// ---------------------------------------------------------------- Probe Zap

/// Probe Zap reach in pixels: 5 tiles, or 8 once powered.
pub const ZAP_RANGE: f32 = 80.0;
pub const ZAP_RANGE_POWERED: f32 = 128.0;
/// Beam thickness, pixels.
pub const BEAM_THICKNESS: f32 = 6.0;
/// How long the beam stays visible, frames.
pub const BEAM_FRAMES: u16 = 8;

/// A fired Probe Zap beam.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beam {
    /// Where it starts (the probe tip) and where it ends, pixels.
    pub x0: f32,
    pub x1: f32,
    /// Height of its centre line.
    pub y: f32,
    pub powered: bool,
    /// Frames of visibility left.
    pub ttl: u16,
}

impl Beam {
    /// The area it covers.
    pub fn rect(&self) -> Aabb {
        let (left, right) = if self.x0 <= self.x1 {
            (self.x0, self.x1)
        } else {
            (self.x1, self.x0)
        };
        Aabb::new(
            left,
            self.y - BEAM_THICKNESS / 2.0,
            right - left,
            BEAM_THICKNESS,
        )
    }
}

/// How far a beam from `x` travelling in `dir` (-1 or 1) at height `y` gets
/// before terrain stops it, capped at `range`. Returns the end x.
pub fn clip_to_terrain(map: &Tilemap, x: f32, y: f32, dir: i8, range: f32) -> f32 {
    let t = TILE as f32;
    let row = (y / t).floor() as i32;
    let end = x + f32::from(dir) * range;
    let mut col = (x / t).floor() as i32;
    let last = (end / t).floor() as i32;
    loop {
        if map.is_solid(col, row) {
            // The near face of the wall.
            let near = if dir > 0 {
                col as f32 * t
            } else {
                (col + 1) as f32 * t
            };
            let hit = if dir > 0 { near.max(x) } else { near.min(x) };
            return if dir > 0 { hit.min(end) } else { hit.max(end) };
        }
        if col == last {
            return end;
        }
        col += i32::from(dir);
    }
}

/// Fire the probe from the player's `body`: where the beam goes and which
/// enemies (by index) it hits. Unpowered it stops at the first thing it hits;
/// powered it pierces everything in line and reaches farther. Terrain always
/// stops it, and enemies it cannot affect (already out, or the boss) are
/// ignored rather than blocking it.
pub fn fire_zap(
    map: &Tilemap,
    body: Aabb,
    facing: i8,
    powered: bool,
    enemies: &[Enemy],
) -> (Beam, Vec<usize>) {
    let dir = if facing < 0 { -1 } else { 1 };
    let range = if powered {
        ZAP_RANGE_POWERED
    } else {
        ZAP_RANGE
    };
    let y = body.y + body.h / 2.0;
    let x0 = if dir > 0 { body.right() } else { body.x };
    let reach = clip_to_terrain(map, x0, y, dir, range);
    let mut beam = Beam {
        x0,
        x1: reach,
        y,
        powered,
        ttl: BEAM_FRAMES,
    };
    // The beam is drawn along the probe, but what it hits is the whole band from the probe
    // down to the hero's feet: a Big or Powered hero is tall, and a beam through their chest
    // would otherwise sail over a rat, a crab or anything else that scuttles along the floor.
    let area = Aabb::new(
        beam.rect().x,
        y - BEAM_THICKNESS / 2.0,
        beam.rect().w,
        (body.bottom() - y + BEAM_THICKNESS / 2.0).max(BEAM_THICKNESS),
    );
    let mut hits: Vec<(usize, f32)> = enemies
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.aabb().overlaps(&area)
                && rules::resolve_attack(Attack::Ability, e.target()) != TargetEffect::None
        })
        .map(|(i, e)| (i, (e.center().x - x0).abs()))
        .collect();
    hits.sort_by(|a, b| a.1.total_cmp(&b.1));
    if !powered {
        hits.truncate(1);
        if let Some(&(i, _)) = hits.first() {
            // Stop the visible beam at the thing it hit.
            beam.x1 = enemies[i].center().x;
        }
    }
    (beam, hits.into_iter().map(|(i, _)| i).collect())
}

// ------------------------------------------------------------ Ground-pound

/// How far (px) from the hero a ground-pound's shockwave stuns things standing on the floor.
pub const POUND_REACH: f32 = 24.0;
/// How far (px) an enemy's feet may be from the hero's for the shockwave to reach it.
pub const POUND_BAND: f32 = 6.0;

// ------------------------------------------------------------ Coffee Dash

/// Dash length in steps (0.25 s).
pub const DASH_FRAMES: u8 = 15;
/// Dash distance in pixels: 4 tiles, or 8 once powered.
pub const DASH_DISTANCE: f32 = 64.0;
pub const DASH_DISTANCE_POWERED: f32 = 128.0;

// -------------------------------------------------------------- Binky Toss

/// Thrown binky hitbox edge, pixels.
pub const SHOT_SIZE: f32 = 6.0;
/// Horizontal speed, px/s.
pub const TOSS_SPEED: f32 = 150.0;
/// Upward launch speeds, px/s. One shot lobs the middle value; the powered fan
/// adds a flat one and a high one.
pub const TOSS_LIFT: f32 = 150.0;
pub const TOSS_LIFT_FLAT: f32 = 90.0;
pub const TOSS_LIFT_HIGH: f32 = 210.0;
/// Gravity on a thrown binky, px/s^2.
pub const SHOT_GRAVITY: f32 = 700.0;
/// Fraction of its speed kept when it bounces off the floor.
pub const BOUNCE_KEEP: f32 = 0.7;
/// Longest a thrown binky lives, frames (2 s).
pub const SHOT_FRAMES: u16 = 120;

/// A binky in flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    /// Top-left of the hitbox, pixels.
    pub pos: Vec2,
    vel: Vec2,
    /// Floor bounces it still has (starts at 1).
    bounces_left: u8,
    ttl: u16,
}

impl Shot {
    fn new(center: Vec2, vel: Vec2) -> Self {
        Self {
            pos: Vec2::new(center.x - SHOT_SIZE / 2.0, center.y - SHOT_SIZE / 2.0),
            vel,
            bounces_left: 1,
            ttl: SHOT_FRAMES,
        }
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.pos.x, self.pos.y, SHOT_SIZE, SHOT_SIZE)
    }

    pub fn velocity(&self) -> Vec2 {
        self.vel
    }

    pub fn is_expired(&self) -> bool {
        self.ttl == 0
    }

    /// Use it up (it hit something).
    pub fn spend(&mut self) {
        self.ttl = 0;
    }

    /// Advance one fixed step: arc, bounce once off the floor, then expire on
    /// the next floor contact, any wall, or when its time runs out.
    pub fn step(&mut self, map: &Tilemap) {
        self.ttl = self.ttl.saturating_sub(1);
        self.vel.y += SHOT_GRAVITY * DT;
        let moved = move_and_collide(
            map,
            self.aabb(),
            Vec2::new(self.vel.x * DT, self.vel.y * DT),
        );
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        if moved.hits.left || moved.hits.right {
            self.ttl = 0;
        }
        if moved.hits.up {
            self.vel.y = 0.0;
        }
        if moved.hits.down {
            if self.bounces_left > 0 {
                self.bounces_left -= 1;
                self.vel.y = -self.vel.y.abs() * BOUNCE_KEEP;
            } else {
                self.ttl = 0;
            }
        }
    }
}

/// The binkies a Toss throws: one, or a fan of three when powered.
pub fn toss_shots(body: Aabb, facing: i8, powered: bool) -> Vec<Shot> {
    let dir = if facing < 0 { -1.0 } else { 1.0 };
    let from = Vec2::new(
        if dir > 0.0 { body.right() } else { body.x } + dir * SHOT_SIZE / 2.0,
        body.y + body.h / 2.0,
    );
    let lifts: &[f32] = if powered {
        &[TOSS_LIFT_FLAT, TOSS_LIFT, TOSS_LIFT_HIGH]
    } else {
        &[TOSS_LIFT]
    };
    lifts
        .iter()
        .map(|lift| Shot::new(from, Vec2::new(dir * TOSS_SPEED, -lift)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- Probe Zap geometry and hit selection

    use crate::{enemies::Enemy, rules::Stance};

    fn zap_map(rows: &[&str]) -> Tilemap {
        Tilemap::parse(&rows.join("\n")).unwrap()
    }

    /// One row of sky over a floor, 40 tiles wide.
    fn flat() -> Tilemap {
        zap_map(&[
            "S.......................................",
            "########################################",
        ])
    }

    /// The player standing on col 1 (x 16..30, y 0..16).
    const BODY: Aabb = Aabb::new(16.0, 0.0, 14.0, 16.0);

    fn crab_at(col: i32) -> Enemy {
        Enemy::crab(col, 0)
    }

    #[test]
    fn a_tall_hero_zaps_what_scuttles_along_the_floor() {
        let m = flat();
        // A Big hero: 24 tall, so the probe is 12 up while a rat is only 8 high.
        let tall = Aabb::new(16.0, -8.0, 14.0, 24.0);
        for powered in [false, true] {
            for e in [Enemy::rat(4, 0), Enemy::crab(4, 0)] {
                let (_, hits) = fire_zap(&m, tall, 1, powered, &[e]);
                assert_eq!(hits, vec![0], "powered {powered}");
            }
        }
        // But it still does not reach what hangs above the hero's head.
        let overhead = Enemy::spider(4, -4);
        assert!(fire_zap(&m, tall, 1, true, &[overhead]).1.is_empty());
    }

    #[test]
    fn unpowered_reach_is_five_tiles_and_powered_is_eight() {
        let m = flat();
        // Beam starts at x = 30. Unpowered covers [30, 110], powered [30, 158].
        for (col, plain, powered) in [
            (6, true, true),
            (7, false, true),
            (9, false, true),
            (10, false, false),
        ] {
            let es = [crab_at(col)];
            let (_, h1) = fire_zap(&m, BODY, 1, false, &es);
            let (_, h2) = fire_zap(&m, BODY, 1, true, &es);
            assert_eq!(!h1.is_empty(), plain, "col {col} unpowered");
            assert_eq!(!h2.is_empty(), powered, "col {col} powered");
        }
    }

    #[test]
    fn the_beam_runs_the_full_range_when_nothing_is_in_the_way() {
        let m = flat();
        let (b, hits) = fire_zap(&m, BODY, 1, false, &[]);
        assert!(hits.is_empty());
        assert_eq!((b.x0, b.x1), (30.0, 110.0));
        let (b, _) = fire_zap(&m, BODY, 1, true, &[]);
        assert_eq!((b.x0, b.x1), (30.0, 158.0));
        assert_eq!(b.ttl, BEAM_FRAMES);
        assert_eq!(b.y, 8.0, "from the middle of the body");
    }

    #[test]
    fn unpowered_stops_at_the_first_enemy_and_powered_pierces_them_all() {
        let m = flat();
        let es = [crab_at(6), crab_at(3), crab_at(4)];
        let (b, hits) = fire_zap(&m, BODY, 1, false, &es);
        assert_eq!(hits, vec![1], "only the nearest (index 1, col 3)");
        assert_eq!(b.x1, es[1].center().x, "the beam ends at its target");
        let (b, hits) = fire_zap(&m, BODY, 1, true, &es);
        assert_eq!(hits, vec![1, 2, 0], "all of them, nearest first");
        assert_eq!(b.x1, 158.0, "and keeps going");
    }

    #[test]
    fn terrain_stops_the_beam_and_shields_what_is_behind_it() {
        // A wall at col 5 (x 80..96) across the beam's row.
        let m = zap_map(&[
            "S....#..................................",
            "########################################",
        ]);
        let es = [crab_at(7)];
        for powered in [false, true] {
            let (b, hits) = fire_zap(&m, BODY, 1, powered, &es);
            assert_eq!(b.x1, 80.0, "ends at the wall face (powered={powered})");
            assert!(hits.is_empty(), "the crab behind the wall is safe");
        }
    }

    #[test]
    fn a_wall_right_in_front_makes_a_zero_length_beam() {
        let m = zap_map(&[
            "S##.....................................",
            "########################################",
        ]);
        let (b, _) = fire_zap(&m, Aabb::new(2.0, 0.0, 14.0, 16.0), 1, false, &[]);
        assert_eq!(b.x0, 16.0);
        assert_eq!(b.x1, 16.0);
    }

    #[test]
    fn facing_left_mirrors_everything() {
        let m = flat();
        let body = Aabb::new(300.0, 0.0, 14.0, 16.0); // x0 = 300 when facing left
        let es = [crab_at(15), crab_at(8)]; // centres 248 and 136
        let (b, hits) = fire_zap(&m, body, -1, false, &es);
        assert_eq!((b.x0, b.x1), (300.0, 248.0), "ends on the nearest target");
        assert_eq!(hits, vec![0]);
        let (b, hits) = fire_zap(&m, body, -1, true, &es);
        assert_eq!(b.x1, 300.0 - ZAP_RANGE_POWERED);
        assert_eq!(
            hits,
            vec![0, 1][..1].to_vec(),
            "128 px reaches col 15 but not col 8"
        );
    }

    #[test]
    fn enemies_that_are_out_do_not_block_or_get_hit() {
        let m = flat();
        let mut dead = crab_at(3);
        dead.defeat();
        assert_eq!(dead.target().stance, Stance::Out);
        let es = [dead, crab_at(5)];
        let (_, hits) = fire_zap(&m, BODY, 1, false, &es);
        assert_eq!(hits, vec![1], "the beam skips the squashed crab");
    }

    #[test]
    fn the_beam_only_hits_things_in_its_line() {
        // Player on row 2 of a 3-row world; an enemy up on row 0 is not in line.
        let m = zap_map(&[
            "........................................",
            "........................................",
            "S.......................................",
            "########################################",
        ]);
        let body = Aabb::new(16.0, 32.0, 14.0, 16.0);
        let es = [Enemy::crab(4, 0), Enemy::crab(5, 2)];
        let (_, hits) = fire_zap(&m, body, 1, true, &es);
        assert_eq!(hits, vec![1]);
    }

    #[test]
    fn sleeping_pedestrians_are_hit_but_bonked_ones_are_not() {
        let m = flat();
        let mut sleeper = Enemy::junkie(3, 0);
        sleeper.state = crate::enemies::EnemyState::Nod(100);
        let mut gone = Enemy::junkie(4, 0);
        assert!(gone.bonk(0.0));
        let (_, hits) = fire_zap(&m, BODY, 1, true, &[sleeper, gone]);
        assert_eq!(hits, vec![0], "a bonk can wake him; the bonked one is out");
    }

    #[test]
    fn clipping_works_in_both_directions() {
        // Walls at cols 2 (x 32..48) and 12 (x 192..208).
        let m = zap_map(&[
            "S.#.........#...........................",
            "########################################",
        ]);
        assert_eq!(
            clip_to_terrain(&m, 60.0, 8.0, 1, 200.0),
            192.0,
            "stops at the near face"
        );
        assert_eq!(
            clip_to_terrain(&m, 150.0, 8.0, -1, 200.0),
            48.0,
            "and from the other side"
        );
        assert_eq!(
            clip_to_terrain(&m, 60.0, 8.0, 1, 50.0),
            110.0,
            "range wins when closer"
        );
        assert_eq!(clip_to_terrain(&m, 60.0, 8.0, -1, 5.0), 55.0);
        assert_eq!(
            clip_to_terrain(&m, 40.0, 8.0, 1, 100.0),
            40.0,
            "starting inside a wall goes nowhere"
        );
    }

    // ---- Binky Toss

    fn toss_floor() -> Tilemap {
        zap_map(&[
            "S.......................................",
            "........................................",
            "........................................",
            "........................................",
            "########################################",
        ])
    }

    #[test]
    fn a_toss_arcs_up_then_down_with_the_expected_apex() {
        let m = toss_floor();
        let mut s = toss_shots(Aabb::new(16.0, 16.0, 14.0, 16.0), 1, false).remove(0);
        let y0 = s.pos.y;
        let mut apex = y0;
        let mut rising = true;
        for _ in 0..20 {
            s.step(&m);
            apex = apex.min(s.pos.y);
            if s.velocity().y > 0.0 {
                rising = false;
            }
        }
        assert!(!rising, "it came back down");
        let rise = y0 - apex;
        // v^2/2g = 16.07 in continuous time; gravity is applied before each
        // move here, which trims about v*dt/2 = 1.25 px.
        assert!((14.0..=16.1).contains(&rise), "apex {rise} px");
        assert!(s.pos.x > 16.0 + 14.0, "carried forward");
    }

    #[test]
    fn it_bounces_once_off_the_floor_keeping_seventy_percent_of_its_speed() {
        let m = toss_floor();
        let mut s = toss_shots(Aabb::new(16.0, 24.0, 14.0, 16.0), 1, false).remove(0);
        let mut bounces = 0;
        let mut last_vy = s.velocity().y;
        for _ in 0..200 {
            s.step(&m);
            let vy = s.velocity().y;
            // A bounce flips a downward velocity to upward in one step.
            if last_vy > 0.0 && vy < 0.0 {
                bounces += 1;
                if bounces == 1 {
                    // `last_vy` is the speed before this step's gravity kick.
                    let impact = last_vy + SHOT_GRAVITY * DT;
                    assert!(
                        (vy.abs() - impact * BOUNCE_KEEP).abs() < 1.0,
                        "kept {} of {impact}",
                        vy.abs()
                    );
                }
            }
            last_vy = vy;
            if s.is_expired() {
                break;
            }
        }
        assert_eq!(bounces, 1, "exactly one bounce");
        assert!(s.is_expired(), "and then it expires on the next landing");
    }

    #[test]
    fn walls_stop_a_thrown_binky_and_so_does_time() {
        // A three-tile wall at col 4 that the arc cannot clear.
        let m = zap_map(&[
            "S...#...................................",
            "....#...................................",
            "....#...................................",
            "########################################",
        ]);
        let mut s = toss_shots(Aabb::new(16.0, 32.0, 14.0, 16.0), 1, false).remove(0);
        for _ in 0..30 {
            s.step(&m);
        }
        assert!(s.is_expired(), "hit the wall at col 4");
        // In open air it still dies when its time is up, and not before.
        let sky = zap_map(&[
            "S...............................",
            "................................",
        ]);
        let mut s = Shot::new(Vec2::new(10.0, -200.0), Vec2::new(0.0, 0.0));
        for i in 1..SHOT_FRAMES {
            s.step(&sky);
            assert!(!s.is_expired(), "still flying at step {i}");
        }
        s.step(&sky);
        assert!(s.is_expired(), "time ran out after {SHOT_FRAMES} steps");
    }

    #[test]
    fn the_powered_fan_is_three_binkies_with_different_lifts() {
        let body = Aabb::new(16.0, 16.0, 14.0, 16.0);
        let one = toss_shots(body, 1, false);
        let fan = toss_shots(body, 1, true);
        assert_eq!(one.len(), 1);
        assert_eq!(fan.len(), 3);
        let mut lifts: Vec<f32> = fan.iter().map(|s| -s.velocity().y).collect();
        lifts.sort_by(f32::total_cmp);
        assert_eq!(lifts, vec![TOSS_LIFT_FLAT, TOSS_LIFT, TOSS_LIFT_HIGH]);
        assert!(fan.iter().all(|s| s.velocity().x == TOSS_SPEED));
        assert_eq!(fan[1].pos, one[0].pos, "the middle one is the plain toss");
    }

    #[test]
    fn throwing_left_mirrors_the_launch() {
        let body = Aabb::new(100.0, 16.0, 14.0, 16.0);
        let left = &toss_shots(body, -1, false)[0];
        let right = &toss_shots(body, 1, false)[0];
        assert_eq!(left.velocity().x, -TOSS_SPEED);
        assert!(left.aabb().right() <= body.x && right.pos.x >= body.right());
    }

    #[test]
    fn cooldowns_match_the_gdd() {
        assert_eq!(cooldown_frames(Hero::Murpin), 72, "1.2 s");
        assert_eq!(cooldown_frames(Hero::Spawn), 48, "0.8 s");
        assert_eq!(cooldown_frames(Hero::Bear), 60, "1.0 s");
    }

    #[test]
    fn a_fresh_state_is_ready_and_fires_once() {
        let mut a = AbilityState::new();
        assert!(a.is_ready());
        assert!(a.try_start(Hero::Spawn));
        assert!(!a.is_ready());
        assert!(!a.try_start(Hero::Spawn), "cannot fire during the cooldown");
    }

    #[test]
    fn ready_again_after_exactly_the_cooldown() {
        for hero in Hero::ALL {
            let n = cooldown_frames(hero);
            let mut a = AbilityState::new();
            a.try_start(hero);
            for i in 1..n {
                a.tick();
                assert!(!a.is_ready(), "{hero:?} still cooling at tick {i}");
            }
            a.tick();
            assert!(a.is_ready(), "{hero:?} ready after {n} ticks");
        }
    }

    #[test]
    fn charge_runs_from_empty_to_full() {
        let mut a = AbilityState::new();
        assert_eq!(a.charge(Hero::Bear), 1.0);
        a.try_start(Hero::Bear);
        assert_eq!(a.charge(Hero::Bear), 0.0);
        for _ in 0..30 {
            a.tick();
        }
        assert!((a.charge(Hero::Bear) - 0.5).abs() < 1e-6);
        a.reset();
        assert!(a.is_ready());
        assert_eq!(a.charge(Hero::Bear), 1.0);
    }

    #[test]
    fn ticking_a_ready_ability_does_nothing() {
        let mut a = AbilityState::new();
        for _ in 0..10 {
            a.tick();
        }
        assert!(a.is_ready());
        assert_eq!(a.remaining(), 0);
    }
}
