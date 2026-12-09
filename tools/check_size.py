#!/usr/bin/env python3
"""Fail if the shipped wasm or its embedded audio outgrows the caps set on purpose in
TUNING.md ("Size, memory and speed"). Run by `make dist`; raise a cap only with a reason."""
import os, re, struct, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
WASM_CAP = 6_000_000      # bytes: the dist/bear-io.wasm that Pages serves
AUDIO_CAP = 4_700_000     # bytes: assets/audio (mirrors AUDIO_BUDGET in crates/core/src/sound.rs)
SPRITE_MEMORY_CAP = 8_000_000  # bytes: decoded RGBA of every sprite sheet (what the GPU holds)


def audio_bytes():
    d = os.path.join(ROOT, "assets", "audio")
    return sum(os.path.getsize(os.path.join(d, f)) for f in os.listdir(d) if f.endswith(".wav"))


def sprite_memory():
    d = os.path.join(ROOT, "assets", "sprites")
    total = 0
    for f in os.listdir(d):
        if f.endswith(".png"):
            with open(os.path.join(d, f), "rb") as fh:
                head = fh.read(24)
            w, h = struct.unpack(">II", head[16:24])
            total += w * h * 4
    return total


def main():
    problems = []
    audio = audio_bytes()
    src = open(os.path.join(ROOT, "crates", "core", "src", "sound.rs")).read()
    budget = int(re.search(r"AUDIO_BUDGET: u64 = ([0-9_]+)", src).group(1).replace("_", ""))
    if budget != AUDIO_CAP:
        problems.append(f"AUDIO_BUDGET ({budget}) and AUDIO_CAP ({AUDIO_CAP}) must agree")
    if audio > AUDIO_CAP:
        problems.append(f"audio is {audio} bytes, over its cap of {AUDIO_CAP}")
    sprites = sprite_memory()
    if sprites > SPRITE_MEMORY_CAP:
        problems.append(f"decoded sprites are {sprites} bytes, over {SPRITE_MEMORY_CAP}")
    wasm = os.path.join(ROOT, "dist", "bear-io.wasm")
    size = os.path.getsize(wasm) if os.path.exists(wasm) else None
    if size is not None and size > WASM_CAP:
        problems.append(f"dist/bear-io.wasm is {size} bytes, over its cap of {WASM_CAP}")
    print(f"audio {audio / 1e6:.2f} MB / {AUDIO_CAP / 1e6:.1f}, sprites decoded {sprites / 1e6:.2f} MB / "
          f"{SPRITE_MEMORY_CAP / 1e6:.1f}, wasm " + (f"{size / 1e6:.2f} MB / {WASM_CAP / 1e6:.1f}" if size else "not built"))
    for p in problems:
        print("SIZE BUDGET:", p, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
