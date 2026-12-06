use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: "bear-io".to_owned(),
        // 3x the internal 320x180 view; the integer-scaling render target arrives in #4.
        window_width: 960,
        window_height: 540,
        high_dpi: true,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    loop {
        clear_background(Color::from_rgba(26, 26, 46, 255));
        // Placeholder bear: a brown rectangle, centered.
        let (w, h) = (96.0, 144.0);
        draw_rectangle(
            (screen_width() - w) / 2.0,
            (screen_height() - h) / 2.0,
            w,
            h,
            Color::from_rgba(139, 94, 60, 255),
        );
        draw_text("bear-io", 20.0, 40.0, 36.0, WHITE);
        next_frame().await;
    }
}
