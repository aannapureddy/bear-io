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
/// Text centred on a horizontal position.
fn centered_at(text: &str, cx: f32, y: f32, size: f32, color: Color) {
    let m = measure_text(text, None, size as u16, 1.0);
    draw_text(text, cx - m.width / 2.0, y, size, color);
}

fn centered(text: &str, y: f32, size: f32, color: Color) {
    let m = measure_text(text, None, size as u16, 1.0);
    draw_text(text, (screen_width() - m.width) / 2.0, y, size, color);
}

/// The title screen. `progress` is how many levels have been cleared (None for a fresh
/// save, which says "start" instead of "continue"); `confirm_new` asks the player to press N
/// again to erase their progress.
pub fn draw_title(visit: u32, level: LevelId, progress: Option<usize>, confirm_new: bool) {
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
    // Blink the prompt (steady when flashing is reduced).
    if crate::options::reduce_flash() || (get_time() * 1.6) as i64 % 2 == 0 {
        let prompt = if progress.is_some() {
            "Press Enter or click to continue"
        } else {
            "Press Enter or click to start"
        };
        centered(prompt, h * 0.72, u * 0.05, WHITE);
    }
    if let Some(cleared) = progress {
        centered(
            &format!("{cleared} of {} levels cleared", LevelId::ALL.len()),
            h * 0.79,
            u * 0.035,
            Color::new(0.36, 0.80, 0.46, 1.0),
        );
        let (text, color) = if confirm_new {
            (
                "Press N (or Y) again to erase your progress and start over",
                Color::new(1.0, 0.55, 0.45, 1.0),
            )
        } else {
            ("N or Y: new game", DIM)
        };
        centered(text, h * 0.85, u * 0.03, color);
    }
}

pub fn draw_char_select(selected: Hero, sprites: &Sprites) {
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
    centered(selected.blurb(), h * 0.875, u * 0.036, WHITE);
    centered(
        &format!("X ability: {}", selected.ability()),
        h * 0.92,
        u * 0.036,
        DIM,
    );
    centered(
        "A / D: hero     Enter: choose     Esc: back",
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
/// The colour of a medal (a dark socket when there is none).
pub fn medal_color(metal: Option<bear_core::medals::Metal>) -> Color {
    use bear_core::medals::Metal;
    match metal {
        Some(Metal::Bronze) => Color::new(0.80, 0.50, 0.25, 1.0),
        Some(Metal::Silver) => Color::new(0.80, 0.84, 0.90, 1.0),
        Some(Metal::Gold) => Color::new(1.0, 0.82, 0.22, 1.0),
        None => Color::new(0.17, 0.18, 0.26, 1.0),
    }
}

/// A medal disc centred at (x, y): a rim, the metal, and a shine.
pub fn draw_medal(x: f32, y: f32, r: f32, metal: Option<bear_core::medals::Metal>) {
    draw_circle(x, y, r, Color::new(0.05, 0.06, 0.12, 1.0));
    draw_circle(x, y, r * 0.84, medal_color(metal));
    if metal.is_some() {
        draw_circle(
            x - r * 0.25,
            y - r * 0.3,
            r * 0.2,
            Color::new(1.0, 1.0, 1.0, 0.55),
        );
    }
}

/// Progress shown under a result: golden beans for the level and levels cleared overall.
#[derive(Clone, Copy)]
pub struct Progress {
    /// Levels cleared in all.
    pub cleared: usize,
    /// Finds in the save for this level, counting this run's.
    pub saved: u32,
    /// How many the level hides (nothing is shown when it is none).
    pub total: u8,
    /// Found for the first time on this run.
    pub fresh: u32,
    /// Medal bits in the save for this level, counting this run's.
    pub medals: u8,
    /// Medal bits this run earned for the first time.
    pub fresh_medals: u8,
    /// Badge bits this run earned for the first time.
    pub fresh_badges: u8,
}

pub fn draw_results(
    hero: Hero,
    level: LevelId,
    s: RunStats,
    best: Option<u64>,
    new_best: bool,
    progress: Progress,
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
    centered(&level.cleared_line(hero.name()), h * 0.29, u * 0.04, DIM);
    let ticks = (get_time() * 60.0) as u64;
    if !sprites.draw_portrait(hero, ticks, w * 0.5, h * 0.50, u * 0.20) {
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
        let y = h * 0.57 + i as f32 * u * 0.058;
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
            h * 0.57 + 4.0 * u * 0.058 + u * 0.005,
            u * 0.05,
            color,
        );
    }
    let finds = progress;
    let cleared = progress.cleared;
    // The two medals, either side of the hero: beans on the left, time on the right.
    {
        use bear_core::medals::{best_bean_medal, best_time_medal};
        let sides = [
            (
                w * 0.5 - u * 0.32,
                "beans",
                best_bean_medal(progress.medals),
                progress.fresh_medals & 0b000_111 != 0,
            ),
            (
                w * 0.5 + u * 0.32,
                "time",
                best_time_medal(progress.medals),
                progress.fresh_medals & 0b111_000 != 0,
            ),
        ];
        for (mx, label, metal, fresh) in sides {
            let my = h * 0.395;
            draw_medal(mx, my, u * 0.05, metal);
            let name = match metal {
                Some(m) => format!("{} {}", m.name(), label),
                None => format!("no {label} medal"),
            };
            centered_at(
                &name,
                mx,
                my + u * 0.105,
                u * 0.032,
                if metal.is_some() { WHITE } else { DIM },
            );
            if fresh {
                centered_at(
                    "NEW",
                    mx,
                    my - u * 0.07,
                    u * 0.04,
                    Color::new(1.0, 0.85, 0.25, 1.0),
                );
            }
        }
    }
    if finds.total > 0 {
        let gold = Color::new(1.0, 0.85, 0.25, 1.0);
        let (text, color) = if finds.fresh > 0 {
            (
                format!(
                    "GOLDEN BEANS  {} of {}  (+{} NEW)",
                    finds.saved, finds.total, finds.fresh
                ),
                gold,
            )
        } else {
            (
                format!("Golden beans  {} of {}", finds.saved, finds.total),
                DIM,
            )
        };
        centered(
            &text,
            h * 0.57 + 4.0 * u * 0.058 + u * 0.058,
            u * 0.036,
            color,
        );
    }
    // Badges won for the first time on this run.
    let names: Vec<&str> = bear_core::badges::Badge::ALL
        .into_iter()
        .filter(|b| progress.fresh_badges & b.bit() != 0)
        .map(|b| b.name())
        .collect();
    if !names.is_empty() {
        centered(
            &format!("BADGE  {}", names.join("  -  ")),
            h * 0.862,
            u * 0.036,
            Color::new(0.55, 0.85, 0.90, 1.0),
        );
    }
    // The touch buttons take the bottom strip: no hint line or progress stars under them.
    if crate::devices::touch_mode() {
        return;
    }
    // Progress through the whole game: a star per level, lit once cleared.
    let total = LevelId::ALL.len();
    let gap = u * 0.055;
    let x0 = w * 0.5 - gap * (total as f32 - 1.0) / 2.0;
    for i in 0..total {
        let lit = i < cleared || LevelId::ALL[i] == level;
        let color = if lit {
            Color::new(1.0, 0.85, 0.25, 1.0)
        } else {
            Color::new(0.25, 0.27, 0.36, 1.0)
        };
        draw_poly(x0 + gap * i as f32, h * 0.895, 5, u * 0.02, 18.0, color);
    }
    centered(
        &format!("{cleared} of {total} levels cleared"),
        h * 0.935,
        u * 0.028,
        DIM,
    );
    let hint = match level.next() {
        Some(next) => format!(
            "Enter: next level ({})    Q / E: swap hero    R: replay    Esc: map",
            next.name()
        ),
        None => "Enter: the ending     R: replay     Esc: map".to_string(),
    };
    centered(&hint, h * 0.98, u * 0.03, DIM);
}

/// The ending: the epilogue one line at a time over a dawn behind the Mountain, then the
/// credits scrolling up and repeating. `secs` is the time since the ending began.
pub fn draw_ending(hero: Hero, secs: f32, sprites: &Sprites) {
    let (w, h) = (screen_width(), screen_height());
    let u = unit();
    // A dawn that brightens over the first twenty seconds: stacked bands from night to peach.
    let dawn = (secs / 20.0).min(1.0);
    let bands = 24;
    for i in 0..bands {
        let f = i as f32 / bands as f32;
        let night = (0.07 + 0.05 * f, 0.08 + 0.08 * f, 0.18 + 0.10 * f);
        let day = (0.30 + 0.65 * f, 0.42 + 0.38 * f, 0.62 + 0.18 * f);
        let c = Color::new(
            night.0 + (day.0 - night.0) * dawn,
            night.1 + (day.1 - night.1) * dawn,
            night.2 + (day.2 - night.2) * dawn,
            1.0,
        );
        draw_rectangle(0.0, h * f, w, h / bands as f32 + 1.0, c);
    }
    // The sun climbs behind the Mountain.
    draw_circle(
        w * 0.5,
        h * (0.78 - 0.30 * dawn),
        u * 0.09,
        Color::new(1.0, 0.92, 0.62, 0.9),
    );
    let base = h * 0.86;
    draw_triangle(
        vec2(w * 0.5 - u * 0.55, base),
        vec2(w * 0.5 + u * 0.55, base),
        vec2(w * 0.5, h * 0.42),
        Color::new(0.30, 0.33, 0.48, 1.0),
    );
    draw_triangle(
        vec2(w * 0.5 - u * 0.14, h * 0.56),
        vec2(w * 0.5 + u * 0.14, h * 0.56),
        vec2(w * 0.5, h * 0.42),
        WHITE,
    );
    draw_rectangle(0.0, base, w, h - base, Color::new(0.12, 0.20, 0.16, 1.0));
    let ticks = (secs * 60.0) as u64;
    if !sprites.draw_portrait(hero, ticks, w * 0.5, base + u * 0.02, u * 0.16) {
        draw_rectangle(
            w * 0.5 - u * 0.04,
            base - u * 0.12,
            u * 0.08,
            u * 0.14,
            hero_color(hero),
        );
    }

    let ink = Color::new(0.05, 0.06, 0.12, 0.55);
    let epilogue = bear_core::credits::EPILOGUE;
    let epilogue_secs = epilogue.len() as f32 * 3.0 + 2.0;
    if secs < epilogue_secs {
        // One line fades in every three seconds and they stay.
        for (i, line) in epilogue.iter().enumerate() {
            let alpha = ((secs - i as f32 * 3.0) / 1.0).clamp(0.0, 1.0);
            if alpha > 0.0 {
                let y = h * 0.12 + i as f32 * u * 0.075;
                let m = measure_text(line, None, (u * 0.05) as u16, 1.0);
                draw_rectangle(
                    (w - m.width) / 2.0 - u * 0.02,
                    y - u * 0.045,
                    m.width + u * 0.04,
                    u * 0.065,
                    Color::new(ink.r, ink.g, ink.b, ink.a * alpha),
                );
                centered(line, y, u * 0.05, Color::new(1.0, 1.0, 1.0, alpha));
            }
        }
    } else {
        // The credits scroll up from below and start over once they have gone past.
        let lines = bear_core::credits::credit_lines();
        let step = u * 0.062;
        let total = lines.len() as f32 * step + h;
        let offset = ((secs - epilogue_secs) * u * 0.07) % total;
        for (i, (heading, text)) in lines.iter().enumerate() {
            let y = h * 1.02 + i as f32 * step - offset;
            if y < -step || y > h * 1.05 || text.is_empty() {
                continue;
            }
            let (size, color) = if *heading {
                (u * 0.05, Color::new(1.0, 0.85, 0.25, 1.0))
            } else {
                (u * 0.04, WHITE)
            };
            let m = measure_text(text, None, size as u16, 1.0);
            draw_rectangle(
                (w - m.width) / 2.0 - u * 0.02,
                y - size * 0.85,
                m.width + u * 0.04,
                size * 1.2,
                ink,
            );
            centered(text, y, size, color);
        }
    }
    centered(
        "Enter: play again     Esc: back to the map",
        h * 0.975,
        u * 0.03,
        Color::new(1.0, 1.0, 1.0, 0.8),
    );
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
    centered("PAUSED", h * 0.38, u * 0.12, WHITE);
    centered(
        "Esc or Enter: resume     Backspace: quit to title",
        h * 0.47,
        u * 0.04,
        DIM,
    );
    centered(
        "M: sound     - and =: volume     R: rain     E: effects",
        h * 0.54,
        u * 0.032,
        DIM,
    );
    let opts = crate::options::get();
    let on = |b: bool| if b { "on" } else { "off" };
    centered(
        &format!(
            "V: reduce flashing ({})     T: bigger touch buttons ({})",
            on(opts.reduce_flash),
            on(opts.big_touch)
        ),
        h * 0.595,
        u * 0.032,
        Color::new(0.95, 0.85, 0.45, 1.0),
    );
    centered(
        "S: duck     S + Space in the air: ground-pound     Umbrella: hold Space to glide",
        h * 0.65,
        u * 0.03,
        Color::new(0.55, 0.85, 0.90, 1.0),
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
    // The touch buttons sit along the bottom edge: leave the list out under them.
    if crate::devices::touch_mode() {
        return;
    }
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
