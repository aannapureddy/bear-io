//! Seattle gags and one-liners: pure data and timing, no drawing.
//!
//! Nothing here touches the simulation. The renderer asks "where is the gull?" and "which
//! line do I show?"; both answers depend only on the tick, the camera or a counter, so
//! they are reproducible and tested. No real brands anywhere: landmarks (Pike Place, the
//! Gum Wall, the Space Needle) are places, not products.

use crate::{LevelId, TILE};

/// Columns where a bronze market pig sits on the ground (checked free in the level by a test).
pub const PIG_COLS: [i32; 2] = [60, 456];

/// Ticks between gull flights, and how long one crossing takes.
pub const GULL_PERIOD: u64 = 900;
pub const GULL_FLIGHT: u64 = 460;
/// Gull distance travelled per flight, in pixels (a little wider than the view).
const GULL_SPAN: f32 = 380.0;
/// The fish stalls (Act 2A, columns 100 to 186): a gull here is carrying lunch.
const STALLS: (f32, f32) = (100.0 * TILE as f32, 186.0 * TILE as f32);

/// A gull in flight (top-left of its 32x24 frame is not used: x is its centre, y its feet).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gull {
    pub x: f32,
    pub y: f32,
    /// Carrying a fish it just stole from a stall.
    pub fish: bool,
}

/// The gull crossing the screen at `tick`, if one is up. It flies right to left across the
/// view the camera shows at `cam_x`, bobbing, and carries a fish while over the fish stalls.
pub fn gull(tick: u64, cam_x: f32) -> Option<Gull> {
    let phase = tick % GULL_PERIOD;
    if phase >= GULL_FLIGHT {
        return None;
    }
    let t = phase as f32 / GULL_FLIGHT as f32;
    let x = cam_x + GULL_SPAN - 20.0 - t * GULL_SPAN;
    let y = 46.0 + (phase as f32 / 14.0).sin() * 6.0;
    Some(Gull {
        x,
        y,
        fish: (STALLS.0..STALLS.1).contains(&x),
    })
}

/// Death one-liners, cycled in order so repeated deaths never repeat a joke early.
pub const DEATH_LINES: [&str; 16] = [
    "You got Seattle Frozen",
    "It's not raining, it's misting",
    "The Sound is colder than it looks",
    "A seagull saw everything",
    "Have you tried not falling?",
    "That was a very Seattle way to go",
    "Your umbrella was in the other bag",
    "The ferry left without you",
    "Traffic on the bridge. Again.",
    "Fish were thrown. Mistakes were made.",
    "The octopus will not be taking questions",
    "Please enjoy this complimentary drizzle",
    "Even the pig is judging you",
    "Pro tip: gravity is undefeated",
    "Somebody call a very polite tow truck",
    "Medium roast, extra regret",
];

/// Lines for the title screen and the page while the game downloads.
pub const LOADING_LINES: [&str; 10] = [
    "Seattle. Pike Place. Burping sea creatures.",
    "Loading rain...",
    "Warming up the coffee...",
    "Untangling the gum wall...",
    "Fresh fish, fresh burps.",
    "Waiting for the ferry...",
    "Now with 40% more drizzle.",
    "Finding parking near the market...",
    "Everything is within walking distance, uphill.",
    "The octopus has been expecting you.",
];

/// One-liners only the Market gets (Gum Wall and rooftops).
pub const MARKET_DEATH_LINES: [&str; 4] = [
    "Stuck on the Gum Wall. Literally.",
    "You ducked too late. Or not at all.",
    "That was a fall with ambition",
    "The rooftop was not a trampoline",
];

/// One-liners only the Docks gets.
pub const DOCKS_DEATH_LINES: [&str; 10] = [
    "Sleeping with the fishes was not the plan",
    "The ferry left. You were not on it.",
    "A seagull ate the evidence",
    "That barge was not coming back",
    "The geoduck says: tsk",
    "Anchors aweigh, and so are you",
    "Dockside lunch: you were on the menu",
    "Fog does not forgive",
    "The hatch on that container was not a door",
    "Glide first, ask the ferry later",
];

/// One-liners only Pioneer Square gets.
pub const SQUARE_DEATH_LINES: [&str; 10] = [
    "Down the hatch. Not on purpose.",
    "The rats unionized",
    "A pigeon witnessed this",
    "Never trust a lantern in a hurry",
    "The Square is older than it looks",
    "Squeak. Then ouch.",
    "Mind the gap. And the rats.",
    "That was the Rat King's idea of a joke",
    "The clock tower keeps better time than you",
    "Ducking is not a character flaw",
];

/// Title-screen lines for the Docks and the Square.
pub const DOCKS_LOADING_LINES: [&str; 4] = [
    "Fog rolling in off the Sound...",
    "Checking the tide tables...",
    "Untangling the anchor chain...",
    "The ferry is only slightly late...",
];
pub const SQUARE_LOADING_LINES: [&str; 4] = [
    "Counting the bricks...",
    "Lighting the lanterns...",
    "Chasing pigeons off the pergola...",
    "Whispering to the rats...",
];

/// One-liners only Beacon Hill gets.
pub const HILL_DEATH_LINES: [&str; 8] = [
    "Everything on Beacon Hill is uphill from here",
    "Outlasted by a Sleepy. Respect.",
    "The light rail came and went. So did you.",
    "A jogger said 'on your left' and meant it",
    "The garden did not need the extra fertilizer",
    "Nap time. Yours, this time.",
    "Caffeinated Sleepies are a lot",
    "The view is great from down here, too",
];
pub const HILL_LOADING_LINES: [&str; 4] = [
    "Watering the community garden...",
    "Waiting for the light rail...",
    "Walking the dog uphill...",
    "Hushing the neighbors' wind chimes...",
];

pub const LOCKS_DEATH_LINES: [&str; 8] = [
    "The gate closed. The gate does that.",
    "Sea lions have right of way",
    "Nobody told the salmon you were coming",
    "Swept down the ship canal, ever so politely",
    "A pufferfish had notes on your landing",
    "The lock filled. So did your hat.",
    "Boat horn. Then no boat. Then you.",
    "The fish ladder is for fish",
];
pub const LOCKS_LOADING_LINES: [&str; 4] = [
    "Raising the water level...",
    "Counting the salmon (twice)...",
    "Waiting for the boat to finish going up...",
    "Telling the seals to use their indoor voices...",
];

pub const BELLEVUE_DEATH_LINES: [&str; 8] = [
    "That was a pivot. You were the pivot.",
    "Synergy has left the building (and you with it)",
    "A scooter had the right of way, as always",
    "Per my last slide, you should have jumped",
    "Disrupted",
    "The standing desk was, in fact, a trap",
    "Circling back to the floor",
    "Your Q4 numbers have been squashed",
];
pub const BELLEVUE_LOADING_LINES: [&str; 4] = [
    "Aligning on the alignment...",
    "Moving the goalposts, gently...",
    "Scheduling a meeting about the meeting...",
    "Charging the scooters...",
];

pub const RAINIER_DEATH_LINES: [&str; 8] = [
    "The mountain is out. It was never going to be out for you.",
    "Rainier is a volcano. This is not news to Rainier.",
    "Should have brought a bigger umbrella",
    "Avalanche: 1. You: 0.",
    "A goat has opinions about your footwork",
    "Thin air, thick snow",
    "The Mountain burps. You are the burp now.",
    "Sliding is, technically, still moving",
];
pub const RAINIER_LOADING_LINES: [&str; 4] = [
    "Lacing up the boots...",
    "Checking the weather (it is snowing)...",
    "Counting the marmots (they are shy)...",
    "Whistling at the mountain...",
];

/// The death line for the `n`th death in `level`: the level's own jokes first, then the
/// general ones, cycling. (The Market has only the general ones.)
pub fn death_line_for(level: LevelId, n: u32) -> &'static str {
    let own = own_death_lines(level);
    let i = (n.max(1) as usize - 1) % (own.len() + DEATH_LINES.len());
    if i < own.len() {
        own[i]
    } else {
        DEATH_LINES[i - own.len()]
    }
}

/// The jokes only `level` has (death lines), before the general ones.
pub fn own_death_lines(level: LevelId) -> &'static [&'static str] {
    match level {
        LevelId::Market => &MARKET_DEATH_LINES,
        LevelId::Rainier => &RAINIER_DEATH_LINES,
        LevelId::Bellevue => &BELLEVUE_DEATH_LINES,
        LevelId::Locks => &LOCKS_DEATH_LINES,
        LevelId::Hill => &HILL_DEATH_LINES,
        LevelId::Docks => &DOCKS_DEATH_LINES,
        LevelId::Square => &SQUARE_DEATH_LINES,
    }
}

/// The title-screen line for the `n`th visit while `level` is selected.
pub fn loading_line_for(level: LevelId, n: u32) -> &'static str {
    let own: &[&str] = match level {
        // The Market uses the general ones.
        LevelId::Market => &[],
        LevelId::Rainier => &RAINIER_LOADING_LINES,
        LevelId::Bellevue => &BELLEVUE_LOADING_LINES,
        LevelId::Locks => &LOCKS_LOADING_LINES,
        LevelId::Hill => &HILL_LOADING_LINES,
        LevelId::Docks => &DOCKS_LOADING_LINES,
        LevelId::Square => &SQUARE_LOADING_LINES,
    };
    let i = n as usize % (own.len() + LOADING_LINES.len());
    if i < own.len() {
        own[i]
    } else {
        LOADING_LINES[i - own.len()]
    }
}

/// The line for the `n`th death of this run (1-based; 0 counts as the first).
pub fn death_line(n: u32) -> &'static str {
    DEATH_LINES[(n.max(1) as usize - 1) % DEATH_LINES.len()]
}

/// The title-screen line for the `n`th visit this session.
pub fn loading_line(n: u32) -> &'static str {
    LOADING_LINES[n as usize % LOADING_LINES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{level::Tilemap, Tile};
    use std::collections::HashSet;

    #[test]
    fn a_gull_crosses_right_to_left_then_goes_away() {
        let cam = 500.0;
        let first = gull(0, cam).expect("a gull at the start of its flight");
        let mid = gull(GULL_FLIGHT / 2, cam).unwrap();
        let last = gull(GULL_FLIGHT - 1, cam).unwrap();
        assert!(
            first.x > cam + 320.0 - 40.0,
            "enters from the right: {}",
            first.x
        );
        assert!(first.x > mid.x && mid.x > last.x, "flies right to left");
        assert!(last.x < cam, "leaves on the left: {}", last.x);
        assert!(gull(GULL_FLIGHT, cam).is_none(), "gone until the next one");
        assert!(gull(GULL_PERIOD, cam).is_some(), "and back again");
    }

    #[test]
    fn the_gull_stays_in_the_sky_and_only_has_a_fish_over_the_stalls() {
        for t in 0..GULL_FLIGHT {
            let g = gull(t, 0.0).unwrap();
            assert!((38.0..=54.0).contains(&g.y), "y {}", g.y);
            assert!(!g.fish, "no fish at the start of the level");
        }
        assert!(
            gull(GULL_FLIGHT / 2, 2000.0).unwrap().fish,
            "over the stalls"
        );
        assert!(
            !gull(GULL_FLIGHT / 2, 4000.0).unwrap().fish,
            "past the stalls"
        );
    }

    #[test]
    fn the_lines_are_unique_short_and_brand_free() {
        // A few obvious ones; the rule is no real brands, which a review keeps honest.
        let banned = [
            "starbucks",
            "amazon",
            "microsoft",
            "boeing",
            "costco",
            "nordstrom",
            "google",
            "nike",
            "uber",
            "tesla",
            "apple",
            "facebook",
            "meta ",
            "nintendo",
            "mario",
        ];
        let all: Vec<&str> = DEATH_LINES
            .iter()
            .chain(LOADING_LINES.iter())
            .chain(MARKET_DEATH_LINES.iter())
            .chain(DOCKS_DEATH_LINES.iter())
            .chain(SQUARE_DEATH_LINES.iter())
            .chain(DOCKS_LOADING_LINES.iter())
            .chain(SQUARE_LOADING_LINES.iter())
            .copied()
            .collect();
        let unique: HashSet<_> = all.iter().collect();
        assert_eq!(unique.len(), all.len(), "no duplicate lines");
        for line in &all {
            assert!(line.len() <= 46, "{line:?} will not fit on screen");
            let lower = line.to_lowercase();
            for b in banned {
                assert!(!lower.contains(b), "{line:?} names a brand: {b}");
            }
        }
    }

    #[test]
    fn each_level_gets_its_own_lines_first_then_the_general_ones() {
        assert_eq!(death_line_for(LevelId::Market, 1), MARKET_DEATH_LINES[0]);
        assert_eq!(death_line_for(LevelId::Market, 5), DEATH_LINES[0]);
        assert_eq!(death_line_for(LevelId::Docks, 1), DOCKS_DEATH_LINES[0]);
        assert_eq!(death_line_for(LevelId::Square, 10), SQUARE_DEATH_LINES[9]);
        assert_eq!(death_line_for(LevelId::Square, 11), DEATH_LINES[0]);
        assert_eq!(
            death_line_for(LevelId::Docks, 10 + 16 + 1),
            DOCKS_DEATH_LINES[0]
        );
        assert_eq!(loading_line_for(LevelId::Market, 3), LOADING_LINES[3]);
        assert_eq!(loading_line_for(LevelId::Docks, 0), DOCKS_LOADING_LINES[0]);
        assert_eq!(loading_line_for(LevelId::Square, 4), LOADING_LINES[0]);
        assert_eq!(
            death_line_for(LevelId::Bellevue, 1),
            BELLEVUE_DEATH_LINES[0]
        );
        assert_eq!(
            loading_line_for(LevelId::Bellevue, 0),
            BELLEVUE_LOADING_LINES[0]
        );
        assert_eq!(death_line_for(LevelId::Rainier, 1), RAINIER_DEATH_LINES[0]);
        assert_eq!(
            loading_line_for(LevelId::Rainier, 0),
            RAINIER_LOADING_LINES[0]
        );
        assert_eq!(death_line_for(LevelId::Locks, 1), LOCKS_DEATH_LINES[0]);
        assert_eq!(loading_line_for(LevelId::Locks, 0), LOCKS_LOADING_LINES[0]);
        assert_eq!(death_line_for(LevelId::Hill, 1), HILL_DEATH_LINES[0]);
        assert_eq!(loading_line_for(LevelId::Hill, 0), HILL_LOADING_LINES[0]);
        // No level repeats a joke within its own cycle.
        for level in LevelId::ALL {
            let cycle = own_death_lines(level).len() + DEATH_LINES.len();
            let seen: HashSet<_> = (1..=cycle as u32)
                .map(|n| death_line_for(level, n))
                .collect();
            assert_eq!(seen.len(), cycle, "{level:?}");
            // And then it wraps to the first.
            assert_eq!(
                death_line_for(level, cycle as u32 + 1),
                death_line_for(level, 1)
            );
        }
    }

    #[test]
    fn death_lines_cycle_in_order() {
        assert_eq!(death_line(0), DEATH_LINES[0]);
        assert_eq!(death_line(1), DEATH_LINES[0]);
        assert_eq!(death_line(2), DEATH_LINES[1]);
        assert_eq!(death_line(17), DEATH_LINES[0]);
        assert_eq!(loading_line(10), LOADING_LINES[0]);
    }

    #[test]
    fn the_pigs_stand_on_open_floor_in_the_real_level() {
        let map = Tilemap::parse(include_str!("../../../assets/levels/level1.txt")).unwrap();
        for col in PIG_COLS {
            for dc in -1..=1 {
                // Floor underneath, nothing in the way at standing height, and not in a pit.
                assert_eq!(
                    map.tile_at(col + dc, 10),
                    Tile::Solid,
                    "floor at {}",
                    col + dc
                );
                assert_eq!(
                    map.tile_at(col + dc, 9),
                    Tile::Empty,
                    "clear at {}",
                    col + dc
                );
            }
        }
    }
}
