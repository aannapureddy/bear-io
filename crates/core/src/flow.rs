//! Screen flow: Title -> Character Select -> Playing <-> Paused.
//!
//! Pure state machine so it is unit-tested; the frontend only feeds it key
//! presses and draws whatever `screen` says.

use crate::hero::Hero;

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
    /// Esc: back out of the select screen, or pause/resume in game.
    pub cancel: bool,
    /// Backspace: abandon the run and return to the title from the pause menu.
    pub quit: bool,
}

/// Something the frontend must react to (at most one per frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlowEvent {
    /// "Press Start" was pressed: a user gesture, so the browser lets audio start.
    StartPressed,
    /// Character confirmed: create a fresh world for this hero.
    BeginLevel(Hero),
    /// Back on the title screen: drop the current run.
    ReturnedToTitle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flow {
    pub screen: Screen,
    /// Currently highlighted (or chosen) hero.
    pub hero: Hero,
}

impl Default for Flow {
    fn default() -> Self {
        Self {
            screen: Screen::Title,
            hero: Hero::Murpin,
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
                    self.screen = Screen::Playing;
                    Some(FlowEvent::BeginLevel(self.hero))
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
                if ui.confirm {
                    // Play again as the same hero.
                    self.screen = Screen::Playing;
                    Some(FlowEvent::BeginLevel(self.hero))
                } else if ui.cancel || ui.quit {
                    self.screen = Screen::Title;
                    Some(FlowEvent::ReturnedToTitle)
                } else {
                    None
                }
            }
            Screen::Paused => {
                if ui.quit {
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
    fn winning_opens_the_results_and_enter_plays_again_as_the_same_hero() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(RIGHT);
        f.handle(CONFIRM);
        assert_eq!(f.screen, Screen::Playing);
        let hero = f.hero;
        f.win();
        assert_eq!(f.screen, Screen::Results);
        assert!(!f.is_simulating());
        assert_eq!(f.handle(CONFIRM), Some(FlowEvent::BeginLevel(hero)));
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

    const CONFIRM: UiInput = UiInput {
        confirm: true,
        left: false,
        right: false,
        cancel: false,
        quit: false,
    };
    const LEFT: UiInput = UiInput {
        left: true,
        ..CONFIRM_OFF
    };
    const RIGHT: UiInput = UiInput {
        right: true,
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
    const CONFIRM_OFF: UiInput = UiInput {
        confirm: false,
        left: false,
        right: false,
        cancel: false,
        quit: false,
    };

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
        assert_eq!(f.handle(CONFIRM), Some(FlowEvent::BeginLevel(Hero::Bear)));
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
        assert_eq!(f.handle(CONFIRM), Some(FlowEvent::BeginLevel(f.hero)));
    }

    #[test]
    fn menu_keys_are_inert_while_playing() {
        let mut f = Flow::new();
        f.handle(CONFIRM);
        f.handle(CONFIRM);
        let hero = f.hero;
        for ui in [CONFIRM, LEFT, RIGHT, QUIT] {
            assert_eq!(f.handle(ui), None);
        }
        assert_eq!((f.screen, f.hero), (Screen::Playing, hero));
    }
}
