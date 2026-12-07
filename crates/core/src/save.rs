//! What the game remembers between visits: the last hero and the best time.
//!
//! Pure text in, text out. Where the text lives (the browser's `localStorage`, or a file
//! next to the player's config on native) is the frontend's business, and every failure
//! there is swallowed: a missing, unreadable or garbled save just means a fresh start.
//! Parsing is deliberately forgiving (unknown keys and bad values are ignored) so a save
//! from a newer or older version never crashes the game.

use crate::Hero;

/// A time of zero or one beyond this many steps (about 9 hours) cannot be real.
const MAX_FRAMES: u64 = 2_000_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Save {
    /// The hero chosen last time.
    pub hero: Option<Hero>,
    /// The fastest win, in simulation steps.
    pub best_frames: Option<u64>,
}

fn hero_key(h: Hero) -> String {
    h.name().to_lowercase()
}

impl Save {
    /// Read a save; anything unrecognised is ignored.
    pub fn parse(text: &str) -> Save {
        let mut save = Save::default();
        for line in text.lines().take(64) {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                "hero" => {
                    save.hero = Hero::ALL.into_iter().find(|h| hero_key(*h) == value);
                }
                "best" => {
                    save.best_frames = value
                        .parse::<u64>()
                        .ok()
                        .filter(|f| (1..=MAX_FRAMES).contains(f));
                }
                _ => {}
            }
        }
        save
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("bear-io save v1\n");
        if let Some(h) = self.hero {
            out += &format!("hero={}\n", hero_key(h));
        }
        if let Some(b) = self.best_frames {
            out += &format!("best={b}\n");
        }
        out
    }

    /// Remember the hero; true if that changed anything (so the caller knows to save).
    pub fn set_hero(&mut self, hero: Hero) -> bool {
        let changed = self.hero != Some(hero);
        self.hero = Some(hero);
        changed
    }

    /// Record a win. Returns true if it is a new best (and so worth saving).
    pub fn record_win(&mut self, frames: u64) -> bool {
        if !(1..=MAX_FRAMES).contains(&frames) {
            return false;
        }
        match self.best_frames {
            Some(best) if best <= frames => false,
            _ => {
                self.best_frames = Some(frames);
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
        let s = Save {
            hero: Some(Hero::Spawn),
            best_frames: Some(14_321),
        };
        assert_eq!(Save::parse(&s.to_text()), s);
        assert_eq!(Save::parse(&Save::default().to_text()), Save::default());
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
            "héro=bear\nbest=∞",
            &"x=y\n".repeat(10_000),
        ] {
            let s = Save::parse(junk);
            assert!(
                s.hero.is_none() && s.best_frames.is_none(),
                "{junk:?} gave {s:?}"
            );
        }
    }

    #[test]
    fn unknown_keys_and_a_future_version_are_tolerated() {
        let s = Save::parse("bear-io save v9\nhero=bear\nsound=off\nbest=500\nfuture=yes\n");
        assert_eq!(s.hero, Some(Hero::Bear));
        assert_eq!(s.best_frames, Some(500));
    }

    #[test]
    fn only_a_faster_win_is_a_new_best() {
        let mut s = Save::default();
        assert!(s.record_win(9000), "the first win is the best so far");
        assert!(!s.record_win(9000), "a tie is not a record");
        assert!(!s.record_win(9500));
        assert!(s.record_win(8999));
        assert_eq!(s.best_frames, Some(8999));
        assert!(!s.record_win(0), "nonsense times are refused");
        assert!(!s.record_win(MAX_FRAMES + 1));
        assert_eq!(s.best_frames, Some(8999));
    }

    #[test]
    fn choosing_the_same_hero_again_changes_nothing() {
        let mut s = Save::default();
        assert!(s.set_hero(Hero::Bear));
        assert!(!s.set_hero(Hero::Bear));
        assert!(s.set_hero(Hero::Murpin));
    }
}
