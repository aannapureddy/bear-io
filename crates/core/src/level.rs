//! ASCII level format and the tile grid.
//!
//! A level file is a rectangle of characters, one per 16px tile, top row first.
//! Lines starting with `;` are comments; blank lines before/after the grid are
//! ignored. Trailing spaces are ignored. Legend:
//!
//! | char | meaning |
//! |------|---------|
//! | `.`  | empty |
//! | `#`  | solid |
//! | `=`  | one-way platform (awning): solid only when landing from above |
//! | `~`  | pit / water: touching it is deadly (the Puget Sound gap) |
//! | `a` `e` `q` | a seal (charges from the water's edge), a barnacle crab, a pufferfish (in the water) |
//! | `f` `h` | a salmon that leaps from this water tile, landing to the right (`f`) or left (`h`) |
//! | `<` `>` | the two edges of a lock chamber on its top row: water (`%`) that rises and falls |
//! | `\|`  | a lock gate: a steel panel that opens in turns with its neighbours |
//! | `%`  | swimmable water: slows you, buoys you up, never hurts (the Locks) |
//! | `b`  | fragile crate (solid; a powered Coffee Dash breaks it) |
//! | `?`  | crate with a Durpin (solid; opens when bumped from below) |
//! | `!` `&` | crate with a Milk Bottle / Baby Binky (solid) |
//! | `D` `V` `P` | Durpin / Milk Bottle / Binky (pacifier) hovering in the level |
//! | `S`  | player spawn (exactly one) |
//! | `F`  | checkpoint flag |
//! | `*`  | coffee bean |
//! | `x`  | "press X" hint: a keycap drawn in the world (no collision) |
//! | `G`  | boss door: crossing it closes the arena behind you and starts the fight |
//! | `K`  | the boss, a Giant Burping Octopus (dormant until the door is crossed) |
//! | `Q`  | the boss of the docks, a Giant Burping Geoduck |
//! | `R`  | the boss of Pioneer Square, the Rat King |
//! | `3`  | the last boss: the Mountain itself, a giant burping Rainier |
//! | `E`  | the boss of Bellevue, the Tech CEO (a generic founder in a fleece vest) |
//! | `X`  | the boss of the Locks, the Lockmaster (a giant burping sea lion) |
//! | `d`  | where the phase-2 Durpin drops during the boss fight |
//! | `H`  | a wave finale: the arena is fought in waves of Sleepies, not against a boss |
//! | `[` `]` | the two ends of a barge's track on one row (see [`crate::movers`]) |
//! | `^` `v` | the top and bottom of a lift's track in one column |
//! | `C` `O` `W` | crab, octopus, spider (web) |
//! | `N`  | a sailor, who lobs anchors (like the barista, a pedestrian: bonk, don't stomp) |
//! | `L`  | a hanging lamp (lights the underground; no collision) |
//! | `r`  | a rat; `Z` a pack of three in a staggered line |
//! | `Y`  | a seagull, hovering in the middle of its tile (dive-bombs from above) |
//! | `t`  | a swarm: three tech-bros on scooters in a staggered line, charging one after another |
//! | `J` `T` `B` `M` | junkie, tech-bro, barista, fishmonger (monger) |
//! | `j` `k` `p` | Sleepy variants: a jogger, a caffeinated one, one in pajamas (long nap) |
//! | `c`  | a crow: a seagull that dives sooner and faster |
//! | `i`  | a delivery drone: hovers like a gull, whines, then zips down at you |
//! | `n`  | a slide-deck consultant: a barista-style thrower that lobs slides |
//! | `l` `1` `2` | a marmot (a shy charger), a mountain goat (a butting charger), a steam vent (jets of steam straight up) |
//! | `A`  | the two ends of an avalanche run: cross the first and a wall of snow starts chasing you; cross the second and you are clear |
//! | `o`  | a loose boulder overhead: it shakes, then falls on a cycle (a rockfall) |
//! | `I`  | ice: the floor under this tile is slippery (poor grip, a long slide) |
//! | `(` `)` | a wind gust tile: it pushes whoever is inside it left (`(`) or right (`)`) |
//! | `}` `{` | a conveyor belt (right / left) on the floor under this tile: it carries whoever stands on it |
//! | `m`  | a standing desk: stand on it and it springs you high (no collision; sits on the floor) |
//!
//! Outside the grid: left/right are solid walls, above is open sky, below is open
//! (falling out of the bottom is handled by the simulation).

use std::fmt;

use crate::{boss::BossKind, math::Vec2, TILE};

/// What a tile does to movement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Solid,
    OneWay,
    Pit,
    /// Swimmable water (`%`): not solid, never deadly; the player floats, strokes with jump
    /// and moves at a gentler pace.
    Water,
    /// A lock gate (`|`): solid while shut.
    Gate,
    /// A lock gate that is open right now: nothing to collide with.
    GateOpen,
    Crate,
    /// A fragile crate (`b`): solid until a Milk-powered Coffee Dash breaks it.
    Fragile,
    /// A secret wall (`s`): looks like plain wall, solid until any dash or a ground-pound
    /// breaks it, hiding a nook.
    Secret,
}

/// Things placed in the level that are not terrain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnKind {
    Player,
    Checkpoint,
    Bean,
    Crab,
    Octopus,
    Spider,
    Seagull,
    Sailor,
    /// A hanging lamp: a light source underground.
    Lamp,
    /// One rat.
    Rat,
    /// A staggered line of three rats.
    RatPack,
    /// A delivery drone, a slide-deck consultant and a standing-desk spring.
    Drone,
    Consultant,
    /// Mountain creatures: a shy marmot, a butting goat, a steam vent.
    Marmot,
    Goat,
    Vent,
    Spring,
    /// A conveyor belt carrying you right or left (the floor under the tile).
    BeltRight,
    BeltLeft,
    /// Ice under this tile; wind gusts pushing left or right.
    Ice,
    GustLeft,
    GustRight,
    /// An end of an avalanche run (the first starts it, the second ends it).
    Avalanche,
    /// A boulder that falls on a cycle.
    Rockfall,
    /// A swarm of three scooter tech-bros in a staggered line.
    TechSwarm,
    Junkie,
    /// A Sleepy jogger, a caffeinated Sleepy, a Sleepy in pajamas, and a crow.
    Jogger,
    Caffeinated,
    Pajama,
    Crow,
    TechBro,
    Barista,
    Fishmonger,
    /// A `?` crate (the tile itself is [`Tile::Crate`]) that releases a Durpin.
    CrateDurpin,
    /// A Durpin hovering in the level.
    Durpin,
    /// A `!` crate that releases a Milk Bottle.
    CrateMilk,
    /// A Milk Bottle hovering in the level.
    Milk,
    /// A `&` crate that releases a Baby Binky.
    CrateBinky,
    /// A Baby Binky hovering in the level.
    Binky,
    /// A Golden Bean hovering in the level (`g`): a hidden find.
    GoldenBean,
    /// A `u` crate that releases an Umbrella.
    CrateUmbrella,
    /// An Umbrella hovering in the level (`U`).
    Umbrella,
    /// An in-world "press X" prompt.
    Hint,
    /// A "hold S to duck" prompt (`y`).
    HintDuck,
    /// A "S + Space in the air to ground-pound" prompt (`z`).
    HintPound,
    /// A "hold Space while falling to glide" prompt (`w`).
    HintGlide,
    /// The boss-arena door (also the boss checkpoint).
    BossDoor,
    /// The boss.
    /// The boss (`K` octopus, `Q` geoduck, `R` Rat King).
    Boss(BossKind),
    /// Where the boss fight's mid-fight Durpin lands.
    DurpinDrop,
    /// Marks a wave finale (`H`): the arena behind the door is fought in waves, with no boss.
    /// Its row is the floor the enemies stand on.
    WaveFinale,
    /// The left and right edge of a tide chamber (`<` `>`); each is also a water tile.
    TideLeft,
    TideRight,
    /// A leaping salmon (`f` right, `h` left), launched from this tile's water.
    SalmonRight,
    SalmonLeft,
    /// Ballard Locks creatures: a seal, a barnacle crab, a pufferfish.
    Seal,
    Barnacle,
    Puffer,
    /// One end of a moving platform's track (`[` `]` across, `^` `v` up and down).
    Track,
}

impl SpawnKind {
    /// Is this a keycap prompt teaching a control?
    pub fn is_hint(self) -> bool {
        matches!(
            self,
            SpawnKind::Hint | SpawnKind::HintDuck | SpawnKind::HintPound | SpawnKind::HintGlide
        )
    }
}

/// A moving platform's track: the (column, row) of each end.
pub type Track = ((i32, i32), (i32, i32));

/// A spawn marker at a tile coordinate (column, row), row 0 at the top.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spawn {
    pub kind: SpawnKind,
    pub col: i32,
    pub row: i32,
}

/// Why a level failed to parse. Line and column are 1-based, as in an editor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LevelError {
    Empty,
    RaggedRow {
        line: usize,
        expected: usize,
        found: usize,
    },
    UnknownChar {
        line: usize,
        col: usize,
        ch: char,
    },
    MissingPlayerSpawn,
    MultiplePlayerSpawns {
        line: usize,
        col: usize,
    },
    /// A track end with no partner: `[` needs a `]` to its right on the same row, `^` a
    /// `v` below it in the same column.
    UnpairedTrack {
        col: usize,
        row: usize,
        ch: char,
    },
}

impl fmt::Display for LevelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "level has no tiles"),
            Self::RaggedRow {
                line,
                expected,
                found,
            } => write!(
                f,
                "line {line}: row is {found} tiles wide, expected {expected}"
            ),
            Self::UnknownChar { line, col, ch } => {
                write!(f, "line {line}, col {col}: unknown tile {ch:?}")
            }
            Self::MissingPlayerSpawn => write!(f, "level has no player spawn 'S'"),
            Self::MultiplePlayerSpawns { line, col } => {
                write!(f, "line {line}, col {col}: second player spawn 'S'")
            }
            Self::UnpairedTrack { col, row, ch } => {
                write!(f, "track end {ch:?} at col {col}, row {row} has no partner")
            }
        }
    }
}

impl std::error::Error for LevelError {}

/// The terrain grid plus spawn markers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tilemap {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
    spawns: Vec<Spawn>,
    player: (i32, i32),
    /// Moving-platform tracks as (from, to) tile pairs.
    tracks: Vec<Track>,
}

impl Tilemap {
    /// Parse the ASCII format described in the module docs.
    pub fn parse(text: &str) -> Result<Self, LevelError> {
        let mut rows: Vec<(usize, &str)> = text
            .lines()
            .enumerate()
            .map(|(i, l)| (i + 1, l.trim_end()))
            .filter(|(_, l)| !l.trim_start().starts_with(';'))
            .collect();
        while rows.last().is_some_and(|(_, l)| l.is_empty()) {
            rows.pop();
        }
        let first = rows.iter().position(|(_, l)| !l.is_empty());
        let rows = &rows[first.ok_or(LevelError::Empty)?..];

        let width = rows[0].1.chars().count();
        let height = rows.len();
        let mut tiles = Vec::with_capacity(width * height);
        let mut spawns = Vec::new();
        let mut player = None;
        // Track ends waiting for a partner: ([ or ^ kind, column, row).
        let mut open: Vec<(char, i32, i32)> = Vec::new();
        let mut tracks = Vec::new();

        for (r, &(line, text)) in rows.iter().enumerate() {
            let found = text.chars().count();
            if found != width {
                return Err(LevelError::RaggedRow {
                    line,
                    expected: width,
                    found,
                });
            }
            for (c, ch) in text.chars().enumerate() {
                let (col, row) = (c as i32, r as i32);
                let tile = match ch {
                    '.' => Tile::Empty,
                    '#' => Tile::Solid,
                    '=' => Tile::OneWay,
                    '~' => Tile::Pit,
                    '%' => Tile::Water,
                    '|' => Tile::Gate,
                    '<' | '>' => {
                        let kind = if ch == '<' {
                            SpawnKind::TideLeft
                        } else {
                            SpawnKind::TideRight
                        };
                        spawns.push(Spawn { kind, col, row });
                        Tile::Water
                    }
                    'b' => Tile::Fragile,
                    's' => Tile::Secret,
                    '?' | '!' | '&' | 'u' => {
                        let kind = match ch {
                            '?' => SpawnKind::CrateDurpin,
                            '!' => SpawnKind::CrateMilk,
                            'u' => SpawnKind::CrateUmbrella,
                            _ => SpawnKind::CrateBinky,
                        };
                        spawns.push(Spawn { kind, col, row });
                        Tile::Crate
                    }
                    other => {
                        let kind = match other {
                            'S' => SpawnKind::Player,
                            'F' => SpawnKind::Checkpoint,
                            '*' => SpawnKind::Bean,
                            'C' => SpawnKind::Crab,
                            'O' => SpawnKind::Octopus,
                            'W' => SpawnKind::Spider,
                            'Y' => SpawnKind::Seagull,
                            'L' => SpawnKind::Lamp,
                            'r' => SpawnKind::Rat,
                            'Z' => SpawnKind::RatPack,
                            'N' => SpawnKind::Sailor,
                            'J' => SpawnKind::Junkie,
                            'j' => SpawnKind::Jogger,
                            'k' => SpawnKind::Caffeinated,
                            'p' => SpawnKind::Pajama,
                            'c' => SpawnKind::Crow,
                            'l' => SpawnKind::Marmot,
                            '1' => SpawnKind::Goat,
                            '2' => SpawnKind::Vent,
                            'i' => SpawnKind::Drone,
                            'n' => SpawnKind::Consultant,
                            'm' => SpawnKind::Spring,
                            'I' => SpawnKind::Ice,
                            'A' => SpawnKind::Avalanche,
                            'o' => SpawnKind::Rockfall,
                            '(' => SpawnKind::GustLeft,
                            ')' => SpawnKind::GustRight,
                            '}' => SpawnKind::BeltRight,
                            '{' => SpawnKind::BeltLeft,
                            'T' => SpawnKind::TechBro,
                            't' => SpawnKind::TechSwarm,
                            'B' => SpawnKind::Barista,
                            'M' => SpawnKind::Fishmonger,
                            'D' => SpawnKind::Durpin,
                            'V' => SpawnKind::Milk,
                            'P' => SpawnKind::Binky,
                            'U' => SpawnKind::Umbrella,
                            'g' => SpawnKind::GoldenBean,
                            'x' => SpawnKind::Hint,
                            'y' => SpawnKind::HintDuck,
                            'z' => SpawnKind::HintPound,
                            'w' => SpawnKind::HintGlide,
                            'G' => SpawnKind::BossDoor,
                            'K' => SpawnKind::Boss(BossKind::Octopus),
                            'Q' => SpawnKind::Boss(BossKind::Geoduck),
                            'R' => SpawnKind::Boss(BossKind::RatKing),
                            'X' => SpawnKind::Boss(BossKind::Lockmaster),
                            'E' => SpawnKind::Boss(BossKind::TechCeo),
                            '3' => SpawnKind::Boss(BossKind::Mountain),
                            'd' => SpawnKind::DurpinDrop,
                            'H' => SpawnKind::WaveFinale,
                            'a' => SpawnKind::Seal,
                            'e' => SpawnKind::Barnacle,
                            'q' => SpawnKind::Puffer,
                            'f' => SpawnKind::SalmonRight,
                            'h' => SpawnKind::SalmonLeft,
                            '[' | '^' => {
                                open.push((other, col, row));
                                SpawnKind::Track
                            }
                            ']' | 'v' => {
                                let want = if other == ']' { '[' } else { '^' };
                                let at = open.iter().rposition(|&(k, c, r)| {
                                    k == want && if other == ']' { r == row } else { c == col }
                                });
                                let Some(at) = at else {
                                    return Err(LevelError::UnpairedTrack {
                                        col: c + 1,
                                        row: r + 1,
                                        ch: other,
                                    });
                                };
                                let (_, c0, r0) = open.remove(at);
                                tracks.push(((c0, r0), (col, row)));
                                SpawnKind::Track
                            }
                            ch => {
                                return Err(LevelError::UnknownChar {
                                    line,
                                    col: c + 1,
                                    ch,
                                })
                            }
                        };
                        if kind == SpawnKind::Player {
                            if player.is_some() {
                                return Err(LevelError::MultiplePlayerSpawns { line, col: c + 1 });
                            }
                            player = Some((col, row));
                        }
                        spawns.push(Spawn { kind, col, row });
                        // A salmon's or pufferfish's marker is the water it lives in.
                        if matches!(
                            kind,
                            SpawnKind::SalmonRight | SpawnKind::SalmonLeft | SpawnKind::Puffer
                        ) {
                            Tile::Water
                        } else {
                            Tile::Empty
                        }
                    }
                };
                tiles.push(tile);
            }
        }

        if let Some(&(ch, c, r)) = open.first() {
            return Err(LevelError::UnpairedTrack {
                col: c as usize + 1,
                row: r as usize + 1,
                ch,
            });
        }

        // A track end sits on whatever is beneath it: a lift's bottom marker set into the
        // floor leaves the floor solid, so it does not punch a hole in the pier.
        for &((c0, r0), (c1, r1)) in &tracks {
            for (c, r) in [(c0, r0), (c1, r1)] {
                let below = (r as usize + 1) * width + c as usize;
                if below < tiles.len() && tiles[below] == Tile::Solid {
                    tiles[r as usize * width + c as usize] = Tile::Solid;
                }
            }
        }

        Ok(Self {
            width,
            height,
            tiles,
            spawns,
            tracks,
            player: player.ok_or(LevelError::MissingPlayerSpawn)?,
        })
    }

    /// Width in tiles.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height in tiles.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Level size in pixels.
    pub fn pixel_size(&self) -> Vec2 {
        Vec2::new(
            self.width as f32 * TILE as f32,
            self.height as f32 * TILE as f32,
        )
    }

    /// Player start tile (column, row).
    pub fn player_spawn(&self) -> (i32, i32) {
        self.player
    }

    /// The moving-platform tracks, as (from, to) tile pairs.
    pub fn tracks(&self) -> &[Track] {
        &self.tracks
    }

    /// Every spawn marker in reading order (includes the player's).
    pub fn spawns(&self) -> &[Spawn] {
        &self.spawns
    }

    /// Terrain at a tile coordinate, with the out-of-bounds rules from the
    /// module docs (side walls solid, sky and bottom open).
    pub fn tile_at(&self, col: i32, row: i32) -> Tile {
        if col < 0 || col >= self.width as i32 {
            Tile::Solid
        } else if row < 0 || row >= self.height as i32 {
            Tile::Empty
        } else {
            self.tiles[row as usize * self.width + col as usize]
        }
    }

    /// Is this tile swimmable water?
    pub fn is_water(&self, col: i32, row: i32) -> bool {
        self.tile_at(col, row) == Tile::Water
    }

    /// Solid from every direction (solid terrain and crates).
    pub fn is_solid(&self, col: i32, row: i32) -> bool {
        matches!(
            self.tile_at(col, row),
            Tile::Solid | Tile::Crate | Tile::Fragile | Tile::Secret | Tile::Gate
        )
    }

    /// Replace one tile (a broken crate becomes air). Out of range is ignored.
    pub fn set_tile(&mut self, col: i32, row: i32, tile: Tile) {
        if col >= 0 && (col as usize) < self.width && row >= 0 && (row as usize) < self.height {
            self.tiles[row as usize * self.width + col as usize] = tile;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Result<Tilemap, LevelError> {
        Tilemap::parse(s)
    }

    #[test]
    fn the_hint_legend_has_a_keycap_for_each_control() {
        let m = parse("Sxyzw.\n######").unwrap();
        let kinds: Vec<SpawnKind> = m.spawns().iter().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            [
                SpawnKind::Player,
                SpawnKind::Hint,
                SpawnKind::HintDuck,
                SpawnKind::HintPound,
                SpawnKind::HintGlide
            ]
        );
        assert!(kinds[1..].iter().all(|k| k.is_hint()));
        assert!(!SpawnKind::Player.is_hint());
        // They are scenery: a world built from them has no enemies or items.
        let w = crate::World::new(m, crate::Hero::Bear);
        assert!(w.enemies().is_empty() && w.items().is_empty());
    }

    #[test]
    fn a_lamp_is_a_spawn_with_no_collision() {
        let map = parse("...\n.L.\nS..\n###").unwrap();
        let lamps: Vec<_> = map
            .spawns()
            .iter()
            .filter(|s| s.kind == SpawnKind::Lamp)
            .collect();
        assert_eq!(lamps.len(), 1);
        assert_eq!((lamps[0].col, lamps[0].row), (1, 1));
        assert!(!map.is_solid(1, 1));
    }

    /// Level 1 is the shipped level: it must always parse, with one spawn.
    #[test]
    fn level1_places_every_enemy_item_and_the_mid_level_flag() {
        let map = Tilemap::parse(include_str!("../../../assets/levels/level1.txt")).unwrap();
        let count = |k: SpawnKind| map.spawns().iter().filter(|s| s.kind == k).count();
        for (kind, name) in [
            (SpawnKind::Crab, "crab"),
            (SpawnKind::Octopus, "octopus"),
            (SpawnKind::Spider, "spider"),
            (SpawnKind::Junkie, "junkie"),
            (SpawnKind::TechBro, "tech-bro"),
            (SpawnKind::Barista, "barista"),
            (SpawnKind::Fishmonger, "fishmonger"),
            (SpawnKind::CrateDurpin, "Durpin crate"),
            (SpawnKind::CrateMilk, "Milk crate"),
            (SpawnKind::Binky, "Binky"),
            (SpawnKind::Checkpoint, "checkpoint flag"),
            (SpawnKind::Hint, "X hint"),
        ] {
            assert!(count(kind) >= 1, "Level 1 has no {name}");
        }
        // The arena has a boss and a marked spot for the phase-2 Durpin.
        assert_eq!(count(SpawnKind::Boss(BossKind::Octopus)), 1);
        assert_eq!(count(SpawnKind::DurpinDrop), 1);
        // Act 3 ends at the boss door, with a Durpin and a Milk before it.
        let door = map
            .spawns()
            .iter()
            .find(|s| s.kind == SpawnKind::BossDoor)
            .expect("a boss door");
        for kind in [
            SpawnKind::CrateDurpin,
            SpawnKind::CrateMilk,
            SpawnKind::Durpin,
            SpawnKind::Milk,
        ] {
            assert!(
                map.spawns()
                    .iter()
                    .any(|s| s.kind == kind && s.col > 279 && s.col < door.col),
                "no {kind:?} between the flag and the door"
            );
        }
        // A flag closes Act 1 (99) and the middle of Act 2 (189); the flag at 278 closes Act 2.
        let flags: Vec<i32> = map
            .spawns()
            .iter()
            .filter(|s| s.kind == SpawnKind::Checkpoint)
            .map(|s| s.col)
            .collect();
        assert!(flags.starts_with(&[99, 189, 278]), "{flags:?}");
    }

    #[test]
    fn level1_parses_and_is_a_clean_rectangle() {
        let src = include_str!("../../../assets/levels/level1.txt");
        let map = Tilemap::parse(src).expect("level1.txt parses");
        let spawns = map
            .spawns()
            .iter()
            .filter(|s| s.kind == SpawnKind::Player)
            .count();
        assert_eq!(spawns, 1);
        assert_eq!(map.height(), 12);
        assert!(map.width() >= 100);
    }

    #[test]
    fn parses_terrain_and_spawns() {
        let m = parse("..F.\nS.C*\n#=~?\n").unwrap();
        assert_eq!((m.width(), m.height()), (4, 3));
        assert_eq!(m.player_spawn(), (0, 1));
        assert_eq!(m.tile_at(0, 2), Tile::Solid);
        assert_eq!(m.tile_at(1, 2), Tile::OneWay);
        assert_eq!(m.tile_at(2, 2), Tile::Pit);
        assert_eq!(m.tile_at(3, 2), Tile::Crate);
        // Spawn markers leave empty terrain behind.
        assert_eq!(m.tile_at(2, 1), Tile::Empty);
        let kinds: Vec<_> = m.spawns().iter().map(|s| (s.kind, s.col, s.row)).collect();
        assert_eq!(
            kinds,
            [
                (SpawnKind::Checkpoint, 2, 0),
                (SpawnKind::Player, 0, 1),
                (SpawnKind::Crab, 2, 1),
                (SpawnKind::Bean, 3, 1),
                (SpawnKind::CrateDurpin, 3, 2),
            ]
        );
    }

    #[test]
    fn every_enemy_char_maps_to_a_kind() {
        let m = parse("SOWJTBM\n#######").unwrap();
        let kinds: Vec<_> = m.spawns().iter().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            [
                SpawnKind::Player,
                SpawnKind::Octopus,
                SpawnKind::Spider,
                SpawnKind::Junkie,
                SpawnKind::TechBro,
                SpawnKind::Barista,
                SpawnKind::Fishmonger
            ]
        );
    }

    #[test]
    fn the_sleepy_variants_and_the_crow_have_their_own_chars() {
        let m = parse("Sjkpc\n#####").unwrap();
        let kinds: Vec<_> = m.spawns().iter().map(|s| s.kind).collect();
        assert_eq!(
            kinds,
            [
                SpawnKind::Player,
                SpawnKind::Jogger,
                SpawnKind::Caffeinated,
                SpawnKind::Pajama,
                SpawnKind::Crow
            ]
        );
    }

    #[test]
    fn comments_blank_edges_trailing_spaces_and_crlf_are_fine() {
        let m = parse("; header\n\n\nS.  \r\n##\r\n\n; end\n\n").unwrap();
        assert_eq!((m.width(), m.height()), (2, 2));
    }

    #[test]
    fn empty_input_is_an_error() {
        assert_eq!(parse(""), Err(LevelError::Empty));
        assert_eq!(parse("; only a comment\n\n"), Err(LevelError::Empty));
    }

    #[test]
    fn track_markers_pair_up_across_a_row_and_down_a_column() {
        let m = Tilemap::parse("S.....\n.[...]\n^.....\n......\nv.....").unwrap();
        assert_eq!(m.tracks(), &[((1, 1), (5, 1)), ((0, 2), (0, 4))]);
        assert!(!m.is_solid(1, 1), "track ends are empty tiles");
    }

    #[test]
    fn a_track_end_set_into_the_floor_leaves_the_floor_solid() {
        let m = Tilemap::parse("S^..\n....\n.v..\n####").unwrap_or_else(|e| panic!("{e}"));
        assert!(!m.is_solid(1, 0), "a track end in the air is empty");
        assert!(m.is_solid(1, 2), "the lift's foot does not dig a hole");
        let over_water = Tilemap::parse("S[.]\n~~~~").unwrap();
        assert!(!over_water.is_solid(1, 0));
    }

    #[test]
    fn an_unpaired_track_end_is_an_error() {
        for bad in ["S[...", "S.]..", "S^\n..", "Sv\n..", "[S..]\n.[...\n"] {
            let e = Tilemap::parse(bad);
            assert!(
                matches!(e, Err(LevelError::UnpairedTrack { .. })),
                "{bad:?} gave {e:?}"
            );
        }
    }

    #[test]
    fn a_y_is_a_seagull_in_the_air() {
        let m = Tilemap::parse("S.Y.\n####").unwrap();
        assert!(m
            .spawns()
            .iter()
            .any(|s| s.kind == SpawnKind::Seagull && (s.col, s.row) == (2, 0)));
        assert!(!m.is_solid(2, 0));
    }

    #[test]
    fn ragged_rows_report_the_line() {
        let err = parse("S..\n##\n").unwrap_err();
        assert_eq!(
            err,
            LevelError::RaggedRow {
                line: 2,
                expected: 3,
                found: 2
            }
        );
        assert_eq!(err.to_string(), "line 2: row is 2 tiles wide, expected 3");
    }

    #[test]
    fn unknown_chars_report_line_and_column() {
        let err = parse("; c\nS.\n.@\n").unwrap_err();
        assert_eq!(
            err,
            LevelError::UnknownChar {
                line: 3,
                col: 2,
                ch: '@'
            }
        );
        assert_eq!(err.to_string(), "line 3, col 2: unknown tile '@'");
    }

    #[test]
    fn interior_blank_lines_are_ragged_not_silently_skipped() {
        assert!(matches!(
            parse("S.\n\n##\n"),
            Err(LevelError::RaggedRow { line: 2, .. })
        ));
    }

    #[test]
    fn exactly_one_player_spawn() {
        assert_eq!(parse("..\n##\n"), Err(LevelError::MissingPlayerSpawn));
        assert_eq!(
            parse("S.\n.S\n"),
            Err(LevelError::MultiplePlayerSpawns { line: 2, col: 2 })
        );
    }

    #[test]
    fn out_of_bounds_rules() {
        let m = parse("S.\n##\n").unwrap();
        assert_eq!(m.tile_at(-1, 0), Tile::Solid);
        assert_eq!(m.tile_at(2, 0), Tile::Solid);
        assert_eq!(m.tile_at(0, -5), Tile::Empty);
        assert_eq!(m.tile_at(0, 2), Tile::Empty);
    }

    #[test]
    fn crates_are_solid_awnings_and_pits_are_not() {
        let m = parse("S?=~\n####\n").unwrap();
        assert!(m.is_solid(1, 0));
        assert!(!m.is_solid(2, 0));
        assert!(!m.is_solid(3, 0));
    }

    #[test]
    fn shipped_levels_parse() {
        let greybox = include_str!("../../../assets/levels/greybox.txt");
        let m = Tilemap::parse(greybox).expect("assets/levels/greybox.txt must stay valid");
        assert_eq!((m.width(), m.height()), (80, 12));
    }
}
