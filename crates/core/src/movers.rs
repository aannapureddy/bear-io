//! Moving platforms: barges that drift along a dock and lifts that rise and fall.
//!
//! A mover is a one-way platform (you land on it from above and can jump up through it)
//! on a straight track that it walks end to end and back, pausing at each end. Its position
//! is a pure function of the tick, so it needs no state of its own: the same world always
//! has the same barge in the same place, which keeps replays and the bots deterministic.
//! The player rides it: while standing on it they are carried by its motion.
//!
//! Level markers: `[` and `]` on one row are the two ends of a barge's track (its centre
//! travels between the middles of those two tiles); `^` and `v` in one column are the top
//! and bottom of a lift's track. `f` and `h` mark water tiles where a **salmon** leaps from,
//! landing to the right (`f`) or the left (`h`): an arcing one-way platform that is only there
//! while it is in the air.

use crate::{collide::Aabb, math::Vec2, TILE};

/// How wide a mover is, in tiles.
pub const WIDTH_TILES: i32 = 3;
/// Its thickness in pixels (the top is the walkable surface).
pub const THICKNESS: f32 = 6.0;
/// Travel speed in pixels per second: slower than walking, so a hero can step on and off.
pub const SPEED: f32 = 36.0;
/// How long it waits at each end, in steps (0.75 s).
pub const PAUSE: u64 = 45;

/// A salmon's whole cycle, in steps (3 s): under water, then a leap.
pub const LEAP_CYCLE: u64 = 180;
/// Steps it spends under water, out of play, at the start of each cycle.
pub const LEAP_SUBMERGED: u64 = 84;
/// How high a leap goes (px) and how far it carries sideways (px).
pub const LEAP_HEIGHT: f32 = 64.0;
pub const LEAP_RUN: f32 = 64.0;
/// A salmon's width in pixels (its thickness is [`THICKNESS`]).
pub const SALMON_WIDTH: f32 = 28.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    /// Straight track, end to end and back.
    Track,
    /// A salmon leaping from the water at `a` to `b` along a parabola.
    Leap,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mover {
    kind: Kind,
    /// Top-left of the platform at one end of the track.
    a: Vec2,
    /// Top-left at the other end.
    b: Vec2,
    /// Phase offset in steps, so neighbouring movers are not in lock-step.
    offset: u64,
}

impl Mover {
    /// A mover whose centre travels between the middles of tiles `from` and `to`
    /// (column, row); the platform's top is level with the tops of those tiles.
    pub fn between(from: (i32, i32), to: (i32, i32)) -> Self {
        let t = TILE as f32;
        let w = WIDTH_TILES as f32 * t;
        let corner = |(c, r): (i32, i32)| Vec2::new(c as f32 * t + t / 2.0 - w / 2.0, r as f32 * t);
        let (a, b) = (corner(from), corner(to));
        Self {
            kind: Kind::Track,
            a,
            b,
            // Spread them out: a pure function of where the track starts.
            offset: (from.0 as u64 * 37 + from.1 as u64 * 11) % 97,
        }
    }

    /// A salmon leaping from the water tile `(col, row)` (its surface is the tile's top),
    /// carrying `dir` (+1 right, -1 left) across and landing back in the water.
    pub fn leap(col: i32, row: i32, dir: i32) -> Self {
        let t = TILE as f32;
        let a = Vec2::new(
            col as f32 * t + t / 2.0 - SALMON_WIDTH / 2.0,
            row as f32 * t,
        );
        Self {
            kind: Kind::Leap,
            a,
            b: Vec2::new(a.x + dir.signum() as f32 * LEAP_RUN, a.y),
            offset: (col as u64 * 53 + row as u64 * 29) % LEAP_CYCLE,
        }
    }

    /// Is it a salmon?
    pub fn is_salmon(&self) -> bool {
        self.kind == Kind::Leap
    }

    /// Is it there to stand on at `tick`? Barges and lifts always are; a salmon only while
    /// it is above the water.
    pub fn is_active(&self, tick: u64) -> bool {
        match self.kind {
            Kind::Track => true,
            Kind::Leap => {
                let t = (tick + self.offset) % LEAP_CYCLE;
                t > LEAP_SUBMERGED + 4 && t < LEAP_CYCLE - 4
            }
        }
    }

    pub fn size(&self) -> Vec2 {
        match self.kind {
            Kind::Track => Vec2::new(WIDTH_TILES as f32 * TILE as f32, THICKNESS),
            Kind::Leap => Vec2::new(SALMON_WIDTH, THICKNESS),
        }
    }

    /// Steps to cross the whole track once.
    fn travel_steps(&self) -> u64 {
        let len = ((self.b.x - self.a.x).powi(2) + (self.b.y - self.a.y).powi(2)).sqrt();
        ((len / SPEED) * crate::SIM_HZ as f32).round().max(1.0) as u64
    }

    /// Where the platform's top-left is after `tick` steps.
    pub fn pos(&self, tick: u64) -> Vec2 {
        if self.kind == Kind::Leap {
            let t = (tick + self.offset) % LEAP_CYCLE;
            // Below the surface until it leaps, then a parabola over the rest of the cycle.
            let air = (LEAP_CYCLE - LEAP_SUBMERGED) as f32;
            let u = if t < LEAP_SUBMERGED {
                0.0
            } else {
                (t - LEAP_SUBMERGED) as f32 / air
            };
            return Vec2::new(
                self.a.x + (self.b.x - self.a.x) * u,
                self.a.y - LEAP_HEIGHT * 4.0 * u * (1.0 - u),
            );
        }
        let go = self.travel_steps();
        let cycle = 2 * (go + PAUSE);
        let t = (tick + self.offset) % cycle;
        // 0: waiting at a, then a->b, then waiting at b, then b->a.
        let f = if t < PAUSE {
            0.0
        } else if t < PAUSE + go {
            (t - PAUSE) as f32 / go as f32
        } else if t < 2 * PAUSE + go {
            1.0
        } else {
            1.0 - (t - 2 * PAUSE - go) as f32 / go as f32
        };
        Vec2::new(
            self.a.x + (self.b.x - self.a.x) * f,
            self.a.y + (self.b.y - self.a.y) * f,
        )
    }

    pub fn aabb(&self, tick: u64) -> Aabb {
        let p = self.pos(tick);
        let s = self.size();
        Aabb::new(p.x, p.y, s.x, s.y)
    }

    /// The two end positions (top-left), for drawing the track.
    pub fn ends(&self) -> (Vec2, Vec2) {
        (self.a, self.b)
    }

    /// Every tile the platform can ever occupy (its swept box), as inclusive ranges.
    pub fn swept_tiles(&self) -> ((i32, i32), (i32, i32)) {
        let t = TILE as f32;
        let s = self.size();
        let (x0, x1) = (self.a.x.min(self.b.x), self.a.x.max(self.b.x) + s.x);
        let (y0, y1) = (self.a.y.min(self.b.y), self.a.y.max(self.b.y) + s.y);
        (
            ((x0 / t).floor() as i32, ((x1 - 0.01) / t).floor() as i32),
            ((y0 / t).floor() as i32, ((y1 - 0.01) / t).floor() as i32),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn barge() -> Mover {
        Mover::between((10, 9), (20, 9))
    }

    #[test]
    fn a_barge_is_three_tiles_wide_and_centred_on_its_track_ends() {
        let m = barge();
        let (a, b) = m.ends();
        let t = TILE as f32;
        assert_eq!(m.size().x, 3.0 * t);
        assert_eq!(a.x + m.size().x / 2.0, 10.0 * t + t / 2.0);
        assert_eq!(b.x + m.size().x / 2.0, 20.0 * t + t / 2.0);
        assert_eq!(a.y, 9.0 * t);
    }

    #[test]
    fn it_waits_at_each_end_and_never_leaves_its_track() {
        let m = barge();
        let (a, b) = m.ends();
        let cycle = 2 * (m.travel_steps() + PAUSE);
        let mut waits = 0;
        for t in 0..cycle * 2 {
            let p = m.pos(t);
            assert!(p.x >= a.x - 0.001 && p.x <= b.x + 0.001, "{p:?}");
            assert_eq!(p.y, a.y);
            if m.pos(t + 1) == p {
                waits += 1;
            }
        }
        assert!(
            waits as u64 >= 2 * PAUSE * 2 - 4,
            "pauses at both ends: {waits}"
        );
    }

    #[test]
    fn it_moves_at_the_stated_speed_and_never_jumps() {
        let m = barge();
        let per_step = SPEED / crate::SIM_HZ as f32;
        for t in 0..2000 {
            let d = (m.pos(t + 1).x - m.pos(t).x).abs();
            assert!(d <= per_step + 0.02, "step {t} moved {d}");
        }
    }

    #[test]
    fn motion_is_a_pure_function_of_the_tick() {
        let (m, n) = (barge(), barge());
        for t in [0, 1, 99, 100_000] {
            assert_eq!(m.pos(t), n.pos(t));
        }
        let cycle = 2 * (m.travel_steps() + PAUSE);
        assert_eq!(m.pos(5), m.pos(5 + cycle), "and it repeats");
    }

    #[test]
    fn a_lift_moves_vertically() {
        let lift = Mover::between((30, 4), (30, 9));
        let (a, b) = lift.ends();
        assert_eq!(a.x, b.x);
        assert!(b.y > a.y);
        let between = (0..2 * (lift.travel_steps() + PAUSE))
            .any(|t| lift.pos(t).y > a.y + 1.0 && lift.pos(t).y < b.y - 1.0);
        assert!(between, "it passes through the middle of its track");
    }

    #[test]
    fn neighbouring_movers_are_out_of_step() {
        let a = Mover::between((10, 9), (20, 9));
        let b = Mover::between((24, 9), (34, 9));
        assert_ne!(a.offset, b.offset);
    }

    #[test]
    fn the_swept_tiles_cover_the_whole_track() {
        let ((c0, c1), (r0, r1)) = barge().swept_tiles();
        assert!(c0 <= 9 && c1 >= 21, "{c0}..{c1}");
        assert_eq!((r0, r1), (9, 9));
    }

    // ---- Salmon

    #[test]
    fn a_salmon_stays_under_water_then_leaps_in_a_parabola_and_lands_across() {
        let m = Mover::leap(10, 20, 1);
        let t = TILE as f32;
        let surface = 20.0 * t;
        let mut peak = surface;
        let mut seen_air = false;
        for k in 0..LEAP_CYCLE * 3 {
            let p = m.pos(k);
            assert!(p.y <= surface + 0.001, "never below the surface: {p:?}");
            assert!(p.x >= m.a.x - 0.001 && p.x <= m.b.x + 0.001);
            if m.is_active(k) {
                seen_air = true;
                assert!(p.y < surface, "only active while above the water: {p:?}");
            }
            peak = peak.min(p.y);
        }
        assert!(seen_air);
        // Apex at the stated height, half way across.
        assert!((surface - peak - LEAP_HEIGHT).abs() < 1.5, "peak {peak}");
        let (a, b) = (m.pos(0), m.b);
        assert!((b.x - a.x - LEAP_RUN).abs() < 0.01, "lands a run away");
    }

    #[test]
    fn a_salmon_leaps_left_when_asked_and_repeats_exactly() {
        let left = Mover::leap(10, 20, -1);
        assert!(left.b.x < left.a.x);
        for k in [0, 7, 100, 179] {
            assert_eq!(left.pos(k), left.pos(k + LEAP_CYCLE));
        }
        assert!(left.is_salmon() && !barge().is_salmon());
    }

    #[test]
    fn a_salmon_moves_smoothly_and_slowly_enough_to_ride() {
        let m = Mover::leap(10, 20, 1);
        for k in 0..LEAP_CYCLE * 2 {
            if m.is_active(k) && m.is_active(k + 1) {
                let (p, q) = (m.pos(k), m.pos(k + 1));
                let d = ((q.x - p.x).powi(2) + (q.y - p.y).powi(2)).sqrt();
                assert!(d < 3.2, "step {k} moved {d}");
            }
        }
    }
}
