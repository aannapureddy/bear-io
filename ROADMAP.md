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

## Labels

`area:*` (core, render, audio, enemy, boss, level, art, infra) and `type:*` (feature, chore).
