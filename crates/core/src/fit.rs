//! Integer scaling of the fixed internal view into an arbitrary window.

use crate::{VIEW_H, VIEW_W};

/// Where the scaled view lands inside the window, in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fit {
    /// Integer scale factor (always >= 1).
    pub scale: u32,
    /// Left edge of the scaled view (letterbox offset).
    pub x: u32,
    /// Top edge of the scaled view (letterbox offset).
    pub y: u32,
    /// Scaled view width (`VIEW_W * scale`).
    pub w: u32,
    /// Scaled view height (`VIEW_H * scale`).
    pub h: u32,
}

/// Largest integer scale that fits the window, centered; the rest is letterbox.
///
/// A window smaller than 1x still returns scale 1 (the view is clipped, offsets are 0).
pub fn fit_integer(win_w: u32, win_h: u32) -> Fit {
    let scale = (win_w / VIEW_W).min(win_h / VIEW_H).max(1);
    let (w, h) = (VIEW_W * scale, VIEW_H * scale);
    Fit {
        scale,
        x: win_w.saturating_sub(w) / 2,
        y: win_h.saturating_sub(h) / 2,
        w,
        h,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_multiples_fill_the_window() {
        for (w, h, s) in [
            (960, 540, 3),
            (1280, 720, 4),
            (1920, 1080, 6),
            (3840, 2160, 12),
        ] {
            let f = fit_integer(w, h);
            assert_eq!((f.scale, f.x, f.y, f.w, f.h), (s, 0, 0, w, h));
        }
    }

    #[test]
    fn height_limited_window_is_pillarboxed() {
        // 1000x800: width allows 3x, height allows 4x -> 3x, vertical letterbox.
        let f = fit_integer(1000, 800);
        assert_eq!(f.scale, 3);
        assert_eq!((f.w, f.h), (960, 540));
        assert_eq!((f.x, f.y), (20, 130));
    }

    #[test]
    fn ultrawide_is_limited_by_height() {
        let f = fit_integer(3440, 1440);
        assert_eq!(f.scale, 8);
        assert_eq!((f.w, f.h), (2560, 1440));
        assert_eq!((f.x, f.y), (440, 0));
    }

    #[test]
    fn tiny_window_clamps_to_1x_without_underflow() {
        let f = fit_integer(100, 50);
        assert_eq!((f.scale, f.x, f.y), (1, 0, 0));
    }

    #[test]
    fn view_never_exceeds_window_when_it_fits() {
        for w in (320..=2000).step_by(37) {
            for h in (180..=1200).step_by(41) {
                let f = fit_integer(w, h);
                assert!(f.x + f.w <= w && f.y + f.h <= h, "{w}x{h} -> {f:?}");
            }
        }
    }
}
