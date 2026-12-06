mod view;

use bear_core::{FixedStepper, Input, Tilemap, World, TILE, VIEW_H, VIEW_W};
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

/// Temporary pixel-grid test pattern (replaced by the greybox in #8).
/// Corner squares are asymmetric on purpose so flips and mirroring are obvious.
fn draw_test_pattern(world: &World) {
    clear_background(Color::from_rgba(26, 26, 46, 255));
    let grid = Color::from_rgba(70, 70, 110, 255);
    for x in (0..=VIEW_W).step_by(TILE as usize) {
        draw_rectangle(x as f32, 0.0, 1.0, VIEW_H as f32, grid);
    }
    for y in (0..=VIEW_H).step_by(TILE as usize) {
        draw_rectangle(0.0, y as f32, VIEW_W as f32, 1.0, grid);
    }
    // 1px border, so any scaling blur or cropping is visible.
    let edge = WHITE;
    draw_rectangle(0.0, 0.0, VIEW_W as f32, 1.0, edge);
    draw_rectangle(0.0, VIEW_H as f32 - 1.0, VIEW_W as f32, 1.0, edge);
    draw_rectangle(0.0, 0.0, 1.0, VIEW_H as f32, edge);
    draw_rectangle(VIEW_W as f32 - 1.0, 0.0, 1.0, VIEW_H as f32, edge);
    // Orientation markers: red top-left, green top-right, blue bottom-left.
    draw_rectangle(2.0, 2.0, 12.0, 12.0, RED);
    draw_rectangle(VIEW_W as f32 - 14.0, 2.0, 12.0, 12.0, GREEN);
    draw_rectangle(2.0, VIEW_H as f32 - 14.0, 12.0, 12.0, BLUE);
    draw_text(&format!("tick {}", world.tick()), 24.0, 40.0, 16.0, WHITE);
    // Placeholder bear, 16x24 px.
    draw_rectangle(152.0, 78.0, 16.0, 24.0, Color::from_rgba(139, 94, 60, 255));
}

/// Sample held keys once per rendered frame (WASD or arrows, Space, X).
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
    loop {
        // Fixed 60 Hz simulation, independent of the display refresh rate.
        let input = read_input();
        for _ in 0..stepper.advance(get_frame_time() as f64) {
            let _events = world.step(&input); // consumed by audio/render in later issues
        }

        view.begin();
        draw_test_pattern(&world);
        view.end();
        next_frame().await;
    }
}
