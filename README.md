# bear-io

A 2D Mario-style sidescroller set in **Pike Place Market, Seattle**, written in Rust and compiled to WebAssembly.
Pick **Murpin** (pink axolotl alien with a probe), **Spawn** (Sasquatch baby with a binky) or **Bear** (hipster brown bear with a coffee), stomp burping sea creatures, bonk Seattle pedestrians, and take down the Giant Burping Octopus.

**Status:** Milestone 3 (all of Level 1: three acts, checkpoints, the Giant Burping Octopus boss, win/lose flow and results screen; still greybox) is feature-complete and awaiting playtest feedback. See [ROADMAP.md](ROADMAP.md) and [TUNING.md](TUNING.md).

## Play

Browser build (auto-deployed from `main`): https://aannapureddy.github.io/bear-io/

## Controls

| Input | Action |
|---|---|
| A / D or Left / Right | Move (and choose a hero on the select screen) |
| Space | Jump (hold for height) |
| X | Your hero's ability: Murpin zaps, Spawn tosses a binky, Bear dashes. The meter in the top-left corner fills as the cooldown ends |
| Enter or click | Start / confirm |
| Esc | Pause / resume, or back |
| Backspace | Quit to title (from the pause screen) |
| R | Toggle the rain |
| F1 or ` | Debug overlay (hitbox, state, FPS); then F2 = take a hit, F3 = cycle tier, F4 = warp ahead (Act 2, Act 3, boss door) |

## Build locally (macOS)

Requires Rust (`rustup`) and Python 3. No Node, trunk or Homebrew packages needed.

```sh
rustup target add wasm32-unknown-unknown   # one time
make run     # native window, fastest loop
make web     # wasm build served at http://localhost:8080
make check   # fmt + clippy + test + wasm build
```

## Docs

- [GDD.md](GDD.md): game design and technical architecture
- [ROADMAP.md](ROADMAP.md): milestones and issues

## License

[MIT](LICENSE)
