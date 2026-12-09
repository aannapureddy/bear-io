//! Medals: bronze, silver and gold for beans and for time, per level.
//!
//! A medal is a bit in the save (`bean` bits 0 to 2, `time` bits 3 to 5) and is never lost.
//! Targets come from the level itself so they need no hand tuning per level: beans are a share
//! of the coffee beans lying in the map, and time is a multiple of the bot's recorded run
//! (the "par"). The multiples are the human factor; see TUNING.md.

use crate::{demo_for, Hero, LevelId, SpawnKind, Tilemap};

/// Bean bits: a medal each for this share of the level's beans.
pub const BEAN_SHARES: [f32; 3] = [0.30, 0.60, 0.90];
/// Time bits: finish within this multiple of the par time. Gold is a fast run, bronze a
/// first-time clear.
pub const TIME_FACTORS: [f32; 3] = [3.6, 2.4, 1.6];
/// Frames per tile column a level takes the bot when there is no recording to measure (the
/// shipped levels come out around 10 to 12).
pub const FALLBACK_FRAMES_PER_COLUMN: u64 = 11;

/// Which medal: bronze, silver or gold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metal {
    Bronze,
    Silver,
    Gold,
}

impl Metal {
    pub const ALL: [Metal; 3] = [Metal::Bronze, Metal::Silver, Metal::Gold];

    pub fn name(self) -> &'static str {
        match self {
            Metal::Bronze => "Bronze",
            Metal::Silver => "Silver",
            Metal::Gold => "Gold",
        }
    }
}

/// The numbers a run is measured against for one level.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Targets {
    /// Beans needed for bronze, silver, gold (zero everywhere when the level has none lying
    /// about, in which case there are no bean medals).
    pub beans: [u32; 3],
    /// Frames allowed for bronze, silver, gold.
    pub frames: [u64; 3],
    /// The bot's time (the par), in frames.
    pub par: u64,
}

/// The bot's fastest recording for `level`, or an estimate from its length.
pub fn par_frames(level: LevelId) -> u64 {
    Hero::ALL
        .iter()
        .filter_map(|&h| demo_for(level, h))
        .map(|d| d.frames())
        .min()
        .unwrap_or_else(|| {
            let map = Tilemap::parse(level.source()).expect("a shipped level parses");
            map.width() as u64 * FALLBACK_FRAMES_PER_COLUMN
        })
}

/// Coffee beans lying in the level.
pub fn beans_in_level(level: LevelId) -> u32 {
    let map = Tilemap::parse(level.source()).expect("a shipped level parses");
    map.spawns()
        .iter()
        .filter(|s| s.kind == SpawnKind::Bean)
        .count() as u32
}

/// The targets for `level`.
pub fn targets(level: LevelId) -> Targets {
    let total = beans_in_level(level);
    let par = par_frames(level);
    Targets {
        beans: BEAN_SHARES.map(|share| {
            if total == 0 {
                0
            } else {
                ((total as f32 * share).ceil() as u32).max(1)
            }
        }),
        frames: TIME_FACTORS.map(|f| (par as f32 * f).round() as u64),
        par,
    }
}

/// The medal bits a finished run earned: a better medal brings the lesser ones with it.
pub fn earned(level: LevelId, frames: u64, beans: u32) -> u8 {
    let t = targets(level);
    let mut bits = 0u8;
    for i in 0..3 {
        if t.beans[i] > 0 && beans >= t.beans[i] {
            bits |= 1 << i;
        }
        if frames <= t.frames[i] {
            bits |= 1 << (3 + i);
        }
    }
    bits
}

/// The best bean medal in `bits`, if any.
pub fn best_bean_medal(bits: u8) -> Option<Metal> {
    best(bits & 0b111)
}

/// The best time medal in `bits`, if any.
pub fn best_time_medal(bits: u8) -> Option<Metal> {
    best((bits >> 3) & 0b111)
}

fn best(three: u8) -> Option<Metal> {
    match three {
        0 => None,
        b if b & 0b100 != 0 => Some(Metal::Gold),
        b if b & 0b010 != 0 => Some(Metal::Silver),
        _ => Some(Metal::Bronze),
    }
}

/// Is this level "perfect": gold in beans and in time?
pub fn is_perfect(bits: u8) -> bool {
    best_bean_medal(bits) == Some(Metal::Gold) && best_time_medal(bits) == Some(Metal::Gold)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets_get_harder_from_bronze_to_gold_for_every_level() {
        for level in LevelId::ALL {
            let t = targets(level);
            assert!(
                t.beans[0] <= t.beans[1] && t.beans[1] <= t.beans[2],
                "{level:?}"
            );
            assert!(
                t.frames[0] > t.frames[1] && t.frames[1] > t.frames[2],
                "{level:?}"
            );
            assert!(
                t.frames[2] > t.par,
                "gold leaves a human some slack over the bot"
            );
            assert!(t.par > 0, "{level:?}");
        }
    }

    #[test]
    fn shipped_levels_measure_their_par_from_the_bots_recordings() {
        for level in [
            LevelId::Market,
            LevelId::Docks,
            LevelId::Square,
            LevelId::Hill,
            LevelId::Locks,
            LevelId::Bellevue,
        ] {
            let fastest = Hero::ALL
                .iter()
                .filter_map(|&h| demo_for(level, h))
                .map(|d| d.frames())
                .min()
                .unwrap();
            assert_eq!(par_frames(level), fastest, "{level:?}");
            assert!(
                fastest > 60 * 20,
                "{level:?}: a real level takes the bot over 20 s"
            );
            assert!(beans_in_level(level) > 0, "{level:?} has beans to medal on");
        }
        // A level with no recording falls back to an estimate from its width.
        let map = Tilemap::parse(LevelId::Rainier.source()).unwrap();
        assert_eq!(
            par_frames(LevelId::Rainier),
            map.width() as u64 * FALLBACK_FRAMES_PER_COLUMN
        );
    }

    #[test]
    fn the_rules_at_their_edges() {
        let level = LevelId::Market;
        let t = targets(level);
        // Nothing: slow and empty-handed.
        assert_eq!(earned(level, t.frames[0] + 1, 0), 0);
        // Exactly on a target counts; one past does not.
        assert_eq!(earned(level, t.frames[0], 0), 0b001_000);
        assert_eq!(earned(level, t.frames[0] + 1, t.beans[0]), 0b001);
        assert_eq!(earned(level, t.frames[0] + 1, t.beans[0] - 1), 0);
        // A great run earns everything below it too.
        assert_eq!(earned(level, t.frames[2], t.beans[2]), 0b111_111);
        // Silver time without gold.
        assert_eq!(earned(level, t.frames[1], 0) >> 3, 0b011);
        // The bot's own run is gold for time.
        assert_eq!(earned(level, t.par, 0) >> 3, 0b111);
    }

    #[test]
    fn a_level_with_no_beans_lying_about_gives_no_bean_medals() {
        // Placeholder levels may have none; then no amount of beans earns a bean medal.
        for level in LevelId::ALL {
            if beans_in_level(level) == 0 {
                assert_eq!(targets(level).beans, [0, 0, 0]);
                assert_eq!(earned(level, u64::MAX, 9_999) & 0b111, 0);
            }
        }
    }

    #[test]
    fn best_medals_and_perfect() {
        assert_eq!(best_bean_medal(0b000_000), None);
        assert_eq!(best_bean_medal(0b000_001), Some(Metal::Bronze));
        assert_eq!(best_bean_medal(0b000_011), Some(Metal::Silver));
        assert_eq!(best_time_medal(0b111_000), Some(Metal::Gold));
        assert_eq!(best_time_medal(0b001_000), Some(Metal::Bronze));
        assert!(is_perfect(0b111_111));
        assert!(!is_perfect(0b111_011));
        assert!(!is_perfect(0b011_111));
        assert_eq!(Metal::Gold.name(), "Gold");
    }
}
