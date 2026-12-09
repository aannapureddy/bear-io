# bear-io v1.0.0 (draft: not tagged until the owner's playtest)

**Play it:** https://aannapureddy.github.io/bear-io/

The full game: seven levels from the Market to the summit, a map of Seattle, an ending, and a pile of new things to do with your hands.

## New

- **Four new levels.** **Beacon Hill** (light-rail rides and a plaza finale of escalating waves of Sleepies), **Ballard Locks** (rising water, lock gates, a salmon ladder, seals, pufferfish and **the Lockmaster**), **Bellevue** (scooter swarms, drones, consultants who throw slides, elevators, conveyors, a glass bridge and **the Tech CEO**) and **Mt. Rainier** (ice, wind, an avalanche run, falling rocks, marmots, goats, steam vents and **the Mountain itself, burping**, which ends the game).
- **Levels 1 to 3 are longer.** The Market gains the Gum Wall alley (a duck-under) and a rooftop run (glide with the Umbrella); the Docks a container yard (ground-pound through a hatch) and a ferry deck (two wide pits); Pioneer Square a cellar loop and a clock tower to climb.
- **New moves.** Duck (S), ground-pound (S and Space in the air) and an Umbrella to glide on (hold Space while falling).
- **A map of Seattle** with your progress saved, an unlock chain, an ending and credits; **switch heroes freely between levels**.
- **Medals and finds.** Bean and time medals for every level (par comes from the bot's own run) and two or three hidden **Golden Beans** per level behind cracked walls.
- **Watch the bot** solve any level (B on the map; hold F to fast-forward).
- **Gamepad and touch.** Controller support natively and in the browser, on-screen touch controls on phones and tablets, and accessibility options (reduced flashing, bigger touch buttons).
- **Sound.** Three tunes for every level (the level, its fast Binky mix and its boss), levelled to one loudness, with jokes of their own for every level.

## Under the hood

- Every act of every level, every boss and the wave finale is proven beatable with no hits by all three heroes (64 slow proofs, `make playthrough`), with negative proofs for each trick a level needs (the fish, barges, lift, hatch, cistern, duck, pound, umbrella, tower, ladder and glass bridge).
- Budgets are enforced: the wasm is about 5.2 MB (cap 6 MB), the audio 4.1 MB (cap 4.7 MB), the decoded sprites 7 MB (cap 8 MB); the simulation costs about a microsecond per step.
- Whole-game balance table: `python3 tools/level_stats.py` (also in TUNING.md).

## Please look at in the playtest

- **Boss and finale design** for the Lockmaster (the giant burping sea lion) and the Tech CEO were my proposals; say if you want different ones.
- **Wall-jump (#99)**, the teaching moments (#101) and the jump/air-control retune (#102) are parked for your call.
- **Length:** levels 4-7 are about 300 columns and a minute of bot time, against 500 and 90 seconds for levels 1-3, and carry fewer beans per column.
- **Frame rate** on a phone in the Square's hall (the darkness layer) and the Locks (the water): the simulation is cheap, the renderers are not profiled.
- **A browser crash was found late:** the web build panicked on its first frame once the Locks added enemy kinds (a fixed-size table in the sprite loader). It was caught only because I loaded the wasm in a browser pane to take screenshots, which means the bots and unit tests could not see it; it is fixed (the tables are sized by their lists and a test builds them from the real manifest), but it is a reason to expect more such things in code that only runs in a real window.
- Nothing past the title screen was seen in a browser or on a real gamepad or phone by me or by anyone yet: the bots, unit tests and CI are the evidence so far. The README screenshots are still the v0.2 ones (none were taken of the new levels; the browser pane I had was hidden, so the canvas would not paint).
