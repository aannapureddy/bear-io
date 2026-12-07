//! Screen flow: Title -> Character Select -> Playing <-> Paused.
//!
//! Pure state machine so it is unit-tested; the frontend only feeds it key
//! presses and draws whatever `screen` says.

use crate::hero::Hero;
use crate::levels::LevelId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    CharSelect,
    Playing,
    Paused,
    /// The boss is beaten: time, beans and bonks.
    Results,
}

/// Menu input for one frame. Every field is "pressed this frame" (an edge), not held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UiInput {
    /// Enter, Space or a click.
    pub confirm: bool,
    pub left: bool,
    pub right: bool,
    /// Up or W on the select screen: the previous level.
    pub up: bool,
    /// Down or S on the select screen: the next level.
    pub down: bool,
    /// R on the results screen: play the same level again.
    pub replay: bool,
    /// Esc: back out of the select screen, or pause/resume in game.
    pub cancel: bool,
    /// Backspace: abandon the run and return to the title from the pause menu.
    pub quit: bool,
    /// B on the select screen: watch the bot play the highlighted level.
    pub watch: bool,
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
}

impl Default for Flow {
    fn default() -> Self {
        Self {
            screen: Screen::Title,
            hero: Hero::Murpin,
            level: LevelId::Market,
            demo: false,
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

    /// Whether the bot has a recorded run of the highlighted level for the highlighted hero.
    pub fn can_watch(&self) -> bool {
        crate::demo_for(self.level, self.hero).is_some()
    }

    /// The bot's run is over (or was stopped): back to the select screen.
    pub fn end_demo(&mut self) {
        if self.demo {
            self.demo = false;
            self.screen = Screen::CharSelect;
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
                if ui.up {
                    self.level = self.level.cycle_prev();
                }
                if ui.down {
                    self.level = self.level.cycle_next();
                }
                if ui.confirm {
                    self.screen = Screen::Playing;
                    self.demo = false;
                    Some(FlowEvent::BeginLevel(self.hero, self.level))
                } else if ui.watch && self.can_watch() {
                    self.screen = Screen::Playing;
                    self.demo = true;
                    Some(FlowEvent::BeginDemo(self.hero, self.level))
                } else if ui.cancel {
                    self.screen = Screen::Title;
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
                if ui.confirm || ui.replay {
                    self.demo = false;
                    // Enter goes on to the next level (the last one just replays);
                    // R replays this one. Same hero either way.
                    if ui.confirm {
                        self.level = self.level.next().unwrap_or(self.level);
                    }
                    self.screen = Screen::Playing;
                    Some(FlowEvent::BeginLevel(self.hero, self.level))
                } else if ui.cancel || ui.quit {
                    self.screen = Screen::Title;
                    Some(FlowEvent::ReturnedToTitle)
                } else {
                    None
                }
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
    fn winning_opens_the_results_and_enter_goes_on_as_the_same_hero() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(RIGHT);
        f.handle(CONFIRM);
        assert_eq!(f.screen, Screen::Playing);
        let hero = f.hero;
        f.win();
        assert_eq!(f.screen, Screen::Results);
        assert!(!f.is_simulating());
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(hero, LevelId::Docks)),
            "Enter goes on to the next level"
        );
        assert_eq!(f.screen, Screen::Playing);
    }

    #[test]
    fn results_back_out_to_the_title_with_esc_or_backspace() {
        for key in [CANCEL, QUIT] {
            let mut f = Flow::new();
            f.handle(CONFIRM);
            f.handle(CONFIRM);
            f.win();
            assert_eq!(f.handle(key), Some(FlowEvent::ReturnedToTitle));
            assert_eq!(f.screen, Screen::Title);
        }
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

    const CONFIRM_OFF: UiInput = UiInput {
        confirm: false,
        left: false,
        right: false,
        up: false,
        down: false,
        replay: false,
        cancel: false,
        quit: false,
        watch: false,
    };
    const WATCH: UiInput = UiInput {
        watch: true,
        ..CONFIRM_OFF
    };
    const CONFIRM: UiInput = UiInput {
        confirm: true,
        ..CONFIRM_OFF
    };
    const LEFT: UiInput = UiInput {
        left: true,
        ..CONFIRM_OFF
    };
    const RIGHT: UiInput = UiInput {
        right: true,
        ..CONFIRM_OFF
    };
    const UP: UiInput = UiInput {
        up: true,
        ..CONFIRM_OFF
    };
    const DOWN: UiInput = UiInput {
        down: true,
        ..CONFIRM_OFF
    };
    const REPLAY: UiInput = UiInput {
        replay: true,
        ..CONFIRM_OFF
    };
    const CANCEL: UiInput = UiInput {
        cancel: true,
        ..CONFIRM_OFF
    };
    const QUIT: UiInput = UiInput {
        quit: true,
        ..CONFIRM_OFF
    };

    #[test]
    fn b_on_the_select_screen_watches_the_bot_and_it_never_reaches_the_results() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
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
        // When the bot finishes it hands back to the select screen.
        f.handle(CONFIRM);
        f.handle(WATCH);
        f.end_demo();
        assert!(!f.demo && f.screen == Screen::CharSelect);
        // A normal start is not a demo.
        f.handle(CONFIRM);
        assert!(!f.demo);
        // B does nothing on other screens.
        let mut t = Flow::new();
        assert_eq!(t.handle(WATCH), None);
    }

    #[test]
    fn starts_on_the_title_and_does_not_simulate() {
        let f = Flow::new();
        assert_eq!(f.screen, Screen::Title);
        assert!(!f.is_simulating());
    }

    #[test]
    fn start_press_goes_to_select_and_raises_the_audio_gesture_event() {
        let mut f = Flow::new();
        assert_eq!(f.handle(CONFIRM_OFF), None);
        assert_eq!(f.handle(LEFT), None, "arrows do nothing on the title");
        assert_eq!(f.screen, Screen::Title);
        assert_eq!(f.handle(CONFIRM), Some(FlowEvent::StartPressed));
        assert_eq!(f.screen, Screen::CharSelect);
    }

    #[test]
    fn select_cycles_heroes_and_confirm_begins_the_level() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(RIGHT);
        assert_eq!(f.hero, Hero::Spawn);
        f.handle(RIGHT);
        f.handle(RIGHT);
        assert_eq!(f.hero, Hero::Murpin, "wraps around");
        f.handle(LEFT);
        assert_eq!(f.hero, Hero::Bear);
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(Hero::Bear, LevelId::Market))
        );
        assert_eq!(f.screen, Screen::Playing);
        assert!(f.is_simulating());
    }

    #[test]
    fn cancel_on_select_returns_to_title_keeping_the_choice() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(RIGHT);
        assert_eq!(f.handle(CANCEL), None);
        assert_eq!(f.screen, Screen::Title);
        assert_eq!(f.hero, Hero::Spawn);
    }

    #[test]
    fn esc_pauses_and_resumes_and_the_sim_stops_while_paused() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(CONFIRM);
        assert!(f.is_simulating());
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::Paused);
        assert!(!f.is_simulating());
        f.handle(CANCEL);
        assert_eq!(f.screen, Screen::Playing);
        f.handle(CANCEL);
        f.handle(CONFIRM);
        assert_eq!(f.screen, Screen::Playing, "confirm also resumes");
    }

    #[test]
    fn quit_from_pause_returns_to_title_and_drops_the_run() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(CONFIRM);
        f.handle(CANCEL);
        assert_eq!(f.handle(QUIT), Some(FlowEvent::ReturnedToTitle));
        assert_eq!(f.screen, Screen::Title);
        // And a new run can start again.
        f.handle(CONFIRM);
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(f.hero, f.level))
        );
    }

    #[test]
    fn up_and_down_choose_the_level_and_wrap() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        assert_eq!(f.level, LevelId::Market);
        f.handle(DOWN);
        assert_eq!(f.level, LevelId::Docks);
        for _ in 0..LevelId::ALL.len() - 1 {
            f.handle(DOWN);
        }
        assert_eq!(f.level, LevelId::Market, "wraps");
        f.handle(UP);
        assert_eq!(f.level, LevelId::Rainier);
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(Hero::Murpin, LevelId::Rainier))
        );
    }

    #[test]
    fn r_replays_the_level_and_the_last_level_replays_on_enter() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(DOWN);
        f.handle(CONFIRM);
        f.win();
        assert_eq!(
            f.handle(REPLAY),
            Some(FlowEvent::BeginLevel(Hero::Murpin, LevelId::Docks))
        );
        // Enter goes on through the levels, and stays on the last one.
        for _ in 0..LevelId::ALL.len() {
            f.win();
            f.handle(CONFIRM);
        }
        f.win();
        assert_eq!(
            f.handle(CONFIRM),
            Some(FlowEvent::BeginLevel(Hero::Murpin, LevelId::Rainier)),
            "there is nothing after the last level"
        );
    }

    #[test]
    fn menu_keys_are_inert_while_playing() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(CONFIRM);
        let hero = f.hero;
        for ui in [CONFIRM, LEFT, RIGHT, UP, DOWN, REPLAY, QUIT] {
            assert_eq!(f.handle(ui), None);
        }
        assert_eq!((f.screen, f.hero), (Screen::Playing, hero));
        assert_eq!(f.level, LevelId::Market);
    }
}
