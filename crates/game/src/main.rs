mod audio;
mod debug;
mod devices;
mod map;
mod options;
mod render;
mod screens;
#[cfg(not(target_arch = "wasm32"))]
mod smoke;
mod sprites;
mod storage;
mod view;

use bear_core::{
    ambient_cue, cue_for, demo_for, format_time, hero_pose, music_for, Animator, Cue, Demo,
    FixedStepper, Flow, FlowEvent, Hero, HeroPose, Input, Juice, LevelId, Music, Screen, SpawnKind,
    Tilemap, World,
};
use macroquad::prelude::*;
use view::PixelView;

#[cfg(not(target_arch = "wasm32"))]
const GREYBOX: &str = include_str!("../../../assets/levels/greybox.txt");

/// The level's map, or (native only) the greybox test level with `BEARIO_LEVEL=greybox`.
fn level_source(level: LevelId) -> &'static str {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::var("BEARIO_LEVEL").as_deref() == Ok("greybox") {
        return GREYBOX;
    }
    level.source()
}

/// Is this a native smoke run (`make smoke`)? It plays the bot at speed.
fn smoke_on() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        smoke::active()
    }
    #[cfg(target_arch = "wasm32")]
    {
        false
    }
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

use devices::{input as read_input, ui as read_ui};

/// Which touch buttons belong on the current screen.
fn touch_layer(flow: &Flow, game: Option<&Game>) -> bear_core::touch::Layer {
    use bear_core::touch::Layer;
    match flow.screen {
        Screen::Title => Layer::Title,
        Screen::CharSelect => Layer::Choose,
        Screen::Map => Layer::Map,
        Screen::Results => Layer::Results,
        Screen::Ending => Layer::Ending,
        Screen::Paused => Layer::Pause,
        Screen::Playing if game.is_some_and(|g| g.demo.is_some()) => Layer::Watch,
        Screen::Playing => Layer::Play,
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
    /// Particles and hit-stop (E turns them all off).
    juice: Juice,
    level: LevelId,
    /// Frames left to show the level's title card.
    card: u16,
    /// The bot's recorded run, when watching it play instead of playing.
    demo: Option<Demo>,
}

impl Game {
    fn new(hero: Hero, level: LevelId) -> Self {
        let map = Tilemap::parse(level_source(level)).expect("the level file is valid");
        Self {
            level,
            card: 150,
            world: World::new(map, hero),
            stepper: FixedStepper::new(),
            latch: read_input(),
            hero_anim: Animator::default(),
            rain: true,
            juice: Juice::new(),
            demo: None,
        }
    }

    /// A world played by the bot's recorded run for `hero` on `level`.
    fn new_demo(hero: Hero, level: LevelId) -> Self {
        let mut game = Self::new(hero, level);
        game.demo = demo_for(level, hero);
        game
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
    /// the tier, F4 warps ahead (each checkpoint, then the boss door, then back to the start).
    fn debug_keys(&mut self) {
        if is_key_pressed(KeyCode::F7) {
            self.world.debug_give_umbrella();
        }
        if is_key_pressed(KeyCode::F4) {
            // The start, every checkpoint flag and the tile before the boss door, in map order:
            // whatever the level, F4 walks you through its acts.
            let mut stops: Vec<(i32, i32)> = self
                .world
                .map()
                .spawns()
                .iter()
                .filter_map(|s| match s.kind {
                    SpawnKind::Player | SpawnKind::Checkpoint => Some((s.col, s.row)),
                    SpawnKind::BossDoor => Some((s.col - 2, s.row)),
                    _ => None,
                })
                .collect();
            stops.sort_unstable();
            let here = (self.world.player().pos.x / 16.0) as i32;
            if let Some(&(col, row)) = stops.iter().find(|&&(c, _)| c > here + 2).or(stops.first())
            {
                self.world.debug_warp(col, row);
            }
        }
        if is_key_pressed(KeyCode::F2) {
            let _events = self.world.hurt_player();
        }
        if is_key_pressed(KeyCode::F3) {
            self.world.set_player_tier(self.world.player().tier.cycle());
        }
    }

    /// Run the steps due this frame; returns what happened, for the sound to react to.
    fn update(&mut self) -> Vec<bear_core::Event> {
        let mut events = Vec::new();
        let now = read_input();
        self.latch = self.latch.merge(now);
        // Fixed 60 Hz simulation, independent of the display refresh rate.
        // Watching the bot: hold F to fast-forward.
        let speed = if self.demo.is_some()
            && (is_key_down(KeyCode::F) || devices::fast_forward() || smoke_on())
        {
            4.0
        } else {
            1.0
        };
        let steps = self.stepper.advance(get_frame_time() as f64 * speed);
        for i in 0..steps {
            // The bot's keys are looked up by tick, so hit-stop pauses cannot throw them off.
            let input = match &self.demo {
                Some(demo) => demo.input_at(self.world.tick()),
                None if i == 0 => self.latch,
                None => now,
            };
            // A heavy hit freezes the world for a few frames.
            if self.juice.frozen() {
                continue;
            }
            let step_events = self.world.step(&input);
            self.juice.react(&step_events, &self.world);
            self.juice.step();
            events.extend(step_events);
        }
        if steps > 0 {
            self.latch = now;
        }
        events
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let view = PixelView::new();
    let sprites = sprites::Sprites::load();
    let mut flow = Flow::new();
    // The last hero and best time, remembered between visits (never fatal if unavailable).
    let mut save = storage::load();
    options::set(save.options());
    if let Some(hero) = save.hero {
        flow.hero = hero;
    }
    if let Some(level) = save.level {
        flow.level = level;
    }
    let mut new_best = false;
    // Golden finds this win turned up for the first time (bits), for the results screen.
    let mut new_finds = 0u8;
    // Medal bits this win earned for the first time.
    let mut new_medals = 0u8;
    // Badge bits this win earned for the first time.
    let mut new_badges = 0u8;
    let mut game: Option<Game> = None;
    let mut show_debug = false;
    let mut audio = audio::Audio::new();
    // Debug: open every level on the map (F5 with the overlay on, or BEARIO_UNLOCK=1 natively).
    #[cfg(not(target_arch = "wasm32"))]
    let mut unlock_all = std::env::var("BEARIO_UNLOCK").is_ok() || smoke::active();
    #[cfg(target_arch = "wasm32")]
    let mut unlock_all = false;
    // When the player last pressed N on the title (a second press within a few seconds starts
    // a new game), and when the ending began (for its timings).
    let mut new_game_asked: Option<f64> = None;
    let mut ending_started = 0.0f64;
    // Where the hero stands on the overworld; it glides toward the highlighted level.
    let mut map_token = flow.level.map_pos();
    let mut last_ambient: Option<u64> = None;
    // Counts returns to the title, so its line changes each visit.
    let mut visits: u32 = 0;
    // A short on-screen message (the effects switch) and the frames left to show it.
    let mut notice: (String, u16) = (String::new(), 0);
    // A smoke run goes straight into the bot's run of one level (or through the menus).
    #[cfg(not(target_arch = "wasm32"))]
    let mut smoke = smoke::Smoke::from_env();
    #[cfg(not(target_arch = "wasm32"))]
    let mut smoke_frame = 0u64;
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(smoke::Smoke {
        plan: smoke::Plan::Level(level, hero),
        ..
    }) = &smoke
    {
        flow.hero = *hero;
        flow.level = *level;
        flow.screen = Screen::Playing;
        flow.demo = true;
        game = Some(Game::new_demo(*hero, *level));
    }

    loop {
        if is_key_pressed(KeyCode::F1) || is_key_pressed(KeyCode::GraveAccent) {
            show_debug = !show_debug;
        }

        if show_debug && is_key_pressed(KeyCode::F5) {
            unlock_all = !unlock_all;
            notice = (
                if unlock_all {
                    "ALL LEVELS OPEN  (F5)"
                } else {
                    "LEVELS LOCKED AGAIN  (F5)"
                }
                .to_string(),
                90,
            );
        }
        if show_debug && is_key_pressed(KeyCode::F6) {
            flow.show_ending();
        }
        flow.set_unlocked(save.unlocked_count(unlock_all));
        devices::begin_frame(touch_layer(&flow, game.as_ref()));
        let ui = read_ui();
        // The accessibility switches live on the pause screen.
        if flow.screen == Screen::Paused && (ui.reduce_flash || ui.big_touch) {
            let mut o = save.options();
            o.reduce_flash ^= ui.reduce_flash;
            o.big_touch ^= ui.big_touch;
            if save.set_options(o) {
                options::set(o);
                storage::store(&save);
            }
        }
        // N (or the pad's Y) twice on the title erases progress (the second press must come
        // within 4 seconds).
        if flow.screen == Screen::Title
            && save.has_progress()
            && (is_key_pressed(KeyCode::N) || ui.watch)
        {
            match new_game_asked {
                Some(at) if get_time() - at < 4.0 => {
                    save.new_game();
                    storage::store(&save);
                    flow.level = LevelId::Market;
                    new_game_asked = None;
                    notice = ("NEW GAME".to_string(), 90);
                }
                _ => new_game_asked = Some(get_time()),
            }
        }

        let before = flow.screen;
        match flow.handle(ui) {
            // A key press or click: the browser now allows audio, so decode the sounds.
            // Nothing plays or even loads before this.
            Some(FlowEvent::StartPressed) => {
                // Continue: the map starts on the first level not beaten yet.
                if save.has_progress() {
                    flow.level = save.continue_level();
                }
                new_game_asked = None;
                audio.unlock().await;
                audio.play(Cue::UiConfirm);
            }
            Some(
                event @ (FlowEvent::BeginLevel(hero, level) | FlowEvent::BeginDemo(hero, level)),
            ) => {
                if save.set_hero(hero) | save.set_level(level) {
                    storage::store(&save);
                }
                audio.unlock().await; // in case the title press was skipped
                audio.play(Cue::UiConfirm);
                game = Some(if matches!(event, FlowEvent::BeginDemo(..)) {
                    Game::new_demo(hero, level)
                } else {
                    Game::new(hero, level)
                });
            }
            Some(FlowEvent::ReturnedToTitle) => {
                game = None;
                visits += 1;
            }
            None => {}
        }
        if before == Screen::Map
            && flow.screen == Screen::Map
            && ui.confirm
            && !flow.level_is_open()
        {
            notice = ("LOCKED: CLEAR THE LEVEL BEFORE IT FIRST".to_string(), 90);
        }
        if before != Screen::Ending && flow.screen == Screen::Ending {
            ending_started = get_time();
        }
        if before != Screen::Map && flow.screen == Screen::Map {
            map_token = flow.level.map_pos();
        }
        if before == Screen::Playing && flow.screen == Screen::Paused {
            audio.play(Cue::UiPause);
        }
        if before == Screen::Paused && flow.screen == Screen::Playing {
            audio.play(Cue::UiResume);
            if let Some(g) = game.as_mut() {
                g.resumed();
            }
        }
        audio.adjust(
            is_key_pressed(KeyCode::M),
            is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd),
            is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract),
        );

        if flow.is_simulating() {
            if let Some(g) = game.as_mut() {
                if show_debug {
                    g.debug_keys();
                }
                if is_key_pressed(KeyCode::R) {
                    g.rain = !g.rain;
                }
                if is_key_pressed(KeyCode::E) {
                    let on = !g.juice.enabled();
                    g.juice.set_enabled(on);
                    notice = (
                        if on {
                            "EFFECTS ON  (E)"
                        } else {
                            "EFFECTS OFF  (E)"
                        }
                        .to_string(),
                        90,
                    );
                }
                for event in g.update() {
                    if let Some(cue) = cue_for(&event) {
                        audio.play(cue);
                    }
                }
                // The place's own sounds, once per tick even when frames outrun the sim.
                if last_ambient != Some(g.world.tick()) {
                    last_ambient = Some(g.world.tick());
                    if let Some(cue) = ambient_cue(&g.world, g.level.theme()) {
                        audio.play(cue);
                    }
                }
                if flow.demo {
                    // The bot's run never counts: no results, no best time.
                    let over = g.demo.as_ref().is_none_or(|d| d.is_over(g.world.tick()));
                    if g.world.is_won() || over {
                        let frames = g.world.stats().frames;
                        notice = (
                            if g.world.is_won() {
                                format!("THE BOT FINISHED IN {}", format_time(frames))
                            } else {
                                "THE BOT RAN OUT OF MOVES".to_string()
                            },
                            240,
                        );
                        flow.end_demo();
                        game = None;
                    }
                } else if g.world.is_won() && flow.screen == Screen::Playing {
                    let stats = g.world.stats();
                    let record = save.record_run(g.level, stats.frames, stats.beans);
                    new_best = record.time;
                    new_finds = stats.finds & !save.finds_for(g.level);
                    let found_more = save.record_finds(g.level, stats.finds);
                    new_medals = bear_core::medals::earned(g.level, stats.frames, stats.beans)
                        & !save.medals_for(g.level);
                    let more_medals = save.add_medals(g.level, new_medals);
                    new_badges = bear_core::badges::earned(&stats) & !save.badges();
                    let more_badges = save.add_badges(new_badges);
                    if record.changed() || found_more || more_medals || more_badges {
                        storage::store(&save);
                    }
                    flow.win();
                }
            }
        }
        // Music follows the game: the level loop, the Binky mix, the boss track; silent on
        // the menus, the pause screen and the results.
        let track = match (flow.screen, game.as_ref()) {
            (Screen::Playing, Some(g)) => music_for(&g.world, g.level.theme()),
            _ => Music::Silence,
        };
        audio.set_music(track);

        match (flow.screen, game.as_mut()) {
            (Screen::Title, _) => {
                let confirming = new_game_asked.is_some_and(|at| get_time() - at < 4.0);
                let progress = save.has_progress().then(|| save.cleared_count());
                screens::draw_title(visits, flow.level, progress, confirming);
            }
            (Screen::Ending, _) => {
                screens::draw_ending(flow.hero, (get_time() - ending_started) as f32, &sprites);
            }
            (Screen::Results, Some(g)) => screens::draw_results(
                flow.hero,
                flow.level,
                g.world.stats(),
                save.best_for(flow.level),
                new_best,
                screens::Progress {
                    cleared: save.cleared_count(),
                    saved: save.find_count(flow.level),
                    total: g.world.finds().1,
                    fresh: new_finds.count_ones(),
                    medals: save.medals_for(flow.level),
                    fresh_medals: new_medals,
                    fresh_badges: new_badges,
                },
                &sprites,
            ),
            (Screen::Results, None) => screens::draw_title(visits, flow.level, None, false),
            (Screen::CharSelect, _) => screens::draw_char_select(flow.hero, &sprites),
            (Screen::Map, _) => {
                let goal = flow.level.map_pos();
                map_token.0 += (goal.0 - map_token.0) * 0.12;
                map_token.1 += (goal.1 - map_token.1) * 0.12;
                map::draw_map(
                    flow.level,
                    flow.hero,
                    map_token,
                    &save,
                    flow.unlocked,
                    flow.can_watch(),
                    &sprites,
                );
            }
            (Screen::Playing | Screen::Paused, Some(g)) => {
                let cam = g.world.camera();
                // A boss hit rattles the whole screen.
                let rattle = if g.juice.enabled() && !options::reduce_flash() {
                    g.world.shake()
                } else {
                    0.0
                };
                let wob = if g.world.tick() % 2 == 0 { 1.0 } else { -1.0 };
                view.begin_world(cam.x + wob * rattle, cam.y - wob * rattle * 0.5);
                let look = g.hero_look(&sprites);
                render::draw_world(&g.world, &sprites, look, g.level.theme());
                render::draw_particles(&g.juice);
                if g.rain {
                    render::draw_rain(g.world.camera(), g.world.tick(), g.level.theme());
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
                    screens::draw_death_line(g.world.stats().deaths, g.level);
                }
                if g.demo.is_some() {
                    screens::draw_demo_banner();
                }
                if g.card > 0 && flow.screen == Screen::Playing {
                    g.card -= 1;
                    screens::draw_level_card(g.level, g.card);
                }
            }
            // Unreachable by construction (BeginLevel always creates a game).
            (Screen::Playing | Screen::Paused, None) => {
                screens::draw_title(visits, flow.level, None, false)
            }
        }
        devices::draw_touch(touch_layer(&flow, game.as_ref()));
        if notice.1 > 0 {
            notice.1 -= 1;
            screens::draw_toast(&notice.0);
        } else if let Some(text) = audio.toast() {
            screens::draw_toast(&text);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(s) = smoke.as_mut() {
            smoke_frame += 1;
            if get_time() > 600.0 {
                eprintln!("SMOKE FAILED: still running after ten minutes");
                std::process::exit(2);
            }
            match s.plan {
                smoke::Plan::Level(level, hero) => match game.as_ref() {
                    Some(g) => {
                        let total = g.demo.as_ref().map_or(0, |d| d.ticks());
                        if flow.screen == Screen::Playing && s.due(g.world.tick(), total) {
                            s.shoot(
                                &format!("{}_{}", level.slug(), format!("{hero:?}").to_lowercase()),
                                total,
                            );
                        }
                    }
                    None => {
                        println!(
                            "SMOKE ok: {} / {hero:?}, {} pictures in {}",
                            level.slug(),
                            s.taken(),
                            s.dir()
                        );
                        std::process::exit(0);
                    }
                },
                smoke::Plan::Screens => match smoke_frame {
                    40 => {
                        s.snap("title");
                        flow.screen = Screen::CharSelect;
                    }
                    80 => {
                        s.snap("hero");
                        flow.screen = Screen::Map;
                    }
                    200 => {
                        s.snap("map");
                        flow.show_ending();
                    }
                    600 => {
                        s.snap("ending");
                        println!("SMOKE ok: menus, {} pictures in {}", s.taken(), s.dir());
                        std::process::exit(0);
                    }
                    _ => {}
                },
            }
        }
        next_frame().await;
    }
}
