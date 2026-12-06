//! The deterministic game world.

use crate::{
    camera::Camera,
    events::{Event, Events},
    hero::Hero,
    input::Input,
    level::Tilemap,
    player::{Player, Tuning},
};

/// All simulation state. Pure data: `Clone + PartialEq` so tests can compare
/// two runs, and no clocks, RNG-from-OS, or I/O anywhere inside.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    hero: Hero,
    tick: u64,
    prev_input: Input,
    map: Tilemap,
    player: Player,
    tuning: Tuning,
    camera: Camera,
}

impl World {
    /// A world for `map`, with `hero` at the map's spawn.
    pub fn new(map: Tilemap, hero: Hero) -> Self {
        let (col, row) = map.player_spawn();
        let player = Player::at_tile(col, row);
        Self {
            hero,
            tick: 0,
            prev_input: Input::default(),
            camera: Camera::centered_on(player.center(), map.pixel_size()),
            player,
            tuning: Tuning::default(),
            map,
        }
    }

    pub fn hero(&self) -> Hero {
        self.hero
    }

    /// Number of steps taken so far.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Input from the previous step (used to derive press/release edges).
    pub fn prev_input(&self) -> Input {
        self.prev_input
    }

    pub fn map(&self) -> &Tilemap {
        &self.map
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// Advance the world by exactly one fixed step of [`crate::DT`] seconds.
    ///
    /// Deterministic: the same starting `World` and `Input` always produce the
    /// same result and the same events.
    pub fn step(&mut self, input: &Input) -> Events {
        let mut events = Events::new();
        let player = self
            .player
            .step(&self.map, input, &self.prev_input, &self.tuning);
        if player.jumped {
            events.push(Event::Jump);
        }
        self.camera
            .follow(self.player.center(), self.map.pixel_size());
        // Enemies, items and abilities hook in here in later issues.
        self.prev_input = *input;
        self.tick += 1;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let level = "........\n........\nS.......\n########\n";
        World::new(Tilemap::parse(level).unwrap(), Hero::Bear)
    }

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
        let mut world = world();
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
        assert!(
            ea.iter().flatten().any(|e| *e == Event::Jump),
            "script should have jumped at least once"
        );
    }

    #[test]
    fn each_step_advances_exactly_one_tick() {
        let mut w = world();
        assert_eq!(w.tick(), 0);
        for n in 1..=10 {
            w.step(&Input::default());
            assert_eq!(w.tick(), n);
        }
    }

    #[test]
    fn remembers_previous_input_for_edge_detection() {
        let mut w = world();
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
    fn player_starts_at_the_map_spawn_and_falls_to_the_floor() {
        let mut w = world();
        let x0 = w.player().pos.x;
        for _ in 0..30 {
            w.step(&Input::default());
        }
        assert!(w.player().on_ground);
        assert_eq!(w.player().pos.x, x0);
        assert_eq!(w.player().pos.y + w.player().size.y, 48.0);
    }

    #[test]
    fn right_key_moves_the_player_right_and_jump_raises_an_event() {
        let mut w = world();
        for _ in 0..10 {
            w.step(&Input::default());
        }
        let x0 = w.player().pos.x;
        let ev = w.step(&Input {
            right: true,
            jump: true,
            ..Input::default()
        });
        assert_eq!(ev, vec![Event::Jump]);
        for _ in 0..20 {
            w.step(&Input {
                right: true,
                ..Input::default()
            });
        }
        assert!(w.player().pos.x > x0 + 20.0);
    }

    #[test]
    fn dt_is_one_sixtieth() {
        assert!((crate::DT * 60.0 - 1.0).abs() < 1e-6);
    }
}
