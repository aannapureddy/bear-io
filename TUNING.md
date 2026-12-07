# Tuning

Every number below is a **starting value to tune in playtests** (GDD §0). They live in
code, not in config files, because the simulation is deterministic and unit-tested; a
tweak is one edit plus `make test`. `make playthrough` re-proves that Level 1 and the
boss are still beatable by all three heroes after a change.

Frames are 60 Hz simulation steps (1 s = 60 frames).

## Movement and survival: `Tuning` in `crates/core/src/player.rs`

| Constant | Value | Notes |
|---|---|---|
| `walk_speed` | 100 px/s | |
| `accel` / `friction` | 600 / 500 px/s² | |
| `air_control` | 0.7 | multiplier on accel and friction in the air |
| `gravity` / `max_fall` | 900 px/s² / 300 px/s | |
| `jump_height` | 3.5 tiles (56 px) | full-hold jump; a horizontal jump covers about 70 px |
| `jump_cut` | 0.5 | upward speed kept when Space is released while rising |
| `coyote_frames` / `jump_buffer_frames` | 6 / 6 | |
| `stomp_bounce` / `stomp_bounce_held` | 220 / 330 px/s | |
| `hurt_invuln_frames` | 90 | after surviving a hit |
| `death_frames` | 45 | hit to respawn |
| `pit_respawn_frames` | 15 | water or off-level to respawn: a quick splash |
| `binky_frames` | 600 | Baby Binky invincibility, 10 s |
| `slow_frames` / `slow_factor` | 120 / 0.5 | web slow, 2 s at half speed |

## Heroes: `crates/core/src/abilities.rs`

| Constant | Value |
|---|---|
| `ZAP_RANGE` / `ZAP_RANGE_POWERED` | 80 / 128 px (powered pierces) |
| `BEAM_THICKNESS` / `BEAM_FRAMES` | 6 px / 8 frames |
| `DASH_DISTANCE` / `DASH_DISTANCE_POWERED` | 64 / 128 px over `DASH_FRAMES` = 15 (air-dash once per landing) |
| `TOSS_SPEED`, `TOSS_LIFT*`, `SHOT_GRAVITY`, `BOUNCE_KEEP`, `SHOT_FRAMES` | 150, 90/150/210, 700, 0.7, 120 |
| Cooldowns | in `Hero` ability definitions (Murpin 1.2 s, Spawn 0.8 s, Bear 1.0 s) |

## Enemies: `crates/core/src/enemies.rs`

Each enemy kind has its own constant block (size, sight range, windup, cooldown, speeds).
Headline timings: crab windup 0.5 s / cooldown 2 s; octopus windup 0.6 s / recover 1 s;
spider shake 0.4 s; junkie patrol 3 s, nod 3 s, wake 0.5 s, lunge 0.6 s at 120 px/s;
tech-bro charge 140 px/s; barista and fishmonger windup 0.5 s / cooldown 2.5 s; bonk
stars 0.5 s then a 2.5 s shuffle away. Who hurts whom is in `crates/core/src/rules.rs`
(the single source of truth), with `STOMP_TOLERANCE` = 4 px.

## Boss: `crates/core/src/boss.rs`

| Constant | Value |
|---|---|
| `INTRO` | 90 frames (1.5 s) |
| `IDLE` / `WINDUP` | 60 / 48 frames (1 s / 0.8 s) |
| `RECOVER` | 150 frames (2.5 s): the only damage window |
| `HURT` / `DEFEAT` | 60 / 180 frames |
| `MAX_HITS` | 3 |
| `SHAKE` | 3 px |

What each phase burps is in `Boss::burp` (P1 three ink lobs, P2 plus two bubbles, P3 plus
two web globs). To make the fight harder or easier, change `RECOVER` and the lob spread
first.

## Camera and level: `crates/core/src/camera.rs`, `assets/levels/level1.txt`

`DEAD_X` 24 px, `DEAD_Y` 32 px, `LIMIT_EASE` 4 px/step. The level is plain ASCII: edit
`assets/levels/level1.txt`, then `make test` (structure checks) and `make playthrough`
(beatability).

## The Act 2 fish gap

6 tiles of water (`level1.txt` cols 128-133): just wider than a running jump (about 5), so
the fishmonger's fish is required. It lands halfway between him and you and floats 2 s;
he stands two tiles back from the bank so a full-length jump from the edge lands on it.
The fish platform is 24 px wide (`ProjKind::FishFlop` in `projectiles.rs`). If it plays too
hard, widen the fish or shave a tile off the gap; `make playthrough` re-checks that plain
hops cross (`the_fish_gap_is_crossable_with_plain_hops`) and that the fish is still needed.

## Is Level 1 about four minutes?

The target arc is about 4 minutes for a competent first-time player. Measured with the
bot (`make playthrough`), *perfect* play without a scratch takes:

| Hero | Act 1 | Act 2 | Act 3 | Boss | Total |
|---|---|---|---|---|---|
| Murpin / Spawn | 15 s | 29 s | 15 s | 13 s | about 72 s |
| Bear (dash shortcuts) | 11 s | 21 s | 10 s | 13 s | about 54 s |

A human reading enemy tells, hunting beans, dying and retrying is typically 2.5 to 3.5
times slower than a bot that never hesitates, which puts a first run at roughly 3 to 4
minutes. That is an estimate, not a measurement: the owner's M3 playtest is the real
check. If it feels short, extend Act 2 (the escalation) before touching anything else;
if the boss feels easy, raise `RECOVER`'s cost by lengthening `IDLE` or adding to
`Boss::burp`.

## Feel and sound: `juice.rs`, `sound.rs`, `gags.rs`

Hit-stop freezes the world for 3 steps on a stomp or bonk, 5 on a hit, 9 on a boss hit (the
longest wins, they do not add up). At most 160 particles are alive. Master volume starts at
6/10 (music plays at 45% of it). A gull crosses every 900 steps (15 s) and takes 460 steps
(7.7 s) to cross; over the fish stalls (columns 100 to 186) it carries a fish. Bronze pigs sit
at columns 60 and 336. The simulation costs about half a microsecond per step.
