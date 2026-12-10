# bear-io v1.0.0

**Play it:** https://aannapureddy.github.io/bear-io/

The full game: seven levels from the Market to the summit, a map of Seattle, an ending, and a pile of new things to do with your hands.

## New since v0.2.0

- **Four new levels.** **Beacon Hill** (light-rail rides and a plaza finale of escalating waves of Sleepies), **Ballard Locks** (rising water, lock gates, a salmon ladder, seals, pufferfish and **the Lockmaster**), **Bellevue** (scooter swarms, drones, consultants who throw slides, elevators, conveyors, a glass bridge and **the Tech CEO**) and **Mt. Rainier** (ice, wind, an avalanche run, falling rocks, marmots, goats, steam vents and **the Mountain itself, burping**, which ends the game).
- **Levels 1 to 3 are longer.** The Market gains the Gum Wall alley (a duck-under) and a rooftop run (glide with the Umbrella); the Docks a container yard (ground-pound through a hatch) and a ferry deck (two wide pits); Pioneer Square a cellar loop and a clock tower to climb.
- **New moves,** each taught by a keycap sign just before the level first needs it: duck (S), ground-pound (S and Space in the air) and an Umbrella to glide on (hold Space while falling).
- **A map of Seattle** with your progress saved, an unlock chain, an ending and credits; **switch heroes freely between levels**.
- **Medals and finds.** Bean and time medals for every level (par comes from the bot's own run) and two or three hidden **Golden Beans** per level, in cracked-wall huts that every hero can open (stand on the cracked block, jump, ground-pound; Bear can also dash through).
- **Watch the bot** solve any level (B on the map; hold F to fast-forward).
- **Gamepad and touch.** Controller support natively and in the browser, on-screen touch controls on phones and tablets, and accessibility options (reduced flashing, bigger touch buttons).
- **Sound.** Three tunes for every level (the level, its fast Binky mix and its boss), levelled to one loudness, with jokes of their own for every level.

## How it was checked

- Every act of every level, every boss and the wave finale is proven beatable with no hits by all three heroes, and every bean and Golden Bean is proven reachable by all three heroes with no Durpin, Milk or Binky (the Umbrella is kept in the three levels built around it). 72 slow proofs, `make playthrough`, plus a negative proof for each trick a level needs.
- `make smoke` plays every level's recorded bot run (and the menus) in the real game window and saves pictures: 22 runs, all clean. It exists because a start-up crash (a fixed-size table in the sprite loader that the new enemy kinds overflowed) got past all the unit tests; the tables are now sized by their lists and a test builds them from the real manifest.
- Budgets are enforced by `make dist`: wasm about 5.2 MB (cap 6 MB), audio 4.1 MB (cap 4.7 MB), decoded sprites 7 MB (cap 8 MB); the simulation costs about a microsecond per step.
- Whole-game balance table: `python3 tools/level_stats.py` (also in TUNING.md).

## Known gaps, said plainly

- **Never played by a person yet.** The bots, tests, CI and the smoke run are the evidence; nobody has played it on a real gamepad or phone, or timed the frame rate on a phone in the Square's dark hall or the Locks' water.
- **Levels 4 to 7 are shorter** (about 300 columns and a minute of bot time, against 500 and 90 seconds for levels 1 to 3, and fewer beans per column).
- **Left out on purpose:** wall-jump, and a retune of the jump and air control (some players found it a little tight). Both change every proof, recording and medal par, and the retune needs a person's hands.
- The Lockmaster (sea lion) and the Tech CEO were my proposals for those bosses.
- Big heroes cannot squeeze into a Golden Bean nook; take a hit first.
