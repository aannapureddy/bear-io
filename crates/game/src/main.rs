mod debug;
mod render;
mod view;

use bear_core::{FixedStepper, Input, Tilemap, World};
use macroquad::prelude::*;
use view::PixelView;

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

/// Sample held keys (WASD or arrows, Space, X).
fn read_input() -> Input {
    Input {
        left: is_key_down(KeyCode::A) || is_key_down(KeyCode::Left),
        right: is_key_down(KeyCode::D) || is_key_down(KeyCode::Right),
        jump: is_key_down(KeyCode::Space),
        x: is_key_down(KeyCode::X),
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let view = PixelView::new();
    let level = Tilemap::parse(include_str!("../../../assets/levels/greybox.txt"))
        .expect("assets/levels/greybox.txt is valid");
    let mut world = World::new(level);
    let mut stepper = FixedStepper::new();
    // Keys seen since the last simulation step. On a 120 Hz display only every
    // other frame runs a step, and without this a very short tap could fall
    // entirely on a frame with no step and be lost.
    let mut latch = Input::default();
    let mut show_debug = false;

    loop {
        if is_key_pressed(KeyCode::F1) || is_key_pressed(KeyCode::GraveAccent) {
            show_debug = !show_debug;
        }
        let now = read_input();
        latch = latch.merge(now);

        // Fixed 60 Hz simulation, independent of the display refresh rate.
        let steps = stepper.advance(get_frame_time() as f64);
        for i in 0..steps {
            let input = if i == 0 { latch } else { now };
            let _events = world.step(&input); // consumed by audio/render in later issues
        }
        if steps > 0 {
            latch = now;
        }

        let cam = world.camera();
        view.begin_world(cam.x, cam.y);
        render::draw_world(&world);
        if show_debug {
            debug::draw_hitboxes(&world);
        }
        view.end();
        if show_debug {
            debug::draw_hud(&world);
        }
        next_frame().await;
    }
}
