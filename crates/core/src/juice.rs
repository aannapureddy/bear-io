//! Game feel: particles and hit-stop, driven by the events a step raised.
//!
//! This is purely cosmetic and lives outside [`World`]: the simulation never reads it, so
//! it cannot change gameplay or break determinism. It has its own tiny seeded generator so
//! the same events always make the same particles (and so it can be tested). One switch
//! turns every effect off (particles, hit-stop and the boss's screen shake) for players who
//! find them tiring; the frontend binds it to a key.

use crate::{Event, Source, Vec2, World};

/// What a particle looks like (the renderer picks colour and size per kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spark {
    /// A grey-brown puff kicked up from the ground.
    Dust,
    /// A yellow star (stomps, bonks).
    Star,
    /// A gold sparkle (beans, power-ups).
    Glint,
    /// A red-orange chip (getting hurt).
    Ouch,
    /// A green-purple blob of burp.
    Burp,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: u8,
    pub max_life: u8,
    pub kind: Spark,
}

impl Particle {
    /// 1.0 when new, fading to 0.0.
    pub fn fade(&self) -> f32 {
        f32::from(self.life) / f32::from(self.max_life.max(1))
    }
}

/// Never more than this many particles alive: a burst in a busy moment cannot snowball.
pub const MAX_PARTICLES: usize = 160;

/// Frames to freeze the world on an impact: a stomp barely, a boss hit a lot.
pub const STOP_STOMP: u8 = 3;
pub const STOP_HURT: u8 = 5;
pub const STOP_BOSS_HIT: u8 = 9;

#[derive(Debug, Clone)]
pub struct Juice {
    particles: Vec<Particle>,
    hit_stop: u8,
    seed: u32,
    enabled: bool,
}

impl Default for Juice {
    fn default() -> Self {
        Self::new()
    }
}

impl Juice {
    pub fn new() -> Self {
        Self {
            particles: Vec::new(),
            hit_stop: 0,
            seed: 0x9E37_79B9,
            enabled: true,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// The accessibility switch: off clears everything that is in flight.
    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if !on {
            self.particles.clear();
            self.hit_stop = 0;
        }
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    /// Whether the world should skip this step (the freeze on an impact). Counts down.
    pub fn frozen(&mut self) -> bool {
        if self.hit_stop > 0 {
            self.hit_stop -= 1;
            true
        } else {
            false
        }
    }

    /// A pseudo-random number in `[-1, 1]` (xorshift: deterministic, no dependency).
    fn rand(&mut self) -> f32 {
        let mut x = self.seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.seed = x;
        (x >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    }

    fn burst(&mut self, at: Vec2, kind: Spark, count: usize, speed: f32, up: f32, life: u8) {
        for _ in 0..count {
            if self.particles.len() >= MAX_PARTICLES {
                return;
            }
            let (rx, ry) = (self.rand(), self.rand());
            let jitter = (self.rand() * 0.5 + 0.5) * f32::from(life / 3);
            self.particles.push(Particle {
                pos: at,
                vel: Vec2::new(rx * speed * 3.0, ry * speed * 1.4 - up * 2.4),
                life: life - jitter as u8,
                max_life: life,
                kind,
            });
        }
    }

    fn freeze(&mut self, frames: u8) {
        self.hit_stop = self.hit_stop.max(frames);
    }

    /// React to what one step did. Call once per simulation step with its events.
    pub fn react(&mut self, events: &[Event], world: &World) {
        if !self.enabled {
            return;
        }
        let body = world.player().aabb();
        let feet = Vec2::new(body.x + body.w / 2.0, body.y + body.h);
        let chest = Vec2::new(body.x + body.w / 2.0, body.y + body.h / 2.0);
        for event in events {
            match event {
                Event::Jump => self.burst(feet, Spark::Dust, 3, 18.0, 6.0, 14),
                Event::Stomp => {
                    self.burst(feet, Spark::Dust, 5, 30.0, 8.0, 16);
                    self.burst(feet, Spark::Star, 4, 36.0, 24.0, 20);
                    self.freeze(STOP_STOMP);
                }
                Event::Pound => {
                    // A ring of dust along the floor both ways and a short jolt.
                    self.burst(feet, Spark::Dust, 10, 56.0, 6.0, 20);
                    // Each hero's pound has its own sparkle: Murpin's probe crackles, Spawn throws
                    // a tantrum of stars, Bear spills coffee-bean glints.
                    let (spark, n) = match world.hero() {
                        crate::Hero::Murpin => (Spark::Glint, 8),
                        crate::Hero::Spawn => (Spark::Star, 9),
                        crate::Hero::Bear => (Spark::Glint, 5),
                    };
                    self.burst(feet, spark, n, 48.0, 22.0, 22);
                    self.freeze(STOP_STOMP);
                }
                Event::Defeat => self.burst(chest, Spark::Star, 5, 40.0, 20.0, 22),
                Event::Bonk => {
                    self.burst(chest, Spark::Star, 8, 44.0, 18.0, 24);
                    self.freeze(STOP_STOMP);
                }
                Event::Bean => self.burst(chest, Spark::Glint, 4, 26.0, 12.0, 16),
                Event::Find => {
                    self.burst(chest, Spark::Glint, 16, 70.0, 26.0, 30);
                    self.burst(chest, Spark::Star, 6, 50.0, 22.0, 26);
                }
                Event::PowerUp(_) => self.burst(chest, Spark::Glint, 12, 52.0, 20.0, 26),
                Event::CrateOpened | Event::CrateBroken => {
                    self.burst(chest, Spark::Dust, 7, 40.0, 14.0, 18);
                }
                Event::Hurt => {
                    self.burst(chest, Spark::Ouch, 10, 56.0, 16.0, 22);
                    self.freeze(STOP_HURT);
                }
                Event::Died => self.burst(chest, Spark::Ouch, 16, 70.0, 26.0, 30),
                Event::Burp(src) => {
                    // At the newest projectile (what was just burped), or the boss's mouth.
                    let at = match (src, world.projectiles().last(), world.boss()) {
                        (_, Some(p), _) => {
                            let b = p.aabb();
                            Vec2::new(b.x + b.w / 2.0, b.y + b.h / 2.0)
                        }
                        (Source::Boss, None, Some(boss)) => {
                            let b = boss.aabb();
                            Vec2::new(b.x + b.w * 0.2, b.y + b.h * 0.5)
                        }
                        _ => continue,
                    };
                    let (n, speed) = if matches!(src, Source::Boss) {
                        (10, 60.0)
                    } else {
                        (5, 28.0)
                    };
                    self.burst(at, Spark::Burp, n, speed, 4.0, 22);
                }
                Event::BossHit => {
                    if let Some(boss) = world.boss() {
                        let b = boss.aabb();
                        let top = Vec2::new(b.x + b.w / 2.0, b.y + 4.0);
                        self.burst(top, Spark::Star, 14, 80.0, 30.0, 30);
                        self.burst(top, Spark::Burp, 8, 60.0, 10.0, 26);
                    }
                    self.freeze(STOP_BOSS_HIT);
                }
                Event::BossDefeated => {
                    if let Some(boss) = world.boss() {
                        let b = boss.aabb();
                        let mid = Vec2::new(b.x + b.w / 2.0, b.y + b.h / 2.0);
                        self.burst(mid, Spark::Burp, 40, 110.0, 20.0, 40);
                        self.burst(mid, Spark::Glint, 30, 120.0, 30.0, 40);
                    }
                    self.freeze(STOP_BOSS_HIT);
                }
                _ => {}
            }
        }
    }

    /// Advance the particles one simulation step: drift, gravity, fade.
    pub fn step(&mut self) {
        let dt = 1.0 / crate::SIM_HZ as f32;
        for p in &mut self.particles {
            p.pos.x += p.vel.x * dt;
            p.pos.y += p.vel.y * dt;
            p.vel.y += 160.0 * dt; // a light pull down
            p.vel.x *= 0.97;
            p.life = p.life.saturating_sub(1);
        }
        self.particles.retain(|p| p.life > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Hero, Input, Tilemap};

    fn world() -> World {
        let map = Tilemap::parse("S...\n####").unwrap();
        let mut w = World::new(map, Hero::Bear);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        w
    }

    #[test]
    fn a_stomp_makes_dust_and_stars_and_a_brief_freeze() {
        let w = world();
        let mut j = Juice::new();
        j.react(&[Event::Stomp], &w);
        assert!(j.particles().iter().any(|p| p.kind == Spark::Dust));
        assert!(j.particles().iter().any(|p| p.kind == Spark::Star));
        let frozen = (0..10).filter(|_| j.frozen()).count();
        assert_eq!(frozen, usize::from(STOP_STOMP));
    }

    #[test]
    fn a_boss_hit_freezes_longer_than_a_stomp() {
        const _: () = assert!(STOP_BOSS_HIT > STOP_HURT && STOP_HURT > STOP_STOMP);
        let w = world();
        let mut j = Juice::new();
        j.react(&[Event::Hurt, Event::Stomp], &w);
        let frozen = (0..20).filter(|_| j.frozen()).count();
        assert_eq!(
            frozen,
            usize::from(STOP_HURT),
            "the longest wins, they do not add up"
        );
    }

    #[test]
    fn particles_start_at_the_player_drift_and_expire() {
        let w = world();
        let mut j = Juice::new();
        j.react(&[Event::Bean], &w);
        let body = w.player().aabb();
        for p in j.particles() {
            assert!((p.pos.x - (body.x + body.w / 2.0)).abs() < 0.01);
            assert!(p.kind == Spark::Glint);
        }
        let n = j.particles().len();
        assert!(n > 0);
        for _ in 0..60 {
            j.step();
        }
        assert!(j.particles().is_empty(), "all faded out, none left behind");
    }

    #[test]
    fn the_same_events_always_make_the_same_particles() {
        let w = world();
        let (mut a, mut b) = (Juice::new(), Juice::new());
        for j in [&mut a, &mut b] {
            j.react(&[Event::Stomp, Event::Bean, Event::Hurt], &w);
            for _ in 0..5 {
                j.step();
            }
        }
        assert_eq!(a.particles(), b.particles());
    }

    #[test]
    fn a_flood_of_events_never_exceeds_the_cap() {
        let w = world();
        let mut j = Juice::new();
        for _ in 0..200 {
            j.react(&[Event::Died, Event::PowerUp(crate::ItemKind::Milk)], &w);
        }
        assert!(j.particles().len() <= MAX_PARTICLES);
    }

    #[test]
    fn the_accessibility_switch_turns_everything_off() {
        let w = world();
        let mut j = Juice::new();
        j.react(&[Event::BossHit, Event::Stomp, Event::Died], &w);
        assert!(!j.particles().is_empty());
        j.set_enabled(false);
        assert!(j.particles().is_empty(), "in-flight effects are cleared");
        assert!(!j.frozen(), "and so is the freeze");
        j.react(&[Event::Stomp, Event::Hurt, Event::BossHit], &w);
        assert!(j.particles().is_empty(), "nothing new while off");
        assert!(!j.frozen());
        j.set_enabled(true);
        j.react(&[Event::Bean], &w);
        assert!(!j.particles().is_empty(), "and back on again");
    }

    #[test]
    fn the_random_numbers_stay_in_range() {
        let mut j = Juice::new();
        for _ in 0..1000 {
            let r = j.rand();
            assert!((-1.0..=1.0).contains(&r), "{r}");
        }
    }
}
