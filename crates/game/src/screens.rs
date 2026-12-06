//! Title, character-select and pause screens. Drawn in window space (crisp text
//! at any size) over a dark backdrop; the pixel view is only used while playing.

use bear_core::Hero;
use macroquad::prelude::*;

const BACKDROP: Color = Color::new(0.07, 0.08, 0.14, 1.0);
const DIM: Color = Color::new(0.65, 0.68, 0.78, 1.0);

/// Placeholder body color per hero (real sprites arrive in M4).
pub fn hero_color(h: Hero) -> Color {
    match h {
        Hero::Murpin => Color::new(0.95, 0.52, 0.72, 1.0),
        Hero::Spawn => Color::new(0.68, 0.52, 0.34, 1.0),
        Hero::Bear => Color::new(0.45, 0.29, 0.17, 1.0),
    }
}

/// Base unit for text sizes: window height, but never more than a 16:9 view of
/// the width, so tall or narrow windows shrink the text instead of clipping it.
fn unit() -> f32 {
    screen_height().min(screen_width() * 9.0 / 16.0)
}

/// Draw `text` horizontally centered at baseline `y`.
fn centered(text: &str, y: f32, size: f32, color: Color) {
    let m = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (screen_width() - m.width) / 2.0, y, size, color);
}

pub fn draw_title() {
    clear_background(BACKDROP);
    let h = screen_height();
    let u = unit();
    centered("BEAR-IO", h * 0.42, u * 0.16, WHITE);
    centered(
        "Seattle. Pike Place. Burping sea creatures.",
        h * 0.52,
        u * 0.04,
        DIM,
    );
    // Blink the prompt.
    if (get_time() * 1.6) as i64 % 2 == 0 {
        centered("Press Enter or click to start", h * 0.72, u * 0.05, WHITE);
    }
}

pub fn draw_char_select(selected: Hero) {
    clear_background(BACKDROP);
    let (w, h) = (screen_width(), screen_height());
    let u = unit();
    centered("Choose your hero", h * 0.16, u * 0.07, WHITE);

    let card_w = w * 0.18;
    let card_h = card_w * 1.25;
    let gap = w * 0.05;
    let total = card_w * 3.0 + gap * 2.0;
    let x0 = (w - total) / 2.0;
    let y0 = h * 0.26;
    for (i, hero) in Hero::ALL.iter().enumerate() {
        let x = x0 + i as f32 * (card_w + gap);
        let chosen = *hero == selected;
        let body = hero_color(*hero);
        // Highlight the selected card with a bright frame and a lifted body.
        if chosen {
            draw_rectangle(x - 6.0, y0 - 6.0, card_w + 12.0, card_h + 12.0, WHITE);
        }
        draw_rectangle(x, y0, card_w, card_h, Color::new(0.13, 0.15, 0.25, 1.0));
        draw_rectangle(
            x + card_w * 0.25,
            y0 + card_h * 0.22,
            card_w * 0.5,
            card_h * 0.56,
            body,
        );
        let name_color = if chosen { WHITE } else { DIM };
        let m = measure_text(hero.name(), None, (u * 0.05) as u16, 1.0);
        draw_text(
            hero.name(),
            x + (card_w - m.width) / 2.0,
            y0 + card_h + u * 0.07,
            u * 0.05,
            name_color,
        );
    }
    centered(selected.blurb(), h * 0.84, u * 0.04, WHITE);
    centered(
        &format!("X ability: {}", selected.ability()),
        h * 0.89,
        u * 0.04,
        DIM,
    );
    centered(
        "A / D or arrows to choose   Enter to play   Esc back",
        h * 0.96,
        u * 0.032,
        DIM,
    );
}

/// Dim the frozen game and show the pause hints (call after the world is blitted).
pub fn draw_pause_overlay() {
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.55));
    let u = unit();
    centered("PAUSED", h * 0.45, u * 0.12, WHITE);
    centered(
        "Esc or Enter: resume     Backspace: quit to title",
        h * 0.55,
        u * 0.04,
        DIM,
    );
}
