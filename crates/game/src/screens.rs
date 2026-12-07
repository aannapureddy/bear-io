//! Title, character-select and pause screens. Drawn in window space (crisp text
//! at any size) over a dark backdrop; the pixel view is only used while playing.

use bear_core::{death_line_for, format_time, EnemyKind, Hero, LevelId, RunStats};
use macroquad::prelude::*;

use crate::sprites::Sprites;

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

pub fn draw_title(visit: u32, level: LevelId) {
    clear_background(BACKDROP);
    let h = screen_height();
    let u = unit();
    centered("BEAR-IO", h * 0.42, u * 0.16, WHITE);
    centered(
        bear_core::loading_line_for(level, visit),
        h * 0.52,
        u * 0.04,
        DIM,
    );
    // Blink the prompt.
    if (get_time() * 1.6) as i64 % 2 == 0 {
        centered("Press Enter or click to start", h * 0.72, u * 0.05, WHITE);
    }
}

pub fn draw_char_select(selected: Hero, level: LevelId, can_watch: bool, sprites: &Sprites) {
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
        // The hero's real idle pose (it breathes, 3 beats a second), or a block if no art.
        let ticks = (get_time() * 60.0) as u64;
        if !sprites.draw_portrait(
            *hero,
            ticks,
            x + card_w / 2.0,
            y0 + card_h * 0.86,
            card_h * 0.64,
        ) {
            draw_rectangle(
                x + card_w * 0.25,
                y0 + card_h * 0.22,
                card_w * 0.5,
                card_h * 0.56,
                body,
            );
        }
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
    // The level row: W / S (or Up / Down) to choose.
    centered(
        &format!("Level {}:  {}", level.number(), level.name()),
        h * 0.81,
        u * 0.05,
        Color::new(1.0, 0.85, 0.25, 1.0),
    );
    centered(selected.blurb(), h * 0.875, u * 0.036, WHITE);
    centered(
        &format!("X ability: {}", selected.ability()),
        h * 0.92,
        u * 0.036,
        DIM,
    );
    centered(
        if can_watch {
            "A / D: hero    W / S: level    Enter: play    B: watch the bot    Esc: back"
        } else {
            "A / D: hero     W / S: level     Enter: play     Esc: back"
        },
        h * 0.97,
        u * 0.03,
        DIM,
    );
}

/// A one-liner while the hero is down; `deaths` picks the line.
pub fn draw_death_line(deaths: u32, level: LevelId) {
    let h = screen_height();
    let u = unit();
    let line = death_line_for(level, deaths);
    let size = u * 0.06;
    let m = measure_text(line, None, size as u16, 1.0);
    let pad = u * 0.03;
    draw_rectangle(
        (screen_width() - m.width) / 2.0 - pad,
        h * 0.40 - size - pad * 0.5,
        m.width + pad * 2.0,
        size + pad * 1.5,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );
    centered(line, h * 0.40, size, WHITE);
}

/// The win screen: how the run went.
pub fn draw_results(
    hero: Hero,
    level: LevelId,
    s: RunStats,
    best: Option<u64>,
    new_best: bool,
    sprites: &Sprites,
) {
    clear_background(BACKDROP);
    let (w, h) = (screen_width(), screen_height());
    let u = unit();
    centered(
        &format!("{} CLEARED", level.name().to_uppercase()),
        h * 0.20,
        u * 0.09,
        WHITE,
    );
    centered(
        &format!("{} saved Pike Place. Mostly.", hero.name()),
        h * 0.29,
        u * 0.04,
        DIM,
    );
    let ticks = (get_time() * 60.0) as u64;
    if !sprites.draw_portrait(hero, ticks, w * 0.5, h * 0.55, u * 0.22) {
        draw_rectangle(
            w * 0.5 - u * 0.08,
            h * 0.34,
            u * 0.16,
            u * 0.2,
            hero_color(hero),
        );
    }
    let rows = [
        ("Time", format_time(s.frames)),
        ("Beans", s.beans.to_string()),
        ("Bonks", s.bonks.to_string()),
        ("Falls & hits", s.deaths.to_string()),
    ];
    for (i, (label, value)) in rows.iter().enumerate() {
        let y = h * 0.62 + i as f32 * u * 0.065;
        let size = u * 0.05;
        draw_text(label, w * 0.5 - u * 0.4, y, size, DIM);
        let m = measure_text(value, None, size as u16, 1.0);
        draw_text(value, w * 0.5 + u * 0.4 - m.width, y, size, WHITE);
    }
    // Best time: gold and loud when this run just set it.
    if let Some(best) = best {
        let (text, color) = if new_best {
            (
                format!("NEW BEST  {}", format_time(best)),
                Color::new(1.0, 0.85, 0.25, 1.0),
            )
        } else {
            (format!("Best  {}", format_time(best)), DIM)
        };
        centered(
            &text,
            h * 0.62 + 4.0 * u * 0.065 + u * 0.01,
            u * 0.05,
            color,
        );
    }
    let hint = match level.next() {
        Some(next) => format!(
            "Enter: next level ({})     R: replay     Esc: title",
            next.name()
        ),
        None => "Enter or R: play again     Esc: title".to_string(),
    };
    centered(&hint, h * 0.96, u * 0.032, DIM);
}

/// The title card shown as a level begins: fades out over its last 40 frames.
pub fn draw_level_card(level: LevelId, frames_left: u16) {
    let alpha = (f32::from(frames_left) / 40.0).min(1.0);
    let (w, h) = (screen_width(), screen_height());
    let u = unit();
    draw_rectangle(
        0.0,
        h * 0.30,
        w,
        u * 0.26,
        Color::new(0.0, 0.0, 0.0, 0.72 * alpha),
    );
    let fade = |c: Color| Color::new(c.r, c.g, c.b, c.a * alpha);
    centered(
        &format!("LEVEL {}", level.number()),
        h * 0.38,
        u * 0.05,
        fade(DIM),
    );
    centered(level.name(), h * 0.47, u * 0.1, fade(WHITE));
    centered(level.tagline(), h * 0.53, u * 0.035, fade(DIM));
}

/// A strip along the bottom while the bot is playing.
pub fn draw_demo_banner() {
    let (w, h) = (screen_width(), screen_height());
    let u = unit();
    draw_rectangle(
        0.0,
        h - u * 0.075,
        w,
        u * 0.075,
        Color::new(0.0, 0.0, 0.0, 0.6),
    );
    centered(
        "THE BOT IS PLAYING     hold F: fast forward     Esc: pause",
        h - u * 0.025,
        u * 0.035,
        Color::new(1.0, 0.85, 0.25, 1.0),
    );
}

/// A short message in the top-middle of the window (volume changes).
pub fn draw_toast(text: &str) {
    let u = unit();
    let size = u * 0.04;
    let m = measure_text(text, None, size as u16, 1.0);
    let (x, y) = ((screen_width() - m.width) / 2.0, u * 0.09);
    draw_rectangle(
        x - size * 0.6,
        y - size * 1.1,
        m.width + size * 1.2,
        size * 1.7,
        Color::new(0.0, 0.0, 0.0, 0.65),
    );
    draw_text(text, x, y, size, WHITE);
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
    centered(
        "M: sound     - and =: volume     R: rain     E: effects",
        h * 0.62,
        u * 0.032,
        DIM,
    );
    // Who you will meet (the names live in bear-core, one constant for the pedestrian).
    let names: Vec<&str> = [
        EnemyKind::Crab,
        EnemyKind::Octopus,
        EnemyKind::Spider,
        EnemyKind::Junkie,
        EnemyKind::TechBro,
        EnemyKind::Barista,
        EnemyKind::Fishmonger,
        EnemyKind::Seagull,
        EnemyKind::Sailor,
        EnemyKind::Rat,
    ]
    .iter()
    .map(|k| k.display_name())
    .collect();
    centered("Locals", h * 0.74, u * 0.035, WHITE);
    for (i, line) in names.chunks(3).enumerate() {
        centered(
            &line.join("  -  "),
            h * (0.79 + 0.045 * i as f32),
            u * 0.03,
            DIM,
        );
    }
}
