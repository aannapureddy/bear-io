"""The Docks (Level 2): a foggy working waterfront at dusk.

Same drawing rules as the market (one palette per place, a bold outlined platform tile so
what you can stand on never looks like backdrop) with a different palette: fog teal,
weathered planks, rust and signal orange. Clips are named `docks.<market clip name>`; the
game falls back to the market's clip for any this file does not define.
"""
import math
import random

from .canvas import Canvas, Sheet, rgb

T = 16
INK = rgb("#16202b")

# Pier planks
PLANK = rgb("#8a6a45")
PLANK_HI = rgb("#a98657")
PLANK_LO = rgb("#6a4e32")
PLANK_DK = rgb("#443220")
NAIL = rgb("#2a1f14")
# Under the pier
PILE = rgb("#4a3a2c")
PILE_LO = rgb("#35291f")
PILE_HI = rgb("#5e4a38")
# Harbour water
HARBOR = rgb("#2f6f7c")
HARBOR_HI = rgb("#63a8b0")
HARBOR_LO = rgb("#235a66")
HARBOR_DK = rgb("#194552")
# Fog, steel, rust
FOG = rgb("#6f8892")
STEEL = rgb("#3b4a58")
STEEL_HI = rgb("#566879")
RUST = rgb("#a4532f")
ORANGE = rgb("#e5822c")


def planks(c, y0, y1, seed, base=PLANK, lo=PLANK_LO):
    """Horizontal boards with staggered butt joints and the odd nail."""
    rnd = random.Random(seed)
    y = y0
    row = 0
    while y < y1:
        h = min(5, y1 - y)
        c.rect(0, y, T, h, base)
        c.hline(0, y + h - 1, T, lo)
        joint = rnd.randint(3, 12)
        c.vline(joint, y, h - 1, lo)
        for nx in (joint + 2, joint - 3):
            if 0 <= nx < T and rnd.random() < 0.6:
                c.px(nx, y + 1, NAIL)
        if rnd.random() < 0.5:
            gx = rnd.randint(0, T - 4)
            c.hline(gx, y + 2, 3, PLANK_DK)  # a wood-grain streak
        y += h
        row += 1


def tile_solid_top(seed):
    c = Canvas(T, T)
    planks(c, 0, T, seed)
    c.hline(0, 0, T, PLANK_HI)
    c.hline(0, 1, T, PLANK)
    return c


def tile_solid_mid(seed):
    """Below the deck: dark boards and the stumps of pilings."""
    c = Canvas(T, T)
    planks(c, 0, T, seed + 50, base=PILE, lo=PILE_LO)
    c.vline(4 + seed * 7, 0, T, PILE_HI)
    c.vline(5 + seed * 7, 0, T, PILE_LO)
    return c


def tile_gangway(variant):
    """A one-way platform: a bright, outlined gangway plank with rope slung beneath it, so it
    reads against the dusky pilings and crates painted on the backdrop."""
    c = Canvas(T, T)
    rope = rgb("#d9c08a")
    rope_lo = rgb("#a58b55")
    top = rgb("#f0cf8a")
    body = rgb("#c9964f")
    body_lo = rgb("#8d6330")
    c.rect(0, 1, T, 4, body)
    c.hline(0, 1, T, top)
    c.hline(0, 4, T, body_lo)
    for x in range(2 + variant * 2, T, 8):
        c.vline(x, 1, 4, body_lo)  # board joints
        c.px(x - 1, 2, NAIL)
    c.hline(0, 0, T, INK)
    c.hline(0, 5, T, INK)
    # Rope loops swagged under the plank, joined across tiles.
    for x in range(T):
        sag = [0, 1, 2, 2, 1, 0, 0, 0][(x + variant * 4) % 8]
        c.px(x, 6 + sag, rope if x % 2 == 0 else rope_lo)
    shadow = rgb("#0c141c", 110)
    for x in range(T):
        c.px(x, 9, shadow)
    return c


def tile_water_top(frame):
    c = Canvas(T, T)
    c.rect(0, 2, T, T - 2, HARBOR)
    c.rect(0, 9, T, T - 9, HARBOR_LO)
    for x in range(T):
        wave = [0, 1, 1, 0][(x + frame * 2) % 4]
        c.px(x, 1 + wave, HARBOR_HI)
        c.px(x, 2 + wave, HARBOR_HI if (x + frame) % 3 == 0 else HARBOR)
    # Oily sheen and a bit of flotsam.
    for k in range(3):
        c.px((k * 6 + frame * 3) % T, 5 + k % 2, HARBOR_HI)
    c.px((frame * 5 + 3) % T, 11, rgb("#8a6a45"))
    return c


def tile_water_deep(seed):
    c = Canvas(T, T)
    c.rect(0, 0, T, T, HARBOR_LO)
    rnd = random.Random(seed + 9)
    c.rect(0, 8, T, 8, HARBOR_DK)
    for _ in range(4):
        c.px(rnd.randint(0, 15), rnd.randint(0, 14), HARBOR)
    return c


def mover_barge():
    """A three-tile-wide barge deck, 48x8: planks on top, a rust hull and rope fenders."""
    c = Canvas(3 * T, 8)
    c.rect(0, 0, 3 * T, 8, RUST)
    c.rect(0, 0, 3 * T, 3, PLANK)
    c.hline(0, 0, 3 * T, rgb("#f0cf8a"))
    for x in range(0, 3 * T, 8):
        c.vline(x, 0, 3, PLANK_LO)
    c.hline(0, 3, 3 * T, PLANK_DK)
    c.hline(0, 7, 3 * T, rgb("#5c2a16"))
    for x in (3, 20, 37):
        c.rect(x, 4, 6, 3, rgb("#c8b68a"))  # a coil of rope fender
        c.hline(x, 5, 6, rgb("#8c7a52"))
    for x in range(3 * T):
        c.px(x, 0, rgb("#f0cf8a") if x % 7 else rgb("#ffe6a8"))
    return c


# ------------------------------------------------------------ backgrounds
def far_layer():
    """Fog, the skyline, the Great Wheel and a ferry. 640x128, tiles horizontally."""
    w, h = 640, 128
    c = Canvas(w, h)
    bands = [rgb("#1f2c38"), rgb("#26394a"), rgb("#2f4658"), rgb("#3c5666"), rgb("#4d6876")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(31)
    # Low cloud.
    for _ in range(12):
        cx, cy = rnd.randint(0, w), rnd.randint(6, 44)
        for dx in range(-26, 27):
            hh = max(0, 5 - abs(dx) // 6)
            c.rect(cx + dx, cy - hh // 2, 1, hh, rgb("#2b3d4d"))
    base = h - 16
    # The skyline, softened by distance.
    x = 0
    while x < w:
        bw = rnd.randint(10, 20)
        bh = rnd.randint(14, 44)
        c.rect(x, base - bh + 12, bw, bh + 6, rgb("#2a3b4b"))
        for wy in range(base - bh + 16, base + 8, 6):
            for wx in range(x + 2, x + bw - 2, 5):
                if rnd.random() < 0.28:
                    c.px(wx, wy, rgb("#e8c878"))
        x += bw + rnd.randint(0, 3)
    # The Great Wheel: a big lit ring on a pier.
    wx, wy, r = 150, 56, 30
    ring = rgb("#8fb0bf")
    for deg in range(0, 360, 3):
        a = math.radians(deg)
        c.px(wx + r * math.cos(a), wy + r * math.sin(a), ring)
        c.px(wx + (r - 1) * math.cos(a), wy + (r - 1) * math.sin(a), rgb("#6d8ea0"))
    for deg in range(0, 360, 30):
        a = math.radians(deg)
        for k in range(0, r, 2):
            c.px(wx + k * math.cos(a), wy + k * math.sin(a), rgb("#6d8ea0"))
        c.rect(wx + r * math.cos(a) - 1, wy + r * math.sin(a) - 1, 3, 3, rgb("#f3d37a") if (deg // 30) % 2 else rgb("#e57a5a"))
    c.rect(wx - 2, wy, 4, base - wy + 4, rgb("#51697a"))
    c.rect(wx - 18, base + 2, 36, 8, rgb("#33475a"))
    # A ferry slipping past, windows lit.
    fx = 420
    c.rect(fx, base - 6, 92, 14, rgb("#1d2a37"))
    c.rect(fx + 10, base - 16, 64, 11, rgb("#26394a"))
    c.rect(fx + 24, base - 25, 28, 10, rgb("#2d4356"))
    c.rect(fx + 36, base - 33, 4, 8, rgb("#2d4356"))
    c.rect(fx + 34, base - 36, 8, 3, rgb("#cf6a3a"))  # funnel
    for k in range(10):
        c.rect(fx + 12 + k * 6, base - 12, 3, 3, rgb("#f3d37a"))
    for k in range(4):
        c.rect(fx + 27 + k * 6, base - 21, 3, 3, rgb("#f3d37a"))
    # The water line.
    c.rect(0, h - 16, w, 16, rgb("#21404f"))
    for x in range(0, w, 6):
        c.px(x + (x // 6) % 3, h - 14 + (x // 6) % 3 * 3, rgb("#4f7d8b"))
    return c


def mid_layer():
    """Warehouses, container stacks, a gantry crane and pilings. 480x112, tiles horizontally."""
    w, h = 480, 112
    c = Canvas(w, h)
    rnd = random.Random(77)
    wall = rgb("#2b3a47")
    wall_lo = rgb("#212d38")
    x = 0
    while x < w:
        bw = rnd.choice((56, 68, 84))
        bh = rnd.randint(40, 70)
        top = h - bh
        c.rect(x, top, bw, bh, wall)
        c.rect(x, top, bw, 3, rgb("#3a4c5b"))
        for rx in range(x + 2, x + bw - 1, 6):  # corrugated siding
            c.vline(rx, top + 3, bh - 3, wall_lo)
        c.vline(x + bw - 1, top, bh, wall_lo)
        for wx in range(x + 8, x + bw - 10, 16):
            lit = rnd.random() < 0.5
            c.rect(wx, top + 10, 8, 6, rgb("#e8c878") if lit else rgb("#18222c"))
        x += bw + rnd.randint(2, 8)
    # Container stacks in muted rust, teal and mustard (dusky: nothing bright enough to be
    # mistaken for a platform).
    cols = [rgb("#6f3c2b"), rgb("#2c5560"), rgb("#7a6128"), rgb("#4a3f5c")]
    cx = 12
    while cx < w - 48:
        stack = rnd.randint(1, 3)
        for s in range(stack):
            col = rnd.choice(cols)
            y = h - 22 - s * 11
            c.rect(cx, y, 40, 10, col)
            c.hline(cx, y, 40, rgb("#1a2530"))
            for rx in range(cx + 3, cx + 38, 4):
                c.vline(rx, y + 1, 8, rgb("#15202a"))
        cx += 40 + rnd.randint(30, 70)
    # A gantry crane.
    gx = 300
    c.rect(gx, 14, 4, h - 14, STEEL)
    c.rect(gx + 56, 14, 4, h - 14, STEEL)
    c.rect(gx - 20, 12, 112, 5, STEEL_HI)
    c.rect(gx - 20, 17, 112, 1, STEEL)
    c.vline(gx + 40, 17, 28, rgb("#2a2f36"))
    c.rect(gx + 36, 45, 9, 5, ORANGE)
    # Lamps with a glow, and pilings along the quay.
    for lx in (96, 232, 404):
        c.vline(lx, h - 52, 36, STEEL)
        c.rect(lx - 3, h - 55, 7, 4, rgb("#f3d37a"))
        for r, col in ((7, rgb("#4a5a5a")), (11, rgb("#33434a"))):
            for deg in range(0, 360, 20):
                a = math.radians(deg)
                c.px(lx + r * math.cos(a), h - 53 + r * math.sin(a), col)
    for px in range(5, w, 24):
        c.rect(px, h - 16, 4, 16, PILE)
        c.rect(px, h - 16, 4, 2, PILE_HI)
    return c


def sheets():
    s = Sheet("docks_tiles", T, T)
    s.add("docks.tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("docks.tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("docks.tile.awning", [tile_gangway(0), tile_gangway(1)], 1, True)
    s.add("docks.tile.water_top", [tile_water_top(f) for f in range(4)], 4, True)
    s.add("docks.tile.water_deep", [tile_water_deep(i) for i in range(2)], 1, True)
    barge = Sheet("docks_barge", 3 * T, 8)
    barge.add("docks.tile.mover", [mover_barge()], 1, True)
    far = Sheet("docks_far", 640, 128)
    far.add("docks.bg.far", [far_layer()], 1, True)
    mid = Sheet("docks_mid", 480, 112)
    mid.add("docks.bg.mid", [mid_layer()], 1, True)
    return [s, barge, far, mid]
