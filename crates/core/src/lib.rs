//! bear-core: the deterministic, engine-agnostic simulation for bear-io.
//!
//! This crate must never depend on macroquad (or any renderer/audio crate) so
//! gameplay rules stay unit-testable headless. See `GDD.md` section 10.

pub mod collide;
pub mod events;
pub mod fit;
pub mod input;
pub mod level;
pub mod math;
pub mod stepper;
pub mod world;

pub use events::{Event, Events};
pub use input::Input;
pub use level::{LevelError, Spawn, SpawnKind, Tile, Tilemap};
pub use math::Vec2;
pub use stepper::FixedStepper;
pub use world::World;

/// Internal render width in pixels (see GDD section 10).
pub const VIEW_W: u32 = 320;
/// Internal render height in pixels.
pub const VIEW_H: u32 = 180;
/// Tile edge length in pixels.
pub const TILE: u32 = 16;
/// Fixed simulation rate in Hz.
pub const SIM_HZ: u32 = 60;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_is_16_9() {
        assert_eq!(VIEW_W * 9, VIEW_H * 16);
    }

    #[test]
    fn view_width_is_whole_tiles() {
        assert_eq!(VIEW_W % TILE, 0);
    }
}
