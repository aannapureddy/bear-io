//! Things that happened during a step. The renderer and audio consume these;
//! the simulation never calls them.

/// Who made a sound that depends on the maker: a burp, or the tell before one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Enemy(crate::EnemyKind),
    Boss,
}

/// A gameplay event emitted by [`crate::World::step`].
///
/// Variants are added as the systems that raise them land; the set below is the
/// list agreed in the GDD (section 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Jump,
    Stomp,
    /// An enemy was defeated (stomp, binky touch or ability).
    Defeat,
    /// A coffee bean was collected.
    Bean,
    /// The hero used their X ability (`powered` after a Milk Bottle).
    Ability {
        hero: crate::Hero,
        powered: bool,
    },
    /// A web stuck to the player (slowed).
    Webbed,
    /// Something burped (or threw) at you.
    Burp(Source),
    /// The warning before an attack: a windup, a spider's shake, a jolt awake.
    Tell(Source),
    /// The Geoduck's spouts burst through the deck.
    Spout,
    /// The Rat King looses its scurriers along the floor.
    Scurry,
    /// The Rat King roars as the door shuts behind you.
    Roar,
    Bonk,
    /// A power-up was collected (which one, for its sound).
    PowerUp(crate::ItemKind),
    Hurt,
    /// A crate was bumped open and released its item.
    CrateOpened,
    /// A powered Coffee Dash (or a ground-pound) smashed a fragile crate.
    CrateBroken,
    /// A ground-pound hit the floor.
    Pound,
    /// A standing desk sprang the player up.
    Spring,
    /// A Golden Bean was found.
    Find,
    /// An Umbrella opened (a glide began).
    Glide,
    /// Went into or out of the water.
    Splash,
    /// A swimming stroke.
    Stroke,
    /// Baby Binky invincibility ran out.
    BinkyEnded,
    /// The player died (pit, fall, or a hit while Small).
    Died,
    /// The player is back at the last checkpoint.
    Respawn,
    /// A head stomp landed on the boss during its slump.
    BossHit,
    /// The boss entered phase 2 or 3.
    BossPhase(u8),
    /// The boss took its last hit.
    BossDefeated,
    /// The fight is won (the boss has floated away).
    Won,
    /// A checkpoint flag was touched for the first time.
    Checkpoint,
    /// The player crossed the boss door and the arena closed behind them.
    DoorClosed,
    /// Wave `n` (1-based) of an arena finale began.
    WaveStart(u8),
    /// Wave `n` was cleared.
    WaveClear(u8),
}

/// Events from one step, in the order they occurred.
pub type Events = Vec<Event>;
