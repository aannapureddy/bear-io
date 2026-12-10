# bear-io

A 2D Mario-style sidescroller set in **Seattle**, written in Rust and compiled to WebAssembly.
Pick **Murpin** (pink axolotl alien with a probe), **Spawn** (Sasquatch baby with a binky) or **Bear** (hipster brown bear with a coffee), stomp burping creatures, bonk Seattle pedestrians, and work your way through seven levels from the waterfront to the summit: **Pike Place Market** (the Giant Burping Octopus), **the Docks** (the Giant Burping Geoduck), **Pioneer Square**, above and below ground (the Rat King), **Beacon Hill** (a plaza finale of escalating waves of Sleepies), **Ballard Locks** (the Lockmaster), **Bellevue** (the Tech CEO) and finally **Mt. Rainier**, where the Mountain itself burps at you.

![Act 2: the fish stalls, a fishmonger mid-throw, and a gull making off with lunch](docs/screenshots/act2-fish-stalls.png)

**Status:** the full game is built (seven levels, an ending, a map and saved progress, medals, new moves, gamepad and touch) and awaiting the owner's playtest before a v1.0 tag; the last tagged release is v0.2.0. See [docs/RELEASE_NOTES_v1.0.0.md](docs/RELEASE_NOTES_v1.0.0.md) (a draft), [ROADMAP.md](ROADMAP.md) and [TUNING.md](TUNING.md).

## Play

Browser build (auto-deployed from `main`): https://aannapureddy.github.io/bear-io/

## Controls

| Input | Action |
|---|---|
| A / D or Left / Right | Move (and choose a hero on the select screen) |
| Q / E or Tab | On the map and the results screen: swap to the previous / next hero (the three are one family; switch freely between levels) |
| N (twice) | On the title screen, once you have progress: erase it and start a new game |
| W / S or arrows | On the map: walk the path to the previous or next level (a level opens when the one before it is cleared) |
| S or Down | Duck (a lower hitbox that slips under one-tile gaps; you stay low until there is room to stand). Space while ducking stands up and jumps |
| S + Space (in the air) | Ground-pound: drop fast, stomp what is below, smash fragile crates under you, and stun small things standing beside the landing |
| Space | Jump (hold for height). With an Umbrella, hold Space while falling to float down slowly (a hit costs the Umbrella first) |
| X | Your hero's ability: Murpin zaps, Spawn tosses a binky, Bear dashes. The meter in the top-left corner fills as the cooldown ends |
| Enter or click | Start / confirm |
| B | On the map: watch the bot play the highlighted level as your hero (hold F to fast-forward, Esc to pause). It never counts toward your best time |
| Esc | Pause / resume, or back |
| V / T (paused) | Accessibility, remembered in the save: V reduces flashing (no blinking, steady cues, no screen shake), T makes touch buttons bigger. On a pad: LB / RB while paused; on touch: FLASH / BIG |
| Touch | On a phone or tablet the on-screen buttons appear on the first touch: < > move, v duck (with JUMP in the air: pound), JUMP, X ability, II pause (top centre); menus get a button strip (OK, BACK, SWAP, BOT, AGAIN). Desktop trial: `BEARIO_TOUCH=1 make run` (the mouse acts as a finger) |
| Gamepad | Left stick or d-pad move and duck; A jump (A + down in the air pounds); X the hero's ability; Y watch the bot (on the map); LB / RB swap hero; Start pause / confirm; B back; Select replay. Works natively and in the browser (standard-mapping pads) |
| Backspace | Quit to title (from the pause screen) |
| M | Sound on / off |
| - and = | Volume down / up |
| E | Effects on / off (particles, hit-stop, boss screen shake) for anyone who finds them tiring |
| R | Toggle the rain |
| F1 or ` | Debug overlay (hitbox, state, FPS); then F2 = take a hit, F3 = cycle tier, F4 = warp ahead (each checkpoint, then the boss door), F5 = open every level on the map (or `BEARIO_UNLOCK=1` natively), F6 = jump to the ending, F7 = give yourself an Umbrella |

## What is in it

- Three heroes with their own X ability, each with a stronger version after a Milk Bottle; Durpin, Milk, Baby Binky and Umbrella power-ups; you can switch heroes freely between levels. New moves: duck, ground-pound and an Umbrella glide.
- Dozens of locals to stomp, dodge or bonk (crabs, octopi, spiders, Sleepies in several flavours, tech-bros on scooters in swarms, baristas, consultants who throw slides, fishmongers, gulls and crows, delivery drones, anchor-lobbing sailors, rats, seals, pufferfish, marmots, mountain goats and steam vents), every attack telegraphed, plus **five bosses** with three phases each that only a head stomp during their slump can hurt, a wave finale, and the Mountain.
- Seven levels with their own art, music and tricks: the market's awnings, fish gap, Gum Wall alley and rooftops; the Docks' barges, lift, container yard and ferry deck; Pioneer Square's brick street, the buried city lit only by your lantern, the cellar, the clock tower and the cistern; Beacon Hill's light rail; the Locks' rising water, gates and salmon ladder; Bellevue's glass bridge, elevators and conveyors; and Mt. Rainier's ice, wind, avalanche run and falling rocks.
- A map of Seattle with your progress, bean and time medals, hidden Golden Beans (two or three per level), a Watch-the-bot option for every level, an ending and credits.
- Checkpoints, a results screen and a remembered best time per level (kept in your browser, or `~/.bear-io/save.txt` natively).
- All pixel art and chiptune sound is generated by code in `tools/`, so every asset is a reviewable diff and the whole game ships as one 5 MB file (caps enforced by `make dist`; see TUNING.md).

| | |
|---|---|
| ![The map](docs/screenshots/world-map.png) | ![Act 1](docs/screenshots/act1-market.png) |
| ![The boss arena](docs/screenshots/boss-arena.png) | ![Results](docs/screenshots/results.png) |
| ![The Docks](docs/screenshots/docks-act2.png) | ![The Geoduck's arena](docs/screenshots/docks-boss.png) |
| ![Pioneer Square, street](docs/screenshots/square-street.png) | ![Pioneer Square, underground](docs/screenshots/square-underground.png) |
| ![The Rat King sends its scurriers](docs/screenshots/rat-king-scurriers.png) | ![The Rat King winds up](docs/screenshots/rat-king-windup.png) |
| ![Beacon Hill, riding the light rail](docs/screenshots/beacon-hill-light-rail.png) | ![Ballard Locks, up the fish ladder on a salmon](docs/screenshots/locks-fish-ladder.png) |
| ![Bellevue, the parking garage](docs/screenshots/bellevue-garage.png) | ![Mt. Rainier, the trail](docs/screenshots/rainier-trail.png) |
| ![The Mountain, burping](docs/screenshots/rainier-mountain.png) | ![The ending](docs/screenshots/ending.png) |

(The newest pictures come straight from the game: `make smoke` plays every level's bot run in a real window and saves them.)

## Build locally (macOS)

Requires Rust (`rustup`) and Python 3. No Node, trunk or Homebrew packages needed.

```sh
rustup target add wasm32-unknown-unknown   # one time
make run     # native window, fastest loop
make web     # wasm build served at http://localhost:8080
make check   # fmt + clippy + test + wasm build
make sprites # regenerate assets/sprites from tools/spritelib (stdlib Python)
make audio   # regenerate assets/audio from tools/gen_audio.py (stdlib Python)
make demos # re-record the bot's runs that "Watch the bot" plays (needed after a level or physics change)
make playthrough # slow proofs: bots beat every act of every level, every boss and the wave finale, and the required tricks (fish gap, barges, lift, hatch, cistern, duck, ground-pound, umbrella, tower) are needed
make smoke # plays every level's bot run in the real game (windows open), saves pictures to target/smoke and fails on any crash
```

## Docs

- [GDD.md](GDD.md): game design and technical architecture
- [ROADMAP.md](ROADMAP.md): milestones and issues
- [TUNING.md](TUNING.md): every number worth changing, and how to re-prove the levels
- [docs/RELEASE_NOTES_v1.0.0.md](docs/RELEASE_NOTES_v1.0.0.md): what is new in the full game (a draft until the tag)
- [docs/RELEASE_NOTES_v0.2.0.md](docs/RELEASE_NOTES_v0.2.0.md): what was new in v0.2.0
- `python3 tools/level_stats.py`: the whole-game balance table

## License

[MIT](LICENSE)
