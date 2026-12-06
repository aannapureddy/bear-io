# web/

- `index.html`: page shell; loads `bear-io.wasm` through macroquad's JS glue.
- `mq_js_bundle.js`: **vendored** macroquad/miniquad JS glue (GL shims + plugins).

## About mq_js_bundle.js

- Source: `js/mq_js_bundle.js` at macroquad commit `fbc3f907f250887ef3d4f3315449d5507e10dac5` (the latest at the time; the file hasn't changed since).
- Why not the file from the v0.4.14 tag: that bundle predates the framebuffer GL calls (`glCheckFramebufferStatus`, `glBlitFramebuffer`, ...) that miniquad 0.4.8 needs for render targets, so our 320x180 pixel view panics in the browser.
- **One local patch:** the `quad_net` plugin assigns an undeclared global (`register_plugin=function...`) inside a `"use strict"` file, which throws `ReferenceError`. We declare it first: `var register_plugin;register_plugin=function...`.
- When upgrading macroquad, re-vendor the bundle, re-apply the patch if still needed, and verify in a browser (CI cannot see JS/GL runtime errors).
