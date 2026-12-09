# bear-io: Game Design Document & Technical Spec

> **Status:** locked (Phase 2 approved). Numbers are starting values to tune in playtests. Live scope and progress: [ROADMAP.md](ROADMAP.md) and GitHub Issues.

## 1. Pitch & Tone
A 2D Mario-style sidescroller set in **Pike Place Market, Seattle**. Pick one of three heroes, stomp burping sea-creatures, bonk Seattle pedestrians, and defeat a Giant Burping Octopus. Humor is **light-touch and visual-first**: rain, Gum Wall, bronze pig, seagulls stealing food, Space Needle backdrop, one-liner death/loading screens ("You got Seattle Frozen", "It's not raining, it's misting"). **No real brands** (no Starbucks etc.). Single-player; "bear-io" is a brand name only.

## 2. Core Loop & Flow
`Title ("Press Start" = unlocks browser audio) → Character Select → Level 1 (3 acts) → Boss → Results (time, beans, bonks) → Title`
- **Win:** Giant Burping Octopus defeated.
- **Lose:** hit while Small, or fall in a pit (the Puget Sound gap) → respawn at last checkpoint as Small. **Unlimited retries.** Checkpoints: mid-level flag (end of Act 2) and boss door.
- **Collectible:** coffee beans (the "coin"). Beans are score only; no lives.
- Persistence: `localStorage` for last character + best time (optional, M4).

## 3. Controls
| Input | Action |
|---|---|
| WASD / Arrows | Move (A/D/←/→), W/↑ unused, S/↓ reserved (duck, later) |
| Space | Jump (hold = higher, release = cut) |
| X | Character ability (always available, cooldown) |
| Enter / Esc | Start / pause |
| F1 (dev) | Hitbox + state overlay |

## 4. Movement Feel ("Modern-tight Mario")
Fixed **60 Hz** simulation (accumulator; render independent, since ProMotion may run 120 Hz). Units: px, 16px tiles.
- Walk speed ~100 px/s; accel ~600 px/s²; decel/friction ~500 px/s²; air control ~70% of ground.
- Gravity ~900 px/s²; full-hold jump ≈ 3.5 tiles; releasing Space while rising halves upward velocity (variable height); max fall ~300 px/s.
- **Coyote time** 6 frames (~100 ms). **Jump buffer** 6 frames.
- **Stomp** bounce ~220 px/s (holding Space ~330).
- Hitbox: Small ≈ 14×16, Big ≈ 14×24.

## 5. Characters (shared physics, unique X)
| Hero | Look | X ability (base) | Powered X (after Milk) |
|---|---|---|---|
| **Murpin** | Pink axolotl alien with a probe | **Probe Zap**: short straight beam (~5 tiles); defeats Burpins, bonks pedestrians; CD ~1.2 s | Pierces everything in line, longer |
| **Spawn** | Sasquatch baby, binky, diaper | **Binky Toss**: arcing projectile that bounces once; CD ~0.8 s | Fan of 3 bouncing binkies |
| **Bear** | Hipster brown bear with coffee | **Coffee Dash**: ~0.25 s dash (~4 tiles), damages on contact, air-dash once per landing; CD ~1.0 s | Double length, breaks fragile crates |
*Draft; powered variants are the thing to react to.* The boss is **never** hurt by X (see §8).

## 6. Power-ups (Mario-faithful)
- **Durpin (mushroom):** Small → **Big** (bigger hitbox, absorbs one hit; a hit while Big → Small).
- **Milk Bottle:** Small → Big; Big → **Powered** (powered X, visible sprite change). A hit while Powered → Big (power lost).
- **Baby Binky:** star-style **invincibility ~10 s** (flashing, speed-up music). Touching Burpins defeats them, touching pedestrians bonks them. Re-pickup refreshes the timer; doesn't stack.
- Hit while Small = death. Pickups come from `?` crates (market crates) and fixed placements.

## 7. Enemies
**Rule:** Burpins **die** when stomped. Pedestrians are **non-lethal**: stomp/X/Binky puts them in *Bonked* (stars, 0.5 s) then they shuffle offscreen (drop beans). Never gore, never realistic drug imagery.

**Burpins** (each burp has a visible wind-up + SFX tell):
- **Crab** — `Patrol → (player ≤5 tiles) Windup 0.5s → Burp (slow floating bubble, pops after ~3s) → Cooldown 2s → Patrol`
- **Octopus (small)** — `Idle on ledge/stall → Windup 0.6s (cheeks puff) → Burp (ink-glob arc) → Recover 1s → Idle`
- **Spider** — `Ceiling hang → (player below) Shake 0.4s → Drop on thread → Burp (web puff; slows player 50% for 2s) → Climb back`

**Pedestrians** (3 state machines for 4 types):
- **Junkie** (internal name; shown in game as **Sleepy**) — `Patrol (slow, ~30px/s) → Nod off (3s, harmless, walkable/standable) → Wake (0.5s jolt telegraph) → Lunge (~120px/s, 0.6s) → Patrol`
- **Tech-bro on scooter** — `Idle until on screen → Charge (~140px/s, straight) → Skid at wall → Charge back`; bonk flips the scooter away.
- **Thrower** (shared machine, 2 skins): `Idle at stand → Windup 0.5s → Throw → Cooldown 2.5s`
  - **Barista**: lobs hot latte in an arc; leaves a short puddle hazard.
  - **Fishmonger**: lobs a fish over gaps; the landed fish flops and acts as a temporary platform (~2 s).
- **Sailor** (Level 2): the thrower machine in a sailor suit, lobbing anchors.

## 8. Boss — Giant Burping Octopus ("final exam")
States: `Intro → [Idle 1s → Windup 0.8s (inflate + loud tell) → Burp → Recover 2.5s (head lowered, VULNERABLE) → Hurt (flash 1s, shake) ] ×3 → Defeated (huge burp, floats away, bean shower, results)`
- **3 hits** = defeated, only by **head stomp during Recover**. Stomping outside Recover just bounces you off. X and Binky don't hurt it.
- Burp by phase: **P1** ink-glob fan (octopus), **P2** + floating crab bubbles, **P3** + web puddles. Arena: flat floor, 2 awnings, one Durpin drop in P2.
- Boss-door checkpoint: dying in the arena restarts the fight, not the level.

## 9. Level 1 Beat Sheet (~4 min, 320×180 view = 20×11.25 tiles)
- **Act 1 (~1 min) — Teach:** flat cobbles under awnings; first jump over a crate gap (tests variable jump), first crab (stomp), first `?` crate → Durpin, coffee beans trail, first coffee-cup X prompt, Gum Wall wall-of-sprites background.
- **Act 2 (~2 min) — Escalate:** fish-stall rooftops (fishmonger platforms), octopus and spider intro, junkie + tech-bro in alleys, barista stand at a gap, Milk bottle reward, Binky for a challenge corridor → **mid-level checkpoint flag**.
- **Act 3 (~1 min) — Boss approach:** short Puget Sound pit-gap corridor (pits = instant respawn), last Durpin/Milk refill, boss door → **boss-door checkpoint** → Boss.
Level data: ASCII tile map with a legend (diffable, easy for me to author); Tiled can replace it later if needed.

## 10. Technical Architecture
**Stack:** Rust 1.89 + **macroquad** (native + WASM from one codebase, no wasm-bindgen/trunk/Node needed; pixel-perfect render target). Few deps: `macroquad`, `fastrand`; `serde`+`ron` only if needed for config.

```
bear-io/
  Cargo.toml                 # workspace
  crates/core/  (bear-core)  # NO macroquad dep: fixed-step sim, physics, tilemap collision,
                             #  player/enemy/boss state machines (enums), power-up rules,
                             #  level parser. Unit-tested headless (coyote, buffer, stomp, tiers).
  crates/game/  (bear-io)    # macroquad frontend: render target, input, audio, screens, camera
  assets/{sprites,levels,audio}
  tools/gen_audio.py         # stdlib-only: procedural chiptune WAVs (burps = pitch-swept noise)
  web/index.html + mq_js_bundle.js   # vendored, version-pinned to macroquad
  Makefile  .github/workflows/{ci,pages}.yml
  GDD.md  ROADMAP.md  README.md
```
- **Architecture:** plain structs + enum state machines (no ECS; enemy count is small); `World::step(dt, input) -> Events` is pure and deterministic, so the renderer and audio just consume events (Stomp, Burp, Bonk, PowerUp, Hurt…).
- **Rendering:** 320×180 offscreen target, `FilterMode::Nearest`, integer scale, letterboxed; camera with horizontal dead-zone; placeholder colored rects until M4.
- **Audio:** prebuilt WAVs via macroquad; browsers block audio before a click, so the title screen's "Press Start" unlocks it. Burp/coffee/binky cues generated by `tools/gen_audio.py`.
- **Mac setup (one-time):** `rustup target add wasm32-unknown-unknown` (Rust 1.89, `gh` auth, Python 3 are already present; **no brew needed**).
- **Daily loop:** `make run` (native, fastest) · `make web` (wasm build + `python3 -m http.server 8080 -d dist`) · `make test` · `make audio` · `make check` (fmt + clippy + test + wasm build).
- **CI:** GitHub Actions runs fmt, clippy, test, and the wasm build on every PR; merge to `main` deploys to GitHub Pages.

## 11. Roadmap (live version in ROADMAP.md and GitHub Issues)
Labels: `area:{core,render,audio,enemy,boss,level,art,infra}`, `type:{feature,chore}`; milestones are GitHub Milestones. Each issue has acceptance criteria and a "Blocked by #n" line.
- **M1 Playable Greybox & Controls:** #1 scaffold workspace + wasm target + Makefile + CI · render target/integer scaling · fixed-step loop · tilemap + collision · player movement with unit tests (coyote/buffer/variable jump) · camera + F1 debug · title/character-select shell + audio unlock · Pages deploy.
- **M2 Protagonists, Enemies & Power-Ups:** hit/health tiers + death/respawn · Durpin / Milk / Binky · stomp + bonk rules · crab, octopus, spider · junkie, tech-bro, thrower (barista + fishmonger) · three X abilities + powered variants · beans/score.
- **M3 Level 1 & Boss:** Level 1 layout (3 acts) · checkpoints · boss state machine, 3 phases · win/lose flow + results screen · playtest-tuning pass.
- **M4 Pixel Art, Audio & Polish:** sprite loader + animation system · art (3 heroes, enemies, tileset, parallax) · generated SFX + music loop · Seattle gags + death/loading one-liners · juice (shake, particles) · wasm size/perf · README + v0.1 release.

## 12. Decisions and Open Items
1. **Repo:** `aannapureddy/bear-io`, **public** (free GitHub Pages hosting for playtests), **MIT** license. Created from this local repo (currently one "Initial commit", clean), pushed to `main`.
2. **Junkie display name:** the internal id stays `Junkie`; the in-game name is **Sleepy** (decided at the M4 playtest).
3. **Powered X variants and all numeric values** in §4–§8 are drafts to tune at the M1/M2 playtests.
4. **Art:** hero sprites likely need your hand or an Aseprite/Pixelorama pass; I'll do code-defined sprites for simple things.

## 13. Verification (how we know each phase worked)
- **Phase 3:** `gh repo view`, `gh issue list --milestone`, and `ROADMAP.md` links resolve; Pages URL returns 200 after the first deploy.
- **M1 #1:** `make check` is green; `make run` opens a window; `make web` serves `localhost:8080` and a colored rectangle renders crisp at integer scale in the browser.
- **Movement:** `cargo test -p bear-core` covers coyote time, jump buffer, variable height, and stomp bounce.
- **Each milestone:** I pause for your playtest (browser on this Mac) before starting the next.

## 14. Levels 2 and 3 (added after v0.1.0)
The same rules, heroes and boss template, three places in Seattle. Level select is W / S on the hero screen; each level keeps its own best time.

**Level 2, the Docks (~4 acts).** Planks over cold water, fog and a different rain tint. New: **moving platforms** (barges that slide, a lift that rises; one-way, they carry you, enemies ignore them), the **seagull** (a Burpin-style flyer: screech, dive, skim, climb home) and the **anchor sailor**. Boss: **the Giant Burping Geoduck**, a shell-and-neck burper that spouts through the deck and lobs anchors; same head-stomp-in-the-slump rule, three hits.

**Level 3, Pioneer Square, above and below ground.** A tall map. The street is brick, a plaza and a totem; a hatch drops you into the buried city under it, lit only by your lantern and the odd wall lamp (a dithered darkness; the boss and projectiles glow so nothing important is unreadable). New: the **rat** (patrols, then a squeak, then a short charge you can hop; packs of three arrive one after another) and a **cistern** you fall into and climb out of. Boss: **the Rat King**, who sends trains of scurriers along the floor, stink clouds above them, and a stampede in its last phase; same rule.

**Cross-level rules.** A level's theme (`Market`, `Docks`, `Square`) picks its tiles, parallax, sky, music, death one-liners and title-screen lines, falling back to Market art for anything it lacks. Every level is proven beatable by all three heroes with no hits by the bot (`make playthrough`), and each trick a level requires has a negative proof that skipping it fails.

## 15. The full game (built after v0.2.0)
**Status: built.** Every epic below (E1-E10) is implemented except two parked items the owner has yet to confirm: wall-jump (#99) and the teaching-moments and air-control retunes (#101, #102). What follows is the plan; TUNING.md has the numbers as built (including the whole-game table).

The roadmap for turning the three-level game into a complete one. Details, dependencies and acceptance criteria live in the milestone epics (see [ROADMAP.md](ROADMAP.md), M7-M16).

**Structure.** Seven levels in the order the map unlocks them: Pike Place Market, the Docks, Pioneer Square, **Judkins Park / Beacon Hill** (five acts; instead of a boss, a plaza finale of escalating waves of Sleepies), **Ballard Locks** (water, lock gates, a salmon ladder, seals and burpins; the Lockmaster boss is a proposal), **Bellevue** (swarms of scooter tech-bros, elevators, conveyors; a generic Tech CEO boss) and **Mt. Rainier** (ice, wind, an avalanche chase; the Mountain itself, burping, ends the game). Levels 1-3 get more acts once the new moves exist. Each new level has four to five acts.

**Systems.** An overworld map of Seattle with progress saved across sessions and an ending; new moves (duck, ground-pound, an Umbrella glide, maybe wall-jump); Golden Beans, bean and time medals and badges; gamepad and touch controls so the web build works on phones and tablets.

**Rules that do not change.** No real brands, companies or people; Burpins die when stomped and pedestrians are only bonked; every attack is telegraphed; every act and boss is proven beatable by all three heroes with a bot, with negative proofs for the tricks a level requires; numbers are starting values to tune.

