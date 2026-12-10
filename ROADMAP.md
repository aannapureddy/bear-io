# bear-io Roadmap

Source of truth for scope is [`GDD.md`](GDD.md); the live work is in [GitHub Issues](https://github.com/aannapureddy/bear-io/issues) grouped by [Milestones](https://github.com/aannapureddy/bear-io/milestones). Each issue has acceptance criteria and a `Blocked by` line. After every milestone we pause for a browser playtest.

## M1: Playable Greybox & Controls

A colored-rectangle hero that moves and jumps with Mario-tight feel, in the browser and natively, with CI and Pages deploys.

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#1](https://github.com/aannapureddy/bear-io/issues/1) | Scaffold Cargo workspace, wasm target and Makefile | `infra` | - |
| [#2](https://github.com/aannapureddy/bear-io/issues/2) | CI: fmt, clippy, test and wasm build on every PR | `infra` | [#1](https://github.com/aannapureddy/bear-io/issues/1) |
| [#3](https://github.com/aannapureddy/bear-io/issues/3) | Deploy the wasm build to GitHub Pages on merge to main | `infra` | [#2](https://github.com/aannapureddy/bear-io/issues/2) |
| [#4](https://github.com/aannapureddy/bear-io/issues/4) | 320x180 render target with integer scaling and letterbox | `render` | [#1](https://github.com/aannapureddy/bear-io/issues/1) |
| [#5](https://github.com/aannapureddy/bear-io/issues/5) | Fixed 60 Hz simulation step and `World::step(dt, input) -> Events` | `core` | [#1](https://github.com/aannapureddy/bear-io/issues/1) |
| [#6](https://github.com/aannapureddy/bear-io/issues/6) | ASCII tilemap loader and AABB tile collision | `core` | [#5](https://github.com/aannapureddy/bear-io/issues/5) |
| [#7](https://github.com/aannapureddy/bear-io/issues/7) | Player movement: accel, variable jump, coyote time and jump buffer | `core` | [#6](https://github.com/aannapureddy/bear-io/issues/6) |
| [#8](https://github.com/aannapureddy/bear-io/issues/8) | Greybox rendering with camera dead-zone | `render` | [#4](https://github.com/aannapureddy/bear-io/issues/4), [#7](https://github.com/aannapureddy/bear-io/issues/7) |
| [#9](https://github.com/aannapureddy/bear-io/issues/9) | F1 debug overlay (hitboxes, state, FPS) | `render` | [#8](https://github.com/aannapureddy/bear-io/issues/8) |
| [#10](https://github.com/aannapureddy/bear-io/issues/10) | Title and character-select shell with 'Press Start' audio unlock | `render` | [#4](https://github.com/aannapureddy/bear-io/issues/4) |

## M2: Protagonists, Enemies & Power-Ups

Health tiers, Durpin/Milk/Binky, all 3 Burpins, 3 pedestrian machines, and 3 hero X abilities, as greybox gameplay.

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#11](https://github.com/aannapureddy/bear-io/issues/11) | Player tiers (Small/Big/Powered), damage, death and respawn | `core` | [#7](https://github.com/aannapureddy/bear-io/issues/7) |
| [#12](https://github.com/aannapureddy/bear-io/issues/12) | Item crates and Durpin pickup | `core` | [#11](https://github.com/aannapureddy/bear-io/issues/11) |
| [#13](https://github.com/aannapureddy/bear-io/issues/13) | Milk Bottle pickup and Powered state | `core` | [#12](https://github.com/aannapureddy/bear-io/issues/12) |
| [#14](https://github.com/aannapureddy/bear-io/issues/14) | Baby Binky invincibility (~10 s) | `core` | [#12](https://github.com/aannapureddy/bear-io/issues/12) |
| [#15](https://github.com/aannapureddy/bear-io/issues/15) | Stomp, bonk and damage rules | `core` | [#11](https://github.com/aannapureddy/bear-io/issues/11) |
| [#16](https://github.com/aannapureddy/bear-io/issues/16) | Crab Burpin (floating bubble burp) | `enemy` | [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#17](https://github.com/aannapureddy/bear-io/issues/17) | Small octopus Burpin (ink-glob arc) | `enemy` | [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#18](https://github.com/aannapureddy/bear-io/issues/18) | Spider Burpin (drop and web slow) | `enemy` | [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#19](https://github.com/aannapureddy/bear-io/issues/19) | Junkie shambler pedestrian (sleep/wake cycle) | `enemy` | [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#20](https://github.com/aannapureddy/bear-io/issues/20) | Tech-bro on scooter pedestrian (charger) | `enemy` | [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#21](https://github.com/aannapureddy/bear-io/issues/21) | Thrower pedestrians: barista (latte) and fishmonger (fish) | `enemy` | [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#22](https://github.com/aannapureddy/bear-io/issues/22) | X ability framework (input, cooldown, powered flag) | `core` | [#13](https://github.com/aannapureddy/bear-io/issues/13) |
| [#23](https://github.com/aannapureddy/bear-io/issues/23) | Murpin: Probe Zap (and powered pierce) | `core` | [#22](https://github.com/aannapureddy/bear-io/issues/22), [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#24](https://github.com/aannapureddy/bear-io/issues/24) | Spawn: Binky Toss (and powered triple fan) | `core` | [#22](https://github.com/aannapureddy/bear-io/issues/22), [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#25](https://github.com/aannapureddy/bear-io/issues/25) | Bear: Coffee Dash (and powered long dash) | `core` | [#22](https://github.com/aannapureddy/bear-io/issues/22), [#15](https://github.com/aannapureddy/bear-io/issues/15) |
| [#26](https://github.com/aannapureddy/bear-io/issues/26) | Coffee beans, score and HUD | `render` | [#8](https://github.com/aannapureddy/bear-io/issues/8), [#11](https://github.com/aannapureddy/bear-io/issues/11) |

## M3: Level 1 & Boss Fight

Level 1 in three acts with checkpoints, the 3-phase Giant Burping Octopus, and the win/lose/results flow.

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#27](https://github.com/aannapureddy/bear-io/issues/27) | Level 1, Act 1 layout (Teach) | `level` | [#6](https://github.com/aannapureddy/bear-io/issues/6), [#16](https://github.com/aannapureddy/bear-io/issues/16), [#12](https://github.com/aannapureddy/bear-io/issues/12) |
| [#28](https://github.com/aannapureddy/bear-io/issues/28) | Level 1, Act 2 layout (Escalate) | `level` | [#27](https://github.com/aannapureddy/bear-io/issues/27), [#17](https://github.com/aannapureddy/bear-io/issues/17), [#18](https://github.com/aannapureddy/bear-io/issues/18), [#19](https://github.com/aannapureddy/bear-io/issues/19), [#20](https://github.com/aannapureddy/bear-io/issues/20), [#21](https://github.com/aannapureddy/bear-io/issues/21), [#13](https://github.com/aannapureddy/bear-io/issues/13), [#14](https://github.com/aannapureddy/bear-io/issues/14) |
| [#29](https://github.com/aannapureddy/bear-io/issues/29) | Level 1, Act 3 corridor and pit respawn | `level` | [#28](https://github.com/aannapureddy/bear-io/issues/28) |
| [#30](https://github.com/aannapureddy/bear-io/issues/30) | Checkpoints: mid-level flag and boss door | `core` | [#11](https://github.com/aannapureddy/bear-io/issues/11) |
| [#31](https://github.com/aannapureddy/bear-io/issues/31) | Boss: Giant Burping Octopus state machine and head-stomp window | `boss` | [#15](https://github.com/aannapureddy/bear-io/issues/15), [#17](https://github.com/aannapureddy/bear-io/issues/17), [#30](https://github.com/aannapureddy/bear-io/issues/30) |
| [#32](https://github.com/aannapureddy/bear-io/issues/32) | Boss phases 1-3: ink fan, crab bubbles, web puddles | `boss` | [#31](https://github.com/aannapureddy/bear-io/issues/31), [#16](https://github.com/aannapureddy/bear-io/issues/16), [#18](https://github.com/aannapureddy/bear-io/issues/18) |
| [#33](https://github.com/aannapureddy/bear-io/issues/33) | Win/lose flow and Results screen | `render` | [#32](https://github.com/aannapureddy/bear-io/issues/32), [#10](https://github.com/aannapureddy/bear-io/issues/10), [#26](https://github.com/aannapureddy/bear-io/issues/26) |
| [#34](https://github.com/aannapureddy/bear-io/issues/34) | Level 1 full playthrough and tuning pass | `level` | [#29](https://github.com/aannapureddy/bear-io/issues/29), [#32](https://github.com/aannapureddy/bear-io/issues/32), [#33](https://github.com/aannapureddy/bear-io/issues/33) |

## M4: Pixel Art, Audio & Polish

Real sprites, generated chiptune SFX and music, Seattle gags, juice, perf pass, and the v0.1.0 release.

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#35](https://github.com/aannapureddy/bear-io/issues/35) | Sprite loader and animation system | `art` | [#4](https://github.com/aannapureddy/bear-io/issues/4) |
| [#36](https://github.com/aannapureddy/bear-io/issues/36) | Tileset and Pike Place parallax art | `art` | [#35](https://github.com/aannapureddy/bear-io/issues/35) |
| [#37](https://github.com/aannapureddy/bear-io/issues/37) | Hero sprites: Murpin, Spawn, Bear | `art` | [#35](https://github.com/aannapureddy/bear-io/issues/35) |
| [#38](https://github.com/aannapureddy/bear-io/issues/38) | Enemy and boss sprites | `art` | [#35](https://github.com/aannapureddy/bear-io/issues/35) |
| [#39](https://github.com/aannapureddy/bear-io/issues/39) | tools/gen_audio.py: generated chiptune SFX | `audio` | [#1](https://github.com/aannapureddy/bear-io/issues/1) |
| [#40](https://github.com/aannapureddy/bear-io/issues/40) | Audio playback: events to sounds, volume and mute | `audio` | [#39](https://github.com/aannapureddy/bear-io/issues/39), [#10](https://github.com/aannapureddy/bear-io/issues/10) |
| [#41](https://github.com/aannapureddy/bear-io/issues/41) | Music loop (and Binky tempo-up) | `audio` | [#39](https://github.com/aannapureddy/bear-io/issues/39) |
| [#42](https://github.com/aannapureddy/bear-io/issues/42) | Seattle gags and death/loading one-liners | `art` | [#33](https://github.com/aannapureddy/bear-io/issues/33), [#36](https://github.com/aannapureddy/bear-io/issues/36) |
| [#43](https://github.com/aannapureddy/bear-io/issues/43) | Choose a softer in-game name for the Junkie | `art` | [#38](https://github.com/aannapureddy/bear-io/issues/38) |
| [#44](https://github.com/aannapureddy/bear-io/issues/44) | Juice: screenshake, particles, hit-stop | `render` | [#33](https://github.com/aannapureddy/bear-io/issues/33) |
| [#45](https://github.com/aannapureddy/bear-io/issues/45) | Persist last character and best time (localStorage) | `infra` | [#33](https://github.com/aannapureddy/bear-io/issues/33) |
| [#46](https://github.com/aannapureddy/bear-io/issues/46) | WASM size and performance pass | `infra` | [#34](https://github.com/aannapureddy/bear-io/issues/34) |
| [#47](https://github.com/aannapureddy/bear-io/issues/47) | README polish and v0.1.0 release | `infra` | [#46](https://github.com/aannapureddy/bear-io/issues/46), [#42](https://github.com/aannapureddy/bear-io/issues/42), [#43](https://github.com/aannapureddy/bear-io/issues/43), [#45](https://github.com/aannapureddy/bear-io/issues/45), [#44](https://github.com/aannapureddy/bear-io/issues/44), [#41](https://github.com/aannapureddy/bear-io/issues/41), [#40](https://github.com/aannapureddy/bear-io/issues/40), [#37](https://github.com/aannapureddy/bear-io/issues/37), [#38](https://github.com/aannapureddy/bear-io/issues/38) |

## M5: The Docks and the multi-level foundation

A level registry with level select and per-level bests, themed art, moving platforms, a generalized boss, and Level 2: the Docks with seagulls, sailors, barges, a lift and the Giant Burping Geoduck.

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#48](https://github.com/aannapureddy/bear-io/issues/48) | Level registry, level select and next-level flow | `core` | - |
| [#49](https://github.com/aannapureddy/bear-io/issues/49) | Per-level best times in the save file | `core` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#50](https://github.com/aannapureddy/bear-io/issues/50) | Theme system: per-level tileset, parallax and palette | `render` `art` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#51](https://github.com/aannapureddy/bear-io/issues/51) | Moving platforms: barges, lifts and bobbing crates | `core` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#52](https://github.com/aannapureddy/bear-io/issues/52) | Generalize the boss: BossKind with per-kind patterns | `boss` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#53](https://github.com/aannapureddy/bear-io/issues/53) | Docks art: tileset, parallax and gags | `art` | [#50](https://github.com/aannapureddy/bear-io/issues/50) |
| [#54](https://github.com/aannapureddy/bear-io/issues/54) | Seagull dive-bomber enemy | `audio` `enemy` `art` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#55](https://github.com/aannapureddy/bear-io/issues/55) | Sailor pedestrian: lobs anchors | `audio` `enemy` `art` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#56](https://github.com/aannapureddy/bear-io/issues/56) | Docks level layout (three acts) and bot proofs | `level` | [#51](https://github.com/aannapureddy/bear-io/issues/51), [#53](https://github.com/aannapureddy/bear-io/issues/53), [#54](https://github.com/aannapureddy/bear-io/issues/54), [#55](https://github.com/aannapureddy/bear-io/issues/55), [#50](https://github.com/aannapureddy/bear-io/issues/50) |
| [#57](https://github.com/aannapureddy/bear-io/issues/57) | Giant Burping Geoduck boss, art and arena | `boss` `art` | [#52](https://github.com/aannapureddy/bear-io/issues/52), [#56](https://github.com/aannapureddy/bear-io/issues/56) |
| [#58](https://github.com/aannapureddy/bear-io/issues/58) | Docks music and sound effects | `audio` | [#54](https://github.com/aannapureddy/bear-io/issues/54), [#55](https://github.com/aannapureddy/bear-io/issues/55), [#51](https://github.com/aannapureddy/bear-io/issues/51) |

## M6: Pioneer Square, above and below ground

Level 3: a tall map with a brick street and a buried city under it, darkness lit by lanterns, rats and rat packs, and the Rat King.

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#59](https://github.com/aannapureddy/bear-io/issues/59) | Underground rendering: tall maps, backdrop split and darkness | `core` `render` | [#50](https://github.com/aannapureddy/bear-io/issues/50) |
| [#60](https://github.com/aannapureddy/bear-io/issues/60) | Rat enemy and rat packs | `audio` `enemy` `art` | [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#61](https://github.com/aannapureddy/bear-io/issues/61) | Pioneer Square art: street and Underground tilesets and gags | `art` | [#50](https://github.com/aannapureddy/bear-io/issues/50), [#59](https://github.com/aannapureddy/bear-io/issues/59) |
| [#62](https://github.com/aannapureddy/bear-io/issues/62) | Pioneer Square street level layout | `level` | [#61](https://github.com/aannapureddy/bear-io/issues/61), [#48](https://github.com/aannapureddy/bear-io/issues/48) |
| [#63](https://github.com/aannapureddy/bear-io/issues/63) | The Underground layout: tunnels, shafts and rat runs | `level` | [#62](https://github.com/aannapureddy/bear-io/issues/62), [#60](https://github.com/aannapureddy/bear-io/issues/60), [#59](https://github.com/aannapureddy/bear-io/issues/59) |
| [#64](https://github.com/aannapureddy/bear-io/issues/64) | Rat King boss, art and arena | `boss` `art` | [#52](https://github.com/aannapureddy/bear-io/issues/52), [#63](https://github.com/aannapureddy/bear-io/issues/63) |
| [#65](https://github.com/aannapureddy/bear-io/issues/65) | Pioneer Square music and sound effects | `audio` | [#60](https://github.com/aannapureddy/bear-io/issues/60) |
| [#66](https://github.com/aannapureddy/bear-io/issues/66) | Multi-level polish, docs and v0.2.0 notes | `infra` | [#64](https://github.com/aannapureddy/bear-io/issues/64), [#57](https://github.com/aannapureddy/bear-io/issues/57), [#58](https://github.com/aannapureddy/bear-io/issues/58), [#65](https://github.com/aannapureddy/bear-io/issues/65), [#49](https://github.com/aannapureddy/bear-io/issues/49) |

## The full game (M7-M16)

**Status (December 2026):** M7-M15 are built and merged; M16 (polish) is down to the release candidates, which wait for the owner's playtest and go-ahead. Parked for the owner: wall-jump (#99), teaching moments (#101) and the jump/air-control retune (#102).

The plan for turning three levels into a complete game: a world map and progress, new moves, collectibles and medals, gamepad and touch, four new levels (Judkins Park / Beacon Hill, Ballard Locks, Bellevue, Mt. Rainier), longer levels 1-3, and a v1.0. Each milestone has an epic issue (label `epic`) with the sub-issues below it; the board is [bear-io: The Full Game](https://github.com/users/aannapureddy/projects/3). Everything was built and merged before the first tag, so v1.0.0 is the one release of this plan (no v0.3 to v0.9 tags were cut). **After 1.0:** wall-jump (#99) and a retune of jump and air control (#102) were left out on purpose (each changes every proof, recording and medal par, and the retune needs a person's hands); longer levels 4-7 are the obvious next content.

### M7: World map & progress

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#88](https://github.com/aannapureddy/bear-io/issues/88) | **Epic E1: World map & progress** | `ui` | - |
| [#89](https://github.com/aannapureddy/bear-io/issues/89) | Generalize the registry to seven levels (placeholders for the new four) | `core` | - |
| [#90](https://github.com/aannapureddy/bear-io/issues/90) | Save format v2: cleared levels, per-level bests, last hero | `core` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#91](https://github.com/aannapureddy/bear-io/issues/91) | Overworld map screen | `ui` | [#89](https://github.com/aannapureddy/bear-io/issues/89), [#90](https://github.com/aannapureddy/bear-io/issues/90) |
| [#92](https://github.com/aannapureddy/bear-io/issues/92) | Unlock rules and next-level flow | `core` | [#90](https://github.com/aannapureddy/bear-io/issues/90), [#91](https://github.com/aannapureddy/bear-io/issues/91) |
| [#93](https://github.com/aannapureddy/bear-io/issues/93) | Ending sequence and credits | `ui` | [#92](https://github.com/aannapureddy/bear-io/issues/92) |
| [#94](https://github.com/aannapureddy/bear-io/issues/94) | Title and results screens for progress | `ui` | [#92](https://github.com/aannapureddy/bear-io/issues/92) |

### M8: New moves

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#95](https://github.com/aannapureddy/bear-io/issues/95) | **Epic E2: New moves** | `core` | - |
| [#96](https://github.com/aannapureddy/bear-io/issues/96) | Duck (S) and low gaps | `core` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#97](https://github.com/aannapureddy/bear-io/issues/97) | Ground-pound | `core` | [#96](https://github.com/aannapureddy/bear-io/issues/96) |
| [#98](https://github.com/aannapureddy/bear-io/issues/98) | Umbrella pickup and glide | `core` | [#96](https://github.com/aannapureddy/bear-io/issues/96) |
| [#99](https://github.com/aannapureddy/bear-io/issues/99) | Wall-jump (stretch) | `core` | [#98](https://github.com/aannapureddy/bear-io/issues/98) |
| [#100](https://github.com/aannapureddy/bear-io/issues/100) | Bot learns to duck, pound and glide | `level` | [#97](https://github.com/aannapureddy/bear-io/issues/97), [#98](https://github.com/aannapureddy/bear-io/issues/98) |
| [#101](https://github.com/aannapureddy/bear-io/issues/101) | Teaching moments and the controls table | `ui` | [#100](https://github.com/aannapureddy/bear-io/issues/100) |
| [#102](https://github.com/aannapureddy/bear-io/issues/102) | Retune jump and air control | `core` | [#100](https://github.com/aannapureddy/bear-io/issues/100) |

### M9: Collectibles & medals

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#103](https://github.com/aannapureddy/bear-io/issues/103) | **Epic E3: Collectibles & medals** | `core` | - |
| [#104](https://github.com/aannapureddy/bear-io/issues/104) | Golden Bean: a hidden collectible | `core` | [#90](https://github.com/aannapureddy/bear-io/issues/90) |
| [#105](https://github.com/aannapureddy/bear-io/issues/105) | Medals: bean and time targets | `core` | [#90](https://github.com/aannapureddy/bear-io/issues/90) |
| [#106](https://github.com/aannapureddy/bear-io/issues/106) | Results screen and map markers | `ui` | [#104](https://github.com/aannapureddy/bear-io/issues/104), [#105](https://github.com/aannapureddy/bear-io/issues/105), [#91](https://github.com/aannapureddy/bear-io/issues/91) |
| [#107](https://github.com/aannapureddy/bear-io/issues/107) | Secret nooks: breakable walls | `level` | [#104](https://github.com/aannapureddy/bear-io/issues/104), [#97](https://github.com/aannapureddy/bear-io/issues/97) |
| [#108](https://github.com/aannapureddy/bear-io/issues/108) | Badges | `core` | [#106](https://github.com/aannapureddy/bear-io/issues/106) |
| [#109](https://github.com/aannapureddy/bear-io/issues/109) | Place finds and medals in levels 1-3 | `level` | [#107](https://github.com/aannapureddy/bear-io/issues/107) |

### M10: Gamepad & touch

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#110](https://github.com/aannapureddy/bear-io/issues/110) | **Epic E4: Gamepad & touch** | `input` | - |
| [#111](https://github.com/aannapureddy/bear-io/issues/111) | Input abstraction: keyboard, gamepad and touch | `input` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#112](https://github.com/aannapureddy/bear-io/issues/112) | Spike: gamepad on native and web | `input` | [#111](https://github.com/aannapureddy/bear-io/issues/111) |
| [#113](https://github.com/aannapureddy/bear-io/issues/113) | Gamepad mapping and menu navigation | `input` | [#112](https://github.com/aannapureddy/bear-io/issues/112) |
| [#114](https://github.com/aannapureddy/bear-io/issues/114) | Touch controls | `input` | [#111](https://github.com/aannapureddy/bear-io/issues/111) |
| [#115](https://github.com/aannapureddy/bear-io/issues/115) | Accessibility options | `ui` | [#114](https://github.com/aannapureddy/bear-io/issues/114) |

### M11: Judkins Park / Beacon Hill

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#116](https://github.com/aannapureddy/bear-io/issues/116) | **Epic E5: Level 4, Judkins Park / Beacon Hill** | `level` | - |
| [#117](https://github.com/aannapureddy/bear-io/issues/117) | Theme and art: hill, houses, garden, station | `art` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#118](https://github.com/aannapureddy/bear-io/issues/118) | Acts 1-3 layout: park, garden, stairs, station | `level` | [#117](https://github.com/aannapureddy/bear-io/issues/117), [#100](https://github.com/aannapureddy/bear-io/issues/100) |
| [#119](https://github.com/aannapureddy/bear-io/issues/119) | Acts 4-5 layout: light-rail rides and the plaza | `level` | [#118](https://github.com/aannapureddy/bear-io/issues/118) |
| [#120](https://github.com/aannapureddy/bear-io/issues/120) | Sleepy variants and crows | `enemy` | [#117](https://github.com/aannapureddy/bear-io/issues/117) |
| [#121](https://github.com/aannapureddy/bear-io/issues/121) | Wave director for arena finales | `core` | [#120](https://github.com/aannapureddy/bear-io/issues/120) |
| [#122](https://github.com/aannapureddy/bear-io/issues/122) | The wave finale: 5-6 waves of Sleepies | `level` | [#119](https://github.com/aannapureddy/bear-io/issues/119), [#121](https://github.com/aannapureddy/bear-io/issues/121) |
| [#123](https://github.com/aannapureddy/bear-io/issues/123) | Music, SFX, gags and death lines for Beacon Hill | `audio` | [#122](https://github.com/aannapureddy/bear-io/issues/122) |
| [#124](https://github.com/aannapureddy/bear-io/issues/124) | Bot proofs and polish for Level 4 | `level` | [#123](https://github.com/aannapureddy/bear-io/issues/123) |

### M12: Ballard Locks

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#125](https://github.com/aannapureddy/bear-io/issues/125) | **Epic E6: Level 5, Ballard Locks** | `level` | - |
| [#126](https://github.com/aannapureddy/bear-io/issues/126) | Theme and art: locks, gates, boats, water | `art` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#127](https://github.com/aannapureddy/bear-io/issues/127) | Water zones: swimming | `core` | [#100](https://github.com/aannapureddy/bear-io/issues/100) |
| [#128](https://github.com/aannapureddy/bear-io/issues/128) | Lock gates and water levels | `core` | [#127](https://github.com/aannapureddy/bear-io/issues/127) |
| [#129](https://github.com/aannapureddy/bear-io/issues/129) | Salmon ladder: leaping salmon | `core` | [#127](https://github.com/aannapureddy/bear-io/issues/127) |
| [#130](https://github.com/aannapureddy/bear-io/issues/130) | Seals and new burpins | `enemy` | [#126](https://github.com/aannapureddy/bear-io/issues/126) |
| [#131](https://github.com/aannapureddy/bear-io/issues/131) | Acts 1-5 layout | `level` | [#128](https://github.com/aannapureddy/bear-io/issues/128), [#129](https://github.com/aannapureddy/bear-io/issues/129), [#130](https://github.com/aannapureddy/bear-io/issues/130) |
| [#132](https://github.com/aannapureddy/bear-io/issues/132) | Boss: the Lockmaster | `boss` | [#131](https://github.com/aannapureddy/bear-io/issues/131) |
| [#133](https://github.com/aannapureddy/bear-io/issues/133) | Music, SFX, gags and death lines for the Locks | `audio` | [#132](https://github.com/aannapureddy/bear-io/issues/132) |
| [#134](https://github.com/aannapureddy/bear-io/issues/134) | Bot proofs and polish for Level 5 | `level` | [#133](https://github.com/aannapureddy/bear-io/issues/133) |

### M13: Bellevue

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#135](https://github.com/aannapureddy/bear-io/issues/135) | **Epic E7: Level 6, Bellevue** | `level` | - |
| [#136](https://github.com/aannapureddy/bear-io/issues/136) | Theme and art: glass, garages, lobbies | `art` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#137](https://github.com/aannapureddy/bear-io/issues/137) | Tech-bro swarms | `enemy` | [#136](https://github.com/aannapureddy/bear-io/issues/136) |
| [#138](https://github.com/aannapureddy/bear-io/issues/138) | Drones, the consultant and the standing-desk trap | `enemy` | [#136](https://github.com/aannapureddy/bear-io/issues/136) |
| [#139](https://github.com/aannapureddy/bear-io/issues/139) | Elevators and conveyor belts | `core` | [#100](https://github.com/aannapureddy/bear-io/issues/100) |
| [#140](https://github.com/aannapureddy/bear-io/issues/140) | Acts 1-5 layout | `level` | [#137](https://github.com/aannapureddy/bear-io/issues/137), [#138](https://github.com/aannapureddy/bear-io/issues/138), [#139](https://github.com/aannapureddy/bear-io/issues/139) |
| [#141](https://github.com/aannapureddy/bear-io/issues/141) | Boss: the Tech CEO | `boss` | [#140](https://github.com/aannapureddy/bear-io/issues/140) |
| [#142](https://github.com/aannapureddy/bear-io/issues/142) | Music, SFX, gags and death lines for Bellevue | `audio` | [#141](https://github.com/aannapureddy/bear-io/issues/141) |
| [#143](https://github.com/aannapureddy/bear-io/issues/143) | Bot proofs and polish for Level 6 | `level` | [#142](https://github.com/aannapureddy/bear-io/issues/142) |

### M14: Mt. Rainier

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#144](https://github.com/aannapureddy/bear-io/issues/144) | **Epic E8: Level 7, Mt. Rainier** | `level` | - |
| [#145](https://github.com/aannapureddy/bear-io/issues/145) | Theme and art: pines, meadow, ice, summit | `art` | [#89](https://github.com/aannapureddy/bear-io/issues/89) |
| [#146](https://github.com/aannapureddy/bear-io/issues/146) | Ice floors and wind gusts | `core` | [#100](https://github.com/aannapureddy/bear-io/issues/100) |
| [#147](https://github.com/aannapureddy/bear-io/issues/147) | Avalanche chase and falling rocks | `core` | [#146](https://github.com/aannapureddy/bear-io/issues/146) |
| [#148](https://github.com/aannapureddy/bear-io/issues/148) | Marmots, goats and steam vents | `enemy` | [#145](https://github.com/aannapureddy/bear-io/issues/145) |
| [#149](https://github.com/aannapureddy/bear-io/issues/149) | Acts 1-5 layout | `level` | [#147](https://github.com/aannapureddy/bear-io/issues/147), [#148](https://github.com/aannapureddy/bear-io/issues/148) |
| [#150](https://github.com/aannapureddy/bear-io/issues/150) | Final boss: the Mountain | `boss` | [#149](https://github.com/aannapureddy/bear-io/issues/149), [#93](https://github.com/aannapureddy/bear-io/issues/93) |
| [#151](https://github.com/aannapureddy/bear-io/issues/151) | Music, SFX, gags and death lines for Rainier | `audio` | [#150](https://github.com/aannapureddy/bear-io/issues/150) |
| [#152](https://github.com/aannapureddy/bear-io/issues/152) | Bot proofs and polish for Level 7 | `level` | [#151](https://github.com/aannapureddy/bear-io/issues/151) |

### M15: Extend levels 1-3

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#153](https://github.com/aannapureddy/bear-io/issues/153) | **Epic E9: Extend levels 1-3** | `level` | - |
| [#154](https://github.com/aannapureddy/bear-io/issues/154) | Level 1: two more acts | `level` | [#100](https://github.com/aannapureddy/bear-io/issues/100), [#109](https://github.com/aannapureddy/bear-io/issues/109) |
| [#155](https://github.com/aannapureddy/bear-io/issues/155) | Level 2: one or two more acts | `level` | [#100](https://github.com/aannapureddy/bear-io/issues/100), [#109](https://github.com/aannapureddy/bear-io/issues/109) |
| [#156](https://github.com/aannapureddy/bear-io/issues/156) | Level 3: one or two more acts | `level` | [#100](https://github.com/aannapureddy/bear-io/issues/100), [#109](https://github.com/aannapureddy/bear-io/issues/109) |
| [#157](https://github.com/aannapureddy/bear-io/issues/157) | Recheck medals, finds, checkpoints and timings | `level` | [#154](https://github.com/aannapureddy/bear-io/issues/154), [#155](https://github.com/aannapureddy/bear-io/issues/155), [#156](https://github.com/aannapureddy/bear-io/issues/156) |
| [#158](https://github.com/aannapureddy/bear-io/issues/158) | Gags and one-liners for the added acts | `art` | [#157](https://github.com/aannapureddy/bear-io/issues/157) |

### M16: Polish & v1.0

| # | Issue | Area | Blocked by |
|---|---|---|---|
| [#159](https://github.com/aannapureddy/bear-io/issues/159) | **Epic E10: Polish & v1.0** | `infra` | - |
| [#160](https://github.com/aannapureddy/bear-io/issues/160) | Balance pass across all seven levels | `level` | [#152](https://github.com/aannapureddy/bear-io/issues/152), [#157](https://github.com/aannapureddy/bear-io/issues/157) |
| [#161](https://github.com/aannapureddy/bear-io/issues/161) | Size and performance budgets | `infra` | [#152](https://github.com/aannapureddy/bear-io/issues/152) |
| [#162](https://github.com/aannapureddy/bear-io/issues/162) | Audio completeness and mix pass | `audio` | [#151](https://github.com/aannapureddy/bear-io/issues/151) |
| [#163](https://github.com/aannapureddy/bear-io/issues/163) | Docs: README, GDD, TUNING, ROADMAP, screenshots | `infra` | [#160](https://github.com/aannapureddy/bear-io/issues/160) |
| [#164](https://github.com/aannapureddy/bear-io/issues/164) | Release candidates and v1.0 | `infra` | [#163](https://github.com/aannapureddy/bear-io/issues/163) |

## Labels

`area:*` (core, render, audio, enemy, boss, level, art, infra, ui, input, world), `type:*` (feature, chore) and `epic` for the parent issue of a milestone.
