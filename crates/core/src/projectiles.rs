//! Things enemies throw, spit or leave behind.

use crate::{
    collide::{overlaps_solid, touches_pit, Aabb},
    level::Tilemap,
    math::Vec2,
    DT, TILE,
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
    /// Barista's hot latte, lobbed in an arc; leaves a puddle where it lands.
    Latte,
    /// The puddle a latte leaves behind: a short-lived floor hazard.
    Puddle,
    /// Fishmonger's fish, lobbed in an arc; flops where it lands.
    Fish,
    /// A landed fish, flopping: a temporary platform.
    FishFlop,
    /// The boss's web glob, lobbed in an arc; lands as a [`ProjKind::WebPuddle`].
    WebGlob,
    /// A sticky puddle on the floor that slows whoever walks through it.
    WebPuddle,
    /// The Geoduck's water spout: a column that bursts up from the deck and hurts for a moment.
    Spout,
    /// A sailor's anchor: lobbed fast and heavy; it hurts, and bites into the deck where it lands.
    Anchor,
    /// One of the Rat King's scurriers: a rat that races along the floor. Jump it.
    Scurrier,
    /// A boulder shaken loose from a cliff: falls straight down and hurts.
    Rock,
    /// One of the Tech CEO's summoned scooter riders: races along the floor at you. Jump it.
    Rider,
    /// A consultant's slide: lobbed flat and quick; it hurts, then is gone where it lands.
    Slide,
    /// The Rat King's stink cloud: a fat green puff drifting at head height. Do not jump it.
    Stink,
}

/// Flight time, in steps, for a lob that must cover `dx` pixels sideways:
/// farther targets take longer (0.5 s to 1.2 s).
pub fn lob_steps(dx: f32) -> u16 {
    ((dx.abs() * 0.6) as u16).clamp(30, 72)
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
            ProjKind::Latte => Vec2::new(8.0, 8.0),
            ProjKind::Puddle => Vec2::new(16.0, 4.0),
            ProjKind::Fish => Vec2::new(12.0, 6.0),
            ProjKind::FishFlop => Vec2::new(24.0, 6.0),
            ProjKind::WebGlob => Vec2::new(8.0, 8.0),
            ProjKind::WebPuddle => Vec2::new(24.0, 4.0),
            ProjKind::Anchor => Vec2::new(10.0, 10.0),
            ProjKind::Spout => Vec2::new(12.0, 36.0),
            ProjKind::Scurrier => Vec2::new(10.0, 6.0),
            ProjKind::Stink => Vec2::new(18.0, 14.0),
            ProjKind::Slide => Vec2::new(10.0, 8.0),
            ProjKind::Rider => Vec2::new(12.0, 8.0),
            ProjKind::Rock => Vec2::new(12.0, 12.0),
        }
    }

    pub fn effect(self) -> Effect {
        match self {
            ProjKind::Bubble | ProjKind::Ink => Effect::Hurt,
            ProjKind::Web | ProjKind::WebGlob | ProjKind::WebPuddle => Effect::Slow,
            ProjKind::Latte
            | ProjKind::Puddle
            | ProjKind::Anchor
            | ProjKind::Spout
            | ProjKind::Scurrier
            | ProjKind::Rider
            | ProjKind::Rock
            | ProjKind::Slide
            | ProjKind::Stink => Effect::Hurt,
            ProjKind::Scooter | ProjKind::Fish | ProjKind::FishFlop => Effect::None,
        }
    }

    /// Downward acceleration, px/s^2 (0 = floats).
    pub fn gravity(self) -> f32 {
        match self {
            ProjKind::Bubble
            | ProjKind::Web
            | ProjKind::Scurrier
            | ProjKind::Rider
            | ProjKind::Stink => 0.0,
            ProjKind::Ink
            | ProjKind::Scooter
            | ProjKind::Latte
            | ProjKind::Fish
            | ProjKind::Anchor
            | ProjKind::Slide
            | ProjKind::WebGlob => 400.0,
            ProjKind::Rock => 600.0,
            ProjKind::Puddle | ProjKind::FishFlop | ProjKind::WebPuddle | ProjKind::Spout => 0.0,
        }
    }

    /// Lifetime in frames.
    fn lifetime(self) -> u16 {
        match self {
            ProjKind::Bubble => 180, // pops after ~3 s
            ProjKind::Ink => 300,
            ProjKind::Web => 45,
            ProjKind::Scooter => 90,
            ProjKind::Latte
            | ProjKind::Fish
            | ProjKind::WebGlob
            | ProjKind::Anchor
            | ProjKind::Slide => 300,
            ProjKind::WebPuddle => 300, // 5 s
            ProjKind::Puddle => 180,    // 3 s
            ProjKind::Spout => 50,      // a little under a second
            ProjKind::Rock => 120,
            ProjKind::Scurrier | ProjKind::Rider => 260, // long enough to cross any arena
            ProjKind::Stink => 210,
            ProjKind::FishFlop => 120, // 2 s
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

    /// Velocity in px/s (for facing the sprite along its flight).
    pub fn velocity(&self) -> Vec2 {
        self.vel
    }

    pub fn aabb(&self) -> Aabb {
        let s = self.kind.size();
        Aabb::new(self.pos.x, self.pos.y, s.x, s.y)
    }

    pub fn effect(&self) -> Effect {
        self.kind.effect()
    }

    /// Touching it uses it up (a puddle stays put and keeps hurting).
    pub fn is_consumed_on_touch(&self) -> bool {
        !matches!(
            self.kind,
            ProjKind::Puddle | ProjKind::WebPuddle | ProjKind::Spout
        )
    }

    /// Can the player stand on this (a flopping fish)?
    pub fn is_platform(&self) -> bool {
        self.kind == ProjKind::FishFlop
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
            // Stationary: they only wait out their life.
            ProjKind::Puddle | ProjKind::FishFlop | ProjKind::WebPuddle | ProjKind::Spout => None,
            // Lobbed things that turn into something where they land.
            ProjKind::Latte
            | ProjKind::Fish
            | ProjKind::WebGlob
            | ProjKind::Anchor
            | ProjKind::Slide => {
                self.vel.y += self.kind.gravity() * DT;
                self.pos.x += self.vel.x * DT;
                self.pos.y += self.vel.y * DT;
                // A fish also lands on the water (the Puget Sound pits) and floats
                // there, flopping; a latte just sinks.
                let fish = self.kind == ProjKind::Fish;
                let blocked = |b: Aabb| overlaps_solid(map, b) || (fish && touches_pit(map, b));
                if !blocked(self.aabb()) {
                    return None;
                }
                self.ttl = 0;
                // An anchor just buries itself in the planks.
                if matches!(self.kind, ProjKind::Anchor | ProjKind::Slide) {
                    return None;
                }
                // Settle on top of whatever it hit, then leave the follow-up there.
                let mut rest = self.aabb();
                for _ in 0..24 {
                    if !blocked(rest) {
                        // Snap onto the tile grid so it sits exactly on the surface.
                        let snapped = (rest.bottom() / TILE as f32).ceil() * TILE as f32 - rest.h;
                        let on_grid = Aabb::new(rest.x, snapped, rest.w, rest.h);
                        if !blocked(on_grid) {
                            rest = on_grid;
                        }
                        break;
                    }
                    rest.y -= 1.0;
                }
                let next = match self.kind {
                    ProjKind::Latte => ProjKind::Puddle,
                    ProjKind::WebGlob => ProjKind::WebPuddle,
                    _ => ProjKind::FishFlop,
                };
                let h = next.size().y;
                Some(Projectile::new(
                    next,
                    Vec2::new(rest.x + rest.w / 2.0, rest.y + rest.h - h / 2.0),
                    Vec2::default(),
                ))
            }
            ProjKind::Bubble
            | ProjKind::Ink
            | ProjKind::Web
            | ProjKind::Scooter
            | ProjKind::Scurrier
            | ProjKind::Rider
            | ProjKind::Rock
            | ProjKind::Stink => {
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

    #[test]
    fn a_slide_hurts_and_vanishes_where_it_lands() {
        let map = Tilemap::parse("S.........\n##########").unwrap();
        assert_eq!(ProjKind::Slide.effect(), Effect::Hurt);
        let mut p = Projectile::lob(
            ProjKind::Slide,
            Vec2::new(20.0, 4.0),
            Vec2::new(100.0, 12.0),
            40,
        );
        let mut follow = None;
        for _ in 0..200 {
            follow = follow.or(p.step(&map));
            if p.is_expired() {
                break;
            }
        }
        assert!(follow.is_none(), "no puddle left behind");
        assert!(p.is_expired());
    }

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
    fn a_spout_stands_where_it_is_hurts_and_lasts_under_a_second() {
        let m = open_map();
        let mut s = Projectile::new(ProjKind::Spout, Vec2::new(100.0, 100.0), Vec2::default());
        let at = s.pos;
        assert_eq!(s.effect(), Effect::Hurt);
        assert!(!s.is_consumed_on_touch(), "it keeps hurting while it lasts");
        for _ in 0..49 {
            s.step(&m);
            assert!(!s.is_expired());
        }
        s.step(&m);
        assert!(s.is_expired());
        assert_eq!(s.pos, at);
    }

    #[test]
    fn an_anchor_hurts_and_buries_itself_where_it_lands_leaving_nothing() {
        let m = open_map();
        assert_eq!(ProjKind::Anchor.effect(), Effect::Hurt);
        let mut a = Projectile::lob(
            ProjKind::Anchor,
            Vec2::new(10.0, 4.0),
            Vec2::new(90.0, 12.0),
            30,
        );
        let mut follow = None;
        for _ in 0..200 {
            follow = a.step(&m);
            if a.is_expired() {
                break;
            }
        }
        assert!(a.is_expired(), "it lands and is gone");
        assert!(follow.is_none(), "no puddle, no platform");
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

    /// A floor with its top at y = 32 (two rows of sky above).
    fn floor_map() -> Tilemap {
        Tilemap::parse(&["S.........", "..........", "##########"].join("\n")).unwrap()
    }

    #[test]
    fn a_latte_that_lands_leaves_a_puddle_resting_on_the_floor() {
        let m = floor_map();
        let mut l = Projectile::new(ProjKind::Latte, Vec2::new(60.0, 10.0), Vec2::new(20.0, 0.0));
        let mut follow = None;
        for _ in 0..120 {
            if let Some(f) = l.step(&m) {
                follow = Some(f);
                break;
            }
        }
        let p = follow.expect("a puddle");
        assert!(l.is_expired(), "the latte is spent");
        assert_eq!(p.kind, ProjKind::Puddle);
        assert_eq!(p.aabb().bottom(), 32.0, "sits right on the floor");
        assert_eq!(p.effect(), Effect::Hurt);
        assert!(!p.is_platform());
    }

    #[test]
    fn a_puddle_stays_put_for_three_seconds() {
        let m = floor_map();
        let mut p = Projectile::new(ProjKind::Puddle, Vec2::new(60.0, 30.0), Vec2::default());
        let at = p.pos;
        for _ in 0..179 {
            assert!(p.step(&m).is_none());
            assert!(!p.is_expired());
        }
        assert_eq!(p.pos, at);
        p.step(&m);
        assert!(p.is_expired());
    }

    #[test]
    fn a_landed_fish_flops_on_the_floor_as_a_platform_for_two_seconds() {
        let m = floor_map();
        let mut f = Projectile::new(ProjKind::Fish, Vec2::new(60.0, 10.0), Vec2::new(0.0, 0.0));
        assert_eq!(f.effect(), Effect::None, "a flying fish is harmless");
        let flop = (0..120).find_map(|_| f.step(&m)).expect("it lands");
        assert_eq!(flop.kind, ProjKind::FishFlop);
        assert!(flop.is_platform());
        assert_eq!(flop.aabb().bottom(), 32.0);
        let mut flop = flop;
        for _ in 0..119 {
            flop.step(&m);
            assert!(!flop.is_expired());
        }
        flop.step(&m);
        assert!(flop.is_expired(), "gone after 2 s");
    }

    #[test]
    fn bubble_hurts_on_touch() {
        assert_eq!(ProjKind::Bubble.effect(), Effect::Hurt);
    }
}
