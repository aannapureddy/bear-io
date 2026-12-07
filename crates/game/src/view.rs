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

    /// Start drawing the world: the 320x180 window's top-left sits at `(cam_x, cam_y)`
    /// in level pixels. Coordinates are rounded so scrolling never shimmers.
    pub fn begin_world(&self, cam_x: f32, cam_y: f32) {
        let rect = Rect::new(cam_x.round(), cam_y.round(), VIEW_W as f32, VIEW_H as f32);
        let mut cam = Camera2D::from_display_rect(rect);
        cam.render_target = Some(self.target.clone());
        set_camera(&cam);
    }

    /// Draw in fixed 320x180 screen space on top of the world (HUD).
    pub fn begin_hud(&self) {
        self.begin_world(0.0, 0.0);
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
