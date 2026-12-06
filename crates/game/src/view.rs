//! The pixel-perfect 320x180 view: draw into an offscreen target, then blit it
//! at the largest integer scale, centered and letterboxed.

use bear_core::{fit::fit_integer, VIEW_H, VIEW_W};
use macroquad::prelude::*;

pub struct PixelView {
    target: RenderTarget,
}

impl PixelView {
    pub fn new() -> Self {
        let target = render_target(VIEW_W, VIEW_H);
        target.texture.set_filter(FilterMode::Nearest);
        Self { target }
    }

    /// Start drawing in internal view coordinates: (0,0) top-left, 320x180.
    pub fn begin(&self) {
        let mut cam =
            Camera2D::from_display_rect(Rect::new(0.0, 0.0, VIEW_W as f32, VIEW_H as f32));
        cam.render_target = Some(self.target.clone());
        set_camera(&cam);
        clear_background(BLACK);
    }

    /// Finish the internal view and blit it to the window.
    pub fn end(&self) {
        set_default_camera();
        clear_background(BLACK);
        // Work in physical pixels so the scale is an integer on Retina too.
        let dpi = screen_dpi_scale();
        let fit = fit_integer(
            (screen_width() * dpi).round() as u32,
            (screen_height() * dpi).round() as u32,
        );
        draw_texture_ex(
            &self.target.texture,
            fit.x as f32 / dpi,
            fit.y as f32 / dpi,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(fit.w as f32 / dpi, fit.h as f32 / dpi)),
                // Render-target textures are stored bottom-up.
                flip_y: true,
                ..Default::default()
            },
        );
    }
}
