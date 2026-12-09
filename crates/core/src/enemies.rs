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

/// The in-game name of the pedestrian whose internal id is `Junkie`. This is the one place
/// to change it: the pause screen and everything else reads it from here.
/// Chosen by the owner (issue #43).
pub const JUNKIE_NAME: &str = "Sleepy";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Crab,
    Octopus,
    Spider,
    Junkie,
    TechBro,
    Barista,
    Fishmonger,
    /// The Docks' dive-bomber.
    Seagull,
    /// A deckhand who lobs anchors (the thrower machine in a sailor suit).
    Sailor,
    /// A scurrying Pioneer Square rat: patrols, hears you, charges in short bursts.
    Rat,
    /// A Ballard Locks seal: rears up at the water's edge, then charges.
    Seal,
    /// A barnacle crab: bolted to the wall, it spits long bubbles after a slow tell.
    Barnacle,
    /// A pufferfish: inflates, then sprays a fan of three bubbles.
    Puffer,
}

impl EnemyKind {
    /// The name shown to the player.
    pub fn display_name(self) -> &'static str {
        match self {
            EnemyKind::Crab => "Burping Crab",
            EnemyKind::Octopus => "Little Octopus",
            EnemyKind::Spider => "Ceiling Spider",
            EnemyKind::Junkie => JUNKIE_NAME,
            EnemyKind::TechBro => "Scooter Tech-Bro",
            EnemyKind::Barista => "Latte Barista",
            EnemyKind::Fishmonger => "Fishmonger",
            EnemyKind::Seagull => "Dive-Bomb Gull",
            EnemyKind::Sailor => "Anchor Sailor",
            EnemyKind::Rat => "Square Rat",
            EnemyKind::Seal => "Locks Seal",
            EnemyKind::Barnacle => "Barnacle Crab",
            EnemyKind::Puffer => "Pufferfish",
        }
    }
}

/// The one throwing machine behind both the barista and the fishmonger. They
/// differ only in what they lob (see [`Enemy::thrown`]).
pub mod thrower {
    pub const SIZE: (f32, f32) = (14.0, 16.0);
    /// Notices the player within 10 tiles across and 5 up or down.
    pub const SIGHT_X: f32 = 160.0;
    pub const SIGHT_Y: f32 = 80.0;
    pub const WINDUP: u16 = 30; // 0.5 s
    pub const COOLDOWN: u16 = 150; // 2.5 s
}

/// The Pioneer Square rat: the fastest thing in the game, but it always squeaks first.
pub mod rat {
    pub const SIZE: (f32, f32) = (12.0, 8.0);
    pub const PATROL_SPEED: f32 = 30.0;
    /// Hears you within 9 tiles sideways and 2 up or down: same street, roughly.
    pub const SIGHT_X: f32 = 144.0;
    pub const SIGHT_Y: f32 = 32.0;
    /// Ears up and a squeak before every charge (0.4 s): the dodge window.
    pub const TELL: u16 = 24;
    /// Extra frames of tell per place in a pack, so a pack arrives one after another.
    pub const STAGGER: u16 = 10;
    pub const CHARGE_SPEED: f32 = 160.0;
    /// A burst lasts this long at most (about 3.5 tiles), then it catches its breath.
    pub const CHARGE: u16 = 22;
    pub const BREATHER: u16 = 40;
    /// Packs are three rats this many pixels apart.
    pub const PACK_GAP: f32 = 22.0;
}

/// Tech-bro on a scooter (GDD section 7): a charger.
/// The Locks' seal: the rat's machine with a longer, readable rear-up and a harder charge.
pub mod seal {
    pub const SIZE: (f32, f32) = (20.0, 12.0);
    pub const PATROL_SPEED: f32 = 20.0;
    pub const SIGHT_X: f32 = 176.0;
    pub const SIGHT_Y: f32 = 40.0;
    pub const TELL: u16 = 42; // 0.7 s, rearing on its flippers
    pub const CHARGE_SPEED: f32 = 150.0;
    pub const CHARGE: u16 = 32;
    pub const BREATHER: u16 = 70;
}

/// A barnacle crab: the crab's machine, rooted to its spot, with a slow tell and a long spit.
pub mod barnacle {
    pub const SIZE: (f32, f32) = (16.0, 12.0);
    pub const SIGHT_X: f32 = 128.0;
    pub const SIGHT_Y: f32 = 40.0;
    pub const WINDUP: u16 = 45; // 0.75 s, shell opens
    pub const COOLDOWN: u16 = 150;
    pub const BUBBLE_VEL: (f32, f32) = (75.0, -6.0);
}

/// A pufferfish hovering in the water: inflates, then sprays three bubbles in a fan.
pub mod puffer {
    pub const SIZE: (f32, f32) = (14.0, 14.0);
    pub const SIGHT_X: f32 = 104.0;
    pub const SIGHT_Y: f32 = 56.0;
    pub const WINDUP: u16 = 42; // 0.7 s, swelling up
    /// Frames of spraying: a bubble at its start, a third and two thirds through.
    pub const SPRAY: u16 = 18;
    pub const COOLDOWN: u16 = 120;
    /// Bubble speed (px/s) and the three vertical fan speeds.
    pub const BUBBLE_VX: f32 = 70.0;
    pub const FAN: [f32; 3] = [-45.0, 0.0, 45.0];
}

pub mod techbro {
    pub const SIZE: (f32, f32) = (14.0, 18.0);
    /// Wakes up once the player is within this far (a bit over half a screen)...
    pub const SIGHT_X: f32 = 176.0;
    /// ...and this far above or below.
    pub const SIGHT_Y: f32 = 96.0;
    pub const CHARGE_SPEED: f32 = 140.0;
    /// Skidding to a stop at a wall or ledge before charging back; frames.
    pub const SKID: u16 = 18;
    /// The flipped scooter's launch velocity (x is multiplied by the shuffle direction).
    pub const SCOOTER_VEL: (f32, f32) = (80.0, -140.0);
    /// A swarm is three tech-bros this many pixels apart...
    pub const SWARM_GAP: f32 = 20.0;
    /// ...and each one rolls out this many frames after the one in front (0.25 s), so they
    /// come one at a time: a rhythm to jump, not a wall.
    pub const SWARM_STAGGER: u16 = 15;
}

/// Shared by every pedestrian: they are bonked, never killed (GDD section 7).
pub mod pedestrian {
    /// Stars over the head before they shuffle off (0.5 s).
    pub const BONK: u16 = 30;
    /// Shuffle-away walk: frames and speed (px/s).
    pub const SHUFFLE: u16 = 150;
    pub const SHUFFLE_SPEED: f32 = 40.0;
    /// Beans dropped by a bonk.
    pub const BEANS: usize = 3;
}

/// A look-and-timing variant of the Sleepy (a junkie on the machine) or the seagull (a crow).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Standard,
    /// A Sleepy jogger: fast on his feet, only ever pauses for a breather.
    Jogger,
    /// A caffeinated Sleepy: short patrols, barely nods off, lunges hard.
    Caffeinated,
    /// A Sleepy in pajamas: slow, and naps for a long time (a long chance to stand on him).
    Pajama,
    /// A crow: a seagull that spots you sooner and dives faster.
    Crow,
    /// A delivery drone: a seagull that whines for longer, then zips down.
    Drone,
    /// A slide-deck consultant: a barista who lobs slides.
    Consultant,
    /// A marmot: a rat-machine charger that is shy (a long whistle, a short dash, a long rest).
    Marmot,
    /// A mountain goat: a rat-machine charger that butts hard.
    Goat,
    /// A steam vent: a rooted crab-machine burpin that jets steam straight up.
    Vent,
}

/// The timings of one Sleepy: patrol speed (px/s) and frames, nod, wake and lunge, and the
/// lunge speed (px/s).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SleepyTiming {
    pub patrol_speed: f32,
    pub patrol: u16,
    pub nod: u16,
    pub wake: u16,
    pub lunge: u16,
    pub lunge_speed: f32,
}

impl Variant {
    pub fn sleepy_timing(self) -> SleepyTiming {
        match self {
            Variant::Jogger => SleepyTiming {
                patrol_speed: 70.0,
                patrol: 120,
                nod: 60,
                wake: 20,
                lunge: 24,
                lunge_speed: 150.0,
            },
            Variant::Caffeinated => SleepyTiming {
                patrol_speed: 45.0,
                patrol: 90,
                nod: 24,
                wake: 18,
                lunge: 30,
                lunge_speed: 160.0,
            },
            Variant::Pajama => SleepyTiming {
                patrol_speed: 20.0,
                patrol: 120,
                nod: 480,
                wake: 45,
                lunge: 36,
                lunge_speed: 100.0,
            },
            _ => SleepyTiming {
                patrol_speed: junkie::PATROL_SPEED,
                patrol: junkie::PATROL,
                nod: junkie::NOD,
                wake: junkie::WAKE,
                lunge: junkie::LUNGE,
                lunge_speed: junkie::LUNGE_SPEED,
            },
        }
    }

    /// (screech frames before the dive, dive speed px/s) for a seagull-machine bird.
    pub fn dive(self) -> (u16, f32) {
        match self {
            Variant::Crow => (16, 180.0),
            Variant::Drone => (drone::TELL, drone::DIVE_SPEED),
            _ => (seagull::TELL, seagull::DIVE_SPEED),
        }
    }
}

/// Mountain creatures on the rat and crab machines.
pub mod mountain {
    /// A marmot: shy. Patrol (px/s), sight x/y, whistle (tell) frames, dash speed and frames,
    /// rest frames.
    pub const MARMOT: (f32, f32, f32, u16, f32, u16, u16) = (14.0, 88.0, 24.0, 42, 120.0, 16, 100);
    /// A goat: the same numbers for a butt: a short tell, a hard fast dash.
    pub const GOAT: (f32, f32, f32, u16, f32, u16, u16) = (26.0, 128.0, 28.0, 32, 200.0, 24, 50);
    /// A steam vent: opens (frames), jets, and rests; the jet's velocity straight up (px/s).
    pub const VENT_WINDUP: u16 = 50;
    pub const VENT_COOLDOWN: u16 = 110;
    pub const VENT_JET: (f32, f32) = (0.0, -85.0);
    /// A vent notices you from this close, px (sideways, up).
    pub const VENT_SIGHT: (f32, f32) = (40.0, 88.0);
}

/// Delivery drone tuning: a gull-machine flyer with a longer whine (so the dive is fairer)
/// and a faster, straighter dive.
pub mod drone {
    /// Whine before the dive, frames (a third of a second).
    pub const TELL: u16 = 20;
    pub const DIVE_SPEED: f32 = 170.0;
}

/// Junkie shambler (internal id; display name decided in M4). Non-lethal, stylized.
pub mod junkie {
    pub const SIZE: (f32, f32) = (12.0, 16.0);
    pub const PATROL_SPEED: f32 = 30.0;
    /// Patrol, nod off (3 s), jolt awake (0.5 s), lunge (~120 px/s for 0.6 s).
    pub const PATROL: u16 = 180;
    pub const NOD: u16 = 180;
    pub const WAKE: u16 = 30;
    pub const LUNGE: u16 = 36;
    pub const LUNGE_SPEED: f32 = 120.0;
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

/// The seagull (Level 2): hovers on a lazy sweep, spots you below, screeches, dives straight
/// at where you were, skims, then flaps back to its post. A stomp ends it.
pub mod seagull {
    pub const SIZE: (f32, f32) = (14.0, 10.0);
    /// Notices the player within this far to either side...
    pub const SIGHT_X: f32 = 96.0;
    /// ...and at least this far, at most that far, below it.
    pub const SIGHT_MIN_DOWN: f32 = 12.0;
    pub const SIGHT_MAX_DOWN: f32 = 120.0;
    /// The screech before the dive; frames (0.4 s).
    pub const TELL: u16 = 24;
    pub const DIVE_SPEED: f32 = 150.0;
    /// Skimming at the bottom of the dive before it climbs; frames.
    pub const SKIM: u16 = 20;
    pub const CLIMB_SPEED: f32 = 70.0;
    /// How far it sweeps either side of its post, px, and the sweep's period, frames.
    pub const SWEEP: f32 = 24.0;
    pub const PERIOD: u16 = 240;
    /// Frames of climbing after which it just snaps home (a safety net).
    pub const GIVE_UP: u16 = 300;
    /// Bobbing up and down as it sweeps, px.
    pub const BOB: [f32; 4] = [0.0, 1.0, 0.0, -1.0];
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
        crate::projectiles::lob_steps(dx)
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
    /// Junkie: asleep on his feet (harmless, can be stood on); frames left.
    Nod(u16),
    /// Junkie: jolting awake, the telegraph before the lunge; frames left.
    Wake(u16),
    /// Junkie: lunging at the player; frames left.
    Lunge(u16),
    /// Pufferfish: spraying its fan of bubbles; frames left.
    Spray(u16),
    /// Tech-bro: charging in a straight line.
    Charge,
    /// Tech-bro: skidding to a stop at a wall or ledge; frames left.
    Skid(u16),
    /// Pedestrian: bonked, stars spinning; frames left.
    Bonked(u16),
    /// Pedestrian: shuffling away after a bonk; frames left.
    Shuffle(u16),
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
    /// Frames spent in the current patrol leg (for cycles that start on a timer).
    clock: u16,
    /// Which flavour of Sleepy or seagull this is.
    pub variant: Variant,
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
            clock: 0,
            variant: Variant::Standard,
        }
    }

    /// A barista behind her stand at tile (`col`, `row`): lobs hot lattes.
    pub fn barista(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Barista, thrower::SIZE, col, row)
    }

    /// A fishmonger at his stall at tile (`col`, `row`): lobs fish.
    pub fn fishmonger(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Fishmonger, thrower::SIZE, col, row)
    }

    /// What a thrower lobs; `None` for everyone else.
    pub fn thrown(&self) -> Option<ProjKind> {
        match self.kind {
            EnemyKind::Barista if self.variant == Variant::Consultant => Some(ProjKind::Slide),
            EnemyKind::Barista => Some(ProjKind::Latte),
            EnemyKind::Fishmonger => Some(ProjKind::Fish),
            EnemyKind::Sailor => Some(ProjKind::Anchor),
            _ => None,
        }
    }

    /// A sailor at his post on tile (`col`, `row`): lobs anchors.
    pub fn sailor(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Sailor, thrower::SIZE, col, row)
    }

    /// A tech-bro on a scooter at the floor of tile (`col`, `row`).
    pub fn techbro(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::TechBro, techbro::SIZE, col, row)
    }

    /// Three tech-bros in a staggered line starting at tile (`col`, `row`): each spots you at
    /// the same moment but rolls out a little after the one in front.
    pub fn tech_swarm(col: i32, row: i32) -> [Self; 3] {
        let mut swarm = [
            Self::techbro(col, row),
            Self::techbro(col, row),
            Self::techbro(col, row),
        ];
        for (i, b) in swarm.iter_mut().enumerate() {
            b.pos.x += i as f32 * techbro::SWARM_GAP;
            b.clock = i as u16 * techbro::SWARM_STAGGER;
        }
        swarm
    }

    /// The scooter that flies off when a tech-bro is bonked (the caller adds it
    /// to the world's projectiles); `None` for anyone else.
    pub fn bonk_debris(&self) -> Option<Projectile> {
        if self.kind != EnemyKind::TechBro {
            return None;
        }
        let (vx, vy) = techbro::SCOOTER_VEL;
        // Flung in the direction opposite his shuffle (he is facing away from the bonk).
        let c = self.center();
        Some(Projectile::new(
            ProjKind::Scooter,
            Vec2::new(c.x, self.pos.y + self.size.y - 3.0),
            Vec2::new(-vx * f32::from(self.facing), vy),
        ))
    }

    /// A junkie shambling on the floor of tile (`col`, `row`).
    pub fn junkie(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Junkie, junkie::SIZE, col, row)
    }

    /// A Sleepy of the given flavour shambling on the floor of tile (`col`, `row`).
    pub fn sleepy(col: i32, row: i32, variant: Variant) -> Self {
        let mut e = Self::junkie(col, row);
        e.variant = variant;
        e
    }

    /// A delivery drone hovering at tile (`col`, `row`).
    pub fn drone(col: i32, row: i32) -> Self {
        let mut e = Self::seagull(col, row);
        e.variant = Variant::Drone;
        e
    }

    /// A slide-deck consultant at his stand at tile (`col`, `row`).
    pub fn consultant(col: i32, row: i32) -> Self {
        let mut e = Self::barista(col, row);
        e.variant = Variant::Consultant;
        e
    }

    /// A marmot at tile (`col`, `row`): a shy charger.
    pub fn marmot(col: i32, row: i32) -> Self {
        let mut e = Self::rat(col, row);
        e.variant = Variant::Marmot;
        e
    }

    /// A mountain goat: a charger that butts hard.
    pub fn goat(col: i32, row: i32) -> Self {
        let mut e = Self::rat(col, row);
        e.variant = Variant::Goat;
        e
    }

    /// A steam vent at tile (`col`, `row`): rooted, jets steam straight up.
    pub fn vent(col: i32, row: i32) -> Self {
        let mut e = Self::crab(col, row);
        e.variant = Variant::Vent;
        e
    }

    /// A crow: a seagull that dives sooner and faster.
    pub fn crow(col: i32, row: i32) -> Self {
        let mut e = Self::seagull(col, row);
        e.variant = Variant::Crow;
        e
    }

    /// A seagull hovering at the middle of tile (`col`, `row`).
    pub fn seagull(col: i32, row: i32) -> Self {
        let t = TILE as f32;
        let mut e = Self::standing(EnemyKind::Seagull, seagull::SIZE, col, row);
        e.pos.y = row as f32 * t + (t - e.size.y) / 2.0;
        e.home = e.pos;
        // Start mid-sweep (at the post) so it never jumps when it comes home.
        e.clock = seagull::PERIOD / 4;
        e
    }

    /// A seal on the floor of tile (`col`, `row`).
    pub fn seal(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Seal, seal::SIZE, col, row)
    }

    /// A barnacle crab on the floor of tile (`col`, `row`).
    pub fn barnacle(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Barnacle, barnacle::SIZE, col, row)
    }

    /// A pufferfish hovering in the middle of tile (`col`, `row`).
    pub fn puffer(col: i32, row: i32) -> Self {
        let t = TILE as f32;
        let mut e = Self::standing(EnemyKind::Puffer, puffer::SIZE, col, row);
        e.pos.y = row as f32 * t + (t - e.size.y) / 2.0;
        e.home = e.pos;
        e
    }

    /// A rat scurrying on the floor of tile (`col`, `row`).
    pub fn rat(col: i32, row: i32) -> Self {
        Self::standing(EnemyKind::Rat, rat::SIZE, col, row)
    }

    /// Three rats in a staggered line starting at tile (`col`, `row`): each hears you a
    /// little later than the one in front, so they come one at a time.
    pub fn rat_pack(col: i32, row: i32) -> [Self; 3] {
        let mut pack = [
            Self::rat(col, row),
            Self::rat(col, row),
            Self::rat(col, row),
        ];
        for (i, r) in pack.iter_mut().enumerate() {
            r.pos.x += i as f32 * rat::PACK_GAP;
            r.clock = i as u16 * rat::STAGGER;
        }
        pack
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
            EnemyKind::Crab
            | EnemyKind::Octopus
            | EnemyKind::Spider
            | EnemyKind::Seagull
            | EnemyKind::Seal
            | EnemyKind::Barnacle
            | EnemyKind::Puffer
            | EnemyKind::Rat => EnemyClass::Burpin,
            EnemyKind::Junkie
            | EnemyKind::TechBro
            | EnemyKind::Barista
            | EnemyKind::Fishmonger
            | EnemyKind::Sailor => EnemyClass::Pedestrian,
        }
    }

    /// What rules should treat this enemy as right now.
    pub fn target(&self) -> Target {
        let stance = match self.state {
            EnemyState::Squashed(_) | EnemyState::Bonked(_) | EnemyState::Shuffle(_) => Stance::Out,
            // Asleep or just jolting awake: safe to walk past or stand on.
            EnemyState::Nod(_) | EnemyState::Wake(_) => Stance::Harmless,
            _ => Stance::Active,
        };
        Target::new(self.class(), stance)
    }

    /// Can the player stand on this enemy right now (a nodding junkie)?
    pub fn is_platform(&self) -> bool {
        matches!(self.state, EnemyState::Nod(_) | EnemyState::Wake(_))
    }

    /// Bonk a pedestrian: stars, then a shuffle away from `from_x`. Returns
    /// false (and does nothing) for anything that cannot be bonked.
    pub fn bonk(&mut self, from_x: f32) -> bool {
        let out = matches!(
            self.state,
            EnemyState::Squashed(_) | EnemyState::Bonked(_) | EnemyState::Shuffle(_)
        );
        if self.class() != EnemyClass::Pedestrian || out {
            return false;
        }
        self.facing = if from_x < self.center().x { 1 } else { -1 };
        self.state = EnemyState::Bonked(pedestrian::BONK);
        true
    }

    /// Has been bonked (stars or shuffling away).
    pub fn is_bonked(&self) -> bool {
        matches!(self.state, EnemyState::Bonked(_) | EnemyState::Shuffle(_))
    }

    pub fn is_defeated(&self) -> bool {
        matches!(self.state, EnemyState::Squashed(_))
    }

    /// Gone for good (squash animation finished) or fell out of the level.
    pub fn is_gone(&self, map: &Tilemap) -> bool {
        matches!(self.state, EnemyState::Squashed(0) | EnemyState::Shuffle(0))
            || self.pos.y > map.pixel_size().y + 32.0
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
        // Every pedestrian leaves the same way once bonked.
        if self.step_bonked(map) {
            return None;
        }
        match self.kind {
            EnemyKind::Crab | EnemyKind::Barnacle => self.step_crab(map, player),
            EnemyKind::Puffer => self.step_puffer(map, player),
            EnemyKind::Octopus => self.step_octopus(map, player),
            EnemyKind::Spider => self.step_spider(map, player),
            EnemyKind::Seagull => self.step_seagull(map, player),
            EnemyKind::Rat | EnemyKind::Seal => self.step_rat(map, player),
            EnemyKind::Junkie => self.step_junkie(map, player),
            EnemyKind::TechBro => self.step_techbro(map, player),
            EnemyKind::Barista | EnemyKind::Fishmonger | EnemyKind::Sailor => {
                self.step_thrower(map, player)
            }
        }
    }

    /// Sweep -> screech -> dive at where you were -> skim -> climb home.
    fn step_seagull(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
        match self.state {
            EnemyState::Squashed(left) => {
                self.fall(map);
                self.state = EnemyState::Squashed(left.saturating_sub(1));
            }
            EnemyState::Patrol => {
                self.clock = (self.clock + 1) % seagull::PERIOD;
                let t = f32::from(self.clock) / f32::from(seagull::PERIOD);
                let tri = if t < 0.5 {
                    4.0 * t - 1.0
                } else {
                    3.0 - 4.0 * t
                };
                let before = self.pos.x;
                self.pos.x = self.home.x + tri * seagull::SWEEP;
                self.pos.y = self.home.y + seagull::BOB[usize::from(self.clock / 8) % 4];
                if self.pos.x != before {
                    self.facing = if self.pos.x > before { 1 } else { -1 };
                }
                let c = self.center();
                let below = p.y - c.y;
                if (p.x - c.x).abs() <= seagull::SIGHT_X
                    && (seagull::SIGHT_MIN_DOWN..=seagull::SIGHT_MAX_DOWN).contains(&below)
                {
                    self.aim = p;
                    self.face_player(player);
                    self.state = EnemyState::Shake(self.variant.dive().0);
                }
            }
            EnemyState::Shake(left) => {
                self.state = if left > 1 {
                    EnemyState::Shake(left - 1)
                } else {
                    EnemyState::Dropping
                };
            }
            EnemyState::Dropping => {
                let c = self.center();
                let to = Vec2::new(self.aim.x - c.x, self.aim.y - c.y);
                let dist = (to.x * to.x + to.y * to.y).sqrt();
                let step = self.variant.dive().1 * DT;
                let delta = if dist <= step {
                    to
                } else {
                    Vec2::new(to.x * step / dist, to.y * step / dist)
                };
                let moved = move_and_collide(map, self.aabb(), delta);
                self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
                let h = moved.hits;
                if dist <= step || h.left || h.right || h.up || h.down {
                    self.state = EnemyState::Cooldown(seagull::SKIM);
                }
            }
            EnemyState::Cooldown(left) => {
                if left > 1 {
                    self.state = EnemyState::Cooldown(left - 1);
                } else {
                    self.clock = 0;
                    self.state = EnemyState::Climbing;
                }
            }
            EnemyState::Climbing => {
                self.clock += 1;
                let to = Vec2::new(self.home.x - self.pos.x, self.home.y - self.pos.y);
                let dist = (to.x * to.x + to.y * to.y).sqrt();
                let step = seagull::CLIMB_SPEED * DT;
                if dist <= step || self.clock >= seagull::GIVE_UP {
                    self.pos = self.home;
                    self.clock = seagull::PERIOD / 4;
                    self.state = EnemyState::Patrol;
                } else {
                    let delta = Vec2::new(to.x * step / dist, to.y * step / dist);
                    let moved = move_and_collide(map, self.aabb(), delta);
                    self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
                    self.facing = if to.x >= 0.0 { 1 } else { -1 };
                }
            }
            _ => {}
        }
        None
    }

    /// Idle -> windup (0.5 s) -> throw -> cooldown (2.5 s). The throw is aimed
    /// at where the player was when the windup began.
    fn step_thrower(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        self.fall(map);
        match self.state {
            EnemyState::Patrol => {
                let c = self.center();
                let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
                if (p.x - c.x).abs() <= thrower::SIGHT_X && (p.y - c.y).abs() <= thrower::SIGHT_Y {
                    self.face_player(player);
                    self.aim = p;
                    if self.kind == EnemyKind::Fishmonger {
                        // He lobs the fish *over* the gap toward you: it lands
                        // halfway, where it can flop as a stepping stone.
                        self.aim.x = (p.x + c.x) / 2.0;
                    }
                    self.state = EnemyState::Windup(thrower::WINDUP);
                }
                None
            }
            EnemyState::Windup(left) if left > 1 => {
                self.state = EnemyState::Windup(left - 1);
                None
            }
            EnemyState::Windup(_) => {
                self.state = EnemyState::Cooldown(thrower::COOLDOWN);
                let kind = self.thrown()?;
                let c = self.center();
                let hand = Vec2::new(c.x + f32::from(self.facing) * 6.0, self.pos.y + 2.0);
                let mut steps = crate::projectiles::lob_steps(self.aim.x - hand.x);
                if kind == ProjKind::Slide {
                    // A slide sails: a flatter, quicker arc than a latte's.
                    steps = (steps * 3 / 4).max(24);
                }
                if kind == ProjKind::Anchor {
                    // Heavy and thrown hard: a flatter, faster arc than a latte's.
                    steps = (steps * 2 / 3).max(24);
                }
                Some(Projectile::lob(kind, hand, self.aim, steps))
            }
            EnemyState::Cooldown(left) => {
                self.state = if left > 1 {
                    EnemyState::Cooldown(left - 1)
                } else {
                    EnemyState::Patrol
                };
                None
            }
            _ => None,
        }
    }

    /// Waits until the player is nearby, then charges back and forth along his
    /// stretch of floor, skidding and reversing at every wall and ledge.
    fn step_techbro(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.state {
            EnemyState::Patrol => {
                self.fall(map);
                let c = self.center();
                let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
                if (p.x - c.x).abs() <= techbro::SIGHT_X && (p.y - c.y).abs() <= techbro::SIGHT_Y {
                    self.face_player(player);
                    // A swarm's later members wait their turn.
                    if self.clock > 0 {
                        self.clock -= 1;
                    } else {
                        self.state = EnemyState::Charge;
                    }
                }
            }
            EnemyState::Charge => {
                if self.ledge_ahead(map) || self.walk_blindly(map, techbro::CHARGE_SPEED) {
                    self.state = EnemyState::Skid(techbro::SKID);
                }
            }
            EnemyState::Skid(left) => {
                self.fall(map);
                self.state = if left > 1 {
                    EnemyState::Skid(left - 1)
                } else {
                    self.facing = -self.facing;
                    EnemyState::Charge
                };
            }
            _ => {}
        }
        None
    }

    /// Scurry -> ears up and squeak -> a short burst -> catch its breath -> repeat.
    /// The charger machine's numbers: (patrol speed, sight x, sight y, tell, charge speed,
    /// charge frames, breather). The rat and the seal share it.
    fn charger(&self) -> (f32, f32, f32, u16, f32, u16, u16) {
        match self.variant {
            Variant::Marmot => return mountain::MARMOT,
            Variant::Goat => return mountain::GOAT,
            _ => {}
        }
        if self.kind == EnemyKind::Seal {
            (
                seal::PATROL_SPEED,
                seal::SIGHT_X,
                seal::SIGHT_Y,
                seal::TELL,
                seal::CHARGE_SPEED,
                seal::CHARGE,
                seal::BREATHER,
            )
        } else {
            (
                rat::PATROL_SPEED,
                rat::SIGHT_X,
                rat::SIGHT_Y,
                rat::TELL,
                rat::CHARGE_SPEED,
                rat::CHARGE,
                rat::BREATHER,
            )
        }
    }

    fn step_rat(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        let (patrol, sight_x, sight_y, tell, speed, charge, breather) = self.charger();
        match self.state {
            EnemyState::Squashed(left) => {
                self.state = EnemyState::Squashed(left.saturating_sub(1));
            }
            EnemyState::Patrol => {
                self.walk(map, patrol);
                let c = self.center();
                let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
                if (p.x - c.x).abs() <= sight_x && (p.y - c.y).abs() <= sight_y {
                    self.face_player(player);
                    self.state = EnemyState::Windup(tell + self.clock);
                }
            }
            EnemyState::Windup(left) => {
                self.fall(map);
                // It keeps watching, so a dodge to the other side is answered.
                self.face_player(player);
                self.state = if left > 1 {
                    EnemyState::Windup(left - 1)
                } else {
                    EnemyState::Lunge(charge)
                };
            }
            EnemyState::Lunge(left) => {
                let blocked = self.ledge_ahead_at(map, speed) || self.walk_blindly(map, speed);
                self.state = if blocked || left <= 1 {
                    EnemyState::Cooldown(breather)
                } else {
                    EnemyState::Lunge(left - 1)
                };
            }
            EnemyState::Cooldown(left) => {
                self.fall(map);
                self.state = if left > 1 {
                    EnemyState::Cooldown(left - 1)
                } else {
                    EnemyState::Patrol
                };
            }
            _ => {}
        }
        None
    }

    /// Hover -> inflate (the tell) -> a fan of three bubbles -> rest.
    fn step_puffer(&mut self, _map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.state {
            EnemyState::Squashed(left) => {
                self.state = EnemyState::Squashed(left.saturating_sub(1));
                None
            }
            EnemyState::Patrol => {
                let c = self.center();
                let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
                if (p.x - c.x).abs() <= puffer::SIGHT_X && (p.y - c.y).abs() <= puffer::SIGHT_Y {
                    self.face_player(player);
                    self.state = EnemyState::Windup(puffer::WINDUP);
                }
                None
            }
            EnemyState::Windup(left) => {
                self.face_player(player);
                self.state = if left > 1 {
                    EnemyState::Windup(left - 1)
                } else {
                    EnemyState::Spray(puffer::SPRAY)
                };
                None
            }
            EnemyState::Spray(left) => {
                // A bubble when `left` is SPRAY, two thirds and one third of it.
                let third = puffer::SPRAY / 3;
                let shot = if left % third == 0 {
                    Some(usize::from((puffer::SPRAY - left) / third).min(2))
                } else {
                    None
                };
                self.state = if left > 1 {
                    EnemyState::Spray(left - 1)
                } else {
                    EnemyState::Cooldown(puffer::COOLDOWN)
                };
                shot.map(|i| {
                    let c = self.center();
                    let mouth = Vec2::new(
                        c.x + f32::from(self.facing) * (self.size.x / 2.0 + 2.0),
                        c.y,
                    );
                    Projectile::new(
                        ProjKind::Bubble,
                        mouth,
                        Vec2::new(puffer::BUBBLE_VX * f32::from(self.facing), puffer::FAN[i]),
                    )
                })
            }
            EnemyState::Cooldown(left) => {
                self.state = if left > 1 {
                    EnemyState::Cooldown(left - 1)
                } else {
                    EnemyState::Patrol
                };
                None
            }
            _ => None,
        }
    }

    /// Is there no floor under the leading edge a step ahead?
    fn ledge_ahead(&self, map: &Tilemap) -> bool {
        self.ledge_ahead_at(map, techbro::CHARGE_SPEED)
    }

    /// Is there no floor under the leading edge a step ahead at `speed`?
    fn ledge_ahead_at(&self, map: &Tilemap, speed: f32) -> bool {
        let step = speed * DT;
        let front = if self.facing > 0 {
            self.pos.x + self.size.x + step
        } else {
            self.pos.x - step - 2.0
        };
        !grounded(map, Aabb::new(front, self.pos.y, 2.0, self.size.y))
    }

    /// Bonked pedestrians: stars for a moment, then shuffle off. Returns true
    /// if the enemy is in one of those states (so the caller skips its AI).
    fn step_bonked(&mut self, map: &Tilemap) -> bool {
        match self.state {
            EnemyState::Bonked(left) => {
                self.fall(map);
                self.state = if left > 1 {
                    EnemyState::Bonked(left - 1)
                } else {
                    EnemyState::Shuffle(pedestrian::SHUFFLE)
                };
                true
            }
            EnemyState::Shuffle(left) => {
                self.walk_blindly(map, pedestrian::SHUFFLE_SPEED);
                self.state = EnemyState::Shuffle(left.saturating_sub(1));
                true
            }
            _ => false,
        }
    }

    /// Shambles back and forth, nods off, jolts awake, lunges, repeat.
    fn step_junkie(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        let t = self.variant.sleepy_timing();
        match self.state {
            EnemyState::Patrol => {
                self.walk(map, t.patrol_speed);
                self.clock += 1;
                if self.clock >= t.patrol {
                    self.clock = 0;
                    self.state = EnemyState::Nod(t.nod);
                }
            }
            EnemyState::Nod(left) => {
                self.fall(map);
                self.state = if left > 1 {
                    EnemyState::Nod(left - 1)
                } else {
                    // Faces the player as he jolts, so the lunge is telegraphed.
                    self.face_player(player);
                    EnemyState::Wake(t.wake)
                };
            }
            EnemyState::Wake(left) => {
                self.fall(map);
                self.state = if left > 1 {
                    EnemyState::Wake(left - 1)
                } else {
                    EnemyState::Lunge(t.lunge)
                };
            }
            EnemyState::Lunge(left) => {
                let blocked = self.walk_blindly(map, t.lunge_speed);
                self.state = if left > 1 && !blocked {
                    EnemyState::Lunge(left - 1)
                } else {
                    EnemyState::Patrol
                };
            }
            _ => {}
        }
        None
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
            _ => None,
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
            // States belonging to other enemies are never entered.
            _ => None,
        }
    }

    fn step_crab(&mut self, map: &Tilemap, player: Aabb) -> Option<Projectile> {
        match self.state {
            EnemyState::Squashed(left) => {
                self.state = EnemyState::Squashed(left.saturating_sub(1));
                None
            }
            EnemyState::Patrol => {
                // A barnacle crab is rooted to its spot.
                if self.kind == EnemyKind::Crab && self.variant != Variant::Vent {
                    self.walk(map, crab::SPEED);
                } else {
                    self.fall(map);
                }
                if self.sees(player) {
                    self.face_player(player);
                    self.state = EnemyState::Windup(if self.variant == Variant::Vent {
                        mountain::VENT_WINDUP
                    } else if self.kind == EnemyKind::Crab {
                        crab::WINDUP
                    } else {
                        barnacle::WINDUP
                    });
                }
                None
            }
            EnemyState::Windup(left) => {
                self.fall(map);
                if left > 1 {
                    self.state = EnemyState::Windup(left - 1);
                    return None;
                }
                let (cooldown, (vx, vy)) = if self.variant == Variant::Vent {
                    (mountain::VENT_COOLDOWN, mountain::VENT_JET)
                } else if self.kind == EnemyKind::Crab {
                    (crab::COOLDOWN, crab::BUBBLE_VEL)
                } else {
                    (barnacle::COOLDOWN, barnacle::BUBBLE_VEL)
                };
                self.state = EnemyState::Cooldown(cooldown);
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
            // States belonging to other enemies are never entered.
            _ => None,
        }
    }

    fn sees(&self, player: Aabb) -> bool {
        let c = self.center();
        let p = Vec2::new(player.x + player.w / 2.0, player.y + player.h / 2.0);
        let (sx, sy) = if self.variant == Variant::Vent {
            mountain::VENT_SIGHT
        } else if self.kind == EnemyKind::Barnacle {
            (barnacle::SIGHT_X, barnacle::SIGHT_Y)
        } else {
            (crab::SIGHT_X, crab::SIGHT_Y)
        };
        (p.x - c.x).abs() <= sx && (p.y - c.y).abs() <= sy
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

    /// Move forward at `speed` ignoring ledges. Returns true if a wall stopped it.
    fn walk_blindly(&mut self, map: &Tilemap, speed: f32) -> bool {
        self.vel_y = (self.vel_y + 900.0 * DT).min(300.0);
        let moved = move_and_collide(
            map,
            self.aabb(),
            Vec2::new(speed * f32::from(self.facing) * DT, self.vel_y * DT),
        );
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        if moved.hits.down || moved.hits.up {
            self.vel_y = 0.0;
        }
        moved.hits.left || moved.hits.right
    }

    /// Walk forward; turn around at walls and ledges.
    fn walk(&mut self, map: &Tilemap, speed: f32) {
        let dir = f32::from(self.facing);
        self.vel_y = (self.vel_y + 900.0 * DT).min(300.0);
        let moved = move_and_collide(
            map,
            self.aabb(),
            Vec2::new(speed * dir * DT, self.vel_y * DT),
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
    #[test]
    fn every_enemy_has_a_distinct_display_name_and_the_junkie_uses_the_constant() {
        use super::{EnemyKind::*, JUNKIE_NAME};
        let kinds = [
            Crab, Octopus, Spider, Junkie, TechBro, Barista, Fishmonger, Seagull, Sailor, Rat,
        ];
        let names: std::collections::HashSet<_> = kinds.iter().map(|k| k.display_name()).collect();
        assert_eq!(names.len(), kinds.len());
        assert_eq!(Junkie.display_name(), JUNKIE_NAME);
        // The internal id must never leak into the UI.
        for k in kinds {
            assert!(!k.display_name().to_lowercase().contains("junkie"));
        }
    }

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

    // ---- seagull

    /// Open sky over a floor; the gull's post is the middle of tile (10, 2).
    fn sky() -> Tilemap {
        let mut rows = vec![".".repeat(24); 9];
        rows[8] = format!("S{}", ".".repeat(23));
        rows.push("#".repeat(24));
        rows.push("#".repeat(24));
        Tilemap::parse(&rows.join("\n")).unwrap()
    }

    fn below_at(x: f32, y: f32) -> Aabb {
        Aabb::new(x, y, 14.0, 16.0)
    }

    #[test]
    fn a_seagull_hovers_in_its_tile_and_sweeps_without_leaving_its_post() {
        let m = sky();
        let mut g = Enemy::seagull(10, 2);
        let home = g.pos;
        assert_eq!(g.center().y, 2.0 * 16.0 + 8.0);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        for _ in 0..seagull::PERIOD * 2 {
            g.step(&m, FAR);
            assert_eq!(g.state, EnemyState::Patrol);
            assert!((g.pos.x - home.x).abs() <= seagull::SWEEP + 0.01);
            assert!((g.pos.y - home.y).abs() <= 1.01);
            lo = lo.min(g.pos.x);
            hi = hi.max(g.pos.x);
        }
        assert!(hi - lo > seagull::SWEEP, "it really sweeps: {lo}..{hi}");
    }

    #[test]
    fn it_ignores_a_player_above_it_or_far_to_the_side() {
        let m = sky();
        for player in [
            below_at(150.0, 0.0),
            below_at(400.0, 128.0),
            below_at(150.0, 30.0),
        ] {
            let mut g = Enemy::seagull(10, 2);
            for _ in 0..300 {
                g.step(&m, player);
                assert_eq!(g.state, EnemyState::Patrol, "{player:?}");
            }
        }
    }

    #[test]
    fn a_player_below_gets_a_screech_then_a_dive_then_it_goes_home() {
        let m = sky();
        let mut g = Enemy::seagull(10, 2);
        let home = g.pos;
        let player = below_at(150.0, 128.0);
        g.step(&m, player);
        assert!(matches!(g.state, EnemyState::Shake(_)), "{:?}", g.state);
        let at = g.pos;
        for _ in 0..seagull::TELL - 1 {
            g.step(&m, player);
            assert_eq!(g.pos, at, "it hangs still while it screeches");
        }
        g.step(&m, player);
        assert_eq!(g.state, EnemyState::Dropping);
        let mut guard = 0;
        while g.state == EnemyState::Dropping {
            g.step(&m, player);
            guard += 1;
            assert!(guard < 200, "the dive ends");
        }
        let target = Vec2::new(157.0, 136.0);
        let c = g.center();
        assert!(
            (c.x - target.x).abs() < 2.0 && (c.y - target.y).abs() < 2.0
                || g.aabb().bottom() >= 144.0 - 0.01,
            "it reached where the player was (or the floor): {c:?}"
        );
        assert!(matches!(g.state, EnemyState::Cooldown(_)));
        let mut guard = 0;
        while g.state != EnemyState::Patrol {
            g.step(&m, FAR);
            guard += 1;
            assert!(guard < 600, "it comes home");
        }
        assert_eq!(g.pos, home);
    }

    #[test]
    fn the_dive_is_a_straight_line_at_dive_speed() {
        let m = sky();
        let mut g = Enemy::seagull(10, 2);
        let player = below_at(150.0, 128.0);
        while g.state != EnemyState::Dropping {
            g.step(&m, player);
        }
        let mut prev = g.center();
        for _ in 0..5 {
            g.step(&m, player);
            let c = g.center();
            let d = ((c.x - prev.x).powi(2) + (c.y - prev.y).powi(2)).sqrt();
            assert!((d - seagull::DIVE_SPEED * DT).abs() < 0.05, "{d}");
            prev = c;
        }
    }

    #[test]
    fn a_stomped_gull_is_defeated_and_drops_out_of_the_sky() {
        let m = sky();
        let mut g = Enemy::seagull(10, 2);
        g.defeat();
        assert!(g.is_defeated());
        let y0 = g.pos.y;
        for _ in 0..60 {
            g.step(&m, FAR);
        }
        assert!(g.pos.y > y0 + 20.0, "it fell: {} -> {}", y0, g.pos.y);
        assert_eq!(g.aabb().bottom(), 9.0 * 16.0, "it lies on the floor");
    }

    #[test]
    fn a_seagull_is_a_burpin_that_dies_to_a_stomp() {
        assert_eq!(Enemy::seagull(1, 1).class(), EnemyClass::Burpin);
        assert_eq!(Enemy::seagull(1, 1).target().stance, Stance::Active);
    }

    #[test]
    fn identical_runs_stay_identical() {
        let m = sky();
        let (mut a, mut b) = (Enemy::seagull(10, 2), Enemy::seagull(10, 2));
        for t in 0..900u32 {
            let p = below_at(150.0 + (t % 90) as f32, 128.0);
            a.step(&m, p);
            b.step(&m, p);
        }
        assert_eq!(a, b);
    }

    #[test]
    fn a_crab_spawns_centered_on_the_floor_of_its_tile() {
        let e = Enemy::crab(2, 1);
        assert_eq!(e.pos, Vec2::new(33.0, 20.0));
        assert_eq!(e.aabb().bottom(), 32.0);
    }

    /// A player box at tile column `col` standing on row `row`'s floor.
    fn player_box(col: f32, row: i32) -> Aabb {
        Aabb::new(col * 16.0, (row + 1) as f32 * 16.0 - 16.0, 14.0, 16.0)
    }

    // ---- the Locks' creatures

    #[test]
    fn a_seal_rears_up_for_longer_than_a_rat_then_charges_faster() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::seal(2, 0);
        settle(&mut e, &m);
        let p = player_box(9.0, 0);
        e.step(&m, p);
        assert!(matches!(e.state, EnemyState::Windup(_)), "it saw you");
        let mut tell = 1;
        while matches!(e.state, EnemyState::Windup(_)) {
            e.step(&m, p);
            tell += 1;
        }
        assert_eq!(
            tell,
            seal::TELL + 1,
            "the whole rear-up is the stated length"
        );
        let x0 = e.pos.x;
        e.step(&m, p);
        assert!(matches!(e.state, EnemyState::Lunge(_)));
        assert!((e.pos.x - x0 - seal::CHARGE_SPEED / 60.0).abs() < 0.2);
        assert_eq!(e.class(), EnemyClass::Burpin);
        assert_eq!(EnemyKind::Seal.display_name(), "Locks Seal");
    }

    #[test]
    fn a_seal_stops_its_charge_at_the_edge_of_the_wall() {
        let m = map(&["S.........", "#####....."]);
        let mut e = Enemy::seal(2, 0);
        settle(&mut e, &m);
        let p = player_box(4.0, 0);
        for _ in 0..400 {
            e.step(&m, p);
            assert!(e.pos.y <= 16.0, "never off the ledge: {}", e.pos.y);
        }
    }

    #[test]
    fn a_barnacle_crab_never_moves_and_spits_a_long_bubble_after_its_slow_tell() {
        let m = map(&["S...............", "################"]);
        let mut e = Enemy::barnacle(4, 0);
        settle(&mut e, &m);
        let x0 = e.pos.x;
        for _ in 0..90 {
            e.step(&m, FAR);
        }
        assert_eq!(e.pos.x, x0, "rooted to its spot");
        let p = player_box(8.0, 0);
        let mut shot = None;
        let mut tell = 0;
        for k in 0..200 {
            if let Some(b) = e.step(&m, p) {
                shot = Some((k, b));
                break;
            }
            if matches!(e.state, EnemyState::Windup(_)) {
                tell += 1;
            }
        }
        let (_, bubble) = shot.expect("it spat");
        assert_eq!(tell, barnacle::WINDUP, "the whole tell");
        assert!(
            bubble.velocity().x > crab::BUBBLE_VEL.0,
            "a longer spit than the crab's"
        );
        assert!(matches!(e.state, EnemyState::Cooldown(c) if c == barnacle::COOLDOWN));
    }

    #[test]
    fn a_puffer_swells_then_sprays_exactly_three_bubbles_in_a_fan() {
        let m = map(&["S...............", "................"]);
        let mut e = Enemy::puffer(4, 0);
        let (home, p) = (e.pos, player_box(8.0, 0));
        // It hovers: nothing moves it while it waits for you.
        for _ in 0..60 {
            e.step(&m, FAR);
        }
        assert_eq!(e.pos, home);
        let mut bubbles = Vec::new();
        let mut swelled = 0;
        for _ in 0..(puffer::WINDUP + puffer::SPRAY + 10) {
            if matches!(e.state, EnemyState::Windup(_)) {
                swelled += 1;
            }
            if let Some(b) = e.step(&m, p) {
                bubbles.push(b);
            }
        }
        assert_eq!(swelled, puffer::WINDUP, "a full-length tell");
        assert_eq!(bubbles.len(), 3, "three bubbles");
        let mut vy: Vec<f32> = bubbles.iter().map(|b| b.velocity().y).collect();
        vy.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(vy, puffer::FAN.to_vec(), "a fan: up, level, down");
        assert!(bubbles.iter().all(|b| b.velocity().x > 0.0), "toward you");
        assert_eq!(e.pos, home, "still hovering");
    }

    #[test]
    fn the_new_creatures_die_to_a_stomp_like_any_burpin() {
        for mut e in [
            Enemy::seal(2, 0),
            Enemy::barnacle(2, 0),
            Enemy::puffer(2, 0),
        ] {
            assert_eq!(e.target().stance, Stance::Active);
            e.defeat();
            assert_eq!(e.target().stance, Stance::Out);
        }
    }

    #[test]
    fn a_rat_squeaks_for_the_whole_tell_before_it_charges() {
        let m = map(&["S..............", "###############"]);
        let mut e = Enemy::rat(10, 0);
        settle(&mut e, &m);
        let me = player_box(2.0, 0);
        let mut told = 0;
        let mut charged_after = None;
        for i in 0..200 {
            e.step(&m, me);
            match e.state {
                EnemyState::Windup(_) => told += 1,
                EnemyState::Lunge(_) => {
                    charged_after = Some(i);
                    break;
                }
                _ => {}
            }
        }
        assert_eq!(told, usize::from(rat::TELL), "ears up for the full tell");
        assert!(charged_after.is_some(), "then it charges");
    }

    #[test]
    fn a_rat_is_faster_than_anything_else_and_its_bursts_are_short() {
        // Tuning relationships, checked when the crate compiles.
        const _: () = {
            assert!(rat::CHARGE_SPEED > techbro::CHARGE_SPEED);
            assert!(rat::CHARGE_SPEED > junkie::LUNGE_SPEED);
            // A burst covers under four tiles...
            assert!(rat::CHARGE_SPEED * (rat::CHARGE as f32) / 60.0 < 64.0);
            // ...and the tell leaves at least a quarter of a second to react.
            assert!(rat::TELL >= 15);
        };
        // And it is a Burpin: a stomp defeats it.
        assert_eq!(Enemy::rat(0, 0).class(), EnemyClass::Burpin);
    }

    #[test]
    fn a_rat_stops_a_burst_at_a_ledge_and_never_falls() {
        let m = map(&["S....", "###.."]);
        let mut e = Enemy::rat(1, 0);
        e.facing = 1;
        settle(&mut e, &m);
        let me = player_box(4.0, 0);
        for _ in 0..600 {
            e.step(&m, me);
            assert!(!e.is_gone(&m), "fell off the ledge");
            assert!(e.aabb().x < 48.0 + rat::SIZE.0, "stays on the floor");
        }
    }

    #[test]
    fn a_rat_catches_its_breath_between_bursts_then_charges_again() {
        let m = map(&[&format!("S{}", ".".repeat(39)), &"#".repeat(40)]);
        let mut e = Enemy::rat(10, 0);
        settle(&mut e, &m);
        let me = player_box(2.0, 0);
        let mut bursts = 0;
        let mut was_lunging = false;
        for _ in 0..600 {
            e.step(&m, me);
            let lunging = matches!(e.state, EnemyState::Lunge(_));
            if lunging && !was_lunging {
                bursts += 1;
            }
            was_lunging = lunging;
        }
        assert!(bursts >= 3, "{bursts} bursts");
    }

    #[test]
    fn a_pack_of_three_hears_you_one_after_another() {
        let m = map(&[&format!("S{}", ".".repeat(39)), &"#".repeat(40)]);
        let mut pack = Enemy::rat_pack(6, 0);
        for r in &mut pack {
            settle(r, &m);
        }
        let xs: Vec<f32> = pack.iter().map(|r| r.pos.x).collect();
        assert!(xs[1] - xs[0] >= rat::PACK_GAP - 0.01 && xs[2] - xs[1] >= rat::PACK_GAP - 0.01);
        let me = player_box(1.0, 0);
        let mut first_lunge = [None; 3];
        for i in 0..200 {
            for (k, r) in pack.iter_mut().enumerate() {
                r.step(&m, me);
                if matches!(r.state, EnemyState::Lunge(_)) && first_lunge[k].is_none() {
                    first_lunge[k] = Some(i);
                }
            }
        }
        let t: Vec<i32> = first_lunge.iter().map(|f| f.expect("charged")).collect();
        assert!(t[0] < t[1] && t[1] < t[2], "staggered: {t:?}");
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

    // ---- throwers (barista and fishmonger)

    fn thrower_at(skin: EnemyKind) -> (Tilemap, Enemy) {
        let m = map(&FLAT);
        let mut e = match skin {
            EnemyKind::Barista => Enemy::barista(16, 0),
            EnemyKind::Sailor => Enemy::sailor(16, 0),
            _ => Enemy::fishmonger(16, 0),
        };
        settle(&mut e, &m);
        (m, e)
    }

    const BOTH: [EnemyKind; 3] = [EnemyKind::Barista, EnemyKind::Fishmonger, EnemyKind::Sailor];

    #[test]
    fn the_two_throwers_run_the_very_same_state_machine() {
        let (m, mut a) = thrower_at(EnemyKind::Barista);
        let (_, mut b) = thrower_at(EnemyKind::Fishmonger);
        let p = player_at(Vec2::new(a.center().x - 90.0, a.center().y));
        for i in 0..500 {
            let fa = a.step(&m, p);
            let fb = b.step(&m, p);
            assert_eq!(a.state, b.state, "diverged at step {i}");
            assert_eq!(
                fa.is_some(),
                fb.is_some(),
                "fired at different times at step {i}"
            );
        }
    }

    #[test]
    fn each_skin_lobs_its_own_thing() {
        for (skin, want) in [
            (EnemyKind::Barista, ProjKind::Latte),
            (EnemyKind::Fishmonger, ProjKind::Fish),
            (EnemyKind::Sailor, ProjKind::Anchor),
        ] {
            let (m, mut e) = thrower_at(skin);
            assert_eq!(e.thrown(), Some(want));
            let p = player_at(Vec2::new(e.center().x - 90.0, e.center().y));
            let shot = (0..100).find_map(|_| e.step(&m, p)).expect("throws");
            assert_eq!(shot.kind, want);
        }
        assert_eq!(Enemy::junkie(0, 0).thrown(), None);
    }

    #[test]
    fn an_anchor_arrives_sooner_than_a_latte_thrown_the_same_distance() {
        let flight = |skin: EnemyKind| {
            let (m, mut e) = thrower_at(skin);
            let p = player_at(Vec2::new(e.center().x - 120.0, e.center().y));
            let mut shot = (0..100).find_map(|_| e.step(&m, p)).expect("throws");
            let mut n = 0;
            while !shot.is_expired() && n < 400 {
                shot.step(&m);
                n += 1;
            }
            n
        };
        assert!(flight(EnemyKind::Sailor) < flight(EnemyKind::Barista));
    }

    #[test]
    fn the_sailor_is_a_pedestrian_you_bonk() {
        let mut s = Enemy::sailor(0, 0);
        assert_eq!(s.class(), EnemyClass::Pedestrian);
        assert!(s.bonk(0.0));
        assert!(s.is_bonked());
    }

    #[test]
    fn throwers_wait_half_a_second_then_rest_two_and_a_half() {
        for skin in BOTH {
            let (m, mut e) = thrower_at(skin);
            let p = player_at(Vec2::new(e.center().x - 90.0, e.center().y));
            let mut fired = Vec::new();
            for i in 0..500u64 {
                if e.step(&m, p).is_some() {
                    fired.push(i);
                }
            }
            let first = u64::from(thrower::WINDUP);
            let gap = u64::from(thrower::WINDUP + thrower::COOLDOWN + 1);
            assert_eq!(
                &fired[..3],
                &[first, first + gap, first + 2 * gap],
                "{skin:?}"
            );
        }
    }

    #[test]
    fn throwers_notice_you_within_ten_tiles() {
        for skin in BOTH {
            let (m, mut e) = thrower_at(skin);
            let c = e.center();
            e.step(&m, player_at(Vec2::new(c.x + 161.0, c.y)));
            assert_eq!(e.state, EnemyState::Patrol, "{skin:?} too far");
            e.step(&m, player_at(Vec2::new(c.x + 160.0, c.y)));
            assert!(
                matches!(e.state, EnemyState::Windup(_)),
                "{skin:?} in range"
            );
        }
    }

    #[test]
    fn a_throw_lands_where_the_player_was_when_the_windup_began() {
        let (m, mut e) = thrower_at(EnemyKind::Barista);
        let target = Vec2::new(e.center().x - 80.0, e.center().y + 2.0);
        e.step(&m, player_at(target));
        let elsewhere = player_at(Vec2::new(e.center().x - 20.0, e.center().y));
        let shot = (0..100)
            .find_map(|_| e.step(&m, elsewhere))
            .expect("throws");
        let open = Tilemap::parse(&open_sky(24, 33)).unwrap();
        let hand_x = e.center().x - 6.0;
        let steps = crate::projectiles::lob_steps(target.x - hand_x);
        let mut g = shot.clone();
        for _ in 0..steps {
            g.step(&open);
        }
        let c = Vec2::new(g.pos.x + 4.0, g.pos.y + 4.0);
        assert!(
            (c.x - target.x).abs() < 0.05 && (c.y - target.y).abs() < 0.05,
            "{c:?} vs {target:?}"
        );
    }

    #[test]
    fn both_throwers_are_pedestrians_who_get_bonked_not_killed() {
        for skin in BOTH {
            let (m, mut e) = thrower_at(skin);
            assert_eq!(e.class(), EnemyClass::Pedestrian);
            assert!(e.bonk(0.0));
            for _ in 0..usize::from(pedestrian::BONK + pedestrian::SHUFFLE) {
                e.step(&m, FAR);
            }
            assert!(e.is_gone(&m));
            assert!(!e.is_defeated(), "never squashed");
        }
    }

    // ---- tech-bro

    /// A 20-tile floor (x 16..304 usable), walls at both ends.
    fn bro_map() -> Tilemap {
        map(&[
            "#..................#",
            "#S.................#",
            "####################",
        ])
    }

    fn bro_at(col: i32) -> (Tilemap, Enemy) {
        let m = bro_map();
        let mut e = Enemy::techbro(col, 1);
        settle(&mut e, &m);
        (m, e)
    }

    #[test]
    fn a_tech_bro_waits_until_you_are_nearly_on_screen() {
        let (m, mut e) = bro_at(10);
        let c = e.center();
        for _ in 0..60 {
            e.step(&m, player_at(Vec2::new(c.x + 177.0, c.y)));
        }
        assert_eq!(e.state, EnemyState::Patrol, "idle, not moving");
        assert_eq!(e.pos.x, 10.0 * 16.0 + 1.0, "stays put");
        e.step(&m, player_at(Vec2::new(c.x + 176.0, c.y)));
        assert_eq!(e.state, EnemyState::Charge);
        assert_eq!(e.facing, 1, "charges toward the player");
        let (m, mut e) = bro_at(10);
        let c = e.center();
        e.step(&m, player_at(Vec2::new(c.x, c.y - 97.0)));
        assert_eq!(e.state, EnemyState::Patrol, "a floor too high");
    }

    #[test]
    fn a_swarm_is_three_tech_bros_who_roll_out_one_after_another() {
        let m = bro_map();
        let mut swarm = Enemy::tech_swarm(6, 1);
        for b in &mut swarm {
            settle(b, &m);
        }
        let xs: Vec<f32> = swarm.iter().map(|b| b.pos.x).collect();
        assert!(
            xs[1] - xs[0] >= techbro::SWARM_GAP - 0.01
                && xs[2] - xs[1] >= techbro::SWARM_GAP - 0.01
        );
        let p = player_at(Vec2::new(14.0 * 16.0, swarm[0].center().y));
        let mut started = [None; 3];
        for t in 0..120u16 {
            for (i, b) in swarm.iter_mut().enumerate() {
                b.step(&m, p);
                if started[i].is_none() && b.state == EnemyState::Charge {
                    started[i] = Some(t);
                }
            }
        }
        let s: Vec<u16> = started
            .iter()
            .map(|x| x.expect("everyone charges"))
            .collect();
        assert_eq!(s[1] - s[0], techbro::SWARM_STAGGER);
        assert_eq!(s[2] - s[1], techbro::SWARM_STAGGER);
        // A lone tech-bro is as before: he charges the moment he sees you.
        let (m2, mut lone) = bro_at(10);
        lone.step(
            &m2,
            player_at(Vec2::new(lone.center().x + 100.0, lone.center().y)),
        );
        assert_eq!(lone.state, EnemyState::Charge);
    }

    /// How many frames after spotting you a charger takes to start its dash, and how fast it
    /// goes: measured by running it.
    fn dash_of(mut e: Enemy) -> (u32, f32) {
        let m = bro_map();
        settle(&mut e, &m);
        let c = e.center();
        let p = player_at(Vec2::new(c.x + 60.0, c.y));
        for tell in 0..200u32 {
            let before = e.pos.x;
            e.step(&m, p);
            if (e.pos.x - before).abs() > 1.5 {
                return (tell, (e.pos.x - before).abs() * 60.0);
            }
        }
        panic!("never dashed");
    }

    #[test]
    fn a_marmot_whistles_long_and_dashes_short_and_a_goat_butts_fast() {
        let (marmot_tell, marmot_speed) = dash_of(Enemy::marmot(8, 1));
        let (goat_tell, goat_speed) = dash_of(Enemy::goat(8, 1));
        let (rat_tell, rat_speed) = dash_of(Enemy::rat(8, 1));
        assert!(
            marmot_tell > rat_tell,
            "a shy marmot gives a long warning: {marmot_tell} vs {rat_tell}"
        );
        assert!(marmot_speed < rat_speed, "and a gentle dash");
        assert!(
            goat_speed > rat_speed,
            "a goat is faster than a rat: {goat_speed}"
        );
        assert!(goat_tell > 24, "but still with a fair tell: {goat_tell}");
        assert_eq!(Enemy::marmot(1, 1).kind, EnemyKind::Rat);
        assert_eq!(Enemy::goat(1, 1).variant, Variant::Goat);
    }

    #[test]
    fn a_steam_vent_is_rooted_and_jets_steam_straight_up() {
        let m = bro_map();
        let mut v = Enemy::vent(8, 1);
        settle(&mut v, &m);
        let home = v.pos.x;
        let c = v.center();
        let near = player_at(Vec2::new(c.x + 20.0, c.y - 30.0));
        let far = player_at(Vec2::new(c.x + 120.0, c.y));
        // Far away: nothing happens.
        for _ in 0..30 {
            assert!(v.step(&m, far).is_none());
        }
        assert_eq!(v.state, EnemyState::Patrol);
        // Near: it opens, then jets straight up (no sideways velocity), and never moves.
        let mut jet = None;
        for _ in 0..120 {
            if let Some(p) = v.step(&m, near) {
                jet = Some(p);
                break;
            }
        }
        let jet = jet.expect("a jet of steam");
        assert_eq!(jet.kind, ProjKind::Bubble);
        assert_eq!(jet.velocity().x, 0.0);
        assert!(jet.velocity().y < -50.0);
        assert_eq!(v.pos.x, home, "rooted");
    }

    #[test]
    fn a_drone_whines_longer_than_a_crow_then_dives_fast() {
        let (tell, speed) = Variant::Drone.dive();
        assert_eq!((tell, speed), (drone::TELL, drone::DIVE_SPEED));
        assert!(
            tell > Variant::Crow.dive().0,
            "a fairer tell than the crow's"
        );
        let d = Enemy::drone(5, 0);
        assert_eq!(d.variant, Variant::Drone);
        assert_eq!(d.kind, EnemyKind::Seagull, "a flyer on the gull machine");
    }

    #[test]
    fn a_consultant_lobs_slides_and_everyone_else_unchanged() {
        let c = Enemy::consultant(5, 0);
        assert_eq!(c.kind, EnemyKind::Barista);
        assert_eq!(c.thrown(), Some(ProjKind::Slide));
        assert_eq!(Enemy::barista(5, 0).thrown(), Some(ProjKind::Latte));
    }

    #[test]
    fn he_charges_at_140_px_per_second_in_a_straight_line() {
        let (m, mut e) = bro_at(4);
        e.step(&m, player_at(Vec2::new(200.0, e.center().y)));
        assert_eq!(e.state, EnemyState::Charge);
        let (x0, y0) = (e.pos.x, e.pos.y);
        let far = player_at(Vec2::new(200.0, e.center().y));
        for _ in 0..30 {
            e.step(&m, far);
        }
        assert!((e.pos.x - x0 - 70.0).abs() < 0.01, "moved {}", e.pos.x - x0);
        assert_eq!(e.pos.y, y0, "straight line");
    }

    #[test]
    fn at_a_wall_he_skids_for_a_third_of_a_second_then_charges_back() {
        let (m, mut e) = bro_at(15);
        let p = player_at(Vec2::new(250.0, e.center().y));
        e.step(&m, p);
        // Run into the right wall (x = 304).
        let mut skid_started = None;
        for i in 0..100 {
            e.step(&m, p);
            assert!(e.aabb().right() <= 304.0 + 0.01, "never inside the wall");
            if matches!(e.state, EnemyState::Skid(_)) {
                skid_started = Some(i);
                break;
            }
        }
        assert!(skid_started.is_some());
        let at = e.pos.x;
        for _ in 0..usize::from(techbro::SKID) - 1 {
            e.step(&m, p);
            assert_eq!(e.pos.x, at, "stationary while skidding");
            assert!(matches!(e.state, EnemyState::Skid(_)));
        }
        e.step(&m, p);
        assert_eq!(e.state, EnemyState::Charge);
        assert_eq!(e.facing, -1, "now heading back");
        e.step(&m, p);
        assert!(e.pos.x < at, "moving away from the wall");
    }

    #[test]
    fn he_reverses_at_ledges_instead_of_riding_off() {
        // Floor ends at col 8; pit beyond.
        let m = map(&["S..............", "#########......"]);
        let mut e = Enemy::techbro(3, 0);
        settle(&mut e, &m);
        let p = player_at(Vec2::new(200.0, e.center().y));
        let mut reversals = 0;
        let mut last = e.facing;
        for _ in 0..900 {
            e.step(&m, p);
            assert!(!e.is_gone(&m), "fell off");
            assert!(e.aabb().x < 9.0 * 16.0 - 2.0, "x {}", e.pos.x);
            if e.facing != last {
                reversals += 1;
                last = e.facing;
            }
        }
        assert!(
            reversals >= 4,
            "kept patrolling back and forth: {reversals}"
        );
    }

    #[test]
    fn a_bonked_tech_bro_loses_his_scooter_and_shuffles_off() {
        let (m, mut e) = bro_at(10);
        e.step(&m, player_at(Vec2::new(250.0, e.center().y)));
        assert!(e.bonk(e.center().x - 10.0));
        let scooter = e.bonk_debris().expect("a scooter");
        assert_eq!(scooter.kind, ProjKind::Scooter);
        assert_eq!(scooter.effect(), crate::projectiles::Effect::None);
        assert!(Enemy::junkie(1, 0).bonk_debris().is_none());
        for _ in 0..usize::from(pedestrian::BONK + pedestrian::SHUFFLE) {
            e.step(&m, FAR);
        }
        assert!(e.is_gone(&m));
        assert_eq!(e.class(), EnemyClass::Pedestrian);
    }

    // ---- junkie

    fn junkie_world() -> (Tilemap, Enemy) {
        let m = map(&[
            "S...............................",
            "################################",
        ]);
        let mut e = Enemy::junkie(16, 0);
        settle(&mut e, &m);
        e.clock = 0;
        (m, e)
    }

    #[test]
    fn junkie_cycle_has_the_exact_gdd_timings() {
        let (m, mut e) = junkie_world();
        let player = Aabb::new(0.0, 0.0, 14.0, 16.0);
        let mut seen: Vec<(&str, usize)> = Vec::new();
        let mut last = "";
        for _ in 0..(180 + 180 + 30 + 36 + 5) {
            e.step(&m, player);
            let name = match e.state {
                EnemyState::Patrol => "patrol",
                EnemyState::Nod(_) => "nod",
                EnemyState::Wake(_) => "wake",
                EnemyState::Lunge(_) => "lunge",
                other => panic!("unexpected {other:?}"),
            };
            if name == last {
                seen.last_mut().unwrap().1 += 1;
            } else {
                seen.push((name, 1));
                last = name;
            }
        }
        // The state is recorded *after* each step, so each stretch is one step
        // shorter than its duration, except the one the next state begins in.
        assert_eq!(seen[0].0, "patrol");
        assert_eq!(seen[1].0, "nod");
        assert_eq!(seen[2].0, "wake");
        assert_eq!(seen[3].0, "lunge");
        assert_eq!(seen[4].0, "patrol");
        assert_eq!(seen[0].1, usize::from(junkie::PATROL) - 1);
        assert_eq!(seen[1].1, usize::from(junkie::NOD));
        assert_eq!(seen[2].1, usize::from(junkie::WAKE));
        assert_eq!(seen[3].1, usize::from(junkie::LUNGE));
    }

    #[test]
    fn stances_follow_the_state() {
        let (_, mut e) = junkie_world();
        let stance = |e: &Enemy| e.target().stance;
        assert_eq!(stance(&e), Stance::Active, "patrol hurts");
        e.state = EnemyState::Nod(10);
        assert_eq!(stance(&e), Stance::Harmless, "nodding is harmless");
        e.state = EnemyState::Wake(10);
        assert_eq!(stance(&e), Stance::Harmless, "the jolt is only a warning");
        e.state = EnemyState::Lunge(10);
        assert_eq!(stance(&e), Stance::Active, "lunge hurts");
        e.state = EnemyState::Bonked(10);
        assert_eq!(stance(&e), Stance::Out);
        e.state = EnemyState::Shuffle(10);
        assert_eq!(stance(&e), Stance::Out);
        assert_eq!(e.class(), EnemyClass::Pedestrian);
    }

    /// The length of each stretch of a Sleepy's cycle, in steps, as (patrol, nod, wake, lunge).
    fn sleepy_cycle(variant: Variant) -> (usize, usize, usize, usize) {
        let (m, _) = junkie_world();
        let mut e = Enemy::sleepy(16, 0, variant);
        settle(&mut e, &m);
        e.clock = 0;
        let player = Aabb::new(0.0, 0.0, 14.0, 16.0);
        let t = variant.sleepy_timing();
        let total = usize::from(t.patrol) + usize::from(t.nod) + 100;
        let mut runs: Vec<(&str, usize)> = Vec::new();
        for _ in 0..total {
            e.step(&m, player);
            let name = match e.state {
                EnemyState::Patrol => "patrol",
                EnemyState::Nod(_) => "nod",
                EnemyState::Wake(_) => "wake",
                EnemyState::Lunge(_) => "lunge",
                other => panic!("unexpected {other:?}"),
            };
            match runs.last_mut() {
                Some((n, c)) if *n == name => *c += 1,
                _ => runs.push((name, 1)),
            }
        }
        assert_eq!(
            runs.iter().take(4).map(|r| r.0).collect::<Vec<_>>(),
            ["patrol", "nod", "wake", "lunge"]
        );
        // As in the standard cycle, the patrol is recorded one step short.
        (runs[0].1 + 1, runs[1].1, runs[2].1, runs[3].1)
    }

    #[test]
    fn each_sleepy_variant_runs_its_own_cycle() {
        for v in [
            Variant::Standard,
            Variant::Jogger,
            Variant::Caffeinated,
            Variant::Pajama,
        ] {
            let t = v.sleepy_timing();
            assert_eq!(
                sleepy_cycle(v),
                (
                    usize::from(t.patrol),
                    usize::from(t.nod),
                    usize::from(t.wake),
                    usize::from(t.lunge)
                ),
                "{v:?}"
            );
        }
    }

    #[test]
    fn the_variants_differ_in_the_ways_their_names_promise() {
        let std = Variant::Standard.sleepy_timing();
        let (jog, caf, paj) = (
            Variant::Jogger.sleepy_timing(),
            Variant::Caffeinated.sleepy_timing(),
            Variant::Pajama.sleepy_timing(),
        );
        assert!(
            jog.patrol_speed > 2.0 * std.patrol_speed,
            "the jogger is quick"
        );
        assert!(jog.nod < std.nod, "and barely stops");
        assert!(
            caf.nod < std.nod / 4 && caf.wake < std.wake,
            "the caffeinated barely sleeps"
        );
        assert!(caf.lunge_speed > std.lunge_speed, "and lunges hard");
        assert!(paj.nod > 2 * std.nod, "pajamas nap for a long time");
        assert!(paj.patrol_speed < std.patrol_speed, "and shuffle slowly");
    }

    #[test]
    fn a_pajama_sleepy_is_a_platform_for_much_longer() {
        let m = map(&[
            "S...............................",
            "################################",
        ]);
        let mut e = Enemy::sleepy(16, 0, Variant::Pajama);
        settle(&mut e, &m);
        e.state = EnemyState::Nod(Variant::Pajama.sleepy_timing().nod);
        let far = Aabb::new(0.0, 0.0, 14.0, 16.0);
        for _ in 0..300 {
            e.step(&m, far);
        }
        assert!(
            matches!(e.state, EnemyState::Nod(_)),
            "still napping after five seconds"
        );
        let mut std = Enemy::junkie(16, 0);
        settle(&mut std, &m);
        std.state = EnemyState::Nod(junkie::NOD);
        for _ in 0..300 {
            std.step(&m, far);
        }
        assert!(
            !matches!(std.state, EnemyState::Nod(_)),
            "a standard Sleepy is up by then"
        );
    }

    #[test]
    fn a_crow_screeches_sooner_and_dives_faster_than_a_seagull() {
        let (tell, speed) = Variant::Crow.dive();
        assert!(tell < seagull::TELL && speed > seagull::DIVE_SPEED);
        assert_eq!(
            Variant::Standard.dive(),
            (seagull::TELL, seagull::DIVE_SPEED)
        );
        let c = Enemy::crow(5, 0);
        assert_eq!(c.kind, EnemyKind::Seagull);
        assert_eq!(c.variant, Variant::Crow);
        assert_eq!(Enemy::seagull(5, 0).variant, Variant::Standard);
    }

    #[test]
    fn only_a_sleeping_junkie_is_a_platform() {
        let (_, mut e) = junkie_world();
        assert!(!e.is_platform());
        e.state = EnemyState::Nod(5);
        assert!(e.is_platform());
        e.state = EnemyState::Wake(5);
        assert!(e.is_platform());
        e.state = EnemyState::Lunge(5);
        assert!(!e.is_platform());
    }

    #[test]
    fn junkie_shambles_slowly() {
        let (m, mut e) = junkie_world();
        e.facing = 1;
        let x0 = e.pos.x;
        for _ in 0..60 {
            e.step(&m, FAR);
        }
        assert!((e.pos.x - x0 - 30.0).abs() < 0.01);
    }

    #[test]
    fn the_jolt_faces_the_player_and_the_lunge_covers_72_pixels() {
        let (m, mut e) = junkie_world();
        e.facing = -1;
        e.state = EnemyState::Nod(1);
        let right = Aabb::new(e.pos.x + 100.0, e.pos.y, 14.0, 16.0);
        e.step(&m, right);
        assert_eq!(e.state, EnemyState::Wake(junkie::WAKE));
        assert_eq!(e.facing, 1, "turned toward the player");
        e.state = EnemyState::Lunge(junkie::LUNGE);
        let x0 = e.pos.x;
        for _ in 0..junkie::LUNGE {
            e.step(&m, right);
        }
        assert!(
            (e.pos.x - x0 - 72.0).abs() < 0.01,
            "lunged {}",
            e.pos.x - x0
        );
        assert_eq!(e.state, EnemyState::Patrol);
    }

    #[test]
    fn a_lunge_stops_at_a_wall() {
        let m = map(&["S....#", "######"]);
        let mut e = Enemy::junkie(2, 0);
        settle(&mut e, &m);
        e.facing = 1;
        e.state = EnemyState::Lunge(junkie::LUNGE);
        for _ in 0..junkie::LUNGE {
            e.step(&m, FAR);
            assert!(e.aabb().right() <= 80.0 + 0.01);
        }
        assert_eq!(e.state, EnemyState::Patrol, "gave up at the wall");
    }

    #[test]
    fn bonk_shows_stars_then_shuffles_away_and_is_gone_on_schedule() {
        let (m, mut e) = junkie_world();
        let c = e.center();
        assert!(e.bonk(c.x - 20.0), "bonked from the left");
        assert_eq!(e.state, EnemyState::Bonked(pedestrian::BONK));
        assert_eq!(e.facing, 1, "shuffles away from the player");
        assert!(e.is_bonked());
        assert!(!e.bonk(c.x), "cannot be bonked twice");
        let x0 = e.pos.x;
        let total = usize::from(pedestrian::BONK + pedestrian::SHUFFLE);
        for i in 0..total {
            assert!(!e.is_gone(&m), "still around at step {i}");
            e.step(&m, FAR);
            if i < usize::from(pedestrian::BONK) - 1 {
                assert_eq!(e.pos.x, x0, "stands still under the stars");
            }
        }
        assert!(e.is_gone(&m));
        assert!(e.pos.x > x0 + 50.0, "walked away");
    }

    #[test]
    fn only_pedestrians_can_be_bonked() {
        let m = map(&["S...............", "################"]);
        let mut crab = Enemy::crab(8, 0);
        settle(&mut crab, &m);
        assert!(!crab.bonk(0.0));
        assert_eq!(crab.state, EnemyState::Patrol);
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
