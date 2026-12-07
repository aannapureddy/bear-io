//! The Giant Burping Octopus (GDD section 8): Level 1's final exam.
//!
//! A pure state machine, like every other enemy. Each round it idles, winds up
//! (a loud, inflating tell), burps, then slumps with its head lowered. That
//! slump, [`BossState::Recover`], is the only time a head stomp hurts it; the
//! rest of the time a stomp just bounces the player off. Three hits and it is
//! defeated. The burp grows with each hit it has taken: ink globs, then crab
//! bubbles, then web puddles (the three small Burpins' attacks).

use crate::{
    collide::Aabb,
    math::Vec2,
    projectiles::{lob_steps, ProjKind, Projectile},
    rules::{EnemyClass, Stance, Target},
    TILE,
};

/// Hitbox with its head up (idle, winding up), pixels.
pub const SIZE_UP: Vec2 = Vec2::new(48.0, 44.0);
/// Hitbox with its head lowered (recovering): easy to land on.
pub const SIZE_LOW: Vec2 = Vec2::new(48.0, 28.0);

/// The roar when the arena door shuts; frames (1.5 s).
pub const INTRO: u16 = 90;
/// Pause between rounds; frames (1 s).
pub const IDLE: u16 = 60;
/// Inflating before the burp; frames (0.8 s).
pub const WINDUP: u16 = 48;
/// Slumped after the burp, vulnerable; frames (2.5 s).
pub const RECOVER: u16 = 150;
/// Flashing and shaking after a hit; frames (1 s).
pub const HURT: u16 = 60;
/// The final burp and float away; frames (3 s).
pub const DEFEAT: u16 = 180;
/// Hits to defeat it.
pub const MAX_HITS: u8 = 3;
/// Arena shake at the moment of a hit, pixels.
pub const SHAKE: f32 = 3.0;
/// Pixels per frame it floats up when defeated.
const FLOAT_SPEED: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BossState {
    /// Waiting behind the door: harmless and untouchable.
    Dormant,
    /// The door has shut and it is roaring; frames left.
    Intro(u16),
    Idle(u16),
    /// The tell before the burp; frames left.
    Windup(u16),
    /// Slumped and vulnerable; frames left.
    Recover(u16),
    /// Just hit: flashing and shaking; frames left.
    Hurt(u16),
    /// Burping its last and floating away; frames left.
    Defeated(u16),
}

/// What the boss wants the world to do after a step.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BossTick {
    /// Things it burped out this step (empty on most steps).
    pub burp: Vec<Projectile>,
    /// A new phase began this step (2 or 3).
    pub new_phase: Option<u8>,
    /// The defeat animation just finished: the fight is won.
    pub won: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Boss {
    pub state: BossState,
    /// Hits taken so far (0 to 3).
    pub hits: u8,
    /// Centre of its feet on the arena floor, pixels.
    foot: Vec2,
    /// How far it has floated up while defeated, pixels.
    float: f32,
    /// -1 facing left, 1 facing right.
    pub facing: i8,
    /// Where the burp in progress is aimed (captured when the windup starts).
    aim: Vec2,
}

impl Boss {
    /// A dormant boss standing on the floor of tile (`col`, `row`).
    pub fn new(col: i32, row: i32) -> Self {
        let t = TILE as f32;
        Self {
            state: BossState::Dormant,
            hits: 0,
            foot: Vec2::new((col as f32 + 0.5) * t, (row + 1) as f32 * t),
            float: 0.0,
            facing: -1,
            aim: Vec2::default(),
        }
    }

    /// The door has shut: begin the fight. Does nothing if already started.
    pub fn start(&mut self) {
        if self.state == BossState::Dormant {
            self.state = BossState::Intro(INTRO);
        }
    }

    pub fn is_started(&self) -> bool {
        self.state != BossState::Dormant
    }

    /// Phase 1 to 3: grows with each hit taken.
    pub fn phase(&self) -> u8 {
        (self.hits + 1).min(3)
    }

    /// Is the head lowered (and so the hitbox shorter)?
    pub fn is_low(&self) -> bool {
        matches!(self.state, BossState::Recover(_) | BossState::Hurt(_))
    }

    pub fn size(&self) -> Vec2 {
        if self.is_low() {
            SIZE_LOW
        } else {
            SIZE_UP
        }
    }

    pub fn aabb(&self) -> Aabb {
        let s = self.size();
        Aabb::new(
            self.foot.x - s.x / 2.0,
            self.foot.y - s.y - self.float,
            s.x,
            s.y,
        )
    }

    pub fn center(&self) -> Vec2 {
        let b = self.aabb();
        Vec2::new(b.x + b.w / 2.0, b.y + b.h / 2.0)
    }

    /// What the rules see: only the slump is vulnerable.
    pub fn target(&self) -> Target {
        let stance = match self.state {
            BossState::Dormant | BossState::Defeated(_) => Stance::Out,
            BossState::Intro(_) | BossState::Hurt(_) => Stance::Harmless,
            BossState::Recover(_) => Stance::Vulnerable,
            BossState::Idle(_) | BossState::Windup(_) => Stance::Active,
        };
        Target::new(EnemyClass::Boss, stance)
    }

    /// Land a head stomp. Only counts during the slump; returns whether it did.
    pub fn hit(&mut self) -> bool {
        if !matches!(self.state, BossState::Recover(_)) {
            return false;
        }
        self.hits += 1;
        self.state = if self.hits >= MAX_HITS {
            BossState::Defeated(DEFEAT)
        } else {
            BossState::Hurt(HURT)
        };
        true
    }

    pub fn is_defeated(&self) -> bool {
        matches!(self.state, BossState::Defeated(_))
    }

    /// 0 to 1: how far through the windup it is (the renderer inflates it).
    pub fn windup_progress(&self) -> f32 {
        match self.state {
            BossState::Windup(left) => 1.0 - f32::from(left) / f32::from(WINDUP),
            _ => 0.0,
        }
    }

    /// Arena shake right now, pixels: a hit rattles the room, then it settles.
    pub fn shake(&self) -> f32 {
        match self.state {
            BossState::Hurt(left) => SHAKE * f32::from(left) / f32::from(HURT),
            // The last burp is the biggest.
            BossState::Defeated(left) if left > DEFEAT - 30 => {
                SHAKE * 2.0 * f32::from(left - (DEFEAT - 30)) / 30.0
            }
            _ => 0.0,
        }
    }

    /// Flash on and off while hurt (and again, faster, while defeated).
    pub fn is_flashing(&self, tick: u64) -> bool {
        match self.state {
            BossState::Hurt(_) | BossState::Defeated(_) => (tick / 3) % 2 == 0,
            _ => false,
        }
    }

    /// Advance one fixed step. `player` is only used to face and aim.
    pub fn step(&mut self, player: Aabb) -> BossTick {
        let mut tick = BossTick::default();
        match self.state {
            BossState::Dormant => {}
            BossState::Intro(left) => {
                self.state = if left > 1 {
                    BossState::Intro(left - 1)
                } else {
                    BossState::Idle(IDLE)
                };
            }
            BossState::Idle(left) => {
                self.face(player);
                self.state = if left > 1 {
                    BossState::Idle(left - 1)
                } else {
                    self.aim = Vec2::new(player.x + player.w / 2.0, player.bottom());
                    BossState::Windup(WINDUP)
                };
            }
            BossState::Windup(left) => {
                if left > 1 {
                    self.state = BossState::Windup(left - 1);
                } else {
                    tick.burp = self.burp();
                    self.state = BossState::Recover(RECOVER);
                }
            }
            BossState::Recover(left) => {
                self.state = if left > 1 {
                    BossState::Recover(left - 1)
                } else {
                    BossState::Idle(IDLE)
                };
            }
            BossState::Hurt(left) => {
                if left > 1 {
                    self.state = BossState::Hurt(left - 1);
                } else {
                    self.state = BossState::Idle(IDLE);
                    tick.new_phase = Some(self.phase());
                }
            }
            BossState::Defeated(left) => {
                self.float += FLOAT_SPEED;
                if left > 1 {
                    self.state = BossState::Defeated(left - 1);
                } else {
                    // Stay at zero: the fight is over.
                    self.state = BossState::Defeated(0);
                }
                tick.won = left == 1;
            }
        }
        tick
    }

    fn face(&mut self, player: Aabb) {
        self.facing = if player.x + player.w / 2.0 < self.foot.x {
            -1
        } else {
            1
        };
    }

    /// Where the burp comes from: the front of the head.
    fn mouth(&self) -> Vec2 {
        let b = SIZE_UP;
        Vec2::new(
            self.foot.x + f32::from(self.facing) * (b.x / 2.0 - 4.0),
            self.foot.y - b.y + 12.0,
        )
    }

    /// The burp for the current phase: each phase adds a new kind on top.
    fn burp(&self) -> Vec<Projectile> {
        let from = self.mouth();
        let floor_y = self.foot.y - 6.0;
        let mut out = Vec::new();
        // Phase 1: a fan of three ink globs, landing around where you stood.
        for dx in [-44.0, 0.0, 44.0] {
            let to = Vec2::new(self.aim.x + dx, floor_y);
            out.push(Projectile::lob(
                ProjKind::Ink,
                from,
                to,
                lob_steps(to.x - from.x),
            ));
        }
        // Phase 2: crab bubbles drifting after you, one high and one low.
        if self.phase() >= 2 {
            let dir = f32::from(self.facing);
            out.push(Projectile::new(
                ProjKind::Bubble,
                from,
                Vec2::new(dir * 48.0, -10.0),
            ));
            out.push(Projectile::new(
                ProjKind::Bubble,
                Vec2::new(from.x, from.y + 18.0),
                Vec2::new(dir * 34.0, 0.0),
            ));
        }
        // Phase 3: two web globs that land as slowing puddles.
        if self.phase() >= 3 {
            for dx in [-20.0, 28.0] {
                let to = Vec2::new(self.aim.x + dx, floor_y);
                out.push(Projectile::lob(
                    ProjKind::WebGlob,
                    from,
                    to,
                    lob_steps(to.x - from.x),
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player_at(x: f32) -> Aabb {
        Aabb::new(x, 144.0, 14.0, 16.0)
    }

    /// A boss on the floor of tile (20, 9) that has started its fight.
    fn started() -> Boss {
        let mut b = Boss::new(20, 9);
        b.start();
        b
    }

    /// Step until `state` matches, returning how many steps it took.
    fn until(b: &mut Boss, p: Aabb, want: impl Fn(&BossState) -> bool) -> usize {
        for n in 0..2000 {
            if want(&b.state) {
                return n;
            }
            b.step(p);
        }
        panic!("never reached the state; stuck in {:?}", b.state);
    }

    #[test]
    fn it_sleeps_until_the_door_shuts_and_cannot_be_touched() {
        let mut b = Boss::new(20, 9);
        for _ in 0..500 {
            b.step(player_at(100.0));
        }
        assert_eq!(b.state, BossState::Dormant);
        assert_eq!(b.target().stance, Stance::Out);
        assert!(!b.is_started());
        b.start();
        assert!(b.is_started());
        b.start();
        assert_eq!(
            b.state,
            BossState::Intro(INTRO),
            "starting twice changes nothing"
        );
    }

    #[test]
    fn the_round_runs_intro_idle_windup_burp_recover_idle_with_exact_lengths() {
        let mut b = started();
        let p = player_at(100.0);
        assert_eq!(
            until(&mut b, p, |s| matches!(s, BossState::Idle(_))),
            INTRO as usize
        );
        assert_eq!(
            until(&mut b, p, |s| matches!(s, BossState::Windup(_))),
            IDLE as usize
        );
        assert_eq!(
            until(&mut b, p, |s| matches!(s, BossState::Recover(_))),
            WINDUP as usize
        );
        assert_eq!(
            until(&mut b, p, |s| matches!(s, BossState::Idle(_))),
            RECOVER as usize
        );
    }

    #[test]
    fn the_burp_happens_on_the_step_the_windup_ends_and_only_then() {
        let mut b = started();
        let p = player_at(100.0);
        until(&mut b, p, |s| matches!(s, BossState::Windup(_)));
        let mut burps = 0;
        let mut at = None;
        for n in 0..(WINDUP as usize + RECOVER as usize + 5) {
            let t = b.step(p);
            if !t.burp.is_empty() {
                burps += 1;
                at = Some(n);
            }
        }
        assert_eq!(burps, 1);
        assert_eq!(at, Some(WINDUP as usize - 1), "the last windup step");
    }

    #[test]
    fn only_the_slump_is_vulnerable() {
        let mut b = started();
        let p = player_at(100.0);
        let mut seen_vulnerable = 0;
        for _ in 0..(INTRO + IDLE + WINDUP + RECOVER + IDLE) {
            let stance = b.target().stance;
            let in_recover = matches!(b.state, BossState::Recover(_));
            assert_eq!(stance == Stance::Vulnerable, in_recover, "{:?}", b.state);
            seen_vulnerable += usize::from(in_recover);
            b.step(p);
        }
        assert_eq!(seen_vulnerable, RECOVER as usize);
    }

    #[test]
    fn stance_by_state() {
        use BossState::*;
        let mut b = started();
        for (s, want) in [
            (Dormant, Stance::Out),
            (Intro(5), Stance::Harmless),
            (Idle(5), Stance::Active),
            (Windup(5), Stance::Active),
            (Recover(5), Stance::Vulnerable),
            (Hurt(5), Stance::Harmless),
            (Defeated(5), Stance::Out),
        ] {
            b.state = s;
            assert_eq!(b.target().stance, want, "{s:?}");
            assert_eq!(b.target().class, EnemyClass::Boss);
        }
    }

    #[test]
    fn a_hit_outside_the_slump_does_nothing() {
        let mut b = started();
        for s in [
            BossState::Dormant,
            BossState::Intro(9),
            BossState::Idle(9),
            BossState::Windup(9),
            BossState::Hurt(9),
            BossState::Defeated(9),
        ] {
            b.state = s;
            assert!(!b.hit(), "{s:?}");
            assert_eq!(b.hits, 0);
            assert_eq!(b.state, s);
        }
    }

    #[test]
    fn a_hit_in_the_slump_hurts_then_the_next_phase_begins() {
        let mut b = started();
        let p = player_at(100.0);
        until(&mut b, p, |s| matches!(s, BossState::Recover(_)));
        assert!(b.hit());
        assert_eq!((b.hits, b.state), (1, BossState::Hurt(HURT)));
        assert_eq!(b.phase(), 2);
        let mut phase = None;
        let mut steps = 0;
        while !matches!(b.state, BossState::Idle(_)) {
            phase = phase.or(b.step(p).new_phase);
            steps += 1;
        }
        assert_eq!(steps, HURT as usize);
        assert_eq!(phase, Some(2), "phase 2 starts as the flash ends");
        // Only that one announcement.
        assert_eq!(b.step(p).new_phase, None);
    }

    #[test]
    fn three_hits_defeat_it_and_the_win_is_announced_once() {
        let mut b = started();
        let p = player_at(100.0);
        for hit in 1..=MAX_HITS {
            until(&mut b, p, |s| matches!(s, BossState::Recover(_)));
            assert!(b.hit());
            assert_eq!(b.hits, hit);
            if hit < MAX_HITS {
                until(&mut b, p, |s| matches!(s, BossState::Idle(_)));
            }
        }
        assert_eq!(b.state, BossState::Defeated(DEFEAT));
        assert!(b.is_defeated());
        let mut wins = 0;
        for _ in 0..DEFEAT + 50 {
            wins += usize::from(b.step(p).won);
        }
        assert_eq!(wins, 1);
        assert_eq!(b.state, BossState::Defeated(0));
        assert_eq!(b.target().stance, Stance::Out);
    }

    #[test]
    fn phases_add_burps_on_top_of_each_other() {
        let count = |hits: u8, kind: ProjKind| {
            let mut b = started();
            b.hits = hits;
            b.facing = -1;
            b.aim = Vec2::new(200.0, 160.0);
            b.burp().iter().filter(|p| p.kind == kind).count()
        };
        assert_eq!(
            [
                count(0, ProjKind::Ink),
                count(0, ProjKind::Bubble),
                count(0, ProjKind::WebGlob)
            ],
            [3, 0, 0],
            "phase 1: an ink fan"
        );
        assert_eq!(
            [
                count(1, ProjKind::Ink),
                count(1, ProjKind::Bubble),
                count(1, ProjKind::WebGlob)
            ],
            [3, 2, 0],
            "phase 2 adds crab bubbles"
        );
        assert_eq!(
            [
                count(2, ProjKind::Ink),
                count(2, ProjKind::Bubble),
                count(2, ProjKind::WebGlob)
            ],
            [3, 2, 2],
            "phase 3 adds web puddles"
        );
    }

    #[test]
    fn the_ink_fan_lands_around_where_the_player_stood_when_it_wound_up() {
        let mut b = started();
        b.facing = -1;
        b.aim = Vec2::new(200.0, 160.0);
        let mut shots = b.burp();
        shots.retain(|p| p.kind == ProjKind::Ink);
        assert_eq!(shots.len(), 3);
        // Fly each one on open ground and see where it comes down.
        // 12 rows: open air down to a floor whose top is y = 160, like Level 1.
        let mut rows: Vec<String> = (0..9).map(|_| ".".repeat(40)).collect();
        rows.push(format!("S{}", ".".repeat(39)));
        rows.push("#".repeat(40));
        rows.push("#".repeat(40));
        let floor = crate::Tilemap::parse(&rows.join("\n")).unwrap();
        let mut landings: Vec<f32> = Vec::new();
        for mut p in shots {
            for _ in 0..200 {
                p.step(&floor);
                if p.is_expired() {
                    break;
                }
            }
            landings.push(p.aabb().x + p.aabb().w / 2.0);
        }
        landings.sort_by(f32::total_cmp);
        for (got, want) in landings.iter().zip([156.0, 200.0, 244.0]) {
            assert!(
                (got - want).abs() < 6.0,
                "landed at {got}, wanted about {want}"
            );
        }
    }

    #[test]
    fn the_head_lowers_during_the_slump_and_the_feet_stay_planted() {
        let mut b = started();
        let p = player_at(100.0);
        let floor = b.aabb().bottom();
        until(&mut b, p, |s| matches!(s, BossState::Windup(_)));
        assert_eq!(b.size(), SIZE_UP);
        until(&mut b, p, |s| matches!(s, BossState::Recover(_)));
        assert_eq!(b.size(), SIZE_LOW);
        assert!(b.aabb().h < SIZE_UP.y);
        assert_eq!(b.aabb().bottom(), floor, "standing on the same floor");
    }

    #[test]
    fn it_faces_the_player_and_floats_up_when_defeated() {
        let mut b = started();
        b.state = BossState::Idle(5);
        b.step(player_at(0.0));
        assert_eq!(b.facing, -1);
        b.state = BossState::Idle(5);
        b.step(player_at(999.0));
        assert_eq!(b.facing, 1);
        b.state = BossState::Defeated(DEFEAT);
        let y0 = b.aabb().y;
        for _ in 0..40 {
            b.step(player_at(0.0));
        }
        assert!(b.aabb().y < y0 - 15.0, "rises");
    }

    #[test]
    fn shaking_peaks_at_the_hit_and_dies_down() {
        let mut b = started();
        b.state = BossState::Hurt(HURT);
        let first = b.shake();
        b.state = BossState::Hurt(HURT / 2);
        let mid = b.shake();
        b.state = BossState::Idle(5);
        assert_eq!(first, SHAKE);
        assert!(mid > 0.0 && mid < first);
        assert_eq!(b.shake(), 0.0);
        assert!(
            !b.is_flashing(0) && !b.is_flashing(3),
            "not flashing at rest"
        );
        b.state = BossState::Hurt(10);
        assert_ne!(b.is_flashing(0), b.is_flashing(3), "blinks while hurt");
    }
}
