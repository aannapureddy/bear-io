# Tuning

Every number below is a **starting value to tune in playtests** (GDD §0). They live in
code, not in config files, because the simulation is deterministic and unit-tested; a
tweak is one edit plus `make test`. `make playthrough` re-proves that all three levels and
all three bosses are still beatable by every hero after a change, and that the tricks each
level *requires* (fish, barges, lift, hatch, cistern) really are required.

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
| `glide_fall` / `glide_brake` | 40 px/s / 1600 px/s^2 | Umbrella float speed and how fast it slows a faster fall |
| `pound_speed` | 420 px/s | ground-pound fall speed (ordinary terminal speed is 300); shockwave reach 24 px (`POUND_REACH`), floor band 6 px (`POUND_BAND`) |
| `DUCK_HEIGHT` / `duck_speed_factor` | 12 px / 0.5 | ducking hitbox (all tiers; a one-tile gap is 16 px) and half walking speed while ducking |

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

## Level 2, the Docks: `assets/levels/level2.txt`

Four acts over water: the wharf, the barge run, the lift and the Geoduck's deck. New moving
parts and where their numbers live:

| Thing | Where | Numbers |
|---|---|---|
| Barges and the lift (`Mover`) | `movers.rs` | 3 tiles wide, 6 px thick, 36 px/s, 45-frame pause at each end |
| Seagull dive-bomber | `enemies::seagull` | sight 96 px sideways, 24-frame screech, dive 150 px/s, climbs home at 70 px/s |
| Anchor sailor | `thrower` machine | the barista's timings (0.5 s windup, 2.5 s cooldown), lobs `ProjKind::Anchor` |
| Geoduck | `boss.rs` (`BossKind::Geoduck`) | shares the boss timings below; its pattern is spouts through the deck and anchors |

To make the barge run easier slow the movers or lengthen `PAUSE`; to make it harder, shorten
the pause. `docks_act_*_is_beatable_by_every_hero` and the Geoduck proofs re-check it.

## Level 3, Pioneer Square: `assets/levels/level3.txt`

A 32-row map: the brick street on top (rows 14-15 are its floor), the buried city under it
(hall floor at rows 24-25), and a cistern below that (floor at rows 30-31). You go down by
the hatch at columns 150-153, climb out through the exit hole, and the Rat King's door is at
column 352.

| Thing | Where | Numbers |
|---|---|---|
| Rat | `enemies::rat` | 30 px/s patrol; hears you within 144 px sideways and 32 px up or down; 24-frame squeak, then a 22-frame charge at 160 px/s, then a 40-frame breather |
| Rat pack (`Z`) | same | three rats 22 px apart, each tell 10 frames later than the last, so they arrive one after another |
| Darkness | `render.rs` | the underground is 80% dark in 4 px dithered cells; your lantern lights 88 px, a wall lamp 60, the boss glows 110, a projectile 36 |
| Rat King | `boss.rs` (`BossKind::RatKing`) | phase 1: 3 scurriers at 80 px/s, 28 px apart; phase 2: 90 px/s and a stink cloud; phase 3: 5 scurriers at 130 px/s, 24 px apart, and 2 clouds |

If the dark is too dark, lower `UNDERGROUND_DARK` or raise `LANTERN`; a rat is easier to read
when its squeak plays before it is lit, which is why the tell is a sound as well as ears-up.
The Rat King's scurriers are 10x6 and spawned at its feet: to make the fight kinder, widen the
gap between them before touching their speed.

## Sound and music across levels

Every level has its own two or three loops (level, Binky/starred, boss); the Square adds a
fourth for below ground, chosen by the player's depth (`in_the_underground`), and its cue set
adds `scurry`, `roar_ratking`, `drip` and `clink`. The last two are ambient: `ambient_cue` is
a pure hash of the tick, about one drip every 3 s and a lantern clink near a lamp every
1.5 s. All WAVs together must stay under `AUDIO_BUDGET` (3.2 MB, raised for Beacon Hill; E10 trims it); `make audio` regenerates
them and `tools/test_audio.py` checks loop lengths and the budget.

## Watch the bot: `crates/core/src/demo.rs`, `assets/demos/`

Each shipped level has a recorded no-hit run per hero (about 400 to 600 bytes: one byte per 8-frame block of held keys), found by the same beam search as the proofs by chaining the acts and the boss fight into one run from a fresh world. The game replays the keys by simulation tick, so hit-stop pauses cannot throw it off. A test (`every_recorded_demo_still_wins_without_a_hit`) replays all of them in `make check`; if you change a level, an enemy or the physics and it fails, run `make demos` (a few minutes; `DEMO_ONLY=docks` records one level) and commit the new files. New levels get a demo by adding their legs to `legs()` in `playthrough.rs`.

## The bot and the newer moves: `crates/core/src/demo.rs`, `playthrough.rs`

`MOVES` has twelve entries. The first nine are what the original bot used and what every recorded
demo contains; the search keeps to them by default (`Search::moves`), so its results and speed are
unchanged. Duck, creep-while-ducking and ground-pound are the last three; a proof opts in with
`ALL_MOVES`. Gliding needs no move of its own: holding Space while falling (`RightJump`) opens
the Umbrella. Each new move has a proof that a gated area is crossed with it and not without it:
a low tunnel (duck, Big hero), a pocket floored with fragile crates (pound), and a ten-tile pit
(Umbrella), for all three heroes.

## Medals: `crates/core/src/medals.rs`

Six medals per level, never lost: bronze, silver and gold for beans, and the same for time. Targets are derived, not typed in per level:

| | Bronze | Silver | Gold |
|---|---|---|---|
| Beans (share of the `*` beans lying in the level) | 30% | 60% | 90% |
| Time (multiple of the par: the bot's fastest recording, or width x 11 frames if none) | 3.6x | 2.4x | 1.6x |

A better medal brings the lesser ones with it. Bonking pedestrians drops extra beans, so gold beans is within reach of a thorough player. Gold time leaves a human 60% over the bot, which `TUNING.md`'s "about four minutes" section puts at a good second or third run.

## Golden Beans: `g` in a level

Up to four per level (`MAX_FINDS`, one save bit each, numbered in map order). Never needed to finish; each is worth `GOLDEN_BEANS` = 5 beans and is remembered per level across runs (finds from different runs add up). The reachability test in `levels.rs` requires every one to be within a sure jump of a floor. The HUD shows found/total once a level hides any, and the results screen lists them.

## Badges: `crates/core/src/badges.rs`

Three global badges, kept forever and announced on the results screen the first time they are earned: **Flawless Burper** (boss beaten without a hit or death inside the arena), **Clean Commute** (reached the boss door from the start with no hit or death), **Gentle Neighbour** (level won with zero bonks). A pit counts as a death, not a hit. The save line is `badges=<bits>`.

## Swimming (`%` water tiles, `crates/core/src/player.rs`)

Swimmable water is gentle by design: no air meter, nothing in it hurts, and the old `~` pit stays the deadly one. You swim while the centre of your body is in a `%` tile. Gravity is 300 px/s^2 with a sink limit of 70 px/s; Jump is a stroke (170 px/s upward) and holding it strokes again every 14 frames; walking speed is 75%; there is no ground-pound or glide in water (the umbrella is kept). A stroke carries any hero out onto a ledge level with the surface (tested for all three sizes). Splash and stroke have their own sounds.

## Lock tides and gates (`crates/core/src/lockworks.rs`)

Both are pure functions of the tick (so replays and the bot see the same lock). A **tide chamber** is marked `<` ... `>` on its top row (the full-water level) and is filled with `%` down to its floor: 180 frames full, 120 draining, 180 dry, 120 filling (a 600-frame cycle, 10 s). A **gate** (`|`) is a steel panel; gates in neighbouring blocks of three columns take turns, each open for 240 of every 480 frames, and blink for the last 45 frames before shutting. A gate never shuts on anyone: it waits until its tile is clear.

## Leaping salmon (`f` / `h`, `crates/core/src/movers.rs`)

A salmon is a mover (an arcing one-way platform) that leaps out of the water tile it is marked on, `f` landing to the right and `h` to the left: a 180-frame cycle, 84 frames under water, then a parabola 64 px high and 64 px across (28 px wide, so it is a small target). It is only there to stand on while it is above the water; you can only land on it from above, never from below (rising salmon pass through you). A hero reaches a ledge four tiles above the surface by catching it on the way down and jumping from it; without the salmon the proof in `playthrough.rs` cannot reach it. Searches over salmon need a height-aware ranking (`x - 3y`): ranking by x alone makes the bot hug the wall instead of waiting.

## The Locks' creatures (`a` seal, `e` barnacle crab, `q` pufferfish)

All three are burpins: a stomp, an ability or a starred touch defeats them. The **seal** is the rat's charger with a longer tell and a harder charge: it sees you within 176 x 40 px, rears up on its flippers for 42 frames (0.7 s) with a bark, then charges at 150 px/s for at most 32 frames and catches its breath for 70 (it stops at ledges). The **barnacle crab** is rooted to its spot: it sees 128 x 40 px, opens its shell for 45 frames, then spits one long bubble (75 px/s) and rests 150 frames. The **pufferfish** hovers where it is marked (its tile is water): it sees 104 x 56 px, swells for 42 frames, then sprays three bubbles in a fan (up, level, down at 45 px/s vertical, 70 px/s forward) over 18 frames and rests 120. Tells: the seal barks (`tell_seal`), the others use the small tell; the puffer's spray has its own sound (`burp_puffer`).

## Wave director (`crates/core/src/waves.rs`)

Arena finales fought in waves (level legend `H` marks one; its row is the floor). The director is told each step how many hostile enemies are up in the arena and answers with spawns and events. Intro 120 frames after the door closes; 150 frames between a cleared wave and the next; a wave is cleared when all its enemies have been released and none is up (bonked Sleepies count as out). The last clear wins the level. Dying restarts from wave 1. Waves are `plaza_waves()`: 2, 3, 4, 5 and 6 Sleepies, escalating through the variants, with a Milk Bottle dropped when wave 3 falls; spawn columns are tiles from the door.

## Sleepy variants and crows (`enemies::Variant`)

Level legend `j` / `k` / `p` / `c`. Timings in frames at 60 Hz; speeds in px/s.

| Variant | Patrol speed / frames | Nod | Wake | Lunge frames / speed | Notes |
|---|---|---|---|---|---|
| Sleepy (`J`) | 30 / 180 | 180 | 30 | 36 / 120 | the standard cycle |
| Jogger (`j`) | 70 / 120 | 60 | 20 | 24 / 150 | quick, hardly rests |
| Caffeinated (`k`) | 45 / 90 | 24 | 18 | 30 / 160 | barely sleeps, lunges hard |
| Pajama (`p`) | 20 / 120 | 480 | 45 | 36 / 100 | an eight-second nap: a long platform |
| Crow (`c`) | seagull machine | tell 16 (seagull 24) | | dive 180 (seagull 150) | spots and dives sooner |

A crow's bounce can chain across a gap, so keep crows away from pits that must need a ride or a glide (the Hill's trench proof caught this).

## Where the finds are (levels 1-3)

Two Golden Beans per level, each in a three-wide hut on the ground (roof `###`, nook `#gs`): approach from the right and dash into the cracked wall. Market cols 94 and 182, Docks 60 and 252, Square 66 and 313. The huts sit on the route, so the bot demos were re-recorded (`make demos`); `make playthrough` still passes for all three heroes.

The extended levels hide a third find each, in the same kind of hut, in a new act: Market col 334 (the Gum Wall alley), Docks col 388 (the ferry deck) and Square col 344 (the cellar loop). Finds are numbered in map order, so the Square's old second find (now at col 433) is now its third; a save that had it keeps a bit that now means the new hut (a one-off, accepted). The ambient pig that stood in the Market's corridor moved with it to col 456.

Recalibration after the extensions (bot recordings, which set every par and so every medal target): Market 91.4 s / 69.3 s (Murpin and Spawn / Bear), Docks 92.5 s / 71.2 s, Square 91.3 s / 70.7 s. Levels 1 to 3 now take about as long as the later ones.

## Secret walls: `s` in a level

A tile that looks like plain wall (with hairline cracks) and breaks to any dash or to a ground-pound landing on top of it. Use it to seal a nook holding a Golden Bean.

**Only Bear dashes** (Murpin and Spawn have a beam and a binky instead), so a find must never depend on a dash: the wall needs open air above it, where any hero can land on it, jump and ground-pound down. Every hut is built that way: `##` roof over the bean and the wall's neighbour, `#gs` below, and nothing over the `s`. The reachability test requires that open air (a find sealed behind a roofed secret wall fails), and `every_bean_in_<level>_is_reachable_without_powers` has the bot prove it.

### Every bean without power-ups

`make playthrough` includes one slow proof per level, for each hero: the bot beats the whole level with every Durpin, Milk and Binky taken out of the world (placed ones, crate contents and the boss's Durpin) as the plain small hero, then goes after every bean and Golden Bean it did not pass, from the points of its route nearest to it. It must get all of them. The Umbrella stays in Market, Docks and Square, because their rooftop run, ferry deck and cellar pit are built around it (their negative proofs say so).

## Teaching keycaps: level legend

A level can carry keycap prompts that bob over the spot where a control is first needed: `x` (press X), `y` (hold S to duck), `z` (S + Space in the air to ground-pound) and `w` (hold Space while falling to glide). Each marker is a single sign in one place, so a control is taught once per level. They are scenery only. The pause screen lists the new moves too. Placed in the shipped levels: duck (`y`) before the Gum Wall alley and the Square's cellar tunnel, ground-pound (`z`) over the Docks' container-yard hatch, glide (`w`) just past the Umbrella in Market, Docks and Square. A test keeps them there.

## The Lockmaster (Ballard Locks boss)

A giant burping sea lion in a harbour-master's cap; 56 x 46 px upright, 28 px slumped, three hits like the other bosses. It is a proposal the owner can still veto; the pattern lives in `Boss::burp_lockmaster`.

| Phase | Burp |
|---|---|
| 1 | Four waterspouts (12 x 36 px) around where you stood, 36 px apart, so the middle gap (24 px) is safe; or jump (a full jump clears 56) |
| 2 | + two drifting bubbles (high and low) |
| 3 | + two ink-black bilge globs lobbed into the gaps beside you (38 px either side), so the safe place keeps moving |

Stomp it while it is slumped (the `recover` pose, head on the deck, stars circling). Bot proof: `the_lockmaster_can_be_beaten_by_every_hero_without_a_scratch` (about 13 s from the door, no hits).

## Tech-bro swarms (Bellevue)

`t` places a swarm: three scooter tech-bros 20 px apart. They are the ordinary tech-bro (sight 176 x 96 px, charge 140 px/s, 18-frame skid at walls and ledges, bonked not killed) with one change: each waits `SWARM_STAGGER` = 15 frames (0.25 s) longer than the one in front after spotting you, so they roll out one at a time. Jump the first, land, jump the second: a rhythm, not a wall. A lone `T` still charges the moment it sees you.

## Bellevue hazards

- **Delivery drone** (`i`): a seagull-machine flyer (hovers on a lazy sweep, spots you below, dives) with a 20-frame whine (a crow's is 16, a gull's longer) and a 170 px/s dive. Bonk-free: stomp it after the dive like a gull.
- **Slide-deck consultant** (`n`): a barista on the thrower machine; lobs slides (10 x 8 px, hurt on touch, 400 px/s^2 arc, 3/4 of a latte's flight time) that vanish where they land, leaving nothing behind.
- **Standing desk** (`m`): sits on the floor tile; stand on it (not jump over it) and it springs you up at 465 px/s, about 120 px of height against a full jump's 56. A boost to reach a high platform, and a trap if you are not ready for what is up there.

## Elevators and conveyor belts (Bellevue)

- **Elevators** are the existing lifts (`^` top, `v` bottom of a column): 36 px/s, 0.75 s pause at each end; Bellevue draws them with its own shuttle-roof platform.
- **Conveyor belts** (`}` right, `{` left): placed on the empty tile just above the floor they move. Whoever stands on that floor is carried 45 px/s (walls still stop them): a stroll's worth, so walking with it is fast and against it a slog. A jump leaves it at once. The belt is drawn as a dark band with sliding yellow chevrons.

## The Tech CEO (Bellevue boss)

A generic founder in a fleece vest, headset and very white sneakers (no real person or company). 28 x 46 px upright, 26 px slumped over a dead laptop (the stomp window), three hits.

| Phase | Keynote |
|---|---|
| 1 | Three slides lobbed around where you stood (40 px apart) |
| 2 | + a squad of three scooter riders racing along the floor at 90 px/s, 28 px apart: jump them |
| 3 | Five slides (32 px apart), four riders at 125 px/s, and after every slump the CEO *pivots* 72 px across the stage (there and back) with a full idle to find it again |

Bot proof: `the_tech_ceo_can_be_beaten_by_every_hero_without_a_scratch` (about 13 s from the door, no hits).

## Ice and wind (Mt. Rainier)

- **Ice** (`I`): placed on the empty tile above the floor it makes slippery. While you stand on it, acceleration is 35% of normal and friction 12%: slow to get going, a long slide to stop (about 3x the distance of plain floor). Jumping is unaffected (you only have poor grip while grounded on it).
- **Wind gusts** (`)` right, `(` left): a block of gust tiles pushes whoever is inside them 40 px/s sideways, in the air or on the ground. Enough to drift you off a jump or hurry you along a ledge, never enough to stop you walking into it. Drawn as pale streaks racing the way it blows.

## Avalanche chase and rockfalls (Mt. Rainier)

- **Avalanche** (`A`, exactly two in a level): cross the first and a wall of snow starts 208 px behind you, rolling right at 68 px/s (a walk is 100). Be behind its front and you are buried (a quick respawn, like a pit). Cross the second marker and you are clear. Dying inside the run restarts the wall behind the new spot; a checkpoint before the run restarts the whole run.
- **Rockfall** (`o`): a boulder on a cliff lip. Every 150 steps (2.5 s; each marker offset so neighbours are not in step) it shakes for 45 steps, then lets go and falls straight down at 600 px/s^2, hurting on touch and breaking on the first thing it hits. Place one in an empty tile above a ledge: it falls to the floor below it.

## Mountain creatures (Mt. Rainier)

All on existing machines, dyed to tell them apart (and sharing their sounds):

| Creature | Char | Machine | Numbers |
|---|---|---|---|
| Marmot | `l` | rat charger | shy: patrols 14 px/s, sight 88 x 24 px, a 42-frame whistle (tell), a 16-frame dash at 120 px/s, a 100-frame rest. Stompable. |
| Mountain goat | `1` | rat charger | patrols 26 px/s, sight 128 x 28 px, a 32-frame tell, a 24-frame butt at 200 px/s, a 50-frame rest. Stompable. |
| Steam vent | `2` | crab burpin | rooted; notices you within 40 px sideways / 88 px up or down, opens for 50 frames, jets a steam puff straight up at 85 px/s, rests 110 frames. Do not jump over it when it opens. |

## The Mountain (the final boss)

Rainier itself, a giant burping peak with a snow cap, heavy brows and glowing eyes. 60 x 52 px upright, 60 x 28 px with its summit slumped (the stomp window, stars circling), three hits. It ends the game: defeating it plays the ending and the credits.

| Phase | Eruption |
|---|---|
| 1 | Three boulders shaken loose from 120 px up, falling (600 px/s^2) around where you stood, 50 px apart: stand in a gap or keep moving |
| 2 | + two steam puffs drifting after you (one high, one low) and two lava globs lobbed into the gaps beside you (30 px either side) |
| 3 | Five boulders (32 px apart), three lava globs (50 px apart) and the steam |

Bot proof: `the_mountain_can_be_beaten_by_every_hero_without_a_scratch` (about 13 s from the door, no hits).

## Mt. Rainier sound

Three new loops: `music_rainier` (a wide-open D-major climb, 112 bpm, triangle lead), `music_rainier_fast` (the Binky mix: 1.3x tempo, up a tone, square lead) and `music_mountain` (the Mountain's heavy D-minor eruption theme, saw lead, 132 bpm). The steam, spring and rock cues reuse existing effects. The audio budget is 4.7 MB (4.12 MB used); E10 trims it.

## Level 1 extension: two more acts

Level 1 is now 512 columns: Act 1 Teach 0-99, Act 2 Escalate 100-279, **Act 3 the Gum Wall alley 280-339**, **Act 4 the rooftop run 340-399**, Act 5 the corridor 400-491, boss arena 492+. New flags at 339 and 397 (and 278 as before).

- **Gum Wall alley:** a Durpin crate (`?`) just ahead of a ten-tile tunnel, one tile high, under a wall that reaches the sky. A small hero walks through; a hero who grew from the Durpin has to duck (S) to fit. Proof: a Big hero cannot pass without ducking (`a_big_hero_cannot_walk_through_the_gum_wall_tunnel`).
- **Rooftop run:** an Umbrella (`U`) right after the flag, an eight-tile pit under an arc of beans (glide across: hold Space while falling), awning stalls, a gull and a four-tile hop. The heroes without a dash cannot cross the eight-tile pit without the umbrella (`the_rooftop_pit_cannot_be_crossed_without_the_umbrella`); Bear's air-dash route is left open.
- Bot recordings re-made: Murpin and Spawn 91.4 s (was about 60 s), Bear 69.1 s; medal targets follow them.

## Level 2 extension: two more acts

The Docks are now 512 columns: Act 1 pier 0-99, Act 2 warehouse row 100-199, Act 3 ferry terminal 200-299 (flag 279), **Act 4 the container yard 280-339**, **Act 5 the ferry deck 340-399**, Act 6 the quay 400-491, boss arena 492+. New flags at 339 and 397.

- **Container yard:** steps up the end of a long container to its roof; the roof ends at a wall too tall to climb and the hold underneath has no door on the near side, so the way on is the **hatch** (three fragile crates) in the roof: stand on it and ground-pound (S, then Space in the air). You drop into the two-tile hold and walk out the far end. Proof: nobody crosses it with the core moves, and every hero's no-hit route pounds (`the_container_yard_cannot_be_crossed_without_a_ground_pound`).
- **Ferry deck:** an Umbrella right after the flag, then two wide pits (8 and 9 tiles) with a six-tile island between them (a crab at its far end) and awnings and a sailor after. Murpin and Spawn cannot cross without the umbrella (`the_ferry_decks_pits_cannot_be_crossed_without_the_umbrella`); Bear's air-dash route is left open.
- Bot recordings re-made: Murpin and Spawn 92.6 s, Bear 71.7 s. The recorder's legs now have a `Leg::Tools` stretch that may use every move (the pound).

## Level 3 extension: two more acts

Pioneer Square is now 496 columns. Two acts are added in the buried city after the flag at 288: **the cellar loop (cols 289-348)** and **the clock tower (cols 349-408)**; the cistern and the Rat King's door move 120 columns right (cistern 416-451, door at 472). New flags at 348 and 406.

- **Cellar loop:** a Durpin crate, a ten-tile low tunnel (one tile high; a big hero has to duck), an Umbrella and an eight-tile water pit to glide over. Proofs: small and big heroes clear it; a big hero cannot walk through the tunnel upright, and Murpin and Spawn cannot cross the pit without the umbrella.
- **Clock tower:** a shaft carved up through the rock above the hall. Five scaffolds (one-way platforms, three tiles apart, alternating sides) lead up to a gallery (a rat and a junkie on it) that runs over a wall across the hall and ends at a drop shaft back down to the hall floor. The wall means the hall cannot be walked under it: `the_clock_tower_cannot_be_skipped_without_its_scaffolds`. About 9 s up and 3.5 s down for Murpin and Spawn, 7 s and 3 s for Bear.
- Bot recordings re-made: Murpin and Spawn 90.6 s, Bear 70.9 s. The recorder uses a `Leg::Climb` for the tower.

## Jokes for the added acts

The Market gets its own death lines now (four, about the Gum Wall and the rooftops) and the Docks and the Square two each (the container hatch and glide; the clock tower and ducking). Every level's cycle is its own lines plus the sixteen general ones, and a test checks each cycle has no repeats and wraps cleanly.

## The whole game at a glance (balance pass)

Generated by `python3 tools/level_stats.py` from the level files and the bot recordings; rerun it after any level change and paste the table. Par is the bot's no-hit run; the medal times are par x 1.6 / 2.4 / 3.6 (a human first clear lands around bronze, a practised run around silver).

| Level | Cols | Flags | Longest gap | Foes (per 100 cols) | Beans | Finds | Par Murpin/Spawn | Par Bear | Gold / silver / bronze time |
|---|---|---|---|---|---|---|---|---|---|
| Pike Place Market | 512 | 5 | 99 | 24 (4.7) | 147 | 3 | 92 s | 69 s | 2.4/3.7/5.5 min |
| The Docks | 512 | 5 | 100 | 23 (4.5) | 141 | 3 | 93 s | 71 s | 2.5/3.7/5.6 min |
| Pioneer Square | 496 | 6 | 132 | 27 (5.4) | 156 | 3 | 91 s | 71 s | 2.4/3.7/5.5 min |
| Beacon Hill | 312 | 6 | 70 | 21 (6.7) | 42 | 3 | 82 s | 67 s | 2.2/3.3/4.9 min |
| Ballard Locks | 300 | 5 | 61 | 16 (5.3) | 34 | 2 | 60 s | 51 s | 1.6/2.4/3.6 min |
| Bellevue | 300 | 5 | 62 | 15 (5.0) | 55 | 2 | 66 s | 51 s | 1.8/2.6/4.0 min |
| Mt. Rainier | 300 | 5 | 62 | 17 (5.7) | 44 | 2 | 64 s | 47 s | 1.7/2.6/3.8 min |

What the pass changed and found:

- **Checkpoints:** the Market went from one flag every 278 columns to one every 100 or less (new flags at 99 and 189), and the Docks' first stretch from 199 to 100 (new flag at 99). A test (`every_level_has_close_checkpoints_and_two_hidden_finds`) now keeps every level to 140 columns between flags.
- **Finds:** the Locks, Bellevue and Rainier hid none; each now has two (cracked-wall huts, like the first three levels: Locks cols 13 and 58, Bellevue 15 and 178, Rainier 43 and 73). Every level now hides two or three.
- **Ramp:** enemy density climbs from 4.5 per 100 columns (the Docks) to 5.3-5.7 in the Locks, Bellevue and Rainier and 6.7 on Beacon Hill, which is a short, busy level. The first three levels are the longest (about 92 s of bot time each) and the last four the shortest (50-80 s); for a finale, Rainier is short. **Open question for the owner's playtest:** lengthen levels 4-7 (and add beans: they carry 0.1-0.2 beans per column against 0.3 in levels 1-3).
- Medal times come out at about 2.4 / 3.7 / 5.5 minutes for the big levels and 1.6-1.8 / 2.4-2.6 / 3.6-4.0 for the small ones.

## Size, memory and speed (budgets set on purpose)

`make dist` now runs `tools/check_size.py`, which fails the build (and so `make check` and CI) if any of these is exceeded. Raise a cap only with a reason written here.

| What | Now | Cap |
|---|---|---|
| Embedded audio (`assets/audio`, 8-bit 11 kHz mono WAV; `AUDIO_BUDGET` in `sound.rs` must match) | 4.12 MB | 4.7 MB |
| `dist/bear-io.wasm` (everything is embedded: levels, sprites, audio, demos) | 5.19 MB | 6.0 MB |
| Decoded sprite sheets (RGBA, what the GPU holds) | 6.97 MB | 8.0 MB |

- The audio is already at 8 bits and 11 kHz, so trimming further would cost quality; the 22 music loops are 90% of it. The earlier 3 MB wasm and 2.4 MB audio figures predate levels 4-7.
- **Speed:** the simulation costs about 1 microsecond per 60 Hz step in every level (`sim_cost_per_step_in_every_level_is_a_small_share_of_a_frame`, an ignored timing test that fails above 1 ms), so a frame's 16 ms budget is the renderer's. The darkness (Pioneer Square's buried city) and water (Locks) layers could not be profiled headlessly here; they draw a handful of rectangles per lamp or per lock chamber each frame. **For the owner's playtest:** check frame rate on a phone in the Square's hall and the Locks.
- **Memory:** not measured in a browser. By arithmetic, sprites (7 MB decoded) plus the audio held for playback (about 4 MB) plus the wasm binary and heap should stay under about 32 MB; confirm in the browser's task manager on the owner's playtest.

## Audio completeness and mix

- **Completeness:** every one of the 58 cues has a wav and every wav is used (`every_cue_and_track_has_a_wav_and_every_wav_is_used`); every event the world emits maps to a cue (checked by reading `cue_for` against the events); every music track is chosen by `music_for` for some situation (`every_track_is_chosen_by_music_for`). Beacon Hill's boss slot borrows the Market's boss tune; the Hill has a wave finale instead of a boss, so it is never heard there.
- **Mix:** the 22 music loops were between 0.133 and 0.214 RMS (a 4 dB spread: the boss tunes were the quietest). `gen_audio.py` now levels every loop to RMS 0.155 (never clipping; the loudest are brought down, the quietest up by about 1.2 dB), and `test_music_loops_are_levelled_to_one_loudness` keeps them within 10%. Effects are peak-normalised to 0.85 as before; the in-game `Volume` (music vs effects) is unchanged.
