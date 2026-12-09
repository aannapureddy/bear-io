//! bear-core: the deterministic, engine-agnostic simulation for bear-io.
//!
//! This crate must never depend on macroquad (or any renderer/audio crate) so
//! gameplay rules stay unit-testable headless. See `GDD.md` section 10.

pub mod abilities;
pub mod anim;
pub mod badges;
pub mod boss;
pub mod camera;
pub mod collide;
pub mod credits;
pub mod demo;
pub mod enemies;
pub mod events;
pub mod fit;
pub mod flow;
pub mod gags;
pub mod hero;
pub mod input;
pub mod items;
pub mod juice;
pub mod level;
pub mod levels;
pub mod lockworks;
pub mod math;
pub mod medals;
pub mod movers;
pub mod options;
pub mod pad;
pub mod player;
#[cfg(test)]
mod playthrough;
pub mod projectiles;
pub mod rules;
pub mod save;
pub mod sound;
pub mod stepper;
pub mod touch;
pub mod waves;
pub mod world;

pub use abilities::{cooldown_frames, AbilityState};
pub use anim::{
    boss_pose_key, enemy_key, enemy_pose, hero_pose, item_key, proj_key, tier_key, AnimDef,
    Animator, EnemyPose, HeroPose, Manifest, SheetDef, BOSS_POSE_KEYS, ENEMY_KINDS, ITEM_KINDS,
    PROJ_KINDS,
};
pub use boss::{Boss, BossKind, BossState};
pub use camera::Camera;
pub use demo::{demo_for, Demo};
pub use enemies::{Enemy, EnemyKind, EnemyState, Variant, JUNKIE_NAME};
pub use events::{Event, Events, Source};
pub use flow::{format_time, Flow, FlowEvent, Screen, UiInput};
pub use gags::{
    death_line, death_line_for, gull, loading_line, loading_line_for, Gull, DEATH_LINES,
    LOADING_LINES, PIG_COLS,
};
pub use hero::Hero;
pub use input::Input;
pub use items::{CrateState, Item, ItemKind};
pub use juice::{Juice, Particle, Spark};
pub use level::{LevelError, Spawn, SpawnKind, Tile, Tilemap};
pub use levels::{LevelId, Theme};
pub use math::Vec2;
pub use player::{Hurt, Player, Tier, Tuning};
pub use projectiles::{Effect, ProjKind, Projectile};
pub use rules::{Attack, Contact, EnemyClass, Stance, Target, TargetEffect};
pub use save::Save;
pub use sound::{
    ambient_cue, cue_for, in_the_underground, music_for, Cue, Music, Volume, AUDIO_BUDGET,
};
pub use stepper::FixedStepper;
pub use world::{RunStats, World};

/// Internal render width in pixels (see GDD section 10).
pub const VIEW_W: u32 = 320;
/// Internal render height in pixels.
pub const VIEW_H: u32 = 180;
/// Tile edge length in pixels.
pub const TILE: u32 = 16;
/// Fixed simulation rate in Hz.
pub const SIM_HZ: u32 = 60;
/// Seconds advanced by every [`World::step`] (fixed, never variable).
pub const DT: f32 = 1.0 / SIM_HZ as f32;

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
