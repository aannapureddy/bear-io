//! On-screen touch buttons: where they sit for each screen and which of them a set of finger
//! positions presses. Pure geometry in screen pixels, so it is unit-tested with fake touches;
//! the frontend only draws the rectangles and feeds in the positions.

use crate::pad::TouchState;

/// A button on the touch overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    // In a level.
    Left,
    Right,
    Down,
    Jump,
    Ability,
    Pause,
    // In menus.
    MenuLeft,
    MenuRight,
    Ok,
    Back,
    Swap,
    Watch,
    Replay,
    Quit,
    Flash,
    Big,
}

impl Button {
    /// The label drawn on the button.
    pub fn label(self) -> &'static str {
        match self {
            Button::Left | Button::MenuLeft => "<",
            Button::Right | Button::MenuRight => ">",
            Button::Down => "v",
            Button::Jump => "JUMP",
            Button::Ability => "X",
            Button::Pause => "II",
            Button::Ok => "OK",
            Button::Back => "BACK",
            Button::Swap => "SWAP",
            Button::Watch => "BOT",
            Button::Replay => "AGAIN",
            Button::Quit => "QUIT",
            Button::Flash => "FLASH",
            Button::Big => "BIG",
        }
    }
}

/// Which set of buttons is showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// Playing a level.
    Play,
    /// Watching the bot play: only pause.
    Watch,
    Title,
    Choose,
    Map,
    Results,
    Ending,
    Pause,
}

/// A rectangle in screen pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, p: (f32, f32)) -> bool {
        p.0 >= self.x && p.0 < self.x + self.w && p.1 >= self.y && p.1 < self.y + self.h
    }
}

/// The buttons of `layer` on a `w` x `h` screen. Sizes follow the shorter edge so the controls
/// stay thumb-sized on a phone in either orientation (and never shrink below 44 px).
pub fn buttons(layer: Layer, w: f32, h: f32, big: bool) -> Vec<(Button, Rect)> {
    let s = (h.min(w * 0.55) * 0.2).max(44.0) * if big { 1.3 } else { 1.0 };
    let m = s * 0.25;
    let r = |x: f32, y: f32, w: f32, h: f32| Rect { x, y, w, h };
    match layer {
        Layer::Play => vec![
            (Button::Left, r(m, h - s - m, s, s)),
            (Button::Right, r(m + s * 1.15, h - s - m, s, s)),
            (Button::Down, r(m + s * 0.575, h - s * 2.15 - m, s, s)),
            (
                Button::Jump,
                r(w - m - s * 1.4, h - s * 1.4 - m, s * 1.4, s * 1.4),
            ),
            (Button::Ability, r(w - m - s * 2.6, h - s - m, s, s)),
            (Button::Pause, r((w - s * 0.8) / 2.0, m, s * 0.8, s * 0.8)),
        ],
        Layer::Watch => vec![(Button::Pause, r((w - s * 0.8) / 2.0, m, s * 0.8, s * 0.8))],
        _ => {
            let row: &[Button] = match layer {
                Layer::Title => &[Button::Ok],
                Layer::Choose => &[
                    Button::MenuLeft,
                    Button::MenuRight,
                    Button::Ok,
                    Button::Back,
                ],
                Layer::Map => &[
                    Button::MenuLeft,
                    Button::MenuRight,
                    Button::Ok,
                    Button::Swap,
                    Button::Watch,
                    Button::Back,
                ],
                Layer::Results => &[Button::Ok, Button::Swap, Button::Replay, Button::Back],
                Layer::Ending => &[Button::Ok, Button::Back],
                _ => &[Button::Ok, Button::Flash, Button::Big, Button::Quit],
            };
            // A thin strip along the bottom edge, so the menu above it stays readable.
            let row_h = (s * 0.45).max(44.0);
            let bw = s * 1.25;
            let gap = m;
            let total = row.len() as f32 * bw + (row.len() as f32 - 1.0) * gap;
            // Keep the row inside the screen on a very narrow phone.
            let bw = if total > w - 2.0 * m {
                (w - 2.0 * m - (row.len() as f32 - 1.0) * gap) / row.len() as f32
            } else {
                bw
            };
            let total = row.len() as f32 * bw + (row.len() as f32 - 1.0) * gap;
            let x0 = (w - total) / 2.0;
            row.iter()
                .enumerate()
                .map(|(i, b)| {
                    (
                        *b,
                        r(x0 + i as f32 * (bw + gap), h - row_h - m * 0.6, bw, row_h),
                    )
                })
                .collect()
        }
    }
}

/// The buttons any of the `points` (finger positions in screen pixels) is on.
pub fn pressed(layer: Layer, w: f32, h: f32, big: bool, points: &[(f32, f32)]) -> TouchState {
    let mut t = TouchState::default();
    for (button, rect) in buttons(layer, w, h, big) {
        if points.iter().any(|p| rect.contains(*p)) {
            match button {
                Button::Left => t.left = true,
                Button::Right => t.right = true,
                Button::Down => t.down = true,
                Button::Jump => t.jump = true,
                Button::Ability => t.x = true,
                Button::Pause => t.pause = true,
                Button::MenuLeft => t.menu_left = true,
                Button::MenuRight => t.menu_right = true,
                Button::Ok => t.ok = true,
                Button::Back => t.back = true,
                Button::Swap => t.swap = true,
                Button::Watch => t.watch = true,
                Button::Replay => t.replay = true,
                Button::Quit => t.quit = true,
                Button::Flash => t.flash = true,
                Button::Big => t.big = true,
            }
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHONE: (f32, f32) = (844.0, 390.0);

    fn centre(layer: Layer, b: Button, (w, h): (f32, f32)) -> (f32, f32) {
        let (_, r) = buttons(layer, w, h, false)
            .into_iter()
            .find(|(x, _)| *x == b)
            .unwrap_or_else(|| panic!("{b:?} is not on {layer:?}"));
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    #[test]
    fn every_layer_fits_on_phones_and_big_screens_and_nothing_overlaps() {
        let sizes = [
            (844.0, 390.0),
            (390.0, 844.0),
            (320.0, 480.0),
            (1920.0, 1080.0),
        ];
        for (size, big) in sizes.into_iter().flat_map(|s| [(s, false), (s, true)]) {
            for layer in [
                Layer::Play,
                Layer::Watch,
                Layer::Title,
                Layer::Choose,
                Layer::Map,
                Layer::Results,
                Layer::Ending,
                Layer::Pause,
            ] {
                let bs = buttons(layer, size.0, size.1, big);
                for (b, r) in &bs {
                    assert!(
                        r.x >= 0.0 && r.y >= 0.0 && r.x + r.w <= size.0 && r.y + r.h <= size.1,
                        "{b:?} on {layer:?} leaves a {size:?} screen (big {big}): {r:?}"
                    );
                    assert!(r.w >= 20.0 && r.h >= 20.0, "{b:?} is too small to touch");
                }
                for (i, (a, ra)) in bs.iter().enumerate() {
                    for (b, rb) in &bs[i + 1..] {
                        let apart = ra.x + ra.w <= rb.x
                            || rb.x + rb.w <= ra.x
                            || ra.y + ra.h <= rb.y
                            || rb.y + rb.h <= ra.y;
                        assert!(
                            apart,
                            "{a:?} and {b:?} overlap on {layer:?} at {size:?} (big {big})"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn a_finger_on_a_button_presses_it_and_only_it() {
        let p = centre(Layer::Play, Button::Jump, PHONE);
        let t = pressed(Layer::Play, PHONE.0, PHONE.1, false, &[p]);
        assert!(t.jump && !t.left && !t.right && !t.x && !t.down && !t.pause);
        let t = pressed(
            Layer::Play,
            PHONE.0,
            PHONE.1,
            false,
            &[(PHONE.0 / 2.0, 10.0)],
        );
        assert_eq!(
            t,
            TouchState::default(),
            "the middle of the screen is not a button"
        );
    }

    #[test]
    fn two_thumbs_press_two_buttons_at_once() {
        let run = centre(Layer::Play, Button::Right, PHONE);
        let jump = centre(Layer::Play, Button::Jump, PHONE);
        let t = pressed(Layer::Play, PHONE.0, PHONE.1, false, &[run, jump]);
        assert!(t.right && t.jump);
        assert!(t.to_input().right && t.to_input().jump);
    }

    #[test]
    fn menus_have_their_own_buttons_and_play_buttons_are_gone() {
        let ok = centre(Layer::Map, Button::Ok, PHONE);
        let t = pressed(Layer::Map, PHONE.0, PHONE.1, false, &[ok]);
        assert!(t.ok && !t.jump);
        let ui = t.to_ui(&TouchState::default());
        assert!(ui.confirm);
        // The same spot on the play layer is not a menu button.
        assert!(!pressed(Layer::Play, PHONE.0, PHONE.1, false, &[ok]).ok);
    }

    #[test]
    fn each_menu_button_maps_to_its_menu_press() {
        let none = TouchState::default();
        let ui = |layer, b| {
            let p = centre(layer, b, PHONE);
            pressed(layer, PHONE.0, PHONE.1, false, &[p]).to_ui(&none)
        };
        assert!(ui(Layer::Map, Button::MenuLeft).left);
        assert!(ui(Layer::Map, Button::MenuRight).right);
        assert!(ui(Layer::Map, Button::Swap).hero_next);
        assert!(ui(Layer::Map, Button::Watch).watch);
        assert!(ui(Layer::Map, Button::Back).cancel);
        assert!(ui(Layer::Results, Button::Replay).replay);
        assert!(ui(Layer::Pause, Button::Quit).quit);
        assert!(ui(Layer::Play, Button::Pause).cancel);
        assert!(ui(Layer::Watch, Button::Pause).cancel);
    }

    #[test]
    fn small_screens_keep_buttons_at_least_thumb_sized() {
        let (_, r) = buttons(Layer::Play, 320.0, 180.0, false)
            .into_iter()
            .find(|(b, _)| *b == Button::Jump)
            .unwrap();
        assert!(r.w >= 44.0);
    }
}
