//! Badges: a few Seattle-flavoured marks for playing a level well. They are global (earned
//! in any level, kept forever) and awarded when a level is won.

use crate::RunStats;

/// One badge. Its bit in the save is its position in [`Badge::ALL`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Badge {
    /// Beat a boss without being hit in the arena.
    FlawlessBurper,
    /// Reached the boss's door without being hit or falling, all the way from the start.
    CleanCommute,
    /// Won a level without bonking a single pedestrian.
    GentleNeighbour,
}

impl Badge {
    pub const ALL: [Badge; 3] = [
        Badge::FlawlessBurper,
        Badge::CleanCommute,
        Badge::GentleNeighbour,
    ];

    pub fn bit(self) -> u8 {
        1 << Badge::ALL.iter().position(|b| *b == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        match self {
            Badge::FlawlessBurper => "Flawless Burper",
            Badge::CleanCommute => "Clean Commute",
            Badge::GentleNeighbour => "Gentle Neighbour",
        }
    }

    /// What it takes, in a line.
    pub fn how(self) -> &'static str {
        match self {
            Badge::FlawlessBurper => "Beat the boss without taking a hit",
            Badge::CleanCommute => "Reach the boss without a hit or a fall",
            Badge::GentleNeighbour => "Win without bonking anyone",
        }
    }
}

/// Mask of every badge bit that exists.
pub const ALL_BITS: u8 = 0b111;

/// The badge bits a won run earned.
pub fn earned(s: &RunStats) -> u8 {
    let mut bits = 0;
    if s.hits_in_boss == 0 && s.deaths_in_boss == 0 {
        bits |= Badge::FlawlessBurper.bit();
    }
    if s.hits_before_boss == 0 && s.deaths_before_boss == 0 {
        bits |= Badge::CleanCommute.bit();
    }
    if s.bonks == 0 {
        bits |= Badge::GentleNeighbour.bit();
    }
    bits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean() -> RunStats {
        RunStats {
            frames: 5000,
            beans: 10,
            bonks: 0,
            deaths: 0,
            finds: 0,
            finds_total: 0,
            hits_before_boss: 0,
            hits_in_boss: 0,
            deaths_before_boss: 0,
            deaths_in_boss: 0,
        }
    }

    #[test]
    fn every_badge_has_a_distinct_bit_inside_the_mask() {
        let mut all = 0u8;
        for b in Badge::ALL {
            assert_eq!(all & b.bit(), 0, "{b:?} overlaps");
            all |= b.bit();
            assert!(!b.name().is_empty() && !b.how().is_empty());
        }
        assert_eq!(all, ALL_BITS);
    }

    #[test]
    fn a_spotless_run_earns_every_badge() {
        assert_eq!(earned(&clean()), ALL_BITS);
    }

    #[test]
    fn each_rule_fails_on_its_own_fault() {
        let mut s = clean();
        s.hits_in_boss = 1;
        assert_eq!(earned(&s), ALL_BITS & !Badge::FlawlessBurper.bit());
        let mut s = clean();
        s.deaths_in_boss = 1;
        assert_eq!(earned(&s), ALL_BITS & !Badge::FlawlessBurper.bit());
        let mut s = clean();
        s.hits_before_boss = 2;
        assert_eq!(earned(&s), ALL_BITS & !Badge::CleanCommute.bit());
        let mut s = clean();
        s.deaths_before_boss = 1;
        assert_eq!(earned(&s), ALL_BITS & !Badge::CleanCommute.bit());
        let mut s = clean();
        s.bonks = 1;
        assert_eq!(earned(&s), ALL_BITS & !Badge::GentleNeighbour.bit());
    }
}
