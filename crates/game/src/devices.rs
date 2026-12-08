//! The devices the game can be played with, merged into one input. The keyboard is read
//! straight from macroquad; a gamepad and a touch screen are read into the plain
//! [`PadState`] / [`TouchState`] from `bear-core` and mapped there (and unit-tested there),
//! so nothing downstream knows which device was used.

use std::cell::Cell;

use bear_core::flow::UiInput;
use bear_core::input::Input;
use bear_core::pad::{merge_ui, PadState, TouchState};
use macroquad::prelude::*;

thread_local! {
    static PREV_PAD: Cell<PadState> = Cell::new(PadState::default());
    static PREV_TOUCH: Cell<TouchState> = Cell::new(TouchState::default());
}

/// The controller right now (the first one connected), or all-up when there is none.
#[cfg(not(target_arch = "wasm32"))]
fn read_pad() -> PadState {
    use gilrs::{Axis, Button, Gilrs};
    thread_local! {
        // `None` when the system has no controller support: the game just goes keyboard-only.
        static GILRS: std::cell::RefCell<Option<Gilrs>> = std::cell::RefCell::new(Gilrs::new().ok());
    }
    GILRS.with(|g| {
        let mut g = g.borrow_mut();
        let Some(g) = g.as_mut() else {
            return PadState::default();
        };
        // Drain events so the cached state is current (and hot-plugging is noticed).
        while g.next_event().is_some() {}
        let Some((_, pad)) = g.gamepads().find(|(_, p)| p.is_connected()) else {
            return PadState::default();
        };
        let b = |button| pad.is_pressed(button);
        PadState {
            stick_x: pad.value(Axis::LeftStickX),
            // gilrs reports up as positive; the game's stick is down-positive.
            stick_y: -pad.value(Axis::LeftStickY),
            dpad_left: b(Button::DPadLeft),
            dpad_right: b(Button::DPadRight),
            dpad_up: b(Button::DPadUp),
            dpad_down: b(Button::DPadDown),
            a: b(Button::South),
            b: b(Button::East),
            x: b(Button::West),
            y: b(Button::North),
            left_shoulder: b(Button::LeftTrigger),
            right_shoulder: b(Button::RightTrigger),
            start: b(Button::Start),
            select: b(Button::Select),
        }
    })
}

/// The controller right now: the browser's Gamepad API, read by the `bear_pad` plugin in
/// `web/index.html` (standard mapping; all-up when none is connected or the plugin is absent).
#[cfg(target_arch = "wasm32")]
fn read_pad() -> PadState {
    extern "C" {
        fn bear_pad_buttons() -> u32;
        fn bear_pad_axis(index: u32) -> f32;
    }
    // SAFETY: plain value-returning imports supplied by the page.
    let (bits, sx, sy) = unsafe { (bear_pad_buttons(), bear_pad_axis(0), bear_pad_axis(1)) };
    let b = |i: u32| bits & (1 << i) != 0;
    PadState {
        stick_x: sx,
        stick_y: sy,
        dpad_up: b(12),
        dpad_down: b(13),
        dpad_left: b(14),
        dpad_right: b(15),
        a: b(0),
        b: b(1),
        x: b(2),
        y: b(3),
        left_shoulder: b(4),
        right_shoulder: b(5),
        select: b(8),
        start: b(9),
    }
}

/// The on-screen buttons right now. (Filled in once touch controls exist.)
fn read_touch() -> TouchState {
    TouchState::default()
}

/// Holding the pad's right shoulder fast-forwards the bot's demo (F on the keyboard).
pub fn fast_forward() -> bool {
    read_pad().right_shoulder
}

/// Sample held gameplay input from every device.
pub fn input() -> Input {
    let keys = Input {
        left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
        right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
        jump: is_key_down(KeyCode::Space),
        x: is_key_down(KeyCode::X),
        down: is_key_down(KeyCode::S) || is_key_down(KeyCode::Down),
    };
    keys.merge(read_pad().to_input())
        .merge(read_touch().to_input())
}

/// Menu presses this frame from every device. Confirm is Enter or a click (not Space,
/// which is jump: confirming with it would hop the hero at spawn). Call once per frame.
pub fn ui() -> UiInput {
    let keys = UiInput {
        confirm: is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left),
        left: is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left),
        right: is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right),
        up: is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up),
        down: is_key_pressed(KeyCode::S) || is_key_pressed(KeyCode::Down),
        replay: is_key_pressed(KeyCode::R),
        cancel: is_key_pressed(KeyCode::Escape),
        quit: is_key_pressed(KeyCode::Backspace),
        watch: is_key_pressed(KeyCode::B),
        hero_prev: is_key_pressed(KeyCode::Q),
        hero_next: is_key_pressed(KeyCode::E) || is_key_pressed(KeyCode::Tab),
    };
    let (pad, touch) = (read_pad(), read_touch());
    let from_pad = pad.to_ui(&PREV_PAD.with(|p| p.replace(pad)));
    let from_touch = touch.to_ui(&PREV_TOUCH.with(|t| t.replace(touch)));
    merge_ui(merge_ui(keys, from_pad), from_touch)
}
