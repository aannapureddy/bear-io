//! The bosses (GDD section 8): the Giant Burping Octopus is Level 1's final exam; the
//! Giant Burping Geoduck and the Rat King guard Levels 2 and 3 and run on the same machine.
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

/// The octopus's hitbox with its head up (idle, winding up), pixels.
pub const SIZE_UP: Vec2 = Vec2::new(48.0, 44.0);
/// The octopus's hitbox with its head lowered (recovering): easy to land on.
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

/// How far the Tech CEO pivots in phase 3, px.
pub const PIVOT: f32 = 72.0;

/// Which boss it is. All share the state machine (idle, windup, burp, a stompable slump,
/// three hits); they differ in size and in what they burp out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum BossKind {
    /// Level 1: Giant Burping Octopus.
    #[default]
    Octopus,
    /// Level 2: Giant Burping Geoduck, a clam the size of a bus with a very long neck.
    Geoduck,
    /// Level 3: the Rat King.
    RatKing,
    /// Level 5: the Lockmaster, a giant burping sea lion who runs the Ballard Locks.
    Lockmaster,
    /// Level 6: the Tech CEO, a generic founder in a fleece vest.
    TechCeo,
    /// Level 7: the Mountain itself, a giant burping Rainier.
    Mountain,
}

impl BossKind {
    pub const ALL: [BossKind; 6] = [
        BossKind::Octopus,
        BossKind::Geoduck,
        BossKind::RatKing,
        BossKind::Lockmaster,
        BossKind::TechCeo,
        BossKind::Mountain,
    ];

    /// Name used in clip names (`boss.geoduck.idle`) and the HUD.
    pub fn key(self) -> &'static str {
        match self {
            BossKind::Octopus => "octopus",
            BossKind::Geoduck => "geoduck",
            BossKind::RatKing => "ratking",
            BossKind::Lockmaster => "lockmaster",
            BossKind::TechCeo => "ceo",
            BossKind::Mountain => "mountain",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            BossKind::Octopus => "Giant Burping Octopus",
            BossKind::Geoduck => "Giant Burping Geoduck",
            BossKind::RatKing => "The Rat King",
            BossKind::Lockmaster => "The Lockmaster",
            BossKind::TechCeo => "The Tech CEO",
            BossKind::Mountain => "The Mountain",
        }
    }

    /// Hitbox with the head up (idle, winding up), pixels.
    pub fn size_up(self) -> Vec2 {
        match self {
            BossKind::Octopus => SIZE_UP,
            BossKind::Geoduck => Vec2::new(40.0, 56.0),
            BossKind::RatKing => Vec2::new(52.0, 40.0),
            BossKind::Lockmaster => Vec2::new(56.0, 46.0),
            BossKind::TechCeo => Vec2::new(28.0, 46.0),
            BossKind::Mountain => Vec2::new(60.0, 52.0),
        }
    }

    /// Hitbox slumped and vulnerable: easy to land on.
    pub fn size_low(self) -> Vec2 {
        match self {
            BossKind::Octopus => SIZE_LOW,
            BossKind::Geoduck => Vec2::new(40.0, 32.0),
            BossKind::RatKing => Vec2::new(52.0, 26.0),
            BossKind::Lockmaster => Vec2::new(56.0, 28.0),
            BossKind::TechCeo => Vec2::new(28.0, 26.0),
            BossKind::Mountain => Vec2::new(60.0, 28.0),
        }
    }
}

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
    kind: BossKind,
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
    /// Where the arena floor spot it started at is, so the pivot can go back to it.
    home: f32,
    /// Has the CEO pivoted away from `home` (phase 3)?
    pivoted: bool,
}

impl Boss {
    /// A dormant octopus standing on the floor of tile (`col`, `row`).
    pub fn new(col: i32, row: i32) -> Self {
        Self::of(BossKind::Octopus, col, row)
    }

    /// A dormant boss of `kind` standing on the floor of tile (`col`, `row`).
    pub fn of(kind: BossKind, col: i32, row: i32) -> Self {
        let t = TILE as f32;
        Self {
            kind,
            state: BossState::Dormant,
            hits: 0,
            foot: Vec2::new((col as f32 + 0.5) * t, (row + 1) as f32 * t),
            float: 0.0,
            facing: -1,
            aim: Vec2::default(),
            home: (col as f32 + 0.5) * t,
            pivoted: false,
        }
    }

    /// The door has shut: begin the fight. Does nothing if already started.
    pub fn start(&mut self) {
        if self.state == BossState::Dormant {
            self.state = BossState::Intro(INTRO);
        }
    }

    pub fn kind(&self) -> BossKind {
        self.kind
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
            self.kind.size_low()
        } else {
            self.kind.size_up()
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
                    self.pivot();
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

    /// The Tech CEO's phase-3 "pivot": after each slump it vanishes and reappears across the
    /// arena (`PIVOT` px toward the door and back), with a full idle to find it again.
    fn pivot(&mut self) {
        if self.kind == BossKind::TechCeo && self.phase() >= 3 {
            self.pivoted = !self.pivoted;
            self.foot.x = if self.pivoted {
                self.home - PIVOT
            } else {
                self.home
            };
        }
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
        let b = self.kind.size_up();
        Vec2::new(
            self.foot.x + f32::from(self.facing) * (b.x / 2.0 - 4.0),
            self.foot.y - b.y + 12.0,
        )
    }

    /// What it burps this round; each boss has its own pattern.
    fn burp(&self) -> Vec<Projectile> {
        match self.kind {
            BossKind::Octopus => self.burp_octopus(),
            BossKind::Geoduck => self.burp_geoduck(),
            BossKind::RatKing => self.burp_ratking(),
            BossKind::Lockmaster => self.burp_lockmaster(),
            BossKind::TechCeo => self.burp_ceo(),
            BossKind::Mountain => self.burp_mountain(),
        }
    }

    /// The geoduck's burp bursts water spouts up through the deck where you were standing:
    /// three in a row, then bubbles too, then a wall of five with narrow gaps between. Stand
    /// in a gap, or jump: a spout is 36 px tall and a full jump clears 56.
    fn burp_geoduck(&self) -> Vec<Projectile> {
        let from = self.mouth();
        let dir = f32::from(self.facing);
        let offsets: &[f32] = if self.phase() >= 3 {
            &[-72.0, -36.0, 0.0, 36.0, 72.0]
        } else {
            &[-36.0, 0.0, 36.0]
        };
        let h = ProjKind::Spout.size().y;
        let mut out: Vec<Projectile> = offsets
            .iter()
            .map(|dx| {
                let at = Vec2::new(self.aim.x + dx, self.foot.y - h / 2.0);
                Projectile::new(ProjKind::Spout, at, Vec2::default())
            })
            .collect();
        if self.phase() >= 2 {
            out.push(Projectile::new(
                ProjKind::Bubble,
                from,
                Vec2::new(dir * 44.0, -8.0),
            ));
            out.push(Projectile::new(
                ProjKind::Bubble,
                Vec2::new(from.x, from.y + 18.0),
                Vec2::new(dir * 32.0, 0.0),
            ));
        }
        out
    }

    /// The Mountain's eruption: boulders shaken loose from the sky around where you stood
    /// (three, then five), steam puffs drifting after you (phase 2 on) and lava belched in
    /// arcs into the gaps beside you. Keep moving, stand in the gaps, and stomp the crater
    /// while it slumps.
    fn burp_mountain(&self) -> Vec<Projectile> {
        let from = self.mouth();
        let dir = f32::from(self.facing);
        let floor_y = self.foot.y - 6.0;
        let offsets: &[f32] = if self.phase() >= 3 {
            &[-64.0, -32.0, 0.0, 32.0, 64.0]
        } else {
            &[-50.0, 0.0, 50.0]
        };
        let mut out: Vec<Projectile> = offsets
            .iter()
            .map(|dx| {
                Projectile::new(
                    ProjKind::Rock,
                    Vec2::new(self.aim.x + dx, self.foot.y - 120.0),
                    Vec2::default(),
                )
            })
            .collect();
        if self.phase() >= 2 {
            out.push(Projectile::new(
                ProjKind::Bubble,
                from,
                Vec2::new(dir * 46.0, -8.0),
            ));
            out.push(Projectile::new(
                ProjKind::Bubble,
                Vec2::new(from.x, from.y + 18.0),
                Vec2::new(dir * 34.0, 0.0),
            ));
            let lava: &[f32] = if self.phase() >= 3 {
                &[-50.0, 0.0, 50.0]
            } else {
                &[-30.0, 30.0]
            };
            for dx in lava {
                let to = Vec2::new(self.aim.x + dx, floor_y);
                out.push(Projectile::lob(
                    ProjKind::Ink,
                    from,
                    to,
                    lob_steps(to.x - from.x),
                ));
            }
        }
        out
    }

    /// The Tech CEO's keynote: a fan of slides lobbed around where you stood (phase 1), then a
    /// squad of scooter riders racing along the floor (jump them), then a wider fan, a faster
    /// squad and a pivot across the stage after every slump (phase 3).
    fn burp_ceo(&self) -> Vec<Projectile> {
        let from = self.mouth();
        let dir = f32::from(self.facing);
        let floor_y = self.foot.y - 4.0;
        let offsets: &[f32] = if self.phase() >= 3 {
            &[-64.0, -32.0, 0.0, 32.0, 64.0]
        } else {
            &[-40.0, 0.0, 40.0]
        };
        let mut out: Vec<Projectile> = offsets
            .iter()
            .map(|dx| {
                let to = Vec2::new(self.aim.x + dx, floor_y);
                Projectile::lob(ProjKind::Slide, from, to, lob_steps(to.x - from.x))
            })
            .collect();
        if self.phase() >= 2 {
            let (speed, count, gap) = if self.phase() >= 3 {
                (125.0, 4, 26.0)
            } else {
                (90.0, 3, 28.0)
            };
            let half = self.kind.size_up().x / 2.0;
            for i in 0..count {
                let x = self.foot.x + dir * (half + 6.0 + gap * i as f32);
                out.push(Projectile::new(
                    ProjKind::Rider,
                    Vec2::new(x, self.foot.y - 4.5),
                    Vec2::new(dir * speed, 0.0),
                ));
            }
        }
        out
    }

    /// The Lockmaster's burp is a surge from the lock: a row of four waterspouts bursting up
    /// around where you stood (the middle gap is the safe one, or jump: a spout is 36 px tall
    /// and a full jump clears 56), then bubbles drifting after you, then two ink-black bilge
    /// globs landing in the gaps beside you, so the safe place keeps moving.
    fn burp_lockmaster(&self) -> Vec<Projectile> {
        let from = self.mouth();
        let dir = f32::from(self.facing);
        let h = ProjKind::Spout.size().y;
        let mut out: Vec<Projectile> = [-56.0, -20.0, 20.0, 56.0]
            .iter()
            .map(|dx| {
                let at = Vec2::new(self.aim.x + dx, self.foot.y - h / 2.0);
                Projectile::new(ProjKind::Spout, at, Vec2::default())
            })
            .collect();
        if self.phase() >= 2 {
            out.push(Projectile::new(
                ProjKind::Bubble,
                from,
                Vec2::new(dir * 46.0, -8.0),
            ));
            out.push(Projectile::new(
                ProjKind::Bubble,
                Vec2::new(from.x, from.y + 18.0),
                Vec2::new(dir * 34.0, 0.0),
            ));
        }
        if self.phase() >= 3 {
            let floor_y = self.foot.y - 6.0;
            for dx in [-38.0, 38.0] {
                let to = Vec2::new(self.aim.x + dx, floor_y);
                out.push(Projectile::lob(
                    ProjKind::Ink,
                    from,
                    to,
                    lob_steps(to.x - from.x),
                ));
            }
        }
        out
    }

    /// The Rat King sends its subjects: a train of scurriers racing along the floor at you
    /// (jump them), then stink clouds drifting at head height (do not jump those), then a
    /// stampede: five rats, much faster. A scurrier is 6 px tall, a full jump clears 56.
    fn burp_ratking(&self) -> Vec<Projectile> {
        let dir = f32::from(self.facing);
        let half = self.kind.size_up().x / 2.0;
        let (speed, count, gap) = match self.phase() {
            1 => (80.0, 3, 28.0),
            2 => (90.0, 3, 28.0),
            _ => (130.0, 5, 24.0),
        };
        // Half a pixel over the floor, so they race along without catching on it.
        let y = self.foot.y - 3.5;
        let mut out: Vec<Projectile> = (0..count)
            .map(|i| {
                let x = self.foot.x + dir * (half + 6.0 + gap * i as f32);
                Projectile::new(
                    ProjKind::Scurrier,
                    Vec2::new(x, y),
                    Vec2::new(dir * speed, 0.0),
                )
            })
            .collect();
        if self.phase() >= 2 {
            let from = self.mouth();
            out.push(Projectile::new(
                ProjKind::Stink,
                Vec2::new(from.x, self.foot.y - 38.0),
                Vec2::new(dir * 36.0, -4.0),
            ));
        }
        if self.phase() >= 3 {
            out.push(Projectile::new(
                ProjKind::Stink,
                Vec2::new(self.foot.x + dir * (half + 40.0), self.foot.y - 44.0),
                Vec2::new(dir * 30.0, 0.0),
            ));
        }
        out
    }

    /// The octopus's burp for the current phase: each phase adds a new kind on top.
    fn burp_octopus(&self) -> Vec<Projectile> {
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

    #[test]
    fn every_boss_is_a_dormant_stompable_three_hit_fight() {
        for kind in BossKind::ALL {
            let mut b = Boss::of(kind, 20, 9);
            assert_eq!(b.kind(), kind);
            assert_eq!(b.state, BossState::Dormant);
            b.start();
            let mut burps = 0;
            for hit in 1..=MAX_HITS {
                // Run to its slump, counting that it burps something each round.
                let mut guard = 0;
                while !matches!(b.state, BossState::Recover(_)) {
                    let t = b.step(Aabb::new(100.0, 144.0, 14.0, 16.0));
                    assert!(t.burp.iter().all(|p| p.pos.x.is_finite()));
                    if !t.burp.is_empty() {
                        burps += 1;
                    }
                    guard += 1;
                    assert!(guard < 2000, "{kind:?} never slumped");
                }
                assert!(b.hit(), "{kind:?} hit {hit}");
                while matches!(b.state, BossState::Hurt(_)) {
                    b.step(Aabb::new(100.0, 144.0, 14.0, 16.0));
                }
            }
            assert!(b.is_defeated(), "{kind:?}");
            assert_eq!(burps, 3, "{kind:?} burped once per round");
        }
    }

    #[test]
    fn the_geoducks_spouts_rise_from_the_deck_around_where_you_stood_and_leave_gaps() {
        let mut b = Boss::of(BossKind::Geoduck, 20, 9);
        b.aim = Vec2::new(200.0, 144.0);
        let floor = 10.0 * TILE as f32;
        for (hits, count) in [(0, 3), (1, 3), (2, 5)] {
            b.hits = hits;
            let spouts: Vec<_> = b
                .burp()
                .into_iter()
                .filter(|p| p.kind == ProjKind::Spout)
                .collect();
            assert_eq!(spouts.len(), count, "{hits} hits taken");
            for s in &spouts {
                assert_eq!(s.aabb().bottom(), floor, "standing on the deck");
            }
            let mut xs: Vec<f32> = spouts.iter().map(|s| s.aabb().x).collect();
            xs.sort_by(f32::total_cmp);
            for pair in xs.windows(2) {
                let gap = pair[1] - (pair[0] + ProjKind::Spout.size().x);
                assert!(gap >= 16.0, "a hero (14 px) fits between spouts: {gap}");
            }
            assert!(
                (xs.iter().sum::<f32>() / xs.len() as f32 + 6.0 - 200.0).abs() < 0.01,
                "centred on where the player stood"
            );
        }
        b.hits = 1;
        let bubbles = b
            .burp()
            .iter()
            .filter(|p| p.kind == ProjKind::Bubble)
            .count();
        assert_eq!(bubbles, 2, "bubbles join from phase 2");
    }

    #[test]
    fn the_lockmasters_surge_is_four_spouts_with_a_safe_middle_then_bubbles_then_bilge() {
        let mut b = Boss::of(BossKind::Lockmaster, 20, 9);
        b.aim = Vec2::new(200.0, 144.0);
        b.hits = 0;
        let burp = b.burp();
        let spouts: Vec<_> = burp.iter().filter(|p| p.kind == ProjKind::Spout).collect();
        assert_eq!(spouts.len(), 4);
        let mut xs: Vec<f32> = spouts.iter().map(|s| s.aabb().x).collect();
        xs.sort_by(f32::total_cmp);
        // The middle gap is wide enough for a hero (14 px) and sits where you stood.
        let mid_gap = xs[2] - (xs[1] + ProjKind::Spout.size().x);
        assert!(mid_gap >= 16.0, "{mid_gap}");
        assert!(
            ((xs[1] + xs[2]) / 2.0 + 6.0 - 200.0).abs() < 0.01,
            "centred on the player"
        );
        assert_eq!(burp.len(), 4, "phase 1 is only spouts");
        b.hits = 1;
        let bubbles = b
            .burp()
            .iter()
            .filter(|p| p.kind == ProjKind::Bubble)
            .count();
        assert_eq!(bubbles, 2, "bubbles join from phase 2");
        b.hits = 2;
        let burp = b.burp();
        let ink: Vec<_> = burp.iter().filter(|p| p.kind == ProjKind::Ink).collect();
        assert_eq!(ink.len(), 2, "bilge globs join in phase 3");
        assert_eq!(burp.len(), 8);
        assert_eq!(BossKind::Lockmaster.name(), "The Lockmaster");
    }

    #[test]
    fn the_tech_ceo_lobs_slides_then_sends_riders_and_pivots_across_the_stage_in_phase_three() {
        let mut b = Boss::of(BossKind::TechCeo, 40, 9);
        b.aim = Vec2::new(500.0, 144.0);
        b.facing = -1;
        let count = |b: &Boss, k: ProjKind| b.burp().iter().filter(|p| p.kind == k).count();
        b.hits = 0;
        assert_eq!(
            (count(&b, ProjKind::Slide), count(&b, ProjKind::Rider)),
            (3, 0)
        );
        b.hits = 1;
        assert_eq!(
            (count(&b, ProjKind::Slide), count(&b, ProjKind::Rider)),
            (3, 3)
        );
        b.hits = 2;
        assert_eq!(
            (count(&b, ProjKind::Slide), count(&b, ProjKind::Rider)),
            (5, 4)
        );
        // Riders race along the floor toward the player, each a jump apart.
        let riders: Vec<_> = b
            .burp()
            .into_iter()
            .filter(|p| p.kind == ProjKind::Rider)
            .collect();
        assert!(
            riders.iter().all(|p| p.velocity().x < 0.0),
            "toward the player on the left"
        );
        let mut xs: Vec<f32> = riders.iter().map(|p| p.aabb().x).collect();
        xs.sort_by(f32::total_cmp);
        assert!(xs.windows(2).all(|w| w[1] - w[0] >= 24.0));
        assert!(riders
            .iter()
            .all(|p| (p.aabb().bottom() - 10.0 * TILE as f32).abs() < 2.0));
        // The pivot: only in phase 3, there and back.
        let home = b.foot.x;
        b.state = BossState::Recover(1);
        b.step(Aabb::new(100.0, 144.0, 14.0, 16.0));
        assert_eq!(b.foot.x, home - PIVOT);
        b.state = BossState::Recover(1);
        b.step(Aabb::new(100.0, 144.0, 14.0, 16.0));
        assert_eq!(b.foot.x, home);
        let mut early = Boss::of(BossKind::TechCeo, 40, 9);
        early.hits = 1;
        let before = early.foot.x;
        early.state = BossState::Recover(1);
        early.step(Aabb::new(100.0, 144.0, 14.0, 16.0));
        assert_eq!(early.foot.x, before, "no pivot before the last phase");
        assert_eq!(BossKind::TechCeo.name(), "The Tech CEO");
    }

    #[test]
    fn the_mountain_drops_boulders_then_adds_steam_and_lava_and_grows_in_phase_three() {
        let mut b = Boss::of(BossKind::Mountain, 40, 9);
        b.aim = Vec2::new(500.0, 144.0);
        b.facing = -1;
        let count = |b: &Boss, k: ProjKind| b.burp().iter().filter(|p| p.kind == k).count();
        b.hits = 0;
        assert_eq!(
            (
                count(&b, ProjKind::Rock),
                count(&b, ProjKind::Bubble),
                count(&b, ProjKind::Ink)
            ),
            (3, 0, 0)
        );
        b.hits = 1;
        assert_eq!(
            (
                count(&b, ProjKind::Rock),
                count(&b, ProjKind::Bubble),
                count(&b, ProjKind::Ink)
            ),
            (3, 2, 2)
        );
        b.hits = 2;
        assert_eq!(
            (
                count(&b, ProjKind::Rock),
                count(&b, ProjKind::Bubble),
                count(&b, ProjKind::Ink)
            ),
            (5, 2, 3)
        );
        // The boulders fall from above where you stood, 32 px apart: a hero (14 px) fits
        // between them.
        let mut xs: Vec<f32> = b
            .burp()
            .iter()
            .filter(|p| p.kind == ProjKind::Rock)
            .map(|p| p.aabb().x)
            .collect();
        xs.sort_by(f32::total_cmp);
        assert!(xs
            .windows(2)
            .all(|w| w[1] - (w[0] + ProjKind::Rock.size().x) >= 16.0));
        assert!(b
            .burp()
            .iter()
            .filter(|p| p.kind == ProjKind::Rock)
            .all(|p| p.aabb().bottom() < 10.0 * TILE as f32 - 80.0));
        assert_eq!(BossKind::Mountain.name(), "The Mountain");
    }

    #[test]
    fn the_bosses_differ_in_size_and_each_has_a_lower_stance() {
        let sizes: std::collections::HashSet<String> = BossKind::ALL
            .iter()
            .map(|k| format!("{:?}", k.size_up()))
            .collect();
        assert_eq!(sizes.len(), 6);
        for k in BossKind::ALL {
            assert!(k.size_low().y < k.size_up().y, "{k:?} slumps lower");
            let b = Boss::of(k, 20, 9);
            assert_eq!(
                b.aabb().bottom(),
                10.0 * TILE as f32,
                "{k:?} stands on its floor"
            );
        }
        assert_eq!(Boss::new(20, 9).kind(), BossKind::Octopus);
    }

    #[test]
    fn each_boss_burps_differently_and_gets_nastier_each_phase() {
        let mut counts = std::collections::HashMap::new();
        for kind in BossKind::ALL {
            let mut per_phase = Vec::new();
            for hits in 0..3 {
                let mut b = Boss::of(kind, 20, 9);
                b.hits = hits;
                per_phase.push(b.burp().len());
            }
            assert!(
                per_phase.windows(2).all(|w| w[0] <= w[1]),
                "{kind:?} {per_phase:?}"
            );
            assert!(
                per_phase[2] > per_phase[0],
                "{kind:?} escalates: {per_phase:?}"
            );
            counts.insert(kind, per_phase);
        }
        assert_ne!(counts[&BossKind::Octopus], counts[&BossKind::RatKing]);
    }

    /// The Rat King's burp at `hits` hits taken, with the player to its left.
    fn rat_burp(hits: u8) -> (Boss, Vec<Projectile>) {
        let mut b = Boss::of(BossKind::RatKing, 20, 9);
        b.hits = hits;
        b.facing = -1;
        let burp = b.burp();
        (b, burp)
    }

    #[test]
    fn the_rat_kings_scurriers_race_along_the_floor_at_you_and_a_jump_clears_them() {
        let (b, burp) = rat_burp(0);
        let rats: Vec<&Projectile> = burp
            .iter()
            .filter(|p| p.kind == ProjKind::Scurrier)
            .collect();
        assert_eq!(rats.len(), 3);
        for r in &rats {
            assert!(r.velocity().x < 0.0, "towards the player on its left");
            assert_eq!(r.velocity().y, 0.0, "along the floor");
            assert!(
                r.aabb().bottom() < b.aabb().bottom()
                    && r.aabb().bottom() > b.aabb().bottom() - 1.0,
                "skimming just above the boards"
            );
        }
        // A staggered line streaming left: each starts behind the one in front.
        assert!(rats[2].pos.x < rats[1].pos.x && rats[1].pos.x < rats[0].pos.x);
        // A hero standing on the floor is in their path; one a hop up is not.
        let floor = b.aabb().bottom();
        let standing = Aabb::new(rats[0].pos.x - 20.0, floor - 16.0, 14.0, 16.0);
        let jumping = Aabb::new(rats[0].pos.x - 20.0, floor - 16.0 - 14.0, 14.0, 16.0);
        let mut hit_standing = false;
        let mut hit_jumping = false;
        let mut rats: Vec<Projectile> = rats.into_iter().cloned().collect();
        let rows = [
            format!("S{}", ".".repeat(39)),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            ".".repeat(40),
            "#".repeat(40),
            "#".repeat(40),
        ];
        let map = crate::Tilemap::parse(&rows.join("\n")).unwrap();
        for _ in 0..60 {
            for r in &mut rats {
                r.step(&map);
                hit_standing |= r.aabb().overlaps(&standing);
                hit_jumping |= r.aabb().overlaps(&jumping);
            }
        }
        assert!(hit_standing && !hit_jumping);
        assert!(
            rats.iter().all(|r| !r.is_expired()),
            "racing along, not popping on the floor"
        );
    }

    #[test]
    fn the_rat_kings_stink_clouds_ride_above_a_standing_hero_and_the_stampede_is_faster() {
        let (b, p1) = rat_burp(0);
        let (_, p2) = rat_burp(1);
        let (_, p3) = rat_burp(2);
        let clouds = |v: &[Projectile]| v.iter().filter(|p| p.kind == ProjKind::Stink).count();
        assert_eq!((clouds(&p1), clouds(&p2), clouds(&p3)), (0, 1, 2));
        // Clouds clear the head of a Big hero (24 px) standing on the boards.
        for c in p2
            .iter()
            .chain(p3.iter())
            .filter(|p| p.kind == ProjKind::Stink)
        {
            assert!(
                c.aabb().bottom() < b.aabb().bottom() - 24.0,
                "a cloud at {} would hit a standing hero",
                c.aabb().bottom()
            );
        }
        let speed = |v: &[Projectile]| {
            v.iter()
                .filter(|p| p.kind == ProjKind::Scurrier)
                .map(|p| p.velocity().x.abs())
                .fold(0.0, f32::max)
        };
        let count = |v: &[Projectile]| v.iter().filter(|p| p.kind == ProjKind::Scurrier).count();
        assert!(
            speed(&p3) > speed(&p1) + 30.0,
            "the stampede is much faster"
        );
        assert_eq!((count(&p1), count(&p3)), (3, 5));
    }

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
