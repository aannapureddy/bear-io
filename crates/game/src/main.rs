mod debug;
mod render;
mod screens;
mod sprites;
mod view;

use bear_core::{
    hero_pose, Animator, FixedStepper, Flow, FlowEvent, Hero, HeroPose, Input, Screen, Tilemap,
    UiInput, World,
};
use macroquad::prelude::*;
use view::PixelView;

const LEVEL1: &str = include_str!("../../../assets/levels/level1.txt");
#[cfg(not(target_arch = "wasm32"))]
const GREYBOX: &str = include_str!("../../../assets/levels/greybox.txt");

/// Level 1, or (native only) the greybox test level with `BEARIO_LEVEL=greybox`.
fn level_source() -> &'static str {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("BEARIO_LEVEL").as_deref() == Ok("greybox") {
        return GREYBOX;
    }
    LEVEL1
}

fn window_conf() -> Conf {
    Conf {
        window_title: "bear-io".to_owned(),
        // 3x the internal 320x180 view.
        window_width: 960,
        window_height: 540,
        high_dpi: true,
        // Render targets (our 320x180 pixel view) need WebGL2 in the browser.
        platform: miniquad::conf::Platform {
            webgl_version: miniquad::conf::WebGLVersion::WebGL2,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Sample held gameplay keys (WASD or arrows, Space, X).
fn read_input() -> Input {
    Input {
        left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
        right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
        jump: is_key_down(KeyCode::Space),
        x: is_key_down(KeyCode::X),
    }
}

/// Menu key presses this frame. Confirm is Enter or a click (not Space, which
/// is jump: confirming with it would hop the hero at spawn).
fn read_ui() -> UiInput {
    UiInput {
        confirm: is_key_pressed(KeyCode::Enter) || is_mouse_button_pressed(MouseButton::Left),
        left: is_key_pressed(KeyCode::A) || is_key_pressed(KeyCode::Left),
        right: is_key_pressed(KeyCode::D) || is_key_pressed(KeyCode::Right),
        cancel: is_key_pressed(KeyCode::Escape),
        quit: is_key_pressed(KeyCode::Backspace),
    }
}

/// One run of the level: the world plus its frame pacing.
struct Game {
    world: World,
    stepper: FixedStepper,
    /// Keys seen since the last simulation step. On a 120 Hz display only every
    /// other frame runs a step, and without this a very short tap could fall
    /// entirely on a frame with no step and be lost.
    latch: Input,
    /// Restarts the hero's clip whenever their pose changes.
    hero_anim: Animator<HeroPose>,
    /// Rain streaks on/off (R).
    rain: bool,
}

impl Game {
    fn new(hero: Hero) -> Self {
        let level = Tilemap::parse(level_source()).expect("the level file is valid");
        Self {
            world: World::new(level, hero),
            stepper: FixedStepper::new(),
            latch: read_input(),
            hero_anim: Animator::default(),
            rain: true,
        }
    }

    /// The hero's pose now, and how many steps it has been showing.
    fn hero_look(&mut self, sprites: &sprites::Sprites) -> render::HeroLook {
        let w = &self.world;
        let pose = hero_pose(
            w.player(),
            w.ability(),
            w.hero(),
            w.tuning().hurt_invuln_frames,
        );
        let ticks = self.hero_anim.update(pose, w.tick());
        render::HeroLook {
            clip: sprites.hero_clip(w.hero(), w.player().tier, pose),
            ticks,
        }
    }

    /// Forget keys from before a pause so they cannot fire on resume.
    fn resumed(&mut self) {
        self.latch = read_input();
    }

    /// Developer shortcuts while the overlay is on: F2 takes a hit, F3 cycles
    /// the tier, F4 warps ahead (Act 2, Act 3, the boss door, then back).
    fn debug_keys(&mut self) {
        if is_key_pressed(KeyCode::F4) {
            const STOPS: [i32; 4] = [3, 100, 280, 368];
            let here = (self.world.player().pos.x / 16.0) as i32;
            let next = STOPS
                .iter()
                .find(|&&c| c > here + 2)
                .copied()
                .unwrap_or(STOPS[0]);
            self.world.debug_warp(next, 9);
        }
        if is_key_pressed(KeyCode::F2) {
            let _events = self.world.hurt_player();
        }
        if is_key_pressed(KeyCode::F3) {
            self.world.set_player_tier(self.world.player().tier.cycle());
        }
    }

    fn update(&mut self) {
        let now = read_input();
        self.latch = self.latch.merge(now);
        // Fixed 60 Hz simulation, independent of the display refresh rate.
        let steps = self.stepper.advance(get_frame_time() as f64);
        for i in 0..steps {
            let input = if i == 0 { self.latch } else { now };
            let _events = self.world.step(&input); // consumed by audio/render in later issues
        }
        if steps > 0 {
            self.latch = now;
        }
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let view = PixelView::new();
    let sprites = sprites::Sprites::load();
    let mut flow = Flow::new();
    let mut game: Option<Game> = None;
    let mut show_debug = false;

    loop {
        if is_key_pressed(KeyCode::F1) || is_key_pressed(KeyCode::GraveAccent) {
            show_debug = !show_debug;
        }

        let before = flow.screen;
        match flow.handle(read_ui()) {
            // A key press or click: the browser now allows audio to start.
            // The audio system (issue #40) hooks in here.
            Some(FlowEvent::StartPressed) => {}
            Some(FlowEvent::BeginLevel(hero)) => game = Some(Game::new(hero)),
            Some(FlowEvent::ReturnedToTitle) => game = None,
            None => {}
        }
        if before == Screen::Paused && flow.screen == Screen::Playing {
            if let Some(g) = game.as_mut() {
                g.resumed();
            }
        }

        if flow.is_simulating() {
            if let Some(g) = game.as_mut() {
                if show_debug {
                    g.debug_keys();
                }
                if is_key_pressed(KeyCode::R) {
                    g.rain = !g.rain;
                }
                g.update();
                if g.world.is_won() {
                    flow.win();
                }
            }
        }

        match (flow.screen, game.as_mut()) {
            (Screen::Title, _) => screens::draw_title(),
            (Screen::Results, Some(g)) => screens::draw_results(flow.hero, g.world.stats()),
            (Screen::Results, None) => screens::draw_title(),
            (Screen::CharSelect, _) => screens::draw_char_select(flow.hero),
            (Screen::Playing | Screen::Paused, Some(g)) => {
                let cam = g.world.camera();
                // A boss hit rattles the whole screen.
                let rattle = g.world.shake();
                let wob = if g.world.tick() % 2 == 0 { 1.0 } else { -1.0 };
                view.begin_world(cam.x + wob * rattle, cam.y - wob * rattle * 0.5);
                let look = g.hero_look(&sprites);
                render::draw_world(&g.world, &sprites, look);
                if g.rain {
                    render::draw_rain(g.world.camera(), g.world.tick());
                }
                if show_debug {
                    debug::draw_hitboxes(&g.world);
                }
                view.begin_hud();
                render::draw_hud(&g.world);
                view.end();
                if show_debug {
                    debug::draw_hud(&g.world);
                }
                if flow.screen == Screen::Paused {
                    screens::draw_pause_overlay();
                } else if g.world.is_dead() {
                    screens::draw_death_line(g.world.stats().deaths);
                }
            }
            // Unreachable by construction (BeginLevel always creates a game).
            (Screen::Playing | Screen::Paused, None) => screens::draw_title(),
        }
        next_frame().await;
    }
}
