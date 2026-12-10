//! A search-based bot that plays levels headlessly (tests only).
//!
//! `World::step` is pure and deterministic, so we can *try* input sequences:
//! a beam search over short blocks of held keys, always keeping the states that
//! got furthest right without taking a hit. If it reaches the goal, the level is
//! beatable with the real physics, and the frame count is a lower bound on how
//! long a perfect player needs (a human takes roughly twice as long).
//!
//! Slow in debug builds, so the long runs are `#[ignore]`d; run them with
//! `make playthrough`.

use std::collections::HashMap;

use crate::demo::{Move, CORE_MOVES, MOVES};
use crate::{Event, Hero, Input, Player, Tier, Tilemap, World, TILE};

/// Frames of held input per search step.
const BLOCK: usize = crate::demo::BLOCK as usize;

/// Every move, including duck and ground-pound, for proofs of the newer moves.
pub const ALL_MOVES: &[Move] = &MOVES;

/// What to search for and how hard to try.
pub struct Search {
    /// States kept per generation.
    pub width: usize,
    /// Give up after this many generations.
    pub max_generations: usize,
    /// Hits taken are forbidden when true (a perfect run).
    pub no_hits: bool,
    /// The moves the bot may try: the original nine by default.
    pub moves: &'static [Move],
}

impl Default for Search {
    fn default() -> Self {
        Self {
            width: 300,
            max_generations: 1500,
            no_hits: true,
            moves: &MOVES[..CORE_MOVES],
        }
    }
}

/// A finished search.
pub struct Run {
    /// Frames the winning line took.
    pub frames: usize,
    /// The final world state.
    pub world: World,
    /// How many beans the line collected.
    pub beans: u32,
    /// The moves played, one per block, for reading a route back.
    pub moves: Vec<String>,
    /// The same moves, to record as a demo.
    pub plan: Vec<Move>,
}

struct Node {
    world: World,
    /// Index into the arena of the node it came from (for the move list).
    parent: usize,
    mv: Move,
}

/// Search for a line that makes `goal` true. `None` if the beam dies out or the
/// budget runs out.
pub fn find_run(start: World, goal: impl Fn(&World) -> bool, cfg: &Search) -> Option<Run> {
    find_run_scored(start, goal, |w| w.player().pos.x, cfg)
}

/// Like [`find_run`], but states are ranked by `score` (higher is better)
/// instead of how far right the player is: for fights, where progress is not
/// a direction.
pub fn find_run_scored(
    start: World,
    goal: impl Fn(&World) -> bool,
    score: impl Fn(&World) -> f32,
    cfg: &Search,
) -> Option<Run> {
    let mut arena = vec![Node {
        world: start,
        parent: usize::MAX,
        mv: Move::Wait,
    }];
    let mut frontier = vec![0usize];

    for generation in 0..cfg.max_generations {
        let mut next: Vec<usize> = Vec::new();
        for &idx in &frontier {
            for &mv in cfg.moves {
                let mut w = arena[idx].world.clone();
                let mut bad = false;
                for f in 0..BLOCK {
                    let events = w.step(&mv.input(f));
                    if w.is_dead()
                        || events.contains(&Event::Died)
                        || (cfg.no_hits && events.contains(&Event::Hurt))
                    {
                        bad = true;
                        break;
                    }
                }
                if bad {
                    continue;
                }
                arena.push(Node {
                    world: w,
                    parent: idx,
                    mv,
                });
                let n = arena.len() - 1;
                if goal(&arena[n].world) {
                    let frames = (generation + 1) * BLOCK;
                    let mut plan = Vec::new();
                    let mut at = n;
                    while arena[at].parent != usize::MAX {
                        plan.push(arena[at].mv);
                        at = arena[at].parent;
                    }
                    plan.reverse();
                    let moves = plan.iter().map(|m| format!("{m:?}")).collect();
                    return Some(Run {
                        frames,
                        beans: arena[n].world.beans(),
                        world: arena[n].world.clone(),
                        moves,
                        plan,
                    });
                }
                next.push(n);
            }
        }
        if next.is_empty() {
            return None;
        }
        // Furthest right first; keep a few per small patch of space so that
        // waiting at a ledge is not crowded out by doomed leaps beyond it.
        next.sort_by(|&a, &b| score(&arena[b].world).total_cmp(&score(&arena[a].world)));
        let mut seen: HashMap<(i32, i32), usize> = HashMap::new();
        let mut kept = Vec::new();
        for n in next {
            let p = arena[n].world.player();
            let key = ((p.pos.x / 6.0) as i32, (p.pos.y / 6.0) as i32);
            let count = seen.entry(key).or_insert(0);
            if *count < 2 {
                *count += 1;
                kept.push(n);
                if kept.len() >= cfg.width {
                    break;
                }
            }
        }
        frontier = kept;
        // Free the worlds we will never use again so memory stays flat.
        if generation % 25 == 24 {
            compact(&mut arena, &frontier);
        }
    }
    None
}

/// Drop the stored worlds of nodes that are no longer on the frontier.
fn compact(arena: &mut [Node], frontier: &[usize]) {
    let keep: std::collections::HashSet<usize> = frontier.iter().copied().collect();
    for (i, n) in arena.iter_mut().enumerate() {
        if !keep.contains(&i) {
            n.world = World::new(Tilemap::parse("S\n#").expect("tiny map"), Hero::Murpin);
        }
    }
}

/// A world standing at tile (`col`, `row`) of `map`, as `tier`.
pub fn start_at(map: &Tilemap, hero: Hero, col: i32, row: i32, tier: Tier) -> World {
    let mut w = World::new(map.clone(), hero);
    *w.player_mut_for_test() = Player::at_tile(col, row);
    w.set_checkpoint(col, row);
    w.set_player_tier(tier);
    w
}

/// Goal: the player's left edge is at or past tile column `col`.
pub fn reached_col(col: i32) -> impl Fn(&World) -> bool {
    move |w| w.player().pos.x >= col as f32 * TILE as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level1() -> Tilemap {
        Tilemap::parse(include_str!("../../../assets/levels/level1.txt")).expect("level1")
    }

    fn secs(frames: usize) -> f32 {
        frames as f32 / 60.0
    }

    /// The bot itself works: it crosses a pit and hops a wall in a toy level.
    #[test]
    fn the_bot_can_cross_a_pit_and_climb_a_step() {
        let map = Tilemap::parse(
            "..........................\n\
             ..........................\n\
             ..........................\n\
             .S...............#........\n\
             ##########~~~#############\n\
             ##########~~~#############",
        )
        .unwrap();
        let start = start_at(&map, Hero::Murpin, 1, 3, Tier::Small);
        let run = find_run(start, reached_col(22), &Search::default()).expect("a route exists");
        assert!(secs(run.frames) < 15.0, "took {} s", secs(run.frames));
    }

    /// Water is part of the level: the bot swims a deep, wide channel (a drop of five tiles
    /// below the surface, twenty wide) and climbs out the far side, for every hero.
    #[test]
    fn the_bot_can_swim_a_flooded_channel_and_climb_out() {
        let rows = [
            "..............................",
            "..............................",
            "..............................",
            ".S............................",
            "####%%%%%%%%%%%%%%%%%%%%%%####",
            "####%%%%%%%%%%%%%%%%%%%%%%####",
            "####%%%%%%%%%%%%%%%%%%%%%%####",
            "####%%%%%%%%%%%%%%%%%%%%%%####",
            "##############################",
        ];
        let map = Tilemap::parse(&rows.join("\n")).unwrap();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 1, 3, Tier::Small);
            let run = find_run(start, reached_col(28), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot swim the channel"));
            assert!(
                secs(run.frames) < 20.0,
                "{hero:?} took {} s",
                secs(run.frames)
            );
        }
    }

    /// A pool with a ledge four tiles above its surface: higher than any jump or stroke can
    /// reach, but a salmon leaps most of the way and carries you to it. `marker` is `f` for the
    /// salmon, `%` for a pool without one.
    fn salmon_pool(marker: char) -> Tilemap {
        let rows = [
            "................".to_string(),
            "................".to_string(),
            "................".to_string(),
            "................".to_string(),
            "...........#####".to_string(),
            "...........#####".to_string(),
            "...........#####".to_string(),
            ".S.........#####".to_string(),
            format!("###%%{marker}%%%%%#####"),
            "###%%%%%%%%#####".to_string(),
            "###%%%%%%%%#####".to_string(),
            "###%%%%%%%%#####".to_string(),
            "################".to_string(),
        ];
        Tilemap::parse(&rows.join("\n")).unwrap()
    }

    #[test]
    fn the_bot_rides_a_salmon_up_to_a_ledge_no_jump_can_reach() {
        let map = salmon_pool('f');
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 1, 7, Tier::Small);
            // Climbing matters as much as going right here, so height counts in the ranking.
            let run = find_run_scored(
                start,
                reached_col(13),
                |w| w.player().pos.x - 3.0 * w.player().pos.y,
                &Search::default(),
            )
            .unwrap_or_else(|| panic!("{hero:?} cannot ride the salmon"));
            assert!(
                secs(run.frames) < 30.0,
                "{hero:?} took {} s",
                secs(run.frames)
            );
        }
    }

    #[test]
    fn without_the_salmon_the_ledge_cannot_be_reached() {
        let map = salmon_pool('%');
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 1, 7, Tier::Small);
            let cfg = Search {
                width: 300,
                max_generations: 600,
                ..Search::default()
            };
            // The same height-aware ranking as the proof above, so this is a fair search.
            assert!(
                find_run_scored(
                    start,
                    reached_col(13),
                    |w| w.player().pos.x - 3.0 * w.player().pos.y,
                    &cfg
                )
                .is_none(),
                "{hero:?} should need the salmon"
            );
        }
    }

    #[test]
    fn the_bot_reports_an_impossible_level() {
        // A wall four tiles high: taller than a full jump.
        let map = Tilemap::parse(
            "....#.........\n\
             ....#.........\n\
             ....#.........\n\
             .S..#.........\n\
             ##############",
        )
        .unwrap();
        let start = start_at(&map, Hero::Murpin, 1, 3, Tier::Small);
        let cfg = Search {
            max_generations: 120,
            ..Search::default()
        };
        assert!(find_run(start, reached_col(12), &cfg).is_none());
    }

    // ---- The newer moves: each gated area is crossed with the move and only with it.

    fn with_all_moves(max_generations: usize) -> Search {
        Search {
            max_generations,
            moves: ALL_MOVES,
            ..Search::default()
        }
    }

    fn with_core_moves(max_generations: usize) -> Search {
        Search {
            max_generations,
            ..Search::default()
        }
    }

    /// A one-tile tunnel (cols 4-8) under a tall wall: a Big hero fits only by ducking.
    fn tunnel() -> Tilemap {
        Tilemap::parse(
            "..........\n\
             ....#####.\n\
             ....#####.\n\
             ....#####.\n\
             ....#####.\n\
             .S........\n\
             ##########",
        )
        .unwrap()
    }

    #[test]
    fn only_a_ducking_bot_gets_a_big_hero_through_a_low_tunnel() {
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&tunnel(), hero, 1, 5, Tier::Big);
            let run = find_run(start.clone(), reached_col(9), &with_all_moves(200))
                .unwrap_or_else(|| panic!("{hero:?} cannot duck through"));
            assert!(
                run.moves.iter().any(|m| m.contains("Duck")),
                "{hero:?} must have ducked: {:?}",
                run.moves
            );
            assert!(
                find_run(start, reached_col(9), &with_core_moves(200)).is_none(),
                "{hero:?} got through without ducking"
            );
        }
    }

    /// A pocket whose floor is fragile crates, over the corridor that leads out.
    fn pocket() -> Tilemap {
        Tilemap::parse(
            "#...#.............\n\
             #...#.............\n\
             #...#.............\n\
             #.S.#.............\n\
             #bbb#.............\n\
             #.................\n\
             ##################",
        )
        .unwrap()
    }

    #[test]
    fn only_a_pounding_bot_breaks_out_of_a_fragile_floored_pocket() {
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&pocket(), hero, 2, 3, Tier::Small);
            let run = find_run(start.clone(), reached_col(15), &with_all_moves(300))
                .unwrap_or_else(|| panic!("{hero:?} cannot pound its way out"));
            assert!(
                run.moves.iter().any(|m| m == "Pound"),
                "{hero:?} must have pounded: {:?}",
                run.moves
            );
            assert!(
                find_run(start, reached_col(15), &with_core_moves(300)).is_none(),
                "{hero:?} escaped without pounding"
            );
        }
    }

    /// A ten-tile pit between two ledges: past a jump, and past Bear's dash too.
    fn wide_pit() -> Tilemap {
        Tilemap::parse(
            "................\n\
             .S..............\n\
             ##~~~~~~~~~~####\n\
             ##~~~~~~~~~~####",
        )
        .unwrap()
    }

    #[test]
    fn only_a_bot_with_the_umbrella_crosses_the_wide_pit() {
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let mut start = start_at(&wide_pit(), hero, 1, 1, Tier::Small);
            let without = start.clone();
            start.player_mut_for_test().give_umbrella();
            let run = find_run(start, reached_col(13), &with_core_moves(200))
                .unwrap_or_else(|| panic!("{hero:?} cannot glide across"));
            println!("pit, {hero:?}: {:.1} s", secs(run.frames));
            assert!(
                find_run(without, reached_col(13), &with_all_moves(200)).is_none(),
                "{hero:?} crossed the pit with no umbrella"
            );
        }
    }

    /// Act 2, from its first column to the mid-level flag, with no hits.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn act_two_is_beatable_by_every_hero() {
        let map = level1();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 100, 9, Tier::Small);
            let run = find_run(start, reached_col(278), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot clear Act 2"));
            println!(
                "Act 2, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// Rank boss-fight states: hits landed dominate; then be near the boss, and
    /// while it is slumped, be above its head.
    fn boss_score(w: &World) -> f32 {
        let boss = w.boss().expect("a boss");
        let me = w.player().center();
        let you = boss.center();
        let low = matches!(boss.state, crate::BossState::Recover(_));
        f32::from(boss.hits) * 10_000.0
            - (me.x - you.x).abs()
            - if low { me.y.max(0.0) * 0.5 } else { 0.0 }
    }

    /// The whole boss fight, from just before the door, with no hits taken.
    /// Ranked by boss hits landed, then by closeness to the boss's head.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_boss_can_be_beaten_by_every_hero_without_a_scratch() {
        let map = level1();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 368, 9, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 1200,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), boss_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot beat the boss without a hit"));
            println!(
                "Boss, {hero:?}: {:.1} s from the door, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// One stretch of Level 1 from a flag to the next, with no hits.
    fn market_stretch(name: &str, from: i32, to: i32, tier: Tier) {
        let map = level1();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, 9, tier);
            let run = find_run(start, reached_col(to), &with_all_moves(600))
                .unwrap_or_else(|| panic!("{hero:?} cannot clear {name}"));
            println!(
                "{name}, {hero:?} ({tier:?}): {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// Act 3, the Gum Wall alley, with no hits: as a small hero, and as a big one who has to
    /// duck under the wall.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn act_three_the_gum_wall_alley_is_beatable_by_every_hero() {
        market_stretch("Act 3", 278, 339, Tier::Small);
        market_stretch("Act 3", 278, 339, Tier::Big);
    }

    /// The one-tile tunnel under the Gum Wall really does need a duck for a big hero.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn a_big_hero_cannot_walk_through_the_gum_wall_tunnel() {
        let map = level1();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 296, 9, Tier::Big);
            assert!(
                find_run(start, reached_col(318), &with_core_moves(200)).is_none(),
                "{hero:?} got through the tunnel without ducking"
            );
        }
    }

    /// Act 4, the rooftop run (the umbrella and the wide pit), with no hits.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn act_four_the_rooftop_run_is_beatable_by_every_hero() {
        market_stretch("Act 4", 339, 397, Tier::Small);
    }

    /// The wide pit on the rooftops is crossed only with the umbrella, by the heroes without a
    /// dash. (Bear can jump and air-dash a long way, a skill route left open.)
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_rooftop_pit_cannot_be_crossed_without_the_umbrella() {
        let src = include_str!("../../../assets/levels/level1.txt").replace('U', ".");
        let map = Tilemap::parse(&src).expect("level1 without the umbrella");
        for hero in [Hero::Murpin, Hero::Spawn] {
            let start = start_at(&map, hero, 339, 9, Tier::Small);
            assert!(
                find_run(start, reached_col(380), &with_all_moves(300)).is_none(),
                "{hero:?} crossed the pit with no umbrella"
            );
        }
    }

    /// Act 5, the corridor, from the last flag to the boss door, with no hits.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn act_five_the_corridor_is_beatable_by_every_hero() {
        market_stretch("Act 5", 397, 490, Tier::Small);
    }

    /// The 7-wide water gap really does need the fishmonger's fish, for the
    /// heroes without a dash. (Bear can jump and air-dash across it: a skill
    /// route that is fine to leave open.)
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_wide_gap_cannot_be_crossed_without_a_fishmonger() {
        let src = include_str!("../../../assets/levels/level1.txt").replace('M', ".");
        let map = Tilemap::parse(&src).expect("level1 without mongers");
        for hero in [Hero::Murpin, Hero::Spawn] {
            let start = start_at(&map, hero, 100, 9, Tier::Small);
            let cfg = Search {
                max_generations: 200,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(140), &cfg).is_none(),
                "{hero:?} found a way across without the fish"
            );
        }
    }

    /// Act 1 is beatable without taking a single hit, by every hero.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn act_one_is_beatable_by_every_hero() {
        let map = level1();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 3, 9, Tier::Small);
            let run = find_run(start, reached_col(96), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot clear Act 1"));
            assert_eq!(run.moves.len() * BLOCK, run.frames);
            println!(
                "Act 1, {hero:?}: {:.1} s, {} beans, ends as {:?}",
                secs(run.frames),
                run.beans,
                run.world.player().tier
            );
        }
    }

    /// One human-style attempt at the fish gap: walk to the edge, wait `wait`
    /// frames for a fish, run up to `jx`, hop onto the floating fish (holding
    /// jump `h1` frames), walk on for `d` frames, then hop to the far bank
    /// (holding jump `h2` frames). Plain inputs only, no search.
    fn fish_gap_attempt(
        map: &Tilemap,
        wait: usize,
        jx: f32,
        h1: usize,
        d: usize,
        h2: usize,
    ) -> bool {
        let idle = Input::default();
        let right = Input {
            right: true,
            ..idle
        };
        let mut w = start_at(map, Hero::Murpin, 123, 9, Tier::Small);
        for _ in 0..200 {
            if w.player().pos.x >= 2022.0 {
                break;
            }
            w.step(&right);
        }
        for _ in 0..wait {
            w.step(&idle);
        }
        for _ in 0..200 {
            if w.player().pos.x >= jx {
                break;
            }
            w.step(&right);
        }
        for k in 0..60 {
            w.step(&Input {
                right: true,
                jump: k < h1,
                ..idle
            });
            if w.is_dead() {
                return false;
            }
            if k > 6 && w.player().vel.y == 0.0 {
                break;
            }
        }
        for _ in 0..d {
            w.step(&right);
        }
        for k in 0..80 {
            w.step(&Input {
                right: true,
                jump: k < h2,
                ..idle
            });
            if w.is_dead() {
                return false;
            }
            if w.player().pos.x > 2150.0 && w.player().vel.y == 0.0 {
                return true;
            }
        }
        false
    }

    /// The fish gap is a real jump, not a bot trick: ordinary run-up hops get a
    /// player across for a healthy share of input patterns, and every moment a
    /// fish is afloat offers at least one way over. (An earlier layout needed a
    /// mid-air stomp on the fishmonger and only about 1 pattern in 10 worked; now
    /// about 4 in 10 do, and a full-length jump from the edge lands on the fish.)
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_fish_gap_is_crossable_with_plain_hops() {
        let map = level1();
        let (mut ok, mut total, mut waits_with_a_way, mut waits) = (0, 0, 0, 0);
        for wait in (0..190).step_by(2) {
            waits += 1;
            let mut any = false;
            for jx in [2030.0, 2036.0, 2041.0, 2045.0] {
                for h1 in [10, 14, 18, 24] {
                    for d in [0, 4, 8, 14] {
                        for h2 in [14, 24] {
                            total += 1;
                            if fish_gap_attempt(&map, wait, jx, h1, d, h2) {
                                ok += 1;
                                any = true;
                            }
                        }
                    }
                }
            }
            waits_with_a_way += any as usize;
        }
        println!("Fish gap: {ok}/{total} input patterns cross; {waits_with_a_way}/{waits} start times have a way");
        assert!(ok * 100 / total >= 35, "only {ok}/{total} patterns cross");
        assert!(waits_with_a_way * 100 / waits >= 60);
    }

    /// The simulation must be a small slice of a 16.6 ms frame, even on slow phones and in
    /// wasm (roughly 2-3x slower than native release). Steps the real level through the
    /// whole boss approach with the boss awake and measures the worst step and the mean.
    #[test]
    #[ignore = "timing: run with `make playthrough` (release)"]
    fn a_simulation_step_costs_a_small_slice_of_a_frame() {
        let mut w = World::new(level1(), Hero::Bear);
        let run = Input {
            right: true,
            ..Input::default()
        };
        let hop = Input {
            right: true,
            jump: true,
            ..Input::default()
        };
        let mut worst = std::time::Duration::ZERO;
        let start = std::time::Instant::now();
        let mut steps = 0u32;
        for i in 0..20_000u32 {
            // Run and hop so the camera, enemies and projectiles all see action; reset when
            // dead or finished so the whole run is spent in play.
            let t = std::time::Instant::now();
            w.step(if i % 40 < 6 { &hop } else { &run });
            worst = worst.max(t.elapsed());
            steps += 1;
            if w.is_won() || i % 3000 == 2999 {
                w = World::new(level1(), Hero::Bear);
            }
        }
        let mean = start.elapsed() / steps;
        println!("sim step: mean {mean:?}, worst {worst:?}");
        assert!(mean.as_micros() < 400, "mean step {mean:?}");
        assert!(worst.as_micros() < 3000, "worst step {worst:?}");
    }

    /// Rats are dodgeable: a corridor with a lone rat and a pack, crossed by every hero with
    /// no hits (a hit while Small ends the line, so the search only keeps clean runs).
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn rats_and_rat_packs_are_dodgeable_by_every_hero() {
        let width = 90;
        let mut top: Vec<char> = ".".repeat(width).chars().collect();
        top[2] = 'S';
        top[30] = 'r';
        top[60] = 'Z';
        let top: String = top.into_iter().collect();
        let rows = [
            ".".repeat(width),
            ".".repeat(width),
            ".".repeat(width),
            top,
            "#".repeat(width),
        ];
        let map = Tilemap::parse(&rows.join("\n")).unwrap();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 2, 3, Tier::Small);
            let run = find_run(start, reached_col(86), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot get past the rats"));
            println!("Rats, {hero:?}: {:.1} s", secs(run.frames));
        }
    }

    // ---- Level 3: Pioneer Square

    fn square() -> Tilemap {
        Tilemap::parse(crate::LevelId::Square.source()).expect("level3")
    }

    /// One stretch of Pioneer Square, by every hero, with no hits. The street's walk row is 13.
    fn square_stretch(name: &str, from: i32, row: i32, to: i32) {
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, row, Tier::Small);
            let run = find_run(start, reached_col(to), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot clear the Square {name}"));
            println!(
                "Square {name}, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_street_act_one_is_beatable_by_every_hero() {
        square_stretch("street 1", 3, 13, 56);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_street_act_two_is_beatable_by_every_hero() {
        square_stretch("street 2", 56, 13, 111);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_street_act_three_reaches_the_hatch_for_every_hero() {
        square_stretch("street 3", 110, 13, 148);
    }

    // The buried city: walk row 23 in the hall, 29 in the cistern.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_buried_hall_is_beatable_by_every_hero() {
        // From the landing under the hatch to the first checkpoint beyond the pit.
        square_stretch("hall 1", 151, 23, 215);
        square_stretch("hall 2", 215, 23, 289);
    }

    /// The cellar loop, from the flag at 288 to the one at 348, as small and as big heroes.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_cellar_loop_is_beatable_by_every_hero() {
        square_stretch("cellar", 289, 23, 348);
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 289, 23, Tier::Big);
            let run = find_run(start, reached_col(348), &with_all_moves(1500))
                .unwrap_or_else(|| panic!("{hero:?} (big) cannot clear the cellar"));
            println!("Square cellar, {hero:?} (big): {:.1} s", secs(run.frames));
        }
    }

    /// The low tunnel needs a duck from a big hero; the wide pit needs the umbrella (Bear's
    /// air-dash route is left open).
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_cellar_tunnel_needs_a_duck_and_its_pit_needs_the_umbrella() {
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 305, 23, Tier::Big);
            assert!(
                find_run(start, reached_col(324), &with_core_moves(200)).is_none(),
                "{hero:?} walked through the low tunnel upright"
            );
        }
        let src = crate::LevelId::Square.source().replace('U', ".");
        let bare = Tilemap::parse(&src).expect("square without the umbrella");
        for hero in [Hero::Murpin, Hero::Spawn] {
            let start = start_at(&bare, hero, 326, 23, Tier::Small);
            assert!(
                find_run(start, reached_col(348), &with_all_moves(300)).is_none(),
                "{hero:?} crossed the cellar pit with no umbrella"
            );
        }
    }

    /// The clock tower, from its flag: climb the scaffolds to the gallery, then drop back down.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_clock_tower_is_climbed_and_descended_by_every_hero() {
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 348, 23, Tier::Small);
            let gallery =
                |w: &World| w.player().pos.x >= 385.0 * 16.0 && w.player().pos.y < 7.0 * 16.0;
            let cfg = Search {
                width: 600,
                max_generations: 2500,
                ..Search::default()
            };
            let up = find_run_scored(start, gallery, locks_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot climb the clock tower"));
            let down = find_run(up.world.clone(), reached_col(406), &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot get down again"));
            println!(
                "Square tower, {hero:?}: {:.1} s up, {:.1} s down",
                secs(up.frames),
                secs(down.frames)
            );
        }
    }

    /// Without its scaffolds nobody gets past the clock tower: the hall is walled off under the
    /// gallery, so the climb is the way on.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_clock_tower_cannot_be_skipped_without_its_scaffolds() {
        let mut rows: Vec<Vec<char>> = crate::LevelId::Square
            .source()
            .lines()
            .filter(|l| !l.starts_with(';'))
            .map(|l| l.chars().collect())
            .collect();
        for row in rows.iter_mut().take(23).skip(6) {
            for cell in row.iter_mut().skip(355).take(15) {
                if *cell == '=' {
                    *cell = '.';
                }
            }
        }
        let bare: String = rows
            .iter()
            .map(|r| r.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        let map = Tilemap::parse(&bare).unwrap();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 348, 23, Tier::Small);
            let cfg = Search {
                max_generations: 300,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(400), &cfg).is_none(),
                "{hero:?} got past the tower without climbing it"
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_cistern_is_crossed_by_dropping_in_and_climbing_out() {
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 409, 23, Tier::Small);
            // Past the wall across the hall, back on the hall floor: down and up again.
            let past = |w: &World| {
                w.player().pos.x >= 454.0 * 16.0 && w.player().pos.y < 24.0 * 16.0 - 8.0
            };
            let run = find_run(start, past, &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot cross the cistern"));
            println!("Square cistern, {hero:?}: {:.1} s", secs(run.frames));
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_last_hall_reaches_the_boss_door_for_every_hero() {
        square_stretch("hall 3", 454, 23, 471);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_wall_in_the_hall_cannot_be_hopped_and_the_cistern_has_no_trap() {
        // Plug the entry hole (rows 24-25, cols 296-301) and nobody gets past the wall in
        // the hall (cols 310-311, floor to ceiling): the cistern is the only way on.
        let mut rows: Vec<Vec<char>> = crate::LevelId::Square
            .source()
            .lines()
            .filter(|l| !l.starts_with(';'))
            .map(|l| l.chars().collect())
            .collect();
        for row in rows.iter_mut().skip(24).take(2) {
            for cell in row.iter_mut().skip(416).take(6) {
                *cell = '#';
            }
        }
        let plugged: String = rows
            .iter()
            .map(|r| r.iter().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n");
        let plugged = Tilemap::parse(&plugged).unwrap();
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&plugged, hero, 409, 23, Tier::Small);
            let cfg = Search {
                max_generations: 220,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(433), &cfg).is_none(),
                "{hero:?} got over the wall"
            );
            // And a player who has dropped into the cistern can always climb back out.
            let down = start_at(&map, hero, 419, 29, Tier::Small);
            let out = |w: &World| w.player().pos.y < 24.0 * 16.0 - 8.0;
            assert!(
                find_run(down, out, &Search::default()).is_some(),
                "{hero:?} is stuck in the cistern"
            );
        }
    }

    // ---- Recording the demos that "Watch the bot" plays

    /// One stretch of a whole-level run.
    enum Leg {
        /// Search until this is true.
        Goal(Box<dyn Fn(&World) -> bool>),
        /// Search until this is true with every move the bot knows (the container yard's
        /// hatch needs a ground-pound).
        Tools(Box<dyn Fn(&World) -> bool>),
        /// Search until this is true, ranking states by height as well as distance (the
        /// Locks' climbs, where waiting for a salmon beats hugging a wall).
        Climb(Box<dyn Fn(&World) -> bool>),
        /// Beat the boss.
        Boss,
        /// Win the wave finale.
        Waves,
    }

    fn to_col(col: i32) -> Leg {
        Leg::Goal(Box::new(reached_col(col)))
    }

    /// The stretches that make up a whole level, in order. The cuts sit where the proofs above
    /// cut them, so each one is a search the bot is known to solve.
    fn legs(level: crate::LevelId) -> Vec<Leg> {
        use crate::LevelId;
        match level {
            LevelId::Market => vec![
                to_col(96),
                to_col(278),
                // The Gum Wall alley, then the rooftop run.
                to_col(339),
                to_col(397),
                to_col(490),
                Leg::Boss,
            ],
            LevelId::Docks => vec![
                to_col(99),
                to_col(199),
                to_col(279),
                // The container yard: down through the hatch, then the ferry deck.
                Leg::Tools(Box::new(reached_col(339))),
                to_col(397),
                to_col(490),
                Leg::Boss,
            ],
            LevelId::Square => vec![
                to_col(56),
                to_col(111),
                // Down the hatch and into the hall.
                Leg::Goal(Box::new(|w| {
                    w.player().pos.x >= 150.0 * 16.0 && w.player().pos.y >= 22.0 * 16.0 - 8.0
                })),
                to_col(215),
                to_col(289),
                // The cellar loop, then up the clock tower to the gallery and back down.
                to_col(348),
                Leg::Climb(Box::new(|w| {
                    w.player().pos.x >= 385.0 * 16.0 && w.player().pos.y < 7.0 * 16.0
                })),
                to_col(406),
                // Down into the cistern and out again, past the wall across the hall.
                Leg::Goal(Box::new(|w| {
                    w.player().pos.x >= 454.0 * 16.0 && w.player().pos.y < 24.0 * 16.0 - 8.0
                })),
                to_col(471),
                Leg::Boss,
            ],
            // Cut at the flags, as the act proofs are, then the plaza.
            LevelId::Hill => vec![
                to_col(68),
                to_col(138),
                to_col(198),
                to_col(262),
                to_col(286),
                Leg::Waves,
            ],
            LevelId::Locks => vec![
                to_col(58),
                to_col(119),
                to_col(178),
                // The fish ladder, up on the salmon.
                Leg::Climb(Box::new(reached_col(218))),
                to_col(279),
                Leg::Boss,
            ],
            LevelId::Bellevue => vec![
                to_col(58),
                to_col(118),
                to_col(178),
                // The glass bridge, shuttle by shuttle.
                to_col(238),
                to_col(281),
                Leg::Boss,
            ],
            LevelId::Rainier => vec![
                to_col(58),
                to_col(118),
                to_col(178),
                // The avalanche run in the ice caves.
                to_col(238),
                to_col(281),
                Leg::Boss,
            ],
        }
    }

    /// Solve a whole level, start to boss, by chaining the legs: each starts where the last
    /// ended. A leg that fails is retried with a wider search before giving up.
    fn solve_level(level: crate::LevelId, hero: Hero) -> Vec<Move> {
        let world = World::new(Tilemap::parse(level.source()).unwrap(), hero);
        solve_level_from(world, level, hero)
    }

    /// [`solve_level`] from a world of the caller's making (one with the power-ups taken out,
    /// say).
    fn solve_level_from(mut world: World, level: crate::LevelId, hero: Hero) -> Vec<Move> {
        let mut plan = Vec::new();
        for (i, leg) in legs(level).into_iter().enumerate() {
            let widths: &[usize] = if matches!(leg, Leg::Boss | Leg::Waves) {
                &[600, 1200]
            } else {
                &[300, 600, 1200]
            };
            let mut found = None;
            for &width in widths {
                let cfg = Search {
                    width,
                    max_generations: 2000,
                    ..Search::default()
                };
                let run = match &leg {
                    Leg::Goal(goal) => find_run(world.clone(), |w| goal(w), &cfg),
                    Leg::Tools(goal) => {
                        let all = Search {
                            moves: ALL_MOVES,
                            ..cfg
                        };
                        find_run(world.clone(), |w| goal(w), &all)
                    }
                    Leg::Climb(goal) => {
                        find_run_scored(world.clone(), |w| goal(w), locks_score, &cfg)
                    }
                    Leg::Boss => find_run_scored(world.clone(), |w| w.is_won(), boss_score, &cfg),
                    Leg::Waves => find_run_scored(world.clone(), |w| w.is_won(), wave_score, &cfg),
                };
                if run.is_some() {
                    found = run;
                    break;
                }
            }
            let run = found.unwrap_or_else(|| panic!("{level:?} / {hero:?}: leg {i} failed"));
            println!(
                "  {level:?} / {hero:?} leg {i}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
            plan.extend(run.plan);
            world = run.world;
        }
        plan
    }

    // ---- Every bean, as the plain small hero

    /// The beans a level lays out: (kind, tile column, row) in map order.
    fn bean_spots(map: &Tilemap) -> Vec<(crate::ItemKind, i32, i32)> {
        map.spawns()
            .iter()
            .filter_map(|s| match s.kind {
                crate::SpawnKind::Bean => Some((crate::ItemKind::Bean, s.col, s.row)),
                crate::SpawnKind::GoldenBean => Some((crate::ItemKind::GoldenBean, s.col, s.row)),
                _ => None,
            })
            .collect()
    }

    /// Is the bean laid out at tile (`col`, `row`) still there to be picked up?
    fn bean_is_there(w: &World, col: i32, row: i32) -> bool {
        let t = TILE as f32;
        let probe = crate::items::Item::placed(crate::ItemKind::Bean, col, row).pos;
        w.items().iter().any(|i| {
            matches!(i.kind, crate::ItemKind::Bean | crate::ItemKind::GoldenBean)
                && (i.pos.x - probe.x).abs() < t / 4.0
                && (i.pos.y - probe.y).abs() < t / 4.0
        })
    }

    /// Does the bot get every bean and golden bean of `level` as `hero`, with no power-ups at
    /// all? First it beats the whole level the way the demo does (picking up whatever lies on
    /// its way), then every bean it did not happen to pass is hunted from the route: a search
    /// from the last few points of the route before it, ranked by how far right the bot is and
    /// then by how close to the bean. Returns the beans nobody could reach.
    fn unreachable_beans(
        level: crate::LevelId,
        hero: Hero,
        keep_umbrella: bool,
    ) -> Vec<(i32, i32)> {
        let map = Tilemap::parse(level.source()).unwrap();
        let fresh = || {
            let mut w = World::new(map.clone(), hero);
            w.strip_powerups_for_test(keep_umbrella);
            w
        };
        let plan = solve_level_from(fresh(), level, hero);

        // Replay the route, keeping a snapshot every few blocks.
        let mut w = fresh();
        let mut snaps: Vec<World> = vec![w.clone()];
        for (i, mv) in plan.iter().enumerate() {
            for f in 0..BLOCK {
                w.step(&mv.input(f));
            }
            if i % 3 == 2 {
                snaps.push(w.clone());
            }
        }
        snaps.push(w.clone());

        let spots = bean_spots(&map);
        let t = TILE as f32;
        let mut missed = Vec::new();
        let (mut on_route, mut hunted) = (0, 0);
        for &(kind, col, row) in &spots {
            if !bean_is_there(&w, col, row) {
                on_route += 1;
                continue;
            }
            let (bx, by) = ((col as f32 + 0.5) * t, (row as f32 + 0.5) * t);
            // Where to start the hunt: first the last few points of the route that are not
            // past the bean (a little slack for beans hung high above the path), nearest
            // first; then, for a bean the route only reaches round the back (a hall that is
            // entered from below), the points of the route nearest to it, wherever they are.
            let mut before: Vec<&World> = snaps
                .iter()
                .filter(|s| s.player().pos.x <= bx + 2.0 * t && bean_is_there(s, col, row))
                .collect();
            before.reverse();
            let dist = |w: &World| {
                let p = w.player().pos;
                (p.x - bx).powi(2) + (p.y - by).powi(2)
            };
            let mut nearest: Vec<&World> = snaps
                .iter()
                .filter(|s| bean_is_there(s, col, row))
                .collect();
            nearest.sort_by(|a, b| dist(a).total_cmp(&dist(b)));
            // And a spread of the route's points within a couple of screens of it, for a bean
            // behind a loop (a hall entered from below).
            let around: Vec<&World> = snaps
                .iter()
                .filter(|s| (s.player().pos.x - bx).abs() <= 24.0 * t && bean_is_there(s, col, row))
                .collect();
            let step = (around.len() / 8).max(1);
            let starts: Vec<&World> = before
                .into_iter()
                .take(4)
                .chain(nearest.into_iter().take(6))
                .chain(around.into_iter().step_by(step))
                .collect();
            let near_score = move |w: &World| {
                let p = w.player().pos;
                -((p.x - bx).powi(2) + (p.y - by).powi(2))
            };
            let mut got = false;
            'tries: for start in starts {
                for width in [100usize, 250] {
                    let cfg = Search {
                        width,
                        max_generations: 300,
                        moves: ALL_MOVES,
                        ..Search::default()
                    };
                    let goal = |w: &World| !bean_is_there(w, col, row);
                    if find_run(start.clone(), goal, &cfg).is_some()
                        || find_run_scored(start.clone(), goal, near_score, &cfg).is_some()
                    {
                        got = true;
                        break 'tries;
                    }
                }
            }
            if got {
                hunted += 1;
            } else {
                missed.push((col, row));
                let _ = kind;
            }
        }
        println!(
            "  {level:?} / {hero:?}: {} beans: {on_route} on the route, {hunted} hunted down, \
             {} out of reach {missed:?}",
            spots.len(),
            missed.len()
        );
        missed
    }

    fn every_bean_without_powers(level: crate::LevelId, keep_umbrella: bool) {
        // The three heroes are independent: one thread each.
        let results: Vec<(Hero, Vec<(i32, i32)>)> = std::thread::scope(|scope| {
            let handles: Vec<_> = Hero::ALL
                .iter()
                .map(|&hero| {
                    scope.spawn(move || (hero, unreachable_beans(level, hero, keep_umbrella)))
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let all: Vec<_> = results.into_iter().filter(|(_, m)| !m.is_empty()).collect();
        assert!(all.is_empty(), "{level:?}: beans out of reach: {all:?}");
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_market_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Market, true);
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_docks_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Docks, true);
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_square_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Square, true);
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_hill_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Hill, false);
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_locks_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Locks, false);
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_bellevue_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Bellevue, false);
    }

    #[test]
    #[ignore = "slow; run with `make playthrough`"]
    fn every_bean_in_rainier_is_reachable_without_powers() {
        every_bean_without_powers(crate::LevelId::Rainier, false);
    }

    /// Record the demos into `assets/demos/` (`make demos`). `DEMO_ONLY=docks` or
    /// `DEMO_ONLY=docks_bear` records just those.
    #[test]
    #[ignore = "slow; run with `make demos`"]
    fn record_demos() {
        use crate::demo::{stem, Demo};
        let only = std::env::var("DEMO_ONLY").unwrap_or_default();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/demos/");
        for level in crate::LevelId::ALL {
            for hero in Hero::ALL {
                let name = stem(level, hero);
                if !name.starts_with(&only) || level.source().is_empty() {
                    continue;
                }
                if ![
                    "market", "docks", "square", "hill", "locks", "bellevue", "rainier",
                ]
                .contains(&level.slug())
                {
                    continue;
                }
                let demo = Demo::new(solve_level(level, hero));
                // Replay it exactly as the game will before keeping it.
                let mut w = World::new(Tilemap::parse(level.source()).unwrap(), hero);
                while !w.is_won() {
                    assert!(!demo.is_over(w.tick()), "{name}: the replay fell short");
                    let ev = w.step(&demo.input_at(w.tick()));
                    assert!(
                        !ev.contains(&Event::Hurt) && !ev.contains(&Event::Died),
                        "{name}: the replay was hit"
                    );
                }
                std::fs::write(format!("{dir}{name}.bin"), demo.to_bytes()).unwrap();
                println!(
                    "{name}: {:.1} s, {} bytes",
                    secs(w.tick() as usize),
                    demo.to_bytes().len()
                );
            }
        }
    }

    // ---- Level 4: Beacon Hill

    fn hill() -> Tilemap {
        Tilemap::parse(crate::LevelId::Hill.source()).expect("level4")
    }

    /// One stretch of Beacon Hill, by every hero, with no hits. `row` is the standing row of
    /// the starting column.
    fn hill_stretch(name: &str, from: i32, row: i32, to: i32) {
        let map = hill();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, row, Tier::Small);
            let run = find_run(start, reached_col(to), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot clear Beacon Hill {name}"));
            println!(
                "Hill {name}, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// Rank wave-fight states: waves cleared dominate, then Sleepies bonked in this wave,
    /// then being close to the nearest one still up (to get at it).
    fn wave_score(w: &World) -> f32 {
        let (wave, _) = w.wave().unwrap_or((0, 0));
        let me = w.player().center();
        let bonked = w.enemies().iter().filter(|e| e.is_bonked()).count();
        let nearest = w
            .enemies()
            .iter()
            .filter(|e| !e.is_bonked() && !e.is_defeated())
            .map(|e| (e.center().x - me.x).abs())
            .fold(f32::MAX, f32::min);
        let near = if nearest == f32::MAX { 0.0 } else { nearest };
        f32::from(wave) * 100_000.0 + bonked as f32 * 1_000.0 - near
    }

    /// The whole plaza finale, from just before the door, with no hits taken.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_hill_wave_finale_can_be_won_by_every_hero_without_a_scratch() {
        let map = hill();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 286, 9, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 4000,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), wave_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot win the plaza without a hit"));
            println!(
                "Hill finale, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// The finale is not a formality: a hero who walks in and then stands still is not
    /// carried to a win (the waves come and have to be fought), and the Sleepies do get to him.
    #[test]
    fn standing_still_in_the_plaza_does_not_win() {
        let map = hill();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let mut w = start_at(&map, hero, 286, 9, Tier::Small);
            let right = crate::Input {
                right: true,
                ..crate::Input::default()
            };
            let mut closed = false;
            for _ in 0..200 {
                closed |= w.step(&right).contains(&Event::DoorClosed);
                if closed {
                    break;
                }
            }
            assert!(closed, "{hero:?} walks through the door");
            let mut hurt = false;
            for _ in 0..4000 {
                let ev = w.step(&crate::Input::default());
                hurt |= ev.contains(&Event::Hurt) || ev.contains(&Event::Died);
                assert!(!w.is_won(), "{hero:?} won by doing nothing");
            }
            assert!(hurt, "{hero:?} should have been caught by a Sleepy");
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn hill_act_one_is_beatable_by_every_hero() {
        hill_stretch("Act 1", 3, 9, 68);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn hill_act_two_is_beatable_by_every_hero() {
        hill_stretch("Act 2", 68, 9, 138);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn hill_act_three_is_beatable_by_every_hero() {
        hill_stretch("Act 3", 138, 9, 198);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn hill_act_four_is_beatable_by_every_hero() {
        hill_stretch("Act 4", 198, 9, 262);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn hill_act_five_is_beatable_by_every_hero() {
        hill_stretch("Act 5", 262, 9, 289);
    }

    /// Without the cars the trench cannot be crossed by anyone, so the light rail is really
    /// what carries you over it (and the proof above really uses it).
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_hills_trench_cannot_be_crossed_without_the_light_rail() {
        let src = crate::LevelId::Hill.source().replace(['[', ']'], ".");
        let map = Tilemap::parse(&src).expect("hill without cars");
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 198, 9, Tier::Small);
            let cfg = Search {
                width: 300,
                max_generations: 400,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(228), &cfg).is_none(),
                "{hero:?} should not clear the trench without the light rail"
            );
        }
    }

    /// A run of 100 tiles with an avalanche chasing from column 10 to 90, two pits to jump and
    /// a rockfall to time: the bot must stay ahead of the wall and dodge the boulders.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_bot_outruns_an_avalanche_and_dodges_rockfalls() {
        let mut top = vec!['.'; 100];
        let mut mid = vec!['.'; 100];
        let mut floor = vec!['#'; 100];
        let mut under = vec!['#'; 100];
        top[40] = 'o';
        top[70] = 'o';
        mid[3] = 'S';
        mid[10] = 'A';
        mid[90] = 'A';
        for c in [30, 31, 60, 61, 62] {
            floor[c] = '.';
            under[c] = '~';
        }
        let rows: Vec<String> = (0..8)
            .map(|_| ".".repeat(100))
            .chain([
                top.iter().collect::<String>(),
                mid.iter().collect::<String>(),
                floor.iter().collect::<String>(),
                under.iter().collect::<String>(),
            ])
            .collect();
        let map = Tilemap::parse(&rows.join("\n")).expect("avalanche level");
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = World::new(map.clone(), hero);
            let cfg = Search {
                width: 400,
                max_generations: 1500,
                ..Search::default()
            };
            let run = find_run(start, reached_col(96), &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot outrun the avalanche"));
            println!("Avalanche, {hero:?}: {:.1} s", secs(run.frames));
        }
    }

    /// How much the simulation costs per 60 Hz step in every level, replaying the bot's runs:
    /// the budget for a phone is 16 ms per frame for everything, so the sim gets a tiny share.
    #[test]
    #[ignore = "timing run; use `cargo test --release -p bear-core sim_cost -- --ignored --nocapture`"]
    fn sim_cost_per_step_in_every_level_is_a_small_share_of_a_frame() {
        use crate::demo::demo_for;
        use std::time::Instant;
        for level in crate::LevelId::ALL {
            let demo = demo_for(level, Hero::Murpin).expect("a recording");
            let mut w = World::new(Tilemap::parse(level.source()).unwrap(), Hero::Murpin);
            let start = Instant::now();
            let mut steps = 0u32;
            while !w.is_won() && !demo.is_over(w.tick()) {
                w.step(&demo.input_at(w.tick()));
                steps += 1;
            }
            let micros = start.elapsed().as_secs_f64() * 1e6 / f64::from(steps);
            println!("{level:?}: {micros:.1} us per step over {steps} steps");
            assert!(micros < 1000.0, "{level:?} costs {micros} us per step");
        }
    }

    // ---- Level 7: Mt. Rainier

    fn rainier() -> Tilemap {
        Tilemap::parse(crate::LevelId::Rainier.source()).expect("level7")
    }

    /// One stretch of Mt. Rainier, by every hero, with no hits.
    fn rainier_stretch(name: &str, from: i32, to: i32) {
        let map = rainier();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, 9, Tier::Small);
            let cfg = Search {
                width: 400,
                max_generations: 2500,
                ..Search::default()
            };
            let run = find_run(start, reached_col(to), &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot clear Rainier {name}"));
            println!(
                "Rainier {name}, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn rainier_act_one_is_beatable_by_every_hero() {
        rainier_stretch("Act 1", 3, 58);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn rainier_act_two_is_beatable_by_every_hero() {
        rainier_stretch("Act 2", 58, 118);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn rainier_act_three_is_beatable_by_every_hero() {
        rainier_stretch("Act 3", 118, 178);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn rainier_act_four_the_avalanche_run_is_beatable_by_every_hero() {
        rainier_stretch("Act 4", 178, 238);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn rainier_act_five_is_beatable_by_every_hero() {
        rainier_stretch("Act 5", 238, 281);
    }

    // ---- Level 6: Bellevue

    fn bellevue() -> Tilemap {
        Tilemap::parse(crate::LevelId::Bellevue.source()).expect("level6")
    }

    /// One stretch of Bellevue, by every hero, with no hits.
    fn bellevue_stretch(name: &str, from: i32, to: i32) {
        let map = bellevue();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, 9, Tier::Small);
            let cfg = Search {
                width: 400,
                max_generations: 2500,
                ..Search::default()
            };
            let run = find_run(start, reached_col(to), &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot clear Bellevue {name}"));
            println!(
                "Bellevue {name}, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn bellevue_act_one_is_beatable_by_every_hero() {
        bellevue_stretch("Act 1", 3, 58);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn bellevue_act_two_is_beatable_by_every_hero() {
        bellevue_stretch("Act 2", 58, 118);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn bellevue_act_three_is_beatable_by_every_hero() {
        bellevue_stretch("Act 3", 118, 178);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn bellevue_act_four_the_glass_bridge_is_beatable_by_every_hero() {
        bellevue_stretch("Act 4", 178, 238);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn bellevue_act_five_is_beatable_by_every_hero() {
        bellevue_stretch("Act 5", 238, 281);
    }

    /// The final fight: the Mountain, from just before the door, with no hits taken.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_mountain_can_be_beaten_by_every_hero_without_a_scratch() {
        let map = rainier();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 281, 9, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 1800,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), boss_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot beat the Mountain without a hit"));
            println!(
                "Mountain, {hero:?}: {:.1} s from the door, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// The Tech CEO fight, from just before the door, with no hits taken.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_tech_ceo_can_be_beaten_by_every_hero_without_a_scratch() {
        let map = bellevue();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 281, 9, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 1600,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), boss_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot beat the Tech CEO without a hit"));
            println!(
                "Tech CEO, {hero:?}: {:.1} s from the door, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// Without the shuttles the glass bridge cannot be crossed: the gaps are too wide.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_glass_bridge_cannot_be_crossed_without_the_shuttles() {
        let src = crate::LevelId::Bellevue.source().replace(['[', ']'], ".");
        let map = Tilemap::parse(&src).expect("bellevue without shuttles");
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 178, 9, Tier::Small);
            let cfg = Search {
                max_generations: 300,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(238), &cfg).is_none(),
                "{hero:?} crossed the glass bridge without a shuttle"
            );
        }
    }

    // ---- Level 5: Ballard Locks

    fn locks() -> Tilemap {
        Tilemap::parse(crate::LevelId::Locks.source()).expect("level5")
    }

    /// Climbing counts as much as going right in the Locks (waiting for a salmon beats
    /// hugging a wall), so the search ranks height too.
    fn locks_score(w: &World) -> f32 {
        w.player().pos.x - 2.0 * w.player().pos.y
    }

    /// One stretch of the Locks, by every hero, with no hits. `row` is the standing row of
    /// the starting column.
    fn locks_stretch(name: &str, from: i32, row: i32, to: i32, width: usize) {
        let map = locks();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, row, Tier::Small);
            let cfg = Search {
                width,
                max_generations: 2500,
                ..Search::default()
            };
            let run = find_run_scored(start, reached_col(to), locks_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot clear the Locks {name}"));
            println!(
                "Locks {name}, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn locks_act_one_is_beatable_by_every_hero() {
        locks_stretch("Act 1", 3, 21, 58, 300);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn locks_act_two_is_beatable_by_every_hero() {
        locks_stretch("Act 2", 58, 21, 119, 300);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn locks_act_three_is_beatable_by_every_hero() {
        locks_stretch("Act 3", 119, 21, 178, 300);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn locks_act_four_the_fish_ladder_is_beatable_by_every_hero() {
        locks_stretch("Act 4", 178, 21, 218, 600);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn locks_act_five_is_beatable_by_every_hero() {
        locks_stretch("Act 5", 218, 9, 279, 300);
    }

    /// Without the salmon the ladder cannot be climbed: the pools rise four tiles each.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_fish_ladder_cannot_be_climbed_without_the_salmon() {
        let src = crate::LevelId::Locks.source().replace('f', "%");
        let map = Tilemap::parse(&src).expect("locks without salmon");
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 178, 21, Tier::Small);
            let cfg = Search {
                width: 400,
                max_generations: 1200,
                ..Search::default()
            };
            assert!(
                find_run_scored(start, reached_col(218), locks_score, &cfg).is_none(),
                "{hero:?} should need the salmon"
            );
        }
    }

    // ---- Level 2: The Docks

    fn docks() -> Tilemap {
        Tilemap::parse(crate::LevelId::Docks.source()).expect("level2")
    }

    /// One stretch of the Docks, by every hero, with no hits.
    fn docks_stretch(name: &str, from: i32, to: i32) {
        let map = docks();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, from, 9, Tier::Small);
            let run = find_run(start, reached_col(to), &Search::default())
                .unwrap_or_else(|| panic!("{hero:?} cannot clear the Docks {name}"));
            println!(
                "Docks {name}, {hero:?}: {:.1} s, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn docks_act_one_is_beatable_by_every_hero() {
        docks_stretch("Act 1", 3, 99);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn docks_act_two_is_beatable_by_every_hero() {
        docks_stretch("Act 2", 99, 199);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn docks_act_three_is_beatable_by_every_hero() {
        docks_stretch("Act 3", 199, 279);
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn docks_act_four_the_container_yard_is_beatable_by_every_hero() {
        let map = docks();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 279, 9, Tier::Small);
            let run = find_run(start, reached_col(339), &with_all_moves(1500))
                .unwrap_or_else(|| panic!("{hero:?} cannot clear the container yard"));
            assert!(
                run.moves.iter().any(|m| m == "Pound"),
                "{hero:?} must have pounded through the hatch: {:?}",
                run.moves
            );
            println!("Container yard, {hero:?}: {:.1} s", secs(run.frames));
        }
    }

    /// The roof of the container cannot be crossed (the end wall is too tall) and its hold has
    /// no other door: without a ground-pound nobody gets through.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_container_yard_cannot_be_crossed_without_a_ground_pound() {
        let map = docks();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 279, 9, Tier::Small);
            assert!(
                find_run(start, reached_col(339), &with_core_moves(300)).is_none(),
                "{hero:?} crossed the yard without pounding"
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn docks_act_five_the_ferry_deck_is_beatable_by_every_hero() {
        docks_stretch("Act 5", 339, 397);
    }

    /// The two wide pits on the ferry deck want the umbrella (Bear's air-dash route is left
    /// open, as in the Market).
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_ferry_decks_pits_cannot_be_crossed_without_the_umbrella() {
        let src = crate::LevelId::Docks.source().replace('U', ".");
        let map = Tilemap::parse(&src).expect("docks without the umbrella");
        for hero in [Hero::Murpin, Hero::Spawn] {
            let start = start_at(&map, hero, 339, 9, Tier::Small);
            assert!(
                find_run(start, reached_col(380), &with_all_moves(300)).is_none(),
                "{hero:?} crossed the ferry deck's pits with no umbrella"
            );
        }
    }

    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn docks_act_six_the_quay_is_beatable_by_every_hero() {
        docks_stretch("Act 6", 397, 490);
    }

    /// Without the barges the wide water cannot be crossed by anyone, so the movers are
    /// really what carries you over it (and the proof above really uses them).
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_docks_water_cannot_be_crossed_without_the_barges() {
        let src = crate::LevelId::Docks.source().replace(['[', ']'], ".");
        let map = Tilemap::parse(&src).expect("docks without barges");
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 60, 9, Tier::Small);
            let cfg = Search {
                max_generations: 200,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(80), &cfg).is_none(),
                "{hero:?} found a way across without the barge"
            );
        }
    }

    /// Likewise the raised pier needs its lift. (A sleepy pedestrian wandering up to the pier is
    /// a fair stepping stone, so this takes the pedestrians out of the picture.)
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_raised_pier_cannot_be_climbed_without_the_lift() {
        let src = crate::LevelId::Docks
            .source()
            .replace(['^', 'v', 'J', 'T', 'N'], ".");
        let map = Tilemap::parse(&src).expect("docks without the lift");
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 205, 9, Tier::Small);
            let cfg = Search {
                max_generations: 200,
                ..Search::default()
            };
            assert!(
                find_run(start, reached_col(236), &cfg).is_none(),
                "{hero:?} climbed the pier without the lift"
            );
        }
    }

    /// The Geoduck fight, from just before the door, with no hits taken.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_geoduck_can_be_beaten_by_every_hero_without_a_scratch() {
        let map = docks();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 488, 9, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 1200,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), boss_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot beat the Geoduck without a hit"));
            println!(
                "Geoduck, {hero:?}: {:.1} s from the door, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }

    /// The Rat King fight, from just before the door, with no hits taken.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_rat_king_can_be_beaten_by_every_hero_without_a_scratch() {
        let map = square();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 470, 23, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 1400,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), boss_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot beat the Rat King without a hit"));
            println!(
                "Rat King, {hero:?}: {:.1} s from the door, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }
    /// The Lockmaster fight, from just before the door, with no hits taken.
    #[test]
    #[ignore = "slow in debug; run with `make playthrough`"]
    fn the_lockmaster_can_be_beaten_by_every_hero_without_a_scratch() {
        let map = locks();
        for hero in [Hero::Murpin, Hero::Spawn, Hero::Bear] {
            let start = start_at(&map, hero, 278, 9, Tier::Small);
            let cfg = Search {
                width: 600,
                max_generations: 1400,
                ..Search::default()
            };
            let run = find_run_scored(start, |w| w.is_won(), boss_score, &cfg)
                .unwrap_or_else(|| panic!("{hero:?} cannot beat the Lockmaster without a hit"));
            println!(
                "Lockmaster, {hero:?}: {:.1} s from the door, {} beans",
                secs(run.frames),
                run.beans
            );
        }
    }
}
