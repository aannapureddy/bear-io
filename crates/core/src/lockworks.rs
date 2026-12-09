//! The lock's machinery: chambers whose water rises and falls, and gates that open and shut.
//!
//! Everything here is a pure function of the tick, so a replay is exact and the bot can plan
//! around it. A *tide* is a chamber marked `<` ... `>` on its top row (the full-water level);
//! it is filled with `%` water from the marked row down to the floor, and the water drains and
//! refills on a fixed cycle. A *gate* (`|`) is a solid steel panel that opens in turns with the
//! gates next to it.

use crate::level::{SpawnKind, Tile, Tilemap};

/// Frames in one tide: full, draining, empty, filling.
pub const TIDE_CYCLE: u64 = 600;
const TIDE_FULL: u64 = 180;
const TIDE_DRAIN: u64 = 120;
const TIDE_EMPTY: u64 = 180;
/// Frames in one gate cycle: bank A open for half of it, bank B for the other half.
pub const GATE_CYCLE: u64 = 480;
/// Frames before a gate shuts that it starts to blink.
pub const GATE_WARN: u64 = 45;

/// A chamber with a tide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tide {
    /// The marked columns, inclusive (the walls are just outside).
    pub left: i32,
    pub right: i32,
    /// The surface row when full.
    pub top: i32,
    /// The first solid row below it: the chamber floor.
    pub floor: i32,
}

impl Tide {
    /// All the chambers of a map: each `<` is paired with the next `>` on its row.
    pub fn all(map: &Tilemap) -> Vec<Tide> {
        let mut out = Vec::new();
        let mut open: Vec<(i32, i32)> = Vec::new();
        for s in map.spawns() {
            match s.kind {
                SpawnKind::TideLeft => open.push((s.col, s.row)),
                SpawnKind::TideRight => {
                    if let Some(at) = open.iter().rposition(|&(_, r)| r == s.row) {
                        let (left, top) = open.remove(at);
                        let mut floor = top;
                        while floor < map.height() as i32 && !map.is_solid(left, floor) {
                            floor += 1;
                        }
                        out.push(Tide {
                            left,
                            right: s.col,
                            top,
                            floor,
                        });
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// Rows of water in the chamber at `tick` (the full depth, down to none).
    pub fn water_rows(&self, tick: u64) -> i32 {
        let depth = (self.floor - self.top) as u64;
        let p = tick % TIDE_CYCLE;
        let rows = if p < TIDE_FULL {
            depth
        } else if p < TIDE_FULL + TIDE_DRAIN {
            depth - depth * (p - TIDE_FULL) / TIDE_DRAIN
        } else if p < TIDE_FULL + TIDE_DRAIN + TIDE_EMPTY {
            0
        } else {
            depth * (p - TIDE_FULL - TIDE_DRAIN - TIDE_EMPTY)
                / (TIDE_CYCLE - TIDE_FULL - TIDE_DRAIN - TIDE_EMPTY)
        };
        rows as i32
    }

    /// Set the chamber's water for `tick`; returns whether anything changed.
    pub fn apply(&self, map: &mut Tilemap, tick: u64) -> bool {
        let rows = self.water_rows(tick);
        let surface = self.floor - rows;
        let mut changed = false;
        for r in self.top..self.floor {
            for c in self.left..=self.right {
                let want = if r >= surface {
                    Tile::Water
                } else {
                    Tile::Empty
                };
                let now = map.tile_at(c, r);
                if matches!(now, Tile::Water | Tile::Empty) && now != want {
                    map.set_tile(c, r, want);
                    changed = true;
                }
            }
        }
        changed
    }
}

/// Is the gate at column `col` open at `tick`? Gates in neighbouring blocks of three columns
/// take turns.
pub fn gate_open(col: i32, tick: u64) -> bool {
    let bank = (col.div_euclid(3) & 1) as u64;
    (tick % GATE_CYCLE) / (GATE_CYCLE / 2) == bank
}

/// Is the gate at `col` about to change (so it should blink)?
pub fn gate_warning(col: i32, tick: u64) -> bool {
    gate_open(col, tick) != gate_open(col, tick + GATE_WARN)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chamber() -> Tilemap {
        Tilemap::parse(
            "#S.....#\n\
             #<%%%%>#\n\
             #%%%%%%#\n\
             #%%%%%%#\n\
             #%%%%%%#\n\
             ########",
        )
        .unwrap()
    }

    #[test]
    fn a_chamber_is_found_with_its_surface_and_floor() {
        let tides = Tide::all(&chamber());
        assert_eq!(
            tides,
            [Tide {
                left: 1,
                right: 6,
                top: 1,
                floor: 5
            }]
        );
    }

    #[test]
    fn the_tide_is_full_then_drains_then_is_empty_then_fills_again() {
        let t = Tide::all(&chamber())[0];
        assert_eq!(t.water_rows(0), 4);
        assert_eq!(t.water_rows(TIDE_FULL - 1), 4);
        let mid = t.water_rows(TIDE_FULL + TIDE_DRAIN / 2);
        assert!((1..=3).contains(&mid), "half drained: {mid}");
        assert_eq!(t.water_rows(TIDE_FULL + TIDE_DRAIN + 10), 0);
        let filling = t.water_rows(TIDE_CYCLE - 30);
        assert!((1..=4).contains(&filling), "filling: {filling}");
        // It repeats exactly.
        for tick in [0, 50, 200, 333, 599] {
            assert_eq!(t.water_rows(tick), t.water_rows(tick + TIDE_CYCLE));
        }
        // Never more than the chamber holds.
        assert!((0..TIDE_CYCLE).all(|k| (0..=4).contains(&t.water_rows(k))));
    }

    #[test]
    fn applying_a_tide_changes_only_water_and_air_and_is_idempotent() {
        let mut map = chamber();
        let t = Tide::all(&map)[0];
        assert!(!t.apply(&mut map, 0), "already full at the start");
        assert!(t.apply(&mut map, TIDE_FULL + TIDE_DRAIN + 10));
        assert_eq!(map.tile_at(3, 1), Tile::Empty);
        assert_eq!(map.tile_at(3, 4), Tile::Empty);
        assert_eq!(map.tile_at(0, 3), Tile::Solid, "walls are left alone");
        assert_eq!(map.tile_at(3, 5), Tile::Solid, "and the floor");
        assert!(!t.apply(&mut map, TIDE_FULL + TIDE_DRAIN + 11));
        assert!(t.apply(&mut map, 0));
        assert_eq!(map.tile_at(3, 1), Tile::Water);
    }

    #[test]
    fn neighbouring_gates_take_turns_and_blink_before_they_change() {
        // Columns 0-2 are one bank, 3-5 the other.
        for tick in 0..GATE_CYCLE {
            assert_ne!(gate_open(0, tick), gate_open(3, tick), "tick {tick}");
            assert_eq!(gate_open(0, tick), gate_open(2, tick));
        }
        assert!(gate_open(0, 0) && !gate_open(0, GATE_CYCLE / 2));
        assert!(gate_warning(0, GATE_CYCLE / 2 - 10));
        assert!(!gate_warning(0, 10));
        // Each gate is open half the time.
        let open = (0..GATE_CYCLE).filter(|&t| gate_open(0, t)).count() as u64;
        assert_eq!(open, GATE_CYCLE / 2);
    }
}
