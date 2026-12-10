//! The levels of the game: which exist, what they are called, what they look like.
//!
//! Pure data. The frontend asks a [`LevelId`] for its map text and theme; the simulation
//! only ever sees the parsed [`crate::Tilemap`].

/// The art set a level is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Theme {
    /// Pike Place Market: cobbles, awnings, night rain.
    Market,
    /// The waterfront: planks, pilings, fog and ferries.
    Docks,
    /// Pioneer Square: brick streets above, the old city below.
    Square,
    /// Judkins Park and Beacon Hill: terraced streets, gardens and the light rail.
    Hill,
    /// The Ballard Locks: lock walls, gates, water and the fish ladder.
    Locks,
    /// Bellevue: glass towers, garages and office parks.
    Eastside,
    /// Mt. Rainier: forest, meadow, glacier and the summit crater.
    Mountain,
}

impl Theme {
    pub const ALL: [Theme; 7] = [
        Theme::Market,
        Theme::Docks,
        Theme::Square,
        Theme::Hill,
        Theme::Locks,
        Theme::Eastside,
        Theme::Mountain,
    ];

    /// Prefix of this theme's clip names in the sprite manifest (`docks.tile.solid_top`).
    /// The market's art has no prefix: it is the default every other theme falls back to.
    pub fn prefix(self) -> Option<&'static str> {
        match self {
            Theme::Market => None,
            Theme::Docks => Some("docks"),
            Theme::Square => Some("square"),
            Theme::Hill => Some("hill"),
            Theme::Locks => Some("locks"),
            Theme::Eastside => Some("bellevue"),
            Theme::Mountain => Some("rainier"),
        }
    }

    /// The tile row of the street's floor: the backdrop stands on it. The Market and the
    /// Docks are 12 rows tall with their floor at row 10; Pioneer Square is taller.
    pub fn ground_row(self) -> i32 {
        match self {
            Theme::Market | Theme::Docks | Theme::Hill | Theme::Eastside | Theme::Mountain => 10,
            Theme::Square => 14,
            // The Locks are a tall level: the walkway is near the bottom, the fish ladder
            // climbs from it to the upper lock.
            Theme::Locks => 22,
        }
    }

    /// The first row of the underground, if the level has one: everything from here down is
    /// dark and walled in rather than open sky.
    pub fn underground_row(self) -> Option<i32> {
        match self {
            Theme::Square => Some(16),
            _ => None,
        }
    }

    /// Sky colour behind the parallax, as (r, g, b) in 0..1.
    pub fn sky(self) -> [f32; 3] {
        match self {
            Theme::Market => [0.10, 0.14, 0.24],
            Theme::Docks => [0.19, 0.26, 0.32],
            Theme::Square => [0.15, 0.12, 0.20],
            Theme::Hill => [0.30, 0.38, 0.52],
            Theme::Locks => [0.22, 0.34, 0.40],
            Theme::Eastside => [0.20, 0.28, 0.40],
            Theme::Mountain => [0.40, 0.52, 0.68],
        }
    }

    /// Rain colour and opacity, as (r, g, b, a).
    pub fn rain(self) -> [f32; 4] {
        match self {
            Theme::Market => [0.75, 0.85, 1.0, 0.35],
            Theme::Docks => [0.80, 0.92, 0.95, 0.42],
            Theme::Square => [0.82, 0.80, 0.92, 0.30],
            Theme::Hill => [0.80, 0.88, 1.0, 0.22],
            Theme::Locks => [0.78, 0.92, 0.96, 0.40],
            Theme::Eastside => [0.80, 0.86, 0.95, 0.25],
            Theme::Mountain => [0.92, 0.95, 1.0, 0.45],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LevelId {
    Market,
    Docks,
    Square,
    Hill,
    Locks,
    Bellevue,
    Rainier,
}

impl LevelId {
    pub const ALL: [LevelId; 7] = [
        LevelId::Market,
        LevelId::Docks,
        LevelId::Square,
        LevelId::Hill,
        LevelId::Locks,
        LevelId::Bellevue,
        LevelId::Rainier,
    ];

    /// 1 to 7.
    pub fn number(self) -> u8 {
        match self {
            LevelId::Market => 1,
            LevelId::Docks => 2,
            LevelId::Square => 3,
            LevelId::Hill => 4,
            LevelId::Locks => 5,
            LevelId::Bellevue => 6,
            LevelId::Rainier => 7,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            LevelId::Market => "Pike Place Market",
            LevelId::Docks => "The Docks",
            LevelId::Square => "Pioneer Square",
            LevelId::Hill => "Beacon Hill",
            LevelId::Locks => "Ballard Locks",
            LevelId::Bellevue => "Bellevue",
            LevelId::Rainier => "Mt. Rainier",
        }
    }

    /// Where the level's node sits on the overworld map, as (x, y) from 0 to 1, left to right
    /// and top to bottom: Seattle with the Sound on the left and the lake in the middle.
    pub fn map_pos(self) -> (f32, f32) {
        match self {
            LevelId::Market => (0.43, 0.36),
            LevelId::Docks => (0.37, 0.50),
            LevelId::Square => (0.46, 0.62),
            LevelId::Hill => (0.53, 0.77),
            LevelId::Locks => (0.34, 0.15),
            LevelId::Bellevue => (0.80, 0.36),
            LevelId::Rainier => (0.88, 0.86),
        }
    }

    /// Position in [`LevelId::ALL`] (0 for the first level).
    pub fn index(self) -> usize {
        usize::from(self.number()) - 1
    }

    /// What the results screen says about `hero` and this level.
    pub fn cleared_line(self, hero: &str) -> String {
        match self {
            LevelId::Market => format!("{hero} saved Pike Place. Mostly."),
            LevelId::Docks => format!("{hero} sent the Geoduck back to bed."),
            LevelId::Square => format!("{hero} took the rats' crown. Politely."),
            LevelId::Hill => format!("{hero} woke up the neighbourhood."),
            LevelId::Locks => format!("{hero} got everyone through the locks."),
            LevelId::Bellevue => format!("{hero} out-pivoted the Eastside."),
            LevelId::Rainier => format!("{hero} climbed the big one."),
        }
    }

    /// A short lowercase id for file names: `market`, `docks`, `square`.
    pub fn slug(self) -> &'static str {
        match self {
            LevelId::Market => "market",
            LevelId::Docks => "docks",
            LevelId::Square => "square",
            LevelId::Hill => "hill",
            LevelId::Locks => "locks",
            LevelId::Bellevue => "bellevue",
            LevelId::Rainier => "rainier",
        }
    }

    /// One line shown on the title card.
    pub fn tagline(self) -> &'static str {
        match self {
            LevelId::Market => "Fresh fish, fresh burps.",
            LevelId::Docks => "Ferries, fog and a very large clam.",
            LevelId::Square => "The city on top. The city underneath. The rats.",
            LevelId::Hill => "Judkins Park to the hilltop. Mind the Sleepies.",
            LevelId::Locks => "Seals, salmon and a very busy staircase of water.",
            LevelId::Bellevue => "Glass towers, standing desks and a great many scooters.",
            LevelId::Rainier => "The big one. It has been waiting. It burps.",
        }
    }

    /// The boss at the end of this level; `None` where the finale is fought in waves.
    pub fn boss(self) -> Option<crate::BossKind> {
        match self {
            LevelId::Market => Some(crate::BossKind::Octopus),
            LevelId::Docks => Some(crate::BossKind::Geoduck),
            LevelId::Square => Some(crate::BossKind::RatKing),
            // Beacon Hill ends in the plaza wave fight, with no boss.
            LevelId::Hill => None,
            // Placeholders until each level gets its own finale (see the epics).
            LevelId::Rainier => Some(crate::BossKind::Mountain),
            LevelId::Bellevue => Some(crate::BossKind::TechCeo),
            LevelId::Locks => Some(crate::BossKind::Lockmaster),
        }
    }

    pub fn theme(self) -> Theme {
        match self {
            LevelId::Market => Theme::Market,
            LevelId::Docks => Theme::Docks,
            LevelId::Square => Theme::Square,
            LevelId::Hill => Theme::Hill,
            LevelId::Locks => Theme::Locks,
            LevelId::Bellevue => Theme::Eastside,
            LevelId::Rainier => Theme::Mountain,
        }
    }

    /// The level's ASCII map (see [`crate::level`] for the legend).
    pub fn source(self) -> &'static str {
        match self {
            LevelId::Market => include_str!("../../../assets/levels/level1.txt"),
            LevelId::Docks => include_str!("../../../assets/levels/level2.txt"),
            LevelId::Square => include_str!("../../../assets/levels/level3.txt"),
            LevelId::Hill => include_str!("../../../assets/levels/level4.txt"),
            LevelId::Locks => include_str!("../../../assets/levels/level5.txt"),
            LevelId::Bellevue => include_str!("../../../assets/levels/level6.txt"),
            LevelId::Rainier => include_str!("../../../assets/levels/level7.txt"),
        }
    }

    /// The level after this one, if any.
    pub fn next(self) -> Option<LevelId> {
        match self {
            LevelId::Market => Some(LevelId::Docks),
            LevelId::Docks => Some(LevelId::Square),
            LevelId::Rainier => None,
            LevelId::Square => Some(LevelId::Hill),
            LevelId::Hill => Some(LevelId::Locks),
            LevelId::Locks => Some(LevelId::Bellevue),
            LevelId::Bellevue => Some(LevelId::Rainier),
        }
    }

    /// Selection order wraps: Mt. Rainier -> Market.
    pub fn cycle_next(self) -> LevelId {
        self.next().unwrap_or(LevelId::Market)
    }

    pub fn cycle_prev(self) -> LevelId {
        match self {
            LevelId::Market => LevelId::Rainier,
            LevelId::Docks => LevelId::Market,
            LevelId::Square => LevelId::Docks,
            LevelId::Hill => LevelId::Square,
            LevelId::Locks => LevelId::Hill,
            LevelId::Bellevue => LevelId::Locks,
            LevelId::Rainier => LevelId::Bellevue,
        }
    }

    /// Key used in the save file.
    pub fn key(self) -> &'static str {
        match self {
            LevelId::Market => "1",
            LevelId::Docks => "2",
            LevelId::Square => "3",
            LevelId::Hill => "4",
            LevelId::Locks => "5",
            LevelId::Bellevue => "6",
            LevelId::Rainier => "7",
        }
    }

    pub fn from_key(s: &str) -> Option<LevelId> {
        LevelId::ALL.into_iter().find(|l| l.key() == s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::SpawnKind, Tile, Tilemap};

    #[test]
    fn only_the_square_has_an_underground_and_it_lies_below_the_street() {
        for t in Theme::ALL {
            match t.underground_row() {
                Some(u) => assert!(u > t.ground_row(), "{t:?}: the street floor is above it"),
                None => assert!(t != Theme::Square),
            }
        }
        assert!(Theme::Square.underground_row().is_some());
    }

    #[test]
    fn every_theme_has_a_distinct_look_and_only_the_market_is_unprefixed() {
        let skies: std::collections::HashSet<String> = Theme::ALL
            .iter()
            .map(|t| format!("{:?}", t.sky()))
            .collect();
        assert_eq!(skies.len(), Theme::ALL.len());
        assert_eq!(Theme::Market.prefix(), None);
        for t in [Theme::Docks, Theme::Square] {
            assert!(t.prefix().is_some());
        }
        for t in Theme::ALL {
            assert!(t.sky().iter().all(|c| (0.0..=1.0).contains(c)));
            assert!(t.rain().iter().all(|c| (0.0..=1.0).contains(c)));
        }
    }

    /// A conservative jump: a little under the 3.5 tiles the heroes really manage.
    const SURE_JUMP: f32 = 3.0;

    /// Can a small hero standing somewhere within four tiles of column `col` get their body
    /// into the tile at (`col`, `row`) by jumping from a floor?
    fn can_touch(map: &Tilemap, col: i32, row: i32) -> bool {
        let h = map.height() as i32;
        (col - 4..=col + 4).any(|x| {
            (row - 1..h).any(|f| {
                // Crates do not count: you cannot stand on one before you have reached it.
                let floor = matches!(map.tile_at(x, f), Tile::Solid | Tile::OneWay)
                    && !map.is_solid(x, f - 1);
                // Feet at the top of the floor; the apex puts them SURE_JUMP higher, and the
                // body must overlap the tile by at least half of it.
                floor && (f as f32 - SURE_JUMP) <= row as f32 + 1.5
            })
        })
    }

    /// Is the find at (`col`, `row`) reachable? In the open level that means a hero can jump to
    /// it. A find in a small sealed nook (up to 60 cells) needs a secret wall that EVERY hero
    /// can open: only Bear dashes, so the wall must have open air above it, where any hero can
    /// land on it and ground-pound down.
    fn find_is_reachable(map: &Tilemap, col: i32, row: i32) -> bool {
        let open = |c: i32, r: i32| {
            !matches!(
                map.tile_at(c, r),
                Tile::Solid | Tile::Crate | Tile::Fragile | Tile::Secret | Tile::OneWay
            ) && c >= 0
                && r >= 0
                && (c as usize) < map.width()
                && (r as usize) < map.height()
        };
        let mut seen = std::collections::HashSet::new();
        let mut queue = vec![(col, row)];
        while let Some((c, r)) = queue.pop() {
            if !seen.insert((c, r)) {
                continue;
            }
            if seen.len() > 60 {
                // Not a nook: open to the level, so it only needs to be within a jump.
                return can_touch(map, col, row);
            }
            for (dc, dr) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nc, nr) = (c + dc, r + dr);
                if open(nc, nr) {
                    queue.push((nc, nr));
                }
            }
        }
        seen.iter().any(|&(c, r)| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(dc, dr)| {
                let (wc, wr) = (c + dc, r + dr);
                map.tile_at(wc, wr) == Tile::Secret
                    && open(wc, wr - 1)
                    && !seen.contains(&(wc, wr - 1))
                    && can_touch(map, wc, wr - 1)
            })
        })
    }

    #[test]
    fn every_crate_can_be_hit_and_every_pickup_can_be_reached() {
        for id in LevelId::ALL {
            let map = Tilemap::parse(id.source()).unwrap();
            for sp in map.spawns() {
                match sp.kind {
                    SpawnKind::CrateDurpin
                    | SpawnKind::CrateMilk
                    | SpawnKind::CrateBinky
                    | SpawnKind::CrateUmbrella => {
                        // Hit from below: the head (one tile above the feet) meets its underside.
                        let hit = (sp.col - 4..=sp.col + 4).any(|x| {
                            (sp.row..map.height() as i32).any(|f| {
                                matches!(map.tile_at(x, f), Tile::Solid | Tile::OneWay)
                                    && !map.is_solid(x, f - 1)
                                    && (f as f32 - SURE_JUMP - 1.0) <= (sp.row + 1) as f32
                            })
                        });
                        assert!(
                            hit,
                            "{id:?}: crate at ({}, {}) cannot be hit",
                            sp.col, sp.row
                        );
                        // The item comes out on top of it.
                        assert!(
                            can_touch(&map, sp.col, sp.row - 1),
                            "{id:?}: the item from the crate at ({}, {}) is out of reach",
                            sp.col,
                            sp.row
                        );
                    }
                    SpawnKind::GoldenBean => assert!(
                        find_is_reachable(&map, sp.col, sp.row),
                        "{id:?}: the find at ({}, {}) has no way in",
                        sp.col,
                        sp.row
                    ),
                    SpawnKind::Durpin
                    | SpawnKind::Milk
                    | SpawnKind::Binky
                    | SpawnKind::Umbrella => assert!(
                        can_touch(&map, sp.col, sp.row),
                        "{id:?}: pickup at ({}, {}) is out of reach",
                        sp.col,
                        sp.row
                    ),
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn no_level_hides_more_finds_than_the_save_has_bits_for() {
        for id in LevelId::ALL {
            let map = Tilemap::parse(id.source()).unwrap();
            let finds = map
                .spawns()
                .iter()
                .filter(|s| s.kind == SpawnKind::GoldenBean)
                .count();
            assert!(finds <= crate::world::MAX_FINDS, "{id:?} hides {finds}");
        }
    }

    #[test]
    fn a_find_in_a_sealed_nook_needs_a_secret_wall_to_get_in() {
        // The bean is walled in on the right of the floor: a nook with no way in.
        let sealed = Tilemap::parse("S....#g#\n#####ss#\n########").unwrap();
        let g = |m: &Tilemap| {
            let s = m
                .spawns()
                .iter()
                .find(|s| s.kind == SpawnKind::GoldenBean)
                .unwrap();
            (s.col, s.row)
        };
        // With plain walls all round it is out of reach.
        let plain = Tilemap::parse("S....#g#\n########\n########").unwrap();
        let (c, r) = g(&plain);
        assert!(!find_is_reachable(&plain, c, r), "no way in");
        // A hut whose roof covers its secret wall can only be opened by a dash: that is Bear's
        // alone, so it does not count.
        let closed = Tilemap::parse("S........\n.....###.\n.....#gs.\n#########").unwrap();
        let (c, r) = g(&closed);
        assert!(
            !find_is_reachable(&closed, c, r),
            "only a dash opens a wall with a roof over it"
        );
        // With open air above the wall, any hero can land on it and ground-pound through.
        let open = Tilemap::parse("S........\n.....##..\n.....#gs.\n#########").unwrap();
        let (c, r) = g(&open);
        assert!(
            find_is_reachable(&open, c, r),
            "pound through the secret wall"
        );
        // A secret floor under a standable cell lets a pound in from above.
        let below = Tilemap::parse("S....\n.....\n.....\n#sss#\n#g.g#\n#####").unwrap();
        let (c, r) = g(&below);
        assert!(
            find_is_reachable(&below, c, r),
            "pound through the secret floor"
        );
        // Sealed behind a secret wall that nobody can get to is still no way in.
        let (c, r) = g(&sealed);
        assert!(
            !find_is_reachable(&sealed, c, r),
            "its secret floor is inside the rock"
        );
    }

    /// Each new move is shown on a keycap just before the level first needs it, once per
    /// control per level: duck where a tunnel is one tile high, ground-pound over a hatch, glide
    /// after an Umbrella that a pit is built around.
    #[test]
    fn the_new_moves_are_taught_where_the_levels_first_need_them() {
        let count = |id: LevelId, kind: SpawnKind| {
            Tilemap::parse(id.source())
                .unwrap()
                .spawns()
                .iter()
                .filter(|s| s.kind == kind)
                .count()
        };
        for (id, duck, pound, glide) in [
            (LevelId::Market, 1, 0, 1),
            (LevelId::Docks, 0, 1, 1),
            (LevelId::Square, 1, 0, 1),
        ] {
            assert_eq!(count(id, SpawnKind::HintDuck), duck, "{id:?}: duck keycaps");
            assert_eq!(
                count(id, SpawnKind::HintPound),
                pound,
                "{id:?}: pound keycaps"
            );
            assert_eq!(
                count(id, SpawnKind::HintGlide),
                glide,
                "{id:?}: glide keycaps"
            );
        }
        // Never more than one sign per control in a level.
        for id in LevelId::ALL {
            for kind in [
                SpawnKind::HintDuck,
                SpawnKind::HintPound,
                SpawnKind::HintGlide,
            ] {
                assert!(count(id, kind) <= 1, "{id:?}: two signs for one control");
            }
        }
    }

    #[test]
    fn the_reachability_check_rejects_a_find_too_high_to_jump_to() {
        // A bean three tiles up is within a jump; one five tiles up is not.
        let low = Tilemap::parse("....\n....\n....\nSg..\n####").unwrap();
        let high = Tilemap::parse(".g..\n....\n....\n....\n....\nS...\n####").unwrap();
        let g = |m: &Tilemap| {
            let s = m
                .spawns()
                .iter()
                .find(|s| s.kind == SpawnKind::GoldenBean)
                .unwrap();
            (s.col, s.row)
        };
        let (c, r) = g(&low);
        assert!(can_touch(&low, c, r));
        let (c, r) = g(&high);
        assert!(
            !can_touch(&high, c, r),
            "nothing reaches a find five tiles up"
        );
    }

    /// Balance guards for the whole game: a death never costs more than 140 columns of
    /// progress, and every level hides at least two Golden Beans.
    #[test]
    fn every_level_has_close_checkpoints_and_two_hidden_finds() {
        for id in LevelId::ALL {
            let map = Tilemap::parse(id.source()).unwrap();
            let mut marks: Vec<i32> = map
                .spawns()
                .iter()
                .filter(|s| s.kind == SpawnKind::Checkpoint)
                .map(|s| s.col)
                .collect();
            marks.push(0);
            marks.push(
                map.spawns()
                    .iter()
                    .find(|s| s.kind == SpawnKind::BossDoor)
                    .map_or(map.width() as i32, |s| s.col),
            );
            marks.sort_unstable();
            let gap = marks.windows(2).map(|w| w[1] - w[0]).max().unwrap();
            assert!(gap <= 140, "{id:?}: {gap} columns between checkpoints");
            let finds = map
                .spawns()
                .iter()
                .filter(|s| s.kind == SpawnKind::GoldenBean)
                .count();
            assert!(
                (2..=crate::world::MAX_FINDS).contains(&finds),
                "{id:?}: {finds} finds"
            );
        }
    }

    #[test]
    fn rainier_climbs_through_its_weather_in_order_and_ends_at_the_boss_door() {
        let map = Tilemap::parse(LevelId::Rainier.source()).unwrap();
        assert_eq!(map.width(), 300);
        let at = |k: SpawnKind| -> Vec<i32> {
            map.spawns()
                .iter()
                .filter(|s| s.kind == k)
                .map(|s| s.col)
                .collect()
        };
        // Marmots first, goats and wind in the meadow, ice on the glacier, the avalanche run
        // in the caves, vents and goats in the crater.
        assert!(at(SpawnKind::Marmot).iter().any(|&c| c < 60));
        assert!(at(SpawnKind::Goat).iter().all(|&c| c >= 60));
        assert!(at(SpawnKind::GustRight)
            .iter()
            .any(|&c| (60..120).contains(&c)));
        assert!(at(SpawnKind::Ice).iter().all(|&c| (120..180).contains(&c)));
        assert!(at(SpawnKind::GustLeft)
            .iter()
            .any(|&c| (120..180).contains(&c)));
        let run = at(SpawnKind::Avalanche);
        assert_eq!(run.len(), 2, "one avalanche run");
        assert!(run.iter().all(|&c| (180..240).contains(&c)));
        assert!(at(SpawnKind::Rockfall).iter().any(|&c| c < 60));
        assert!(at(SpawnKind::Rockfall)
            .iter()
            .any(|&c| (180..240).contains(&c)));
        assert!(at(SpawnKind::Vent).iter().any(|&c| c >= 240));
        assert!(
            !at(SpawnKind::Checkpoint)
                .iter()
                .any(|&c| c > run[0] && c < run[1]),
            "no flag inside the avalanche run"
        );
        assert!(at(SpawnKind::Checkpoint).len() >= 5, "a flag per act");
        assert!(at(SpawnKind::BossDoor).iter().all(|&c| c >= 240));
    }

    #[test]
    fn bellevue_teaches_its_hazards_in_order_and_ends_at_the_boss_door() {
        let map = Tilemap::parse(LevelId::Bellevue.source()).unwrap();
        assert_eq!(map.width(), 300);
        let at = |k: SpawnKind| -> Vec<i32> {
            map.spawns()
                .iter()
                .filter(|s| s.kind == k)
                .map(|s| s.col)
                .collect()
        };
        // A swarm, a desk and a lone tech-bro open the garage; belts and consultants are the
        // lobby; drones arrive on the roofs; the bridge has its shuttles.
        assert!(at(SpawnKind::TechSwarm).iter().any(|&c| c < 60));
        assert!(at(SpawnKind::Spring).iter().any(|&c| c < 60));
        assert!(at(SpawnKind::BeltRight)
            .iter()
            .any(|&c| (60..120).contains(&c)));
        assert!(at(SpawnKind::BeltLeft)
            .iter()
            .any(|&c| (60..120).contains(&c)));
        assert!(at(SpawnKind::Consultant).iter().all(|&c| c >= 60));
        assert!(at(SpawnKind::Drone).iter().all(|&c| c >= 120));
        assert!(map.tracks().len() >= 2, "shuttles on the glass bridge");
        assert!(at(SpawnKind::Checkpoint).len() >= 5, "a flag per act");
        assert!(at(SpawnKind::BossDoor).iter().all(|&c| c >= 240));
    }

    #[test]
    fn the_locks_introduce_each_mechanic_and_end_at_the_boss_door() {
        let map = Tilemap::parse(LevelId::Locks.source()).unwrap();
        let count = |k: SpawnKind| map.spawns().iter().filter(|s| s.kind == k).count();
        let at = |k: SpawnKind| -> Vec<i32> {
            map.spawns()
                .iter()
                .filter(|s| s.kind == k)
                .map(|s| s.col)
                .collect()
        };
        assert_eq!(map.width(), 300);
        assert!(map.height() >= 24, "a tall level for the fish ladder");
        // The lock machinery.
        assert_eq!(
            crate::lockworks::Tide::all(&map).len(),
            2,
            "two tide chambers"
        );
        let gates = (0..map.height() as i32)
            .flat_map(|r| (0..map.width() as i32).map(move |c| (c, r)))
            .filter(|&(c, r)| map.tile_at(c, r) == crate::Tile::Gate)
            .count();
        assert!(gates >= 16, "four gates, four tall: {gates}");
        assert_eq!(
            count(SpawnKind::SalmonRight),
            3,
            "one salmon per ladder pool"
        );
        // The creatures appear in the order they are taught: seals and crabs first, the
        // pufferfish in the big lock.
        assert!(
            at(SpawnKind::Seal).iter().any(|&c| c < 60),
            "a seal in act 1"
        );
        assert!(at(SpawnKind::Barnacle)
            .iter()
            .any(|&c| (60..120).contains(&c)));
        assert!(at(SpawnKind::Puffer).iter().all(|&c| c >= 120));
        assert!(count(SpawnKind::Puffer) >= 3);
        // Five checkpoints, one per act, and the door is in the last act.
        assert!(count(SpawnKind::Checkpoint) >= 5);
        assert!(at(SpawnKind::BossDoor).iter().all(|&c| c >= 240));
        // Boats on the big lock's channel.
        assert!(map.tracks().len() >= 2);
    }

    #[test]
    fn every_level_parses_and_has_one_spawn_one_door_and_one_boss() {
        for id in LevelId::ALL {
            let map = Tilemap::parse(id.source()).unwrap_or_else(|e| panic!("{id:?}: {e}"));
            let count = |k: SpawnKind| map.spawns().iter().filter(|s| s.kind == k).count();
            assert_eq!(count(SpawnKind::Player), 1, "{id:?} spawn");
            assert_eq!(count(SpawnKind::BossDoor), 1, "{id:?} door");
            match id.boss() {
                Some(boss) => {
                    assert_eq!(
                        count(SpawnKind::Boss(boss)),
                        1,
                        "{id:?} needs exactly one {boss:?}"
                    );
                    let bosses = map
                        .spawns()
                        .iter()
                        .filter(|s| matches!(s.kind, SpawnKind::Boss(_)))
                        .count();
                    assert_eq!(bosses, 1, "{id:?} has only its own boss");
                    assert_eq!(count(SpawnKind::WaveFinale), 0, "{id:?} has a boss");
                }
                None => {
                    assert_eq!(
                        count(SpawnKind::WaveFinale),
                        1,
                        "{id:?} needs a wave finale"
                    );
                    assert!(
                        !map.spawns()
                            .iter()
                            .any(|s| matches!(s.kind, SpawnKind::Boss(_))),
                        "{id:?} fights in waves, not a boss"
                    );
                }
            }
            assert!(
                count(SpawnKind::Checkpoint) >= 1,
                "{id:?} needs a checkpoint"
            );
        }
    }

    #[test]
    fn map_nodes_are_distinct_and_on_the_map() {
        for (i, a) in LevelId::ALL.iter().enumerate() {
            let (x, y) = a.map_pos();
            assert!(
                (0.05..=0.95).contains(&x) && (0.05..=0.95).contains(&y),
                "{a:?}"
            );
            assert_eq!(a.index(), i);
            for b in &LevelId::ALL[i + 1..] {
                let (bx, by) = b.map_pos();
                let d = ((x - bx).powi(2) + (y - by).powi(2)).sqrt();
                assert!(d > 0.1, "{a:?} and {b:?} overlap on the map");
            }
        }
    }

    #[test]
    fn levels_chain_in_order_and_the_last_has_no_next() {
        assert_eq!(LevelId::Market.next(), Some(LevelId::Docks));
        assert_eq!(LevelId::Docks.next(), Some(LevelId::Square));
        assert_eq!(LevelId::Square.next(), Some(LevelId::Hill));
        assert_eq!(LevelId::Rainier.next(), None);
        let numbers: Vec<u8> = LevelId::ALL.iter().map(|l| l.number()).collect();
        assert_eq!(numbers, [1, 2, 3, 4, 5, 6, 7]);
        // `next` walks the whole list in order and the selection wraps both ways.
        let mut at = LevelId::Market;
        for want in &LevelId::ALL[1..] {
            at = at.next().unwrap();
            assert_eq!(at, *want);
        }
        assert_eq!(LevelId::Rainier.cycle_next(), LevelId::Market);
        assert_eq!(LevelId::Market.cycle_prev(), LevelId::Rainier);
        for l in LevelId::ALL {
            assert_eq!(l.cycle_next().cycle_prev(), l);
            assert_eq!(LevelId::from_key(l.key()), Some(l));
        }
    }

    #[test]
    fn the_docks_use_their_movers_gulls_and_sailors() {
        let map = Tilemap::parse(LevelId::Docks.source()).unwrap();
        let count = |k: SpawnKind| map.spawns().iter().filter(|s| s.kind == k).count();
        assert!(map.tracks().len() >= 6, "barges and a lift");
        assert!(
            map.tracks().iter().any(|((c0, _), (c1, _))| c0 == c1),
            "at least one lift"
        );
        assert!(count(SpawnKind::Seagull) >= 6);
        assert!(count(SpawnKind::Sailor) >= 5);
        assert!(count(SpawnKind::Checkpoint) >= 2);
    }

    #[test]
    fn the_square_is_tall_with_a_street_a_hatch_and_a_buried_city() {
        let map = Tilemap::parse(LevelId::Square.source()).unwrap();
        let theme = Theme::Square;
        assert!(map.height() as i32 > theme.underground_row().unwrap() + 6);
        // The street floor is where the theme's backdrop expects it.
        let ground = theme.ground_row();
        assert!(map.is_solid(10, ground) && !map.is_solid(10, ground - 1));
        let count = |k: SpawnKind| map.spawns().iter().filter(|s| s.kind == k).count();
        assert!(count(SpawnKind::Rat) >= 3 && count(SpawnKind::RatPack) >= 1);
        assert!(count(SpawnKind::Junkie) >= 2 && count(SpawnKind::TechBro) >= 2);
        assert!(count(SpawnKind::Lamp) >= 3, "lanterns for the dark");
        assert!(count(SpawnKind::Checkpoint) >= 2);
        // A hatch: a column of open tiles from the street floor down into the hall.
        let hatch = (0..map.width() as i32)
            .find(|&c| (ground..ground + 6).all(|r| !map.is_solid(c, r)))
            .expect("a hatch");
        assert!(hatch > 100, "the street comes first");
    }

    #[test]
    fn the_buried_city_has_spiders_packs_a_cistern_and_the_rat_kings_door() {
        let map = Tilemap::parse(LevelId::Square.source()).unwrap();
        let under = Theme::Square.underground_row().unwrap();
        let below = |k: SpawnKind| {
            map.spawns()
                .iter()
                .filter(|s| s.kind == k && s.row >= under)
                .count()
        };
        assert!(below(SpawnKind::Spider) >= 2, "ceiling spiders");
        assert!(below(SpawnKind::RatPack) >= 3, "rat packs");
        assert!(below(SpawnKind::Rat) >= 6);
        assert!(below(SpawnKind::Checkpoint) >= 3);
        assert!(
            below(SpawnKind::BossDoor) == 1
                && below(SpawnKind::Boss(crate::BossKind::RatKing)) == 1
        );
        // The cistern: open room two floors under the street hall.
        assert!(
            !map.is_solid(430, 28) && map.is_solid(430, 24),
            "a sub-basement under the hall"
        );
        assert!(
            map.is_solid(420, 31) && map.is_solid(445, 30),
            "with a floor of its own"
        );
    }

    #[test]
    fn falling_down_the_hatch_lands_you_safe_in_the_buried_city() {
        use crate::{Hero, Input, Tier, World};
        let map = Tilemap::parse(LevelId::Square.source()).unwrap();
        let mut w = World::new(map, Hero::Bear);
        w.set_player_tier(Tier::Small);
        w.debug_warp(151, 13);
        for _ in 0..180 {
            w.step(&Input::default());
        }
        assert!(!w.is_dead(), "a nine-tile drop is not a fall to death");
        assert!(
            w.player().pos.y > 23.0 * 16.0 - 20.0,
            "down on the buried floor, y = {}",
            w.player().pos.y
        );
        assert!(w.camera().y > 150.0, "the camera followed it down");
    }

    #[test]
    fn selection_wraps_both_ways() {
        let mut l = LevelId::Market;
        for _ in 0..LevelId::ALL.len() {
            l = l.cycle_next();
        }
        assert_eq!(l, LevelId::Market);
        assert_eq!(LevelId::Market.cycle_prev(), LevelId::Rainier);
        assert_eq!(LevelId::Square.cycle_prev().cycle_next(), LevelId::Square);
    }

    #[test]
    fn save_keys_round_trip_and_names_are_distinct() {
        for id in LevelId::ALL {
            assert_eq!(LevelId::from_key(id.key()), Some(id));
        }
        assert_eq!(LevelId::from_key("9"), None);
        let names: std::collections::HashSet<_> = LevelId::ALL.iter().map(|l| l.name()).collect();
        assert_eq!(names.len(), LevelId::ALL.len());
    }
}
