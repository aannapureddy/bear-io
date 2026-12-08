//! What the game remembers between visits: the last hero, and per level the best time, most beans, whether it was cleared, golden finds and medals.
//!
//! Pure text in, text out. Where the text lives (the browser's `localStorage`, or a file
//! next to the player's config on native) is the frontend's business, and every failure
//! there is swallowed: a missing, unreadable or garbled save just means a fresh start.
//! Parsing is deliberately forgiving (unknown keys and bad values are ignored) so a save
//! from a newer or older version never crashes the game.

use crate::{Hero, LevelId};

/// A time of zero or one beyond this many steps (about 9 hours) cannot be real.
const MAX_FRAMES: u64 = 2_000_000;

const N: usize = LevelId::ALL.len();

/// Most beans a level can record, golden finds per level and medal bits (see [`Save`]).
const MAX_BEANS: u32 = 9_999;
/// Golden finds are one bit each: up to four per level.
const MAX_FINDS: u8 = 0b1111;
const MAX_MEDALS: u8 = 0b11_1111;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Save {
    /// The hero chosen last time.
    pub hero: Option<Hero>,
    /// The level chosen last time.
    pub level: Option<LevelId>,
    /// The fastest win of each level, in simulation steps (index = level number - 1).
    best: [Option<u64>; N],
    /// The most beans picked up in a winning run of each level.
    best_beans: [u32; N],
    /// Levels beaten at least once.
    cleared: [bool; N],
    /// Golden finds found in each level, one bit per find (in the order they sit in the map).
    finds: [u8; N],
    /// Medals earned in each level, one bit each (bronze/silver/gold for beans and time).
    medals: [u8; N],
    /// Badges earned anywhere, one bit each (see [`crate::badges`]).
    badges: u8,
    /// Accessibility options as bits (see [`crate::options`]).
    options: u8,
}

/// What a finished run changed in the save.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RunRecord {
    /// A new best time.
    pub time: bool,
    /// A new most-beans record.
    pub beans: bool,
    /// The first time this level was beaten.
    pub first_clear: bool,
}

impl RunRecord {
    /// Anything worth writing to disk.
    pub fn changed(self) -> bool {
        self.time || self.beans || self.first_clear
    }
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

/// The level named by a key such as `best3` (prefix `best`, level key `3`).
fn keyed(key: &str, prefix: &str) -> Option<LevelId> {
    key.strip_prefix(prefix).and_then(LevelId::from_key)
}

impl Save {
    /// Read a save of any version; anything unrecognised is ignored. The old single `best=`
    /// line (from before there were more levels) is the best time of level 1, and any level
    /// with a best time counts as cleared (older saves had no `cleared` lines).
    pub fn parse(text: &str) -> Save {
        let mut save = Save::default();
        for line in text.lines().take(128) {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let (key, value) = (key.trim(), value.trim());
            match key {
                "hero" => {
                    save.hero = Hero::ALL.into_iter().find(|h| hero_key(*h) == value);
                }
                "level" => save.level = LevelId::from_key(value),
                "options" => {
                    if let Some(n) = value
                        .parse::<u8>()
                        .ok()
                        .filter(|n| *n <= crate::options::ALL_BITS)
                    {
                        save.options = n;
                    }
                }
                "badges" => {
                    if let Some(n) = value
                        .parse::<u8>()
                        .ok()
                        .filter(|n| *n <= crate::badges::ALL_BITS)
                    {
                        save.badges = n;
                    }
                }
                "best" => save.set_best(0, value),
                _ => {
                    if let Some(level) = keyed(key, "best") {
                        save.set_best(slot(level), value);
                    } else if let Some(level) = keyed(key, "cleared") {
                        save.cleared[slot(level)] |= value == "1";
                    } else if let Some(level) = keyed(key, "beans") {
                        if let Some(n) = value.parse().ok().filter(|n| *n <= MAX_BEANS) {
                            save.best_beans[slot(level)] = n;
                        }
                    } else if let Some(level) = keyed(key, "finds") {
                        if let Some(n) = value.parse().ok().filter(|n| *n <= MAX_FINDS) {
                            save.finds[slot(level)] = n;
                        }
                    } else if let Some(level) = keyed(key, "medals") {
                        if let Some(n) = value.parse().ok().filter(|n| *n <= MAX_MEDALS) {
                            save.medals[slot(level)] = n;
                        }
                    }
                }
            }
        }
        save
    }

    fn set_best(&mut self, slot: usize, value: &str) {
        if let Some(frames) = value.parse().ok().filter(|f| valid_time(*f)) {
            self.best[slot] = Some(frames);
            self.cleared[slot] = true;
        }
    }

    pub fn to_text(&self) -> String {
        let mut out = String::from("bear-io save v3\n");
        if let Some(h) = self.hero {
            out += &format!("hero={}\n", hero_key(h));
        }
        if let Some(l) = self.level {
            out += &format!("level={}\n", l.key());
        }
        if self.badges > 0 {
            out += &format!("badges={}\n", self.badges);
        }
        if self.options > 0 {
            out += &format!("options={}\n", self.options);
        }
        for level in LevelId::ALL {
            let i = slot(level);
            let k = level.key();
            if let Some(b) = self.best[i] {
                out += &format!("best{k}={b}\n");
            }
            if self.cleared[i] {
                out += &format!("cleared{k}=1\n");
            }
            if self.best_beans[i] > 0 {
                out += &format!("beans{k}={}\n", self.best_beans[i]);
            }
            if self.finds[i] > 0 {
                out += &format!("finds{k}={}\n", self.finds[i]);
            }
            if self.medals[i] > 0 {
                out += &format!("medals{k}={}\n", self.medals[i]);
            }
        }
        out
    }

    /// The fastest win of `level`, if there is one.
    pub fn best_for(&self, level: LevelId) -> Option<u64> {
        self.best[slot(level)]
    }

    /// The most beans picked up in a winning run of `level` (0 if never won).
    pub fn best_beans_for(&self, level: LevelId) -> u32 {
        self.best_beans[slot(level)]
    }

    /// Has `level` been beaten?
    pub fn is_cleared(&self, level: LevelId) -> bool {
        self.cleared[slot(level)]
    }

    /// How many levels have been beaten.
    pub fn cleared_count(&self) -> usize {
        self.cleared.iter().filter(|c| **c).count()
    }

    /// How many levels are open to play: the first, then each one after a cleared level.
    /// `all` (the debug unlock) opens every level.
    pub fn unlocked_count(&self, all: bool) -> usize {
        if all {
            return N;
        }
        let cleared_in_a_row = self.cleared.iter().take_while(|c| **c).count();
        (cleared_in_a_row + 1).min(N)
    }

    /// Is `level` open to play?
    pub fn is_unlocked(&self, level: LevelId, all: bool) -> bool {
        level.index() < self.unlocked_count(all)
    }

    /// Golden find bits found in `level`.
    pub fn finds_for(&self, level: LevelId) -> u8 {
        self.finds[slot(level)]
    }

    /// How many golden finds `level` has given up so far.
    pub fn find_count(&self, level: LevelId) -> u32 {
        self.finds[slot(level)].count_ones()
    }

    /// Add find bits for `level` (finds are never lost, and finds from different runs add
    /// up); true if any were new.
    pub fn record_finds(&mut self, level: LevelId, found: u8) -> bool {
        let slot = &mut self.finds[slot(level)];
        let new = found & MAX_FINDS & !*slot;
        *slot |= new;
        new != 0
    }

    /// The accessibility options.
    pub fn options(&self) -> crate::options::Options {
        crate::options::Options::from_bits(self.options)
    }

    /// Change the options; true if they differ from before.
    pub fn set_options(&mut self, options: crate::options::Options) -> bool {
        let changed = self.options != options.bits();
        self.options = options.bits();
        changed
    }

    /// Badge bits earned so far.
    pub fn badges(&self) -> u8 {
        self.badges
    }

    /// Add badge bits (never lost); true if any were new.
    pub fn add_badges(&mut self, bits: u8) -> bool {
        let new = bits & crate::badges::ALL_BITS & !self.badges;
        self.badges |= new;
        new != 0
    }

    /// Medal bits earned in `level`.
    pub fn medals_for(&self, level: LevelId) -> u8 {
        self.medals[slot(level)]
    }

    /// Add medal bits for `level` (medals are never lost); true if any were new.
    pub fn add_medals(&mut self, level: LevelId, bits: u8) -> bool {
        let slot = &mut self.medals[slot(level)];
        let new = bits & MAX_MEDALS & !*slot;
        *slot |= new;
        new != 0
    }

    /// Forget all progress (a new game), keeping only the last hero.
    pub fn new_game(&mut self) {
        // Settings (the hero and the accessibility options) are not progress.
        *self = Save {
            hero: self.hero,
            options: self.options,
            ..Save::default()
        };
    }

    /// Has any level been beaten?
    pub fn has_progress(&self) -> bool {
        self.cleared_count() > 0
    }

    /// Where Continue picks up: the first level not yet beaten (the last one when all are).
    pub fn continue_level(&self) -> LevelId {
        LevelId::ALL[self.unlocked_count(false) - 1]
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

    /// Record a win of `level` with `beans` picked up. Nonsense times are refused outright.
    pub fn record_run(&mut self, level: LevelId, frames: u64, beans: u32) -> RunRecord {
        if !valid_time(frames) {
            return RunRecord::default();
        }
        let i = slot(level);
        let mut record = RunRecord {
            first_clear: !self.cleared[i],
            ..RunRecord::default()
        };
        self.cleared[i] = true;
        if self.best[i].is_none_or(|b| frames < b) {
            self.best[i] = Some(frames);
            record.time = true;
        }
        let beans = beans.min(MAX_BEANS);
        if beans > self.best_beans[i] {
            self.best_beans[i] = beans;
            record.beans = true;
        }
        record
    }

    /// Record a win of `level`. Returns true if it is a new best time (and so worth saving).
    pub fn record_win(&mut self, level: LevelId, frames: u64) -> bool {
        self.record_run(level, frames, 0).time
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
    fn a_run_records_its_time_its_beans_and_the_first_clear() {
        let mut s = Save::default();
        assert!(!s.is_cleared(LevelId::Hill));
        let r = s.record_run(LevelId::Hill, 5_000, 40);
        assert_eq!(
            r,
            RunRecord {
                time: true,
                beans: true,
                first_clear: true
            }
        );
        assert!(s.is_cleared(LevelId::Hill) && s.cleared_count() == 1);
        // A slower run with fewer beans changes nothing.
        let r = s.record_run(LevelId::Hill, 6_000, 10);
        assert!(!r.changed());
        // A slower run with more beans improves only the beans.
        let r = s.record_run(LevelId::Hill, 6_000, 55);
        assert_eq!(
            r,
            RunRecord {
                time: false,
                beans: true,
                first_clear: false
            }
        );
        assert_eq!(s.best_for(LevelId::Hill), Some(5_000));
        assert_eq!(s.best_beans_for(LevelId::Hill), 55);
        // A nonsense time is refused and clears nothing.
        assert!(!s.record_run(LevelId::Locks, 0, 99).changed());
        assert!(!s.is_cleared(LevelId::Locks));
        assert_eq!(Save::parse(&s.to_text()), s);
    }

    #[test]
    fn older_saves_load_and_every_level_with_a_time_counts_as_cleared() {
        let v2 = Save::parse("bear-io save v2\nhero=bear\nlevel=2\nbest1=9000\nbest3=7000\n");
        assert!(v2.is_cleared(LevelId::Market) && v2.is_cleared(LevelId::Square));
        assert!(!v2.is_cleared(LevelId::Docks));
        assert_eq!(v2.cleared_count(), 2);
        let v1 = Save::parse("bear-io save v1\nbest=12345\n");
        assert!(v1.is_cleared(LevelId::Market));
        assert!(v1.to_text().starts_with("bear-io save v3\n"));
    }

    #[test]
    fn clearing_a_level_opens_the_next_and_the_debug_flag_opens_all() {
        let mut s = Save::default();
        assert_eq!(s.unlocked_count(false), 1);
        assert!(s.is_unlocked(LevelId::Market, false));
        assert!(!s.is_unlocked(LevelId::Docks, false));
        s.record_run(LevelId::Market, 4_000, 10);
        assert_eq!(s.unlocked_count(false), 2);
        assert!(s.is_unlocked(LevelId::Docks, false));
        // Beating a later level without the ones before it (an odd save) does not skip ahead.
        s.record_run(LevelId::Square, 4_000, 10);
        assert_eq!(s.unlocked_count(false), 2);
        for level in LevelId::ALL {
            s.record_run(level, 4_000, 10);
        }
        assert_eq!(
            s.unlocked_count(false),
            LevelId::ALL.len(),
            "capped at the last level"
        );
        assert_eq!(Save::default().unlocked_count(true), LevelId::ALL.len());
    }

    #[test]
    fn continue_picks_up_at_the_first_unbeaten_level_and_a_new_game_keeps_only_the_hero() {
        let mut s = Save::default();
        s.set_hero(Hero::Bear);
        assert!(!s.has_progress());
        assert_eq!(s.continue_level(), LevelId::Market);
        s.record_run(LevelId::Market, 4_000, 20);
        s.record_run(LevelId::Docks, 4_000, 20);
        assert!(s.has_progress());
        assert_eq!(s.continue_level(), LevelId::Square);
        for level in LevelId::ALL {
            s.record_run(level, 4_000, 20);
        }
        assert_eq!(
            s.continue_level(),
            LevelId::Rainier,
            "the last, once all are beaten"
        );
        s.new_game();
        assert_eq!(s.hero, Some(Hero::Bear));
        assert_eq!(s.cleared_count(), 0);
        assert_eq!(s.best_for(LevelId::Market), None);
        assert_eq!(Save::parse(&s.to_text()), s);
    }

    #[test]
    fn options_persist_survive_a_new_game_and_ignore_junk() {
        use crate::options::Options;
        let mut s = Save::default();
        assert_eq!(s.options(), Options::default());
        let on = Options {
            reduce_flash: true,
            big_touch: true,
        };
        assert!(s.set_options(on));
        assert!(!s.set_options(on), "no change");
        assert_eq!(Save::parse(&s.to_text()).options(), on);
        s.new_game();
        assert_eq!(s.options(), on, "a new game keeps your settings");
        assert_eq!(Save::parse("options=9\n").options(), Options::default());
        assert_eq!(Save::parse("options=x\n").options(), Options::default());
    }

    #[test]
    fn badges_are_kept_forever_and_round_trip() {
        let mut s = Save::default();
        assert!(s.add_badges(0b001));
        assert!(!s.add_badges(0b001), "nothing new");
        assert!(s.add_badges(0b110));
        assert_eq!(s.badges(), 0b111);
        assert!(!s.add_badges(0b1000_0000), "unknown bits are refused");
        assert_eq!(Save::parse(&s.to_text()), s);
        assert_eq!(
            Save::parse("badges=8\n").badges(),
            0,
            "out of range in a file is ignored"
        );
        s.new_game();
        assert_eq!(s.badges(), 0, "a new game forgets them");
    }

    #[test]
    fn finds_and_medals_only_ever_grow_and_are_bounded() {
        let mut s = Save::default();
        assert!(s.record_finds(LevelId::Docks, 0b10));
        assert!(!s.record_finds(LevelId::Docks, 0b10), "nothing new");
        assert!(
            s.record_finds(LevelId::Docks, 0b01),
            "another run finds the other one"
        );
        assert_eq!(s.finds_for(LevelId::Docks), 0b11);
        assert_eq!(s.find_count(LevelId::Docks), 2);
        assert!(!s.record_finds(LevelId::Docks, 0b0), "never goes down");
        assert!(s.record_finds(LevelId::Docks, 255));
        assert_eq!(
            s.finds_for(LevelId::Docks),
            MAX_FINDS,
            "unknown bits are refused"
        );
        assert!(s.add_medals(LevelId::Docks, 0b101));
        assert!(!s.add_medals(LevelId::Docks, 0b001));
        assert!(s.add_medals(LevelId::Docks, 0b010));
        assert_eq!(s.medals_for(LevelId::Docks), 0b111);
        assert!(
            !s.add_medals(LevelId::Docks, 0b1100_0000),
            "unknown bits are refused"
        );
        assert_eq!(Save::parse(&s.to_text()), s);
        // Out-of-range values in a file are ignored.
        let bad = Save::parse("finds1=16\nmedals1=64\nbeans1=10000\ncleared1=yes\n");
        assert_eq!(bad, Save::default());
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
