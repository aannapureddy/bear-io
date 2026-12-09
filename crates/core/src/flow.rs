//! Screen flow: Title -> Character Select -> Map -> Playing <-> Paused -> Results.
//!
//! Pure state machine so it is unit-tested; the frontend only feeds it key
//! presses and draws whatever `screen` says.

use crate::hero::Hero;
use crate::levels::LevelId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    CharSelect,
    /// The overworld: choose which unlocked level to play.
    Map,
    Playing,
    Paused,
    /// The boss is beaten: time, beans and bonks.
    Results,
    /// After the last level: the epilogue and the credits.
    Ending,
}

/// Menu input for one frame. Every field is "pressed this frame" (an edge), not held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiInput {
    /// Enter, Space or a click.
    pub confirm: bool,
    pub left: bool,
    pub right: bool,
    /// Up or W: on the map, the previous level.
    pub up: bool,
    /// Down or S: on the map, the next level.
    pub down: bool,
    /// R on the results screen: play the same level again.
    pub replay: bool,
    /// Esc: back out of the select screen, or pause/resume in game.
    pub cancel: bool,
    /// Backspace: abandon the run and return to the title from the pause menu.
    pub quit: bool,
    /// B on the map: watch the bot play the highlighted level.
    pub watch: bool,
    /// Q: on the map and the results screen, swap to the previous hero.
    pub hero_prev: bool,
    /// E or Tab: swap to the next hero.
    pub hero_next: bool,
    /// V on the pause screen: toggle reduced flashing.
    pub reduce_flash: bool,
    /// T on the pause screen: toggle bigger touch buttons.
    pub big_touch: bool,
}

/// Something the frontend must react to (at most one per frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowEvent {
    /// "Press Start" was pressed: a user gesture, so the browser lets audio start.
    StartPressed,
    /// Hero and level confirmed: create a fresh world for them.
    BeginLevel(Hero, LevelId),
    /// Hero and level chosen to watch: a fresh world driven by the bot's recorded run.
    BeginDemo(Hero, LevelId),
    /// Back on the title screen: drop the current run.
    ReturnedToTitle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flow {
    pub screen: Screen,
    /// Currently highlighted (or chosen) hero.
    pub hero: Hero,
    /// The level highlighted (or being played).
    pub level: LevelId,
    /// The bot is playing this run, not the player.
    pub demo: bool,
    /// How many levels (from the first) are open to play; the frontend keeps this in step
    /// with the save.
    pub unlocked: usize,
}

impl Default for Flow {
    fn default() -> Self {
        Self {
            screen: Screen::Title,
            hero: Hero::Murpin,
            level: LevelId::Market,
            demo: false,
            unlocked: 1,
        }
    }
}

impl Flow {
    pub fn new() -> Self {
        Self::default()
    }

    /// True while the simulation should advance.
    pub fn is_simulating(&self) -> bool {
        self.screen == Screen::Playing
    }

    /// Tell the flow how many levels are open (at least the first).
    pub fn set_unlocked(&mut self, count: usize) {
        self.unlocked = count.clamp(1, LevelId::ALL.len());
    }

    /// Can the highlighted level be played?
    pub fn level_is_open(&self) -> bool {
        self.level.index() < self.unlocked
    }

    /// Whether the bot has a recorded run of the highlighted level for the highlighted hero.
    pub fn can_watch(&self) -> bool {
        crate::demo_for(self.level, self.hero).is_some()
    }

    /// The three heroes are one family, so any of them can be swapped in between levels.
    fn swap_hero(&mut self, ui: UiInput) {
        if ui.hero_prev {
            self.hero = self.hero.prev();
        }
        if ui.hero_next {
            self.hero = self.hero.next();
        }
    }

    /// Jump to the ending (the debug overlay's F6): to look at it without beating the game.
    pub fn show_ending(&mut self) {
        self.demo = false;
        self.screen = Screen::Ending;
    }

    /// The bot's run is over (or was stopped): back to the select screen.
    pub fn end_demo(&mut self) {
        if self.demo {
            self.demo = false;
            self.screen = Screen::Map;
        }
    }

    /// The boss has been beaten: show the results.
    pub fn win(&mut self) {
        if self.screen == Screen::Playing {
            self.screen = Screen::Results;
        }
    }

    pub fn handle(&mut self, ui: UiInput) -> Option<FlowEvent> {
        match self.screen {
            Screen::Title if ui.confirm => {
                self.screen = Screen::CharSelect;
                Some(FlowEvent::StartPressed)
            }
            Screen::CharSelect => {
                if ui.left {
                    self.hero = self.hero.prev();
                }
                if ui.right {
                    self.hero = self.hero.next();
                }
                if ui.confirm {
                    self.screen = Screen::Map;
                } else if ui.cancel {
                    self.screen = Screen::Title;
                }
                None
            }
            Screen::Map => {
                self.swap_hero(ui);
                // Up/left and down/right walk the path; the ends do not wrap.
                if (ui.up || ui.left) && self.level != LevelId::Market {
                    self.level = self.level.cycle_prev();
                }
                if (ui.down || ui.right) && self.level.next().is_some() {
                    self.level = self.level.cycle_next();
                }
                if ui.confirm && self.level_is_open() {
                    self.screen = Screen::Playing;
                    self.demo = false;
                    Some(FlowEvent::BeginLevel(self.hero, self.level))
                } else if ui.watch && self.level_is_open() && self.can_watch() {
                    self.screen = Screen::Playing;
                    self.demo = true;
                    Some(FlowEvent::BeginDemo(self.hero, self.level))
                } else if ui.cancel {
                    self.screen = Screen::CharSelect;
                    None
                } else {
                    None
                }
            }
            Screen::Playing if ui.cancel => {
                self.screen = Screen::Paused;
                None
            }
            Screen::Results => {
                self.demo = false;
                // The family is one team: tag in a different hero for the next level.
                self.swap_hero(ui);
                if ui.replay {
                    self.screen = Screen::Playing;
                    Some(FlowEvent::BeginLevel(self.hero, self.level))
                } else if ui.confirm {
                    // Enter goes on to the next level, which the win has just opened; after
                    // the last one it goes back to the map.
                    match self.level.next() {
                        Some(next) => {
                            self.level = next;
                            self.screen = Screen::Playing;
                            Some(FlowEvent::BeginLevel(self.hero, self.level))
                        }
                        None => {
                            self.screen = Screen::Ending;
                            None
                        }
                    }
                } else if ui.cancel || ui.quit {
                    self.screen = Screen::Map;
                    None
                } else {
                    None
                }
            }
            Screen::Ending => {
                // Enter plays again (a fresh hero choice); Esc goes back to the map.
                if ui.confirm {
                    self.screen = Screen::CharSelect;
                } else if ui.cancel {
                    self.screen = Screen::Map;
                }
                None
            }
            Screen::Paused => {
                if ui.quit {
                    self.demo = false;
                    self.screen = Screen::Title;
                    Some(FlowEvent::ReturnedToTitle)
                } else if ui.cancel || ui.confirm {
                    self.screen = Screen::Playing;
                    None
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

/// A run time as `m:ss.t` (tenths), from simulation steps.
pub fn format_time(frames: u64) -> String {
    let tenths = frames * 10 / u64::from(crate::SIM_HZ);
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: UiInput = UiInput {
        confirm: false,
        left: false,
        right: false,
        up: false,
        down: false,
        replay: false,
        cancel: false,
        quit: false,
        watch: false,
        hero_prev: false,
        hero_next: false,
        reduce_flash: false,
        big_touch: false,
    };
    const NEXT_HERO: UiInput = UiInput {
        hero_next: true,
        ..NONE
    };
    const PREV_HERO: UiInput = UiInput {
        hero_prev: true,
        ..NONE
    };
    const CONFIRM: UiInput = UiInput {
        confirm: true,
        ..NONE
    };
    const LEFT: UiInput = UiInput { left: true, ..NONE };
    const RIGHT: UiInput = UiInput {
        right: true,
        ..NONE
    };
    const UP: UiInput = UiInput { up: true, ..NONE };
    const DOWN: UiInput = UiInput { down: true, ..NONE };
    const REPLAY: UiInput = UiInput {
        replay: true,
        ..NONE
    };
    const CANCEL: UiInput = UiInput {
        cancel: true,
        ..NONE
    };
    const QUIT: UiInput = UiInput { quit: true, ..NONE };
    const WATCH: UiInput = UiInput {
        watch: true,
        ..NONE
    };

    /// A flow on the map with every level open.
    fn on_the_map() -> Flow {
        let mut f = Flow::new();
        f.set_unlocked(LevelId::ALL.len());
        f.handle(CONFIRM);
        f.handle(CONFIRM);
        assert_eq!(f.screen, Screen::Map);
        f
    }

    /// A flow in the first level, as the first hero.
    fn playing() -> Flow {
        let mut f = on_the_map();
        assert!(matches!(f.handle(CONFIRM), Some(FlowEvent::BeginLevel(..))));
        f
    }

    #[test]
    fn the_hero_can_be_swapped_on_the_map_and_between_levels() {
        let mut f = on_the_map();
        let first = f.hero;
        assert_eq!(f.handle(NEXT_HERO), None);
        assert_eq!(f.hero, first.next());
        assert_eq!(f.screen, Screen::Map, "swapping stays on the map");
        f.handle(PREV_HERO);
        f.handle(PREV_HERO);
        assert_eq!(f.hero, first.prev(), "and wraps around");
        // The swapped-in hero is the one who plays.
        let picked = f.hero;
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(picked, f.level))
        );
        // After a win, tag in another hero before the next level.
        f.win();
        f.handle(NEXT_HERO);
        assert_eq!(f.hero, picked.next());
        assert_eq!(f.screen, Screen::Results);
        let level = f.level;
        match f.handle(CONFIRM) {
            Some(FlowEvent::BeginLevel(h, l)) => {
                assert_eq!(h, picked.next());
                assert_ne!(l, level);
            }
            other => panic!("expected the next level, got {other:?}"),
        }
        // Nothing swaps while playing.
        let mut g = playing();
        let h = g.hero;
        g.handle(NEXT_HERO);
        assert_eq!(g.hero, h);
    }

    #[test]
    fn times_are_minutes_seconds_tenths() {
        assert_eq!(format_time(0), "0:00.0");
        assert_eq!(format_time(60), "0:01.0");
        assert_eq!(format_time(90), "0:01.5");
        assert_eq!(format_time(59 * 60 + 54), "0:59.9");
        assert_eq!(format_time(60 * 60), "1:00.0");
        assert_eq!(format_time(4 * 60 * 60 + 7 * 60 + 12), "4:07.2");
    }

    #[test]
    fn starts_on_the_title_and_does_not_simulate() {
        let f = Flow::new();
        assert_eq!(f.screen, Screen::Title);
        assert!(!f.is_simulating());
        assert_eq!(f.unlocked, 1);
    }

    #[test]
    fn start_press_goes_to_select_and_raises_the_audio_gesture_event() {
        let mut f = Flow::new();
        assert_eq!(f.handle(CONFIRM), Some(FlowEvent::StartPressed));
        assert_eq!(f.screen, Screen::CharSelect);
    }

    #[test]
    fn heroes_are_chosen_first_then_the_map_and_confirm_begins_the_level() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(RIGHT);
        f.handle(RIGHT);
        assert_eq!(f.hero, Hero::Bear);
        // Up and down do nothing on the hero screen any more: the map picks the level.
        f.handle(DOWN);
        assert_eq!(f.level, LevelId::Market);
        assert_eq!(f.handle(CONFIRM), None);
        assert_eq!(f.screen, Screen::Map);
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(Hero::Bear, LevelId::Market))
        );
        assert_eq!(f.screen, Screen::Playing);
    }

    #[test]
    fn cancel_walks_back_through_the_screens_keeping_the_choice() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(RIGHT);
        f.handle(CONFIRM);
        assert_eq!(f.screen, Screen::Map);
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::CharSelect);
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::Title);
        assert_eq!(f.hero, Hero::Spawn);
    }

    #[test]
    fn the_map_walks_the_path_without_wrapping_and_enter_plays_the_level() {
        let mut f = on_the_map();
        f.handle(UP);
        f.handle(LEFT);
        assert_eq!(
            f.level,
            LevelId::Market,
            "no wrapping back past the first level"
        );
        f.handle(DOWN);
        assert_eq!(f.level, LevelId::Docks);
        f.handle(RIGHT);
        assert_eq!(f.level, LevelId::Square);
        for _ in 0..10 {
            f.handle(DOWN);
        }
        assert_eq!(f.level, LevelId::Rainier, "and none past the last");
        f.handle(UP);
        assert_eq!(f.level, LevelId::Bellevue);
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(Hero::Murpin, LevelId::Bellevue))
        );
    }

    #[test]
    fn locked_levels_cannot_be_entered_or_watched() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(CONFIRM);
        assert_eq!(f.unlocked, 1);
        f.handle(DOWN);
        assert_eq!(f.level, LevelId::Docks, "a locked level can be looked at");
        assert!(!f.level_is_open());
        assert_eq!(f.handle(CONFIRM), None);
        assert_eq!(f.handle(WATCH), None);
        assert_eq!(f.screen, Screen::Map);
        f.set_unlocked(2);
        assert!(f.level_is_open());
        assert!(matches!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(_, LevelId::Docks))
        ));
        // The count is kept between 1 and the number of levels.
        f.set_unlocked(0);
        assert_eq!(f.unlocked, 1);
        f.set_unlocked(99);
        assert_eq!(f.unlocked, LevelId::ALL.len());
    }

    #[test]
    fn b_on_the_map_watches_the_bot_and_it_never_reaches_the_results() {
        let mut f = on_the_map();
        assert!(f.can_watch());
        assert_eq!(
            f.handle(WATCH),
            Some(FlowEvent::BeginDemo(f.hero, LevelId::Market))
        );
        assert!(f.demo && f.screen == Screen::Playing);
        // Pausing and quitting out of a demo clears the flag.
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::Paused);
        f.handle(QUIT);
        assert!(!f.demo && f.screen == Screen::Title);
        // When the bot finishes it hands back to the map.
        let mut f = on_the_map();
        f.handle(WATCH);
        f.end_demo();
        assert!(!f.demo && f.screen == Screen::Map);
        // A normal start is not a demo.
        f.handle(CONFIRM);
        assert!(!f.demo);
        // B does nothing on other screens.
        let mut t = Flow::new();
        assert_eq!(t.handle(WATCH), None);
        // And no recorded run means no watching: the placeholder levels have none.
        let mut p = on_the_map();
        for _ in 0..5 {
            p.handle(DOWN);
        }
        assert_eq!(p.level, LevelId::Bellevue);
        assert!(!p.can_watch());
        assert_eq!(p.handle(WATCH), None);
    }

    #[test]
    fn esc_pauses_and_resumes_and_the_sim_stops_while_paused() {
        let mut f = playing();
        assert!(f.is_simulating());
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::Paused);
        assert!(!f.is_simulating());
        f.handle(CANCEL);
        assert!(f.is_simulating());
        f.handle(CANCEL);
        f.handle(CONFIRM);
        assert!(f.is_simulating(), "Enter also resumes");
    }

    #[test]
    fn quit_from_pause_returns_to_title_and_drops_the_run() {
        let mut f = playing();
        f.handle(CANCEL);
        assert_eq!(f.handle(QUIT), Some(FlowEvent::ReturnedToTitle));
        assert_eq!(f.screen, Screen::Title);
        let mut g = playing();
        assert_eq!(
            g.handle(QUIT),
            None,
            "Backspace only quits from the pause screen"
        );
        assert_eq!(g.screen, Screen::Playing);
    }

    #[test]
    fn winning_opens_the_results_and_enter_goes_on_as_the_same_hero() {
        let mut f = on_the_map();
        f.handle(DOWN); // Pike Place -> the Docks
        f.handle(CONFIRM);
        assert_eq!(f.screen, Screen::Playing);
        f.hero = Hero::Spawn;
        f.win();
        assert_eq!(f.screen, Screen::Results);
        assert!(!f.is_simulating());
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(Hero::Spawn, LevelId::Square)),
            "Enter goes on to the next level"
        );
        assert_eq!(f.screen, Screen::Playing);
    }

    #[test]
    fn r_replays_and_esc_goes_back_to_the_map_and_the_last_level_has_no_next() {
        let mut f = playing();
        f.win();
        assert_eq!(
            f.handle(REPLAY),
            Some(FlowEvent::BeginLevel(Hero::Murpin, LevelId::Market))
        );
        for key in [CANCEL, QUIT] {
            f.win();
            assert_eq!(f.handle(key), None);
            assert_eq!(
                f.screen,
                Screen::Map,
                "the map is where the results leave to"
            );
            f.handle(CONFIRM);
        }
        // Enter walks on through every level and then back to the map.
        for _ in 1..LevelId::ALL.len() {
            f.win();
            assert!(matches!(f.handle(CONFIRM), Some(FlowEvent::BeginLevel(..))));
        }
        assert_eq!(f.level, LevelId::Rainier);
        f.win();
        assert_eq!(f.handle(CONFIRM), None);
        assert_eq!(
            f.screen,
            Screen::Ending,
            "after the last level comes the ending"
        );
        // Enter from the ending plays again from the hero choice; Esc is back to the map.
        let mut again = f;
        again.handle(CONFIRM);
        assert_eq!(again.screen, Screen::CharSelect);
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::Map);
        // The debug jump lands there too.
        let mut g = on_the_map();
        g.show_ending();
        assert_eq!(g.screen, Screen::Ending);
    }

    #[test]
    fn win_only_counts_while_playing() {
        let mut f = Flow::new();
        f.win();
        assert_eq!(f.screen, Screen::Title);
        f.handle(CONFIRM);
        f.win();
        assert_eq!(f.screen, Screen::CharSelect, "not in a level yet");
    }

    #[test]
    fn menu_keys_are_inert_while_playing() {
        let mut f = playing();
        let hero = f.hero;
        for ui in [CONFIRM, LEFT, RIGHT, UP, DOWN, REPLAY, QUIT, WATCH] {
            assert_eq!(f.handle(ui), None);
        }
        assert_eq!((f.screen, f.hero), (Screen::Playing, hero));
        assert_eq!(f.level, LevelId::Market);
    }
}
