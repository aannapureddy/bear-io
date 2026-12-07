//! The levels of the game: which exist, what they are called, what they look like.
//!
//! Pure data. The frontend asks a [`LevelId`] for its map text and theme; the simulation
//! only ever sees the parsed [`crate::Tilemap`].

/// The art set a level is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    /// Pike Place Market: cobbles, awnings, night rain.
    Market,
    /// The waterfront: planks, pilings, fog and ferries.
    Docks,
    /// Pioneer Square: brick streets above, the old city below.
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LevelId {
    Market,
    Docks,
    Square,
}

impl LevelId {
    pub const ALL: [LevelId; 3] = [LevelId::Market, LevelId::Docks, LevelId::Square];

    /// 1, 2 or 3.
    pub fn number(self) -> u8 {
        match self {
            LevelId::Market => 1,
            LevelId::Docks => 2,
            LevelId::Square => 3,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LevelId::Market => "Pike Place Market",
            LevelId::Docks => "The Docks",
            LevelId::Square => "Pioneer Square",
        }
    }

    /// One line shown on the title card.
    pub fn tagline(self) -> &'static str {
        match self {
            LevelId::Market => "Fresh fish, fresh burps.",
            LevelId::Docks => "Ferries, fog and a very large clam.",
            LevelId::Square => "The city on top. The city underneath. The rats.",
        }
    }

    pub fn theme(self) -> Theme {
        match self {
            LevelId::Market => Theme::Market,
            LevelId::Docks => Theme::Docks,
            LevelId::Square => Theme::Square,
        }
    }

    /// The level's ASCII map (see [`crate::level`] for the legend).
    pub fn source(self) -> &'static str {
        match self {
            LevelId::Market => include_str!("../../../assets/levels/level1.txt"),
            LevelId::Docks => include_str!("../../../assets/levels/level2.txt"),
            LevelId::Square => include_str!("../../../assets/levels/level3.txt"),
        }
    }

    /// The level after this one, if any.
    pub fn next(self) -> Option<LevelId> {
        match self {
            LevelId::Market => Some(LevelId::Docks),
            LevelId::Docks => Some(LevelId::Square),
            LevelId::Square => None,
        }
    }

    /// Selection order wraps: Square -> Market.
    pub fn cycle_next(self) -> LevelId {
        self.next().unwrap_or(LevelId::Market)
    }

    pub fn cycle_prev(self) -> LevelId {
        match self {
            LevelId::Market => LevelId::Square,
            LevelId::Docks => LevelId::Market,
            LevelId::Square => LevelId::Docks,
        }
    }

    /// Key used in the save file.
    pub fn key(self) -> &'static str {
        match self {
            LevelId::Market => "1",
            LevelId::Docks => "2",
            LevelId::Square => "3",
        }
    }

    pub fn from_key(s: &str) -> Option<LevelId> {
        LevelId::ALL.into_iter().find(|l| l.key() == s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::SpawnKind, Tilemap};

    #[test]
    fn every_level_parses_and_has_one_spawn_one_door_and_one_boss() {
        for id in LevelId::ALL {
            let map = Tilemap::parse(id.source()).unwrap_or_else(|e| panic!("{id:?}: {e}"));
            let count = |k: SpawnKind| map.spawns().iter().filter(|s| s.kind == k).count();
            assert_eq!(count(SpawnKind::Player), 1, "{id:?} spawn");
            assert_eq!(count(SpawnKind::BossDoor), 1, "{id:?} door");
            assert_eq!(count(SpawnKind::Boss), 1, "{id:?} boss");
            assert!(
                count(SpawnKind::Checkpoint) >= 1,
                "{id:?} needs a checkpoint"
            );
        }
    }

    #[test]
    fn levels_chain_in_order_and_the_last_has_no_next() {
        assert_eq!(LevelId::Market.next(), Some(LevelId::Docks));
        assert_eq!(LevelId::Docks.next(), Some(LevelId::Square));
        assert_eq!(LevelId::Square.next(), None);
        let numbers: Vec<u8> = LevelId::ALL.iter().map(|l| l.number()).collect();
        assert_eq!(numbers, [1, 2, 3]);
    }

    #[test]
    fn selection_wraps_both_ways() {
        let mut l = LevelId::Market;
        for _ in 0..3 {
            l = l.cycle_next();
        }
        assert_eq!(l, LevelId::Market);
        assert_eq!(LevelId::Market.cycle_prev(), LevelId::Square);
        assert_eq!(LevelId::Square.cycle_prev().cycle_next(), LevelId::Square);
    }

    #[test]
    fn save_keys_round_trip_and_names_are_distinct() {
        for id in LevelId::ALL {
            assert_eq!(LevelId::from_key(id.key()), Some(id));
        }
        assert_eq!(LevelId::from_key("9"), None);
        let names: std::collections::HashSet<_> = LevelId::ALL.iter().map(|l| l.name()).collect();
        assert_eq!(names.len(), 3);
    }
}
