//! What the game remembers between visits: the last hero and the best time.
//!
//! Pure text in, text out. Where the text lives (the browser's `localStorage`, or a file
//! next to the player's config on native) is the frontend's business, and every failure
//! there is swallowed: a missing, unreadable or garbled save just means a fresh start.
//! Parsing is deliberately forgiving (unknown keys and bad values are ignored) so a save
//! from a newer or older version never crashes the game.

use crate::{Hero, LevelId};

/// A time of zero or one beyond this many steps (about 9 hours) cannot be real.
const MAX_FRAMES: u64 = 2_000_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Save {
    /// The hero chosen last time.
    pub hero: Option<Hero>,
    /// The level chosen last time.
    pub level: Option<LevelId>,
    /// The fastest win of each level, in simulation steps (index = level number - 1).
    best: [Option<u64>; LevelId::ALL.len()],
}

fn hero_key(h: Hero) -> String {
    h.name().to_lowercase()
}

fn slot(level: LevelId) -> usize {
    usize::from(level.number()) - 1
}

fn valid_time(f: u64) -> bool {
    (1..=MAX_FRAMES).contains(&f)
}

impl Save {
    /// Read a save; anything unrecognised is ignored. The old single `best=` line (from
    /// before there were more levels) is the best time of level 1.
    pub fn parse(text: &str) -> Save {
        let mut save = Save::default();
        for line in text.lines().take(64) {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "hero" => {
                    save.hero = Hero::ALL.into_iter().find(|h| hero_key(*h) == value);
                }
                "level" => save.level = LevelId::from_key(value),
                "best" => save.best[0] = value.parse().ok().filter(|f| valid_time(*f)),
                _ => {
                    if let Some(level) = key.strip_prefix("best").and_then(LevelId::from_key) {
                        save.best[slot(level)] = value.parse().ok().filter(|f| valid_time(*f));
                    }
                }
            }
        }
        save
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("bear-io save v2\n");
        if let Some(h) = self.hero {
            out += &format!("hero={}\n", hero_key(h));
        }
        if let Some(l) = self.level {
            out += &format!("level={}\n", l.key());
        }
        for level in LevelId::ALL {
            if let Some(b) = self.best[slot(level)] {
                out += &format!("best{}={b}\n", level.key());
            }
        }
        out
    }

    /// The fastest win of `level`, if there is one.
    pub fn best_for(&self, level: LevelId) -> Option<u64> {
        self.best[slot(level)]
    }

    /// Remember the hero; true if that changed anything (so the caller knows to save).
    pub fn set_hero(&mut self, hero: Hero) -> bool {
        let changed = self.hero != Some(hero);
        self.hero = Some(hero);
        changed
    }

    /// Remember the level; true if that changed anything.
    pub fn set_level(&mut self, level: LevelId) -> bool {
        let changed = self.level != Some(level);
        self.level = Some(level);
        changed
    }

    /// Record a win of `level`. Returns true if it is a new best (and so worth saving).
    pub fn record_win(&mut self, level: LevelId, frames: u64) -> bool {
        if !valid_time(frames) {
            return false;
        }
        let best = &mut self.best[slot(level)];
        match *best {
            Some(b) if b <= frames => false,
            _ => {
                *best = Some(frames);
                true
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_save_round_trips() {
        let mut s = Save {
            hero: Some(Hero::Spawn),
            level: Some(LevelId::Docks),
            ..Save::default()
        };
        s.record_win(LevelId::Market, 14_321);
        s.record_win(LevelId::Square, 9_000);
        assert_eq!(Save::parse(&s.to_text()), s);
        assert_eq!(Save::parse(&Save::default().to_text()), Save::default());
    }

    #[test]
    fn an_old_single_best_is_the_time_of_level_one() {
        let s = Save::parse("bear-io save v1\nhero=bear\nbest=12345\n");
        assert_eq!(s.hero, Some(Hero::Bear));
        assert_eq!(s.best_for(LevelId::Market), Some(12_345));
        assert_eq!(s.best_for(LevelId::Docks), None);
        assert!(
            s.to_text().contains("best1=12345"),
            "rewritten in the new format"
        );
    }

    #[test]
    fn garbage_never_panics_and_yields_a_fresh_save() {
        for junk in [
            "",
            "\0\0\0",
            "hero",
            "=",
            "hero=\nbest=",
            "hero=dragon\nbest=-4",
            "best=99999999999999999999999",
            "best=0",
            "best=2000001",
            "best2=0\nbest9=5\nbest=x\nlevel=8",
            "héro=bear\nbest=∞",
            &"x=y\n".repeat(10_000),
        ] {
            let s = Save::parse(junk);
            assert_eq!(s, Save::default(), "{junk:?} gave {s:?}");
        }
    }

    #[test]
    fn unknown_keys_and_a_future_version_are_tolerated() {
        let s = Save::parse("bear-io save v9\nhero=bear\nsound=off\nbest3=500\nfuture=yes\n");
        assert_eq!(s.hero, Some(Hero::Bear));
        assert_eq!(s.best_for(LevelId::Square), Some(500));
    }

    #[test]
    fn each_level_keeps_its_own_best_and_only_a_faster_win_counts() {
        let mut s = Save::default();
        assert!(
            s.record_win(LevelId::Docks, 9000),
            "the first win is the best so far"
        );
        assert!(!s.record_win(LevelId::Docks, 9000), "a tie is not a record");
        assert!(!s.record_win(LevelId::Docks, 9500));
        assert!(s.record_win(LevelId::Docks, 8999));
        assert!(
            s.record_win(LevelId::Market, 20_000),
            "a slower time on another level is still its first"
        );
        assert_eq!(s.best_for(LevelId::Docks), Some(8999));
        assert_eq!(s.best_for(LevelId::Market), Some(20_000));
        assert!(
            !s.record_win(LevelId::Docks, 0),
            "nonsense times are refused"
        );
        assert!(!s.record_win(LevelId::Docks, MAX_FRAMES + 1));
        assert_eq!(s.best_for(LevelId::Docks), Some(8999));
    }

    #[test]
    fn choosing_the_same_hero_or_level_again_changes_nothing() {
        let mut s = Save::default();
        assert!(s.set_hero(Hero::Bear));
        assert!(!s.set_hero(Hero::Bear));
        assert!(s.set_hero(Hero::Murpin));
        assert!(s.set_level(LevelId::Square));
        assert!(!s.set_level(LevelId::Square));
    }
}
