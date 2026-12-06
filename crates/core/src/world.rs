//! The deterministic game world.

use crate::{events::Events, input::Input, SIM_HZ};

/// Seconds advanced by every [`World::step`] (fixed, never variable).
pub const DT: f32 = 1.0 / SIM_HZ as f32;

/// All simulation state. Pure data: `Clone + PartialEq` so tests can compare
/// two runs, and no clocks, RNG-from-OS, or I/O anywhere inside.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct World {
    tick: u64,
    prev_input: Input,
}

impl World {
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of steps taken so far.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Input from the previous step (used to derive press/release edges).
    pub fn prev_input(&self) -> Input {
        self.prev_input
    }

    /// Advance the world by exactly one fixed step of [`DT`] seconds.
    ///
    /// Deterministic: the same starting `World` and `Input` always produce the
    /// same result and the same events.
    pub fn step(&mut self, input: &Input) -> Events {
        let events = Events::new();
        // Gameplay systems (movement #7, enemies, ...) hook in here.
        self.prev_input = *input;
        self.tick += 1;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tiny LCG so tests need no RNG dependency.
    fn scripted_input(seed: &mut u64) -> Input {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let b = (*seed >> 33) as u32;
        Input {
            left: b & 1 != 0,
            right: b & 2 != 0,
            jump: b & 4 != 0,
            x: b & 8 != 0,
        }
    }

    fn run(steps: usize) -> (World, Vec<Events>) {
        let mut world = World::new();
        let mut seed = 42;
        let mut all = Vec::new();
        for _ in 0..steps {
            let input = scripted_input(&mut seed);
            all.push(world.step(&input));
        }
        (world, all)
    }

    #[test]
    fn same_inputs_give_same_world_and_events() {
        let (a, ea) = run(2_000);
        let (b, eb) = run(2_000);
        assert_eq!(a, b);
        assert_eq!(ea, eb);
    }

    #[test]
    fn each_step_advances_exactly_one_tick() {
        let mut w = World::new();
        assert_eq!(w.tick(), 0);
        for n in 1..=10 {
            w.step(&Input::default());
            assert_eq!(w.tick(), n);
        }
    }

    #[test]
    fn remembers_previous_input_for_edge_detection() {
        let mut w = World::new();
        let held = Input {
            jump: true,
            ..Input::default()
        };
        w.step(&held);
        assert_eq!(w.prev_input(), held);
        w.step(&Input::default());
        assert_eq!(w.prev_input(), Input::default());
    }

    #[test]
    fn dt_is_one_sixtieth() {
        assert!((DT * 60.0 - 1.0).abs() < 1e-6);
    }
}
