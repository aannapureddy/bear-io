# bear-io

A 2D Mario-style sidescroller set in **Pike Place Market, Seattle**, written in Rust and compiled to WebAssembly.
Pick **Murpin** (pink axolotl alien with a probe), **Spawn** (Sasquatch baby with a binky) or **Bear** (hipster brown bear with a coffee), stomp burping sea creatures, bonk Seattle pedestrians, and take down the Giant Burping Octopus.

**Status:** planning complete, building Milestone 1 (playable greybox). See [ROADMAP.md](ROADMAP.md).

## Play

Browser build (live after [M1 deploy issue](https://github.com/aannapureddy/bear-io/issues/3)): https://aannapureddy.github.io/bear-io/

## Controls

| Input | Action |
|---|---|
| WASD / Arrow keys | Move |
| Space | Jump (hold for height) |
| X | Character ability |

## Build locally (macOS)

Requires Rust (`rustup`) and Python 3. No Node, trunk or Homebrew packages needed.

```sh
rustup target add wasm32-unknown-unknown   # one time
make run     # native window, fastest loop
make web     # wasm build served at http://localhost:8080
make check   # fmt + clippy + test + wasm build
```

The `make` targets arrive with [issue #1](https://github.com/aannapureddy/bear-io/issues/1).

## Docs

- [GDD.md](GDD.md): game design and technical architecture
- [ROADMAP.md](ROADMAP.md): milestones and issues

## License

[MIT](LICENSE)
