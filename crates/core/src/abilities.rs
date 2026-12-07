//! The X ability: shared plumbing (GDD section 5).
//!
//! Every hero has one move on X, with its own cooldown. This module owns the
//! cooldown clock; the move itself (beam, thrown binky, dash) lives with the
//! hero and receives `powered` (Milk) when it fires. `World` calls
//! [`AbilityState::tick`] once per step, then [`AbilityState::try_start`] when
//! X goes down.

use crate::hero::Hero;

/// Cooldown after using the ability, in 60 Hz frames.
pub fn cooldown_frames(hero: Hero) -> u16 {
    match hero {
        Hero::Murpin => 72, // 1.2 s
        Hero::Spawn => 48,  // 0.8 s
        Hero::Bear => 60,   // 1.0 s
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbilityState {
    /// Frames until the ability can be used again (0 = ready).
    cooldown: u16,
}

impl AbilityState {
    /// A fresh state: ready to use.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_ready(&self) -> bool {
        self.cooldown == 0
    }

    /// Frames left on the cooldown.
    pub fn remaining(&self) -> u16 {
        self.cooldown
    }

    /// 0.0 just after use, 1.0 when ready (for the HUD meter).
    pub fn charge(&self, hero: Hero) -> f32 {
        let total = f32::from(cooldown_frames(hero));
        1.0 - f32::from(self.cooldown) / total
    }

    /// One step of cooldown.
    pub fn tick(&mut self) {
        self.cooldown = self.cooldown.saturating_sub(1);
    }

    /// Use the ability if it is ready; returns whether it fired.
    pub fn try_start(&mut self, hero: Hero) -> bool {
        if !self.is_ready() {
            return false;
        }
        self.cooldown = cooldown_frames(hero);
        true
    }

    /// Back to ready (a respawn starts fresh).
    pub fn reset(&mut self) {
        self.cooldown = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldowns_match_the_gdd() {
        assert_eq!(cooldown_frames(Hero::Murpin), 72, "1.2 s");
        assert_eq!(cooldown_frames(Hero::Spawn), 48, "0.8 s");
        assert_eq!(cooldown_frames(Hero::Bear), 60, "1.0 s");
    }

    #[test]
    fn a_fresh_state_is_ready_and_fires_once() {
        let mut a = AbilityState::new();
        assert!(a.is_ready());
        assert!(a.try_start(Hero::Spawn));
        assert!(!a.is_ready());
        assert!(!a.try_start(Hero::Spawn), "cannot fire during the cooldown");
    }

    #[test]
    fn ready_again_after_exactly_the_cooldown() {
        for hero in Hero::ALL {
            let n = cooldown_frames(hero);
            let mut a = AbilityState::new();
            a.try_start(hero);
            for i in 1..n {
                a.tick();
                assert!(!a.is_ready(), "{hero:?} still cooling at tick {i}");
            }
            a.tick();
            assert!(a.is_ready(), "{hero:?} ready after {n} ticks");
        }
    }

    #[test]
    fn charge_runs_from_empty_to_full() {
        let mut a = AbilityState::new();
        assert_eq!(a.charge(Hero::Bear), 1.0);
        a.try_start(Hero::Bear);
        assert_eq!(a.charge(Hero::Bear), 0.0);
        for _ in 0..30 {
            a.tick();
        }
        assert!((a.charge(Hero::Bear) - 0.5).abs() < 1e-6);
        a.reset();
        assert!(a.is_ready());
        assert_eq!(a.charge(Hero::Bear), 1.0);
    }

    #[test]
    fn ticking_a_ready_ability_does_nothing() {
        let mut a = AbilityState::new();
        for _ in 0..10 {
            a.tick();
        }
        assert!(a.is_ready());
        assert_eq!(a.remaining(), 0);
    }
}
