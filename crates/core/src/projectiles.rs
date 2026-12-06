//! Things enemies throw, spit or leave behind.

use crate::{
    collide::{overlaps_solid, Aabb},
    level::Tilemap,
    math::Vec2,
    DT,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjKind {
    /// Crab burp: a slow bubble that floats upward and pops.
    Bubble,
}

/// What touching a projectile does to the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    None,
    Hurt,
    /// Web: halves walking speed for a while.
    Slow,
}

impl ProjKind {
    /// Hitbox size, pixels.
    pub fn size(self) -> Vec2 {
        match self {
            ProjKind::Bubble => Vec2::new(10.0, 10.0),
        }
    }

    pub fn effect(self) -> Effect {
        match self {
            ProjKind::Bubble => Effect::Hurt,
        }
    }

    /// Lifetime in frames.
    fn lifetime(self) -> u16 {
        match self {
            ProjKind::Bubble => 180, // pops after ~3 s
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Projectile {
    pub kind: ProjKind,
    /// Top-left of the hitbox, pixels.
    pub pos: Vec2,
    vel: Vec2,
    ttl: u16,
}

impl Projectile {
    /// A projectile centered on `center` moving at `vel` (px/s).
    pub fn new(kind: ProjKind, center: Vec2, vel: Vec2) -> Self {
        let s = kind.size();
        Self {
            kind,
            pos: Vec2::new(center.x - s.x / 2.0, center.y - s.y / 2.0),
            vel,
            ttl: kind.lifetime(),
        }
    }

    pub fn aabb(&self) -> Aabb {
        let s = self.kind.size();
        Aabb::new(self.pos.x, self.pos.y, s.x, s.y)
    }

    pub fn effect(&self) -> Effect {
        self.kind.effect()
    }

    pub fn is_expired(&self) -> bool {
        self.ttl == 0
    }

    /// Frames of life left.
    pub fn ttl(&self) -> u16 {
        self.ttl
    }

    /// Advance one fixed step. May leave a follow-up projectile behind.
    pub fn step(&mut self, map: &Tilemap) -> Option<Projectile> {
        self.ttl = self.ttl.saturating_sub(1);
        match self.kind {
            ProjKind::Bubble => {
                self.pos.x += self.vel.x * DT;
                self.pos.y += self.vel.y * DT;
                // Bubbles pop on anything solid.
                if overlaps_solid(map, self.aabb()) {
                    self.ttl = 0;
                }
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_map() -> Tilemap {
        Tilemap::parse(&["S.........", "##########"].join("\n")).unwrap()
    }

    #[test]
    fn a_bubble_floats_slowly_upward_and_pops_after_three_seconds() {
        let m = open_map();
        let mut b = Projectile::new(
            ProjKind::Bubble,
            Vec2::new(40.0, 0.0),
            Vec2::new(20.0, -10.0),
        );
        let start = b.pos;
        for i in 0..180 {
            assert!(!b.is_expired(), "alive until frame 180 (frame {i})");
            b.step(&m);
        }
        assert!(b.is_expired(), "pops at exactly 180 frames");
        assert!(
            (b.pos.x - start.x - 60.0).abs() < 0.01,
            "drifted 20 px/s for 3 s"
        );
        assert!(
            (start.y - b.pos.y - 30.0).abs() < 0.01,
            "rose 10 px/s for 3 s"
        );
    }

    #[test]
    fn a_bubble_pops_when_it_touches_a_wall() {
        let m = Tilemap::parse(&["S..#", "####"].join("\n")).unwrap();
        let mut b = Projectile::new(ProjKind::Bubble, Vec2::new(30.0, 8.0), Vec2::new(40.0, 0.0));
        for _ in 0..60 {
            b.step(&m);
            if b.is_expired() {
                return;
            }
        }
        panic!("bubble should pop on the wall");
    }

    #[test]
    fn bubble_hurts_on_touch() {
        assert_eq!(ProjKind::Bubble.effect(), Effect::Hurt);
    }
}
