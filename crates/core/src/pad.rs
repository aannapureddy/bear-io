//! Controllers and touch screens, as plain data. A frontend reads its devices into a
//! [`PadState`] / [`TouchState`] and these map them onto the same [`Input`] and [`UiInput`]
//! the keyboard produces, so the simulation never knows which device was used.

use crate::flow::UiInput;
use crate::input::Input;

/// How far a stick must lean before it counts as a direction.
pub const STICK_DEADZONE: f32 = 0.45;

/// One gamepad, in a standard layout (Xbox naming: A is the bottom face button).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PadState {
    /// Left stick, -1..1 (right and down are positive).
    pub stick_x: f32,
    pub stick_y: f32,
    pub dpad_left: bool,
    pub dpad_right: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    /// Bottom face button: jump, confirm.
    pub a: bool,
    /// Right face button: back.
    pub b: bool,
    /// Left face button: the hero's ability.
    pub x: bool,
    /// Top face button: watch the bot.
    pub y: bool,
    /// Shoulders: swap hero.
    pub left_shoulder: bool,
    pub right_shoulder: bool,
    /// Start: pause and confirm on title. Select: replay on results, quit from pause.
    pub start: bool,
    pub select: bool,
}

impl PadState {
    pub fn left(&self) -> bool {
        self.dpad_left || self.stick_x < -STICK_DEADZONE
    }
    pub fn right(&self) -> bool {
        self.dpad_right || self.stick_x > STICK_DEADZONE
    }
    pub fn up(&self) -> bool {
        self.dpad_up || self.stick_y < -STICK_DEADZONE
    }
    pub fn down(&self) -> bool {
        self.dpad_down || self.stick_y > STICK_DEADZONE
    }

    /// Held state for the simulation: A jumps, X is the ability, down (stick or d-pad) ducks
    /// and, with a fresh jump in the air, ground-pounds.
    pub fn to_input(&self) -> Input {
        Input {
            left: self.left() && !self.right(),
            right: self.right() && !self.left(),
            jump: self.a,
            x: self.x,
            down: self.down(),
        }
    }

    /// Menu presses this frame: what is down now but was not down in `prev`.
    pub fn to_ui(&self, prev: &PadState) -> UiInput {
        let edge = |now: bool, before: bool| now && !before;
        UiInput {
            confirm: edge(self.a, prev.a) || edge(self.start, prev.start),
            left: edge(self.left(), prev.left()),
            right: edge(self.right(), prev.right()),
            up: edge(self.up(), prev.up()),
            down: edge(self.down(), prev.down()),
            replay: edge(self.select, prev.select),
            cancel: edge(self.b, prev.b) || edge(self.start, prev.start),
            // Quitting only does anything from the pause screen, so Select can share the job.
            quit: edge(self.select, prev.select),
            watch: edge(self.y, prev.y),
            hero_prev: edge(self.left_shoulder, prev.left_shoulder),
            hero_next: edge(self.right_shoulder, prev.right_shoulder),
            // On the pause screen the shoulders also flip the two options.
            reduce_flash: edge(self.left_shoulder, prev.left_shoulder),
            big_touch: edge(self.right_shoulder, prev.right_shoulder),
        }
    }
}

/// The on-screen buttons currently touched.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TouchState {
    pub left: bool,
    pub right: bool,
    pub down: bool,
    pub jump: bool,
    pub x: bool,
    pub pause: bool,
    // Menu buttons (see `crate::touch`).
    pub menu_left: bool,
    pub menu_right: bool,
    pub ok: bool,
    pub back: bool,
    pub swap: bool,
    pub watch: bool,
    pub replay: bool,
    pub quit: bool,
    pub flash: bool,
    pub big: bool,
}

impl TouchState {
    pub fn to_input(&self) -> Input {
        Input {
            left: self.left && !self.right,
            right: self.right && !self.left,
            jump: self.jump,
            x: self.x,
            down: self.down,
        }
    }

    /// Menu presses from touch: a menu button newly touched, or the pause button in a level.
    pub fn to_ui(&self, prev: &TouchState) -> UiInput {
        let edge = |now: bool, before: bool| now && !before;
        UiInput {
            confirm: edge(self.ok, prev.ok),
            left: edge(self.menu_left, prev.menu_left),
            right: edge(self.menu_right, prev.menu_right),
            replay: edge(self.replay, prev.replay),
            cancel: edge(self.pause, prev.pause) || edge(self.back, prev.back),
            quit: edge(self.quit, prev.quit),
            watch: edge(self.watch, prev.watch),
            hero_next: edge(self.swap, prev.swap),
            reduce_flash: edge(self.flash, prev.flash),
            big_touch: edge(self.big, prev.big),
            ..UiInput::default()
        }
    }
}

/// Either of two menu inputs: a press on any device counts.
pub fn merge_ui(a: UiInput, b: UiInput) -> UiInput {
    UiInput {
        confirm: a.confirm || b.confirm,
        left: a.left || b.left,
        right: a.right || b.right,
        up: a.up || b.up,
        down: a.down || b.down,
        replay: a.replay || b.replay,
        cancel: a.cancel || b.cancel,
        quit: a.quit || b.quit,
        watch: a.watch || b.watch,
        hero_prev: a.hero_prev || b.hero_prev,
        hero_next: a.hero_next || b.hero_next,
        reduce_flash: a.reduce_flash || b.reduce_flash,
        big_touch: a.big_touch || b.big_touch,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_must_lean_past_the_deadzone() {
        let slight = PadState {
            stick_x: 0.3,
            ..PadState::default()
        };
        assert_eq!(slight.to_input(), Input::default());
        let lean = PadState {
            stick_x: 0.8,
            ..PadState::default()
        };
        assert!(lean.to_input().right && !lean.to_input().left);
    }

    #[test]
    fn dpad_and_stick_agree_and_opposites_cancel() {
        let both = PadState {
            dpad_left: true,
            dpad_right: true,
            ..PadState::default()
        };
        let i = both.to_input();
        assert!(!i.left && !i.right, "left and right together do nothing");
        let down = PadState {
            stick_y: 0.9,
            ..PadState::default()
        };
        assert!(down.to_input().down, "stick down ducks");
    }

    #[test]
    fn buttons_map_to_the_game_keys() {
        let p = PadState {
            a: true,
            x: true,
            ..PadState::default()
        };
        let i = p.to_input();
        assert!(i.jump && i.x && !i.down);
    }

    #[test]
    fn menu_presses_are_edges_not_holds() {
        let none = PadState::default();
        let a = PadState {
            a: true,
            ..PadState::default()
        };
        assert!(a.to_ui(&none).confirm);
        assert!(!a.to_ui(&a).confirm, "held is not pressed");
        let right = PadState {
            stick_x: 1.0,
            ..PadState::default()
        };
        assert!(right.to_ui(&none).right);
        assert!(!right.to_ui(&right).right);
        let swap = PadState {
            right_shoulder: true,
            ..PadState::default()
        };
        assert!(swap.to_ui(&none).hero_next && !swap.to_ui(&none).hero_prev);
        let y = PadState {
            y: true,
            ..PadState::default()
        };
        assert!(y.to_ui(&none).watch);
    }

    #[test]
    fn start_confirms_and_pauses_and_b_backs_out() {
        let none = PadState::default();
        let start = PadState {
            start: true,
            ..PadState::default()
        };
        let u = start.to_ui(&none);
        assert!(u.confirm && u.cancel);
        let b = PadState {
            b: true,
            ..PadState::default()
        };
        let u = b.to_ui(&none);
        assert!(u.cancel && !u.confirm);
        let select = PadState {
            select: true,
            ..PadState::default()
        };
        let u = select.to_ui(&none);
        assert!(
            u.replay && u.quit,
            "Select replays on results and quits from pause"
        );
    }

    #[test]
    fn touch_buttons_map_and_pause_is_an_edge() {
        let t = TouchState {
            right: true,
            jump: true,
            ..TouchState::default()
        };
        let i = t.to_input();
        assert!(i.right && i.jump && !i.left);
        let paused = TouchState {
            pause: true,
            ..TouchState::default()
        };
        assert!(paused.to_ui(&TouchState::default()).cancel);
        assert!(!paused.to_ui(&paused).cancel);
    }

    #[test]
    fn merging_menu_inputs_is_a_per_field_or() {
        let a = UiInput {
            confirm: true,
            ..UiInput::default()
        };
        let b = UiInput {
            watch: true,
            ..UiInput::default()
        };
        let m = merge_ui(a, b);
        assert!(m.confirm && m.watch && !m.left);
        assert_eq!(
            merge_ui(UiInput::default(), UiInput::default()),
            UiInput::default()
        );
    }
}
