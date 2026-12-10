//! A native-only smoke run (`make smoke`): the real game, window and all, plays each level's
//! recorded bot run at speed and saves screenshots along the way. It exists because the unit
//! tests cannot draw: a table that was too small for the enemy kinds crashed the first frame
//! of the real game and nothing noticed. If any frame of any level panics, this run does.
//!
//! `BEARIO_SMOKE=<level slug>[:<hero>]` plays that bot run; `BEARIO_SMOKE=screens` shows the
//! title, the hero choice, the map and the ending. `BEARIO_SHOTS=<dir>` says where the
//! pictures go (default `target/smoke`).

use bear_core::{Hero, LevelId};
use macroquad::prelude::*;

/// Pictures per level run.
const SHOTS: u64 = 8;

/// What the smoke run is doing.
pub enum Plan {
    /// Watch the bot beat this level as this hero.
    Level(LevelId, Hero),
    /// Walk through the menu screens.
    Screens,
}

pub struct Smoke {
    pub plan: Plan,
    dir: String,
    /// Ticks (or frames, for the screens) at which to take the next pictures.
    next: u64,
    taken: u32,
}

/// Is a smoke run on? (Checked every frame to speed the bot up, so keep it cheap.)
pub fn active() -> bool {
    use std::sync::OnceLock;
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("BEARIO_SMOKE").is_ok())
}

impl Smoke {
    pub fn from_env() -> Option<Self> {
        let spec = std::env::var("BEARIO_SMOKE").ok()?;
        let dir = std::env::var("BEARIO_SHOTS").unwrap_or_else(|_| "target/smoke".to_string());
        std::fs::create_dir_all(&dir).expect("the pictures folder");
        let plan = if spec == "screens" {
            Plan::Screens
        } else {
            let (slug, hero) = spec.split_once(':').unwrap_or((spec.as_str(), "murpin"));
            let level = LevelId::ALL
                .into_iter()
                .find(|l| l.slug() == slug)
                .unwrap_or_else(|| panic!("no level called {slug}"));
            let hero = Hero::ALL
                .into_iter()
                .find(|h| format!("{h:?}").to_lowercase() == hero)
                .unwrap_or_else(|| panic!("no hero called {hero}"));
            Plan::Level(level, hero)
        };
        Some(Self {
            plan,
            dir,
            next: 200,
            taken: 0,
        })
    }

    /// Is it time for a picture? `now` counts ticks, and `total` is how many there will be.
    pub fn due(&self, now: u64, total: u64) -> bool {
        self.taken < SHOTS as u32 && now >= self.next.min(total.saturating_sub(30))
    }

    /// Save the picture of what is on the screen now, then work out when the next one is due.
    pub fn shoot(&mut self, name: &str, total: u64) {
        let path = format!("{}/{name}_{}.png", self.dir, self.taken + 1);
        get_screen_data().export_png(&path);
        self.taken += 1;
        let span = total.saturating_sub(230).max(SHOTS);
        self.next += span / (SHOTS - 1).max(1);
    }

    /// Save the picture of what is on the screen now as `<dir>/<file>.png`.
    pub fn snap(&mut self, file: &str) {
        get_screen_data().export_png(&format!("{}/{file}.png", self.dir));
        self.taken += 1;
    }

    pub fn taken(&self) -> u32 {
        self.taken
    }

    pub fn dir(&self) -> &str {
        &self.dir
    }
}
