//! Recorded runs: what the bot found, played back through the real simulation.
//!
//! The bot ([`crate::playthrough`], tests only) searches for a no-hit line through a level by
//! trying short blocks of held keys. A finished line is just a list of those blocks, one byte
//! each, so it is stored next to the level (`assets/demos/<level>_<hero>.bin`) and embedded in
//! the game. "Watch the bot" feeds the blocks to a fresh [`World`](crate::World) by tick.
//!
//! The world is deterministic, so a demo only stays valid while the level and the physics stay
//! as they were when it was recorded. A test replays every embedded demo and fails when one
//! has gone stale; `make demos` records them again.

use crate::{Hero, Input, LevelId};

/// Frames of held input per recorded block.
pub const BLOCK: u64 = 8;

/// The moves the bot may choose from, each held for one block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Move {
    Wait,
    Right,
    RightJump,
    Jump,
    Left,
    LeftJump,
    /// Press X on the first frame, then stand still.
    Ability,
    /// Press X on the first frame, then run right.
    RightAbility,
    /// Press X, then run right and jump.
    JumpAbility,
    /// Crouch in place.
    Duck,
    /// Crouch and creep right.
    RightDuck,
    /// Ground-pound: S held, with a fresh Space press after the first frame.
    Pound,
}

pub const MOVES: [Move; 12] = [
    Move::Wait,
    Move::Right,
    Move::RightJump,
    Move::Jump,
    Move::Left,
    Move::LeftJump,
    Move::Ability,
    Move::RightAbility,
    Move::JumpAbility,
    Move::Duck,
    Move::RightDuck,
    Move::Pound,
];

/// How many of [`MOVES`] the original bot used. Recorded demos only use these, and the search
/// keeps to them unless a proof asks for the rest, so its results and speed stay as they were.
pub const CORE_MOVES: usize = 9;

impl Move {
    /// The input held on frame `frame` (0 to `BLOCK - 1`) of this move's block.
    pub fn input(self, frame: usize) -> Input {
        let mut i = Input::default();
        match self {
            Move::Wait => {}
            Move::Right => i.right = true,
            Move::RightJump => {
                i.right = true;
                i.jump = true;
            }
            Move::Jump => i.jump = true,
            Move::Left => i.left = true,
            Move::LeftJump => {
                i.left = true;
                i.jump = true;
            }
            Move::Ability => i.x = frame == 0,
            Move::RightAbility => {
                i.right = true;
                i.x = frame == 0;
            }
            Move::JumpAbility => {
                i.right = true;
                i.jump = true;
                i.x = frame == 0;
            }
            Move::Duck => i.down = true,
            Move::RightDuck => {
                i.right = true;
                i.down = true;
            }
            Move::Pound => {
                i.down = true;
                // Space comes down after the first frame so it is a fresh press.
                i.jump = frame >= 1;
            }
        }
        i
    }

    fn byte(self) -> u8 {
        MOVES.iter().position(|&m| m == self).expect("a known move") as u8
    }
}

/// File format version, the first byte of a stored demo.
const VERSION: u8 = 1;

/// A recorded run: one move per block, starting from a fresh world at tick 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demo {
    moves: Vec<Move>,
}

impl Demo {
    pub fn new(moves: Vec<Move>) -> Self {
        Self { moves }
    }

    /// Read a stored demo; `None` for an empty (not yet recorded) or unknown file.
    pub fn parse(bytes: &[u8]) -> Option<Demo> {
        let (&version, rest) = bytes.split_first()?;
        if version != VERSION || rest.is_empty() {
            return None;
        }
        let moves: Option<Vec<Move>> = rest
            .iter()
            .map(|&b| MOVES.get(b as usize).copied())
            .collect();
        Some(Demo { moves: moves? })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = vec![VERSION];
        out.extend(self.moves.iter().map(|m| m.byte()));
        out
    }

    /// The input to feed the world at simulation tick `tick`. Past the end: no keys.
    pub fn input_at(&self, tick: u64) -> Input {
        self.moves
            .get((tick / BLOCK) as usize)
            .map(|m| m.input((tick % BLOCK) as usize))
            .unwrap_or_default()
    }

    /// Length in simulation steps.
    pub fn frames(&self) -> u64 {
        self.moves.len() as u64 * BLOCK
    }

    /// How many simulation steps the recording lasts.
    pub fn ticks(&self) -> u64 {
        self.moves.len() as u64 * BLOCK
    }

    /// Has the recording run out at `tick`?
    pub fn is_over(&self, tick: u64) -> bool {
        tick >= self.frames()
    }
}

/// File stem of a stored demo: `market_murpin`.
pub fn stem(level: LevelId, hero: Hero) -> String {
    format!("{}_{}", level.slug(), hero.name().to_lowercase())
}

macro_rules! demos {
    ($($level:ident / $hero:ident => $file:literal),* $(,)?) => {
        /// The recorded run for `hero` on `level`, if there is one.
        pub fn demo_for(level: LevelId, hero: Hero) -> Option<Demo> {
            let bytes: &[u8] = match (level, hero) {
                $((LevelId::$level, Hero::$hero) => {
                    include_bytes!(concat!("../../../assets/demos/", $file, ".bin"))
                })*
                #[allow(unreachable_patterns)]
                _ => return None,
            };
            Demo::parse(bytes)
        }
    };
}

demos! {
    Market / Murpin => "market_murpin",
    Market / Spawn => "market_spawn",
    Market / Bear => "market_bear",
    Docks / Murpin => "docks_murpin",
    Docks / Spawn => "docks_spawn",
    Docks / Bear => "docks_bear",
    Square / Murpin => "square_murpin",
    Square / Spawn => "square_spawn",
    Square / Bear => "square_bear",
    Hill / Murpin => "hill_murpin",
    Hill / Spawn => "hill_spawn",
    Hill / Bear => "hill_bear",
    Locks / Murpin => "locks_murpin",
    Locks / Spawn => "locks_spawn",
    Locks / Bear => "locks_bear",
    Bellevue / Murpin => "bellevue_murpin",
    Bellevue / Spawn => "bellevue_spawn",
    Bellevue / Bear => "bellevue_bear",
    Rainier / Murpin => "rainier_murpin",
    Rainier / Spawn => "rainier_spawn",
    Rainier / Bear => "rainier_bear",
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Event, Tilemap, World};

    #[test]
    fn a_demo_round_trips_and_feeds_inputs_by_tick() {
        let d = Demo::new(vec![Move::Right, Move::RightAbility, Move::Wait]);
        assert_eq!(Demo::parse(&d.to_bytes()), Some(d.clone()));
        assert_eq!(d.frames(), 3 * BLOCK);
        assert!(d.input_at(0).right && !d.input_at(0).x);
        // The ability is pressed on the first frame of its block only.
        assert!(d.input_at(BLOCK).x && !d.input_at(BLOCK + 1).x);
        assert_eq!(d.input_at(2 * BLOCK + 3), Input::default());
        assert_eq!(d.input_at(99 * BLOCK), Input::default());
        assert!(!d.is_over(d.frames() - 1) && d.is_over(d.frames()));
    }

    #[test]
    fn empty_or_unknown_files_are_not_demos() {
        assert_eq!(Demo::parse(&[]), None);
        assert_eq!(Demo::parse(&[VERSION]), None);
        assert_eq!(Demo::parse(&[9, 1, 2]), None);
        assert_eq!(Demo::parse(&[VERSION, 200]), None);
    }

    /// The recordings are the bot's no-hit runs: replay each from a fresh world, as the game
    /// does, and require a win without a single hit. A level or physics change that breaks
    /// one fails here: `make demos` records them again.
    #[test]
    fn every_recorded_demo_still_wins_without_a_hit() {
        for level in [
            LevelId::Market,
            LevelId::Docks,
            LevelId::Square,
            LevelId::Hill,
            LevelId::Locks,
            LevelId::Bellevue,
            LevelId::Rainier,
        ] {
            for hero in Hero::ALL {
                let demo = demo_for(level, hero).unwrap_or_else(|| {
                    panic!("no demo for {level:?} / {hero:?}: run `make demos`")
                });
                let map = Tilemap::parse(level.source()).unwrap();
                let mut w = World::new(map, hero);
                while !w.is_won() {
                    assert!(
                        !demo.is_over(w.tick()),
                        "{level:?} / {hero:?}: the demo ends before the win (stale? `make demos`)"
                    );
                    let events = w.step(&demo.input_at(w.tick()));
                    assert!(
                        !events.contains(&Event::Hurt) && !events.contains(&Event::Died),
                        "{level:?} / {hero:?}: hit at tick {} (stale? `make demos`)",
                        w.tick()
                    );
                }
            }
        }
    }
}
