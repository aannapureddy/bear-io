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

/// The controller right now. (Filled in by the platform backends; none yet.)
fn read_pad() -> PadState {
    PadState::default()
}

/// The on-screen buttons right now. (Filled in once touch controls exist.)
fn read_touch() -> TouchState {
    TouchState::default()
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
