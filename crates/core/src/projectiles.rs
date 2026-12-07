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
    /// Octopus burp: an ink glob lobbed in an arc.
    Ink,
    /// Spider burp: a sticky puff that drifts and slows whoever it touches.
    Web,
    /// A bonked tech-bro's scooter, flipped away (harmless scenery).
    Scooter,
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
            ProjKind::Ink => Vec2::new(8.0, 8.0),
            ProjKind::Web => Vec2::new(16.0, 16.0),
            ProjKind::Scooter => Vec2::new(14.0, 6.0),
        }
    }

    pub fn effect(self) -> Effect {
        match self {
            ProjKind::Bubble | ProjKind::Ink => Effect::Hurt,
            ProjKind::Web => Effect::Slow,
            ProjKind::Scooter => Effect::None,
        }
    }

    /// Downward acceleration, px/s^2 (0 = floats).
    pub fn gravity(self) -> f32 {
        match self {
            ProjKind::Bubble | ProjKind::Web => 0.0,
            ProjKind::Ink | ProjKind::Scooter => 400.0,
        }
    }

    /// Lifetime in frames.
    fn lifetime(self) -> u16 {
        match self {
            ProjKind::Bubble => 180, // pops after ~3 s
            ProjKind::Ink => 300,
            ProjKind::Web => 45,
            ProjKind::Scooter => 90,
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

    /// A projectile that follows a ballistic arc from `from` and reaches `to`
    /// after exactly `steps` simulation steps (if nothing is in the way).
    pub fn lob(kind: ProjKind, from: Vec2, to: Vec2, steps: u16) -> Self {
        let n = f32::from(steps.max(1));
        let g = kind.gravity();
        // Semi-implicit Euler (what `step` does): after n steps,
        //   x = x0 + vx*DT*n          y = y0 + vy*DT*n + g*DT^2*n*(n+1)/2
        let vx = (to.x - from.x) / (n * DT);
        let vy = (to.y - from.y - g * DT * DT * n * (n + 1.0) / 2.0) / (n * DT);
        Self::new(kind, from, Vec2::new(vx, vy))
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
            ProjKind::Bubble | ProjKind::Ink | ProjKind::Web | ProjKind::Scooter => {
                self.vel.y += self.kind.gravity() * DT;
                self.pos.x += self.vel.x * DT;
                self.pos.y += self.vel.y * DT;
                // Bubbles and ink pop on anything solid; a flipped scooter just
                // tumbles through for its short life.
                if self.kind != ProjKind::Scooter && overlaps_solid(map, self.aabb()) {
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

    /// An empty `rows` x `cols` map with the single player spawn top-left.
    fn open_sky(rows: usize, cols: usize) -> String {
        let mut v = vec![".".repeat(cols); rows];
        v[0].replace_range(0..1, "S");
        v.join("\n")
    }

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
    fn a_lobbed_glob_lands_exactly_on_its_target_after_the_requested_steps() {
        let open = Tilemap::parse(&open_sky(20, 31)).unwrap();
        for (from, to, steps) in [
            (Vec2::new(200.0, 250.0), Vec2::new(120.0, 260.0), 48u16),
            (Vec2::new(200.0, 250.0), Vec2::new(300.0, 200.0), 36),
            (Vec2::new(100.0, 100.0), Vec2::new(100.0, 250.0), 60),
        ] {
            let mut g = Projectile::lob(ProjKind::Ink, from, to, steps);
            for _ in 0..steps {
                g.step(&open);
            }
            let c = Vec2::new(g.pos.x + 4.0, g.pos.y + 4.0);
            assert!(
                (c.x - to.x).abs() < 0.01 && (c.y - to.y).abs() < 0.01,
                "{from:?} -> {to:?}: landed {c:?}"
            );
        }
    }

    #[test]
    fn ink_pops_on_a_tile_and_hurts() {
        let m = Tilemap::parse(&["S..", "###"].join("\n")).unwrap();
        let mut g = Projectile::new(ProjKind::Ink, Vec2::new(24.0, 8.0), Vec2::new(0.0, 100.0));
        for _ in 0..30 {
            g.step(&m);
        }
        assert!(g.is_expired());
        assert_eq!(ProjKind::Ink.effect(), Effect::Hurt);
    }

    #[test]
    fn a_web_slows_instead_of_hurting_and_fades_after_three_quarters_of_a_second() {
        assert_eq!(ProjKind::Web.effect(), Effect::Slow);
        let m = open_map();
        let mut w = Projectile::new(ProjKind::Web, Vec2::new(40.0, 0.0), Vec2::new(40.0, 0.0));
        for _ in 0..44 {
            w.step(&m);
        }
        assert!(!w.is_expired());
        w.step(&m);
        assert!(w.is_expired());
    }

    #[test]
    fn a_flipped_scooter_is_harmless_tumbling_scenery() {
        assert_eq!(ProjKind::Scooter.effect(), Effect::None);
        let m = open_map();
        let mut s = Projectile::new(
            ProjKind::Scooter,
            Vec2::new(40.0, 20.0),
            Vec2::new(80.0, -140.0),
        );
        let y0 = s.pos.y;
        s.step(&m);
        assert!(s.pos.y < y0, "flips upward first");
        for _ in 0..89 {
            s.step(&m);
        }
        assert!(s.is_expired());
    }

    #[test]
    fn bubble_hurts_on_touch() {
        assert_eq!(ProjKind::Bubble.effect(), Effect::Hurt);
    }
}
