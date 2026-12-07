"""Tileset and parallax backgrounds for Pike Place Market at dusk.

One palette throughout (rain-blue sky, violet cobbles, red/cream awnings, warm wood,
Puget Sound blue) so tiles, markers and parallax read as one place.
"""
import random

from .canvas import Canvas, Sheet, rgb

T = 16
SKY_TOP = rgb("#1a243d")  # matches the clear colour in render.rs

# Cobbles
COB_BASE = rgb("#5b5466")
COB_HI = rgb("#7a7389")
COB_MID = rgb("#6a6378")
COB_LO = rgb("#46404f")
MORTAR = rgb("#37323f")
# Awning
RED = rgb("#d9534f")
RED_LO = rgb("#a83a37")
CREAM = rgb("#f2e7d5")
CREAM_LO = rgb("#cdbfa6")
# Wood
WOOD = rgb("#c8962e")
WOOD_HI = rgb("#e8b84a")
WOOD_LO = rgb("#8a6420")
WOOD_DK = rgb("#5a3f12")
USED = rgb("#6b5233")
USED_LO = rgb("#4a3721")
# Water
SEA = rgb("#1f5fb0")
SEA_HI = rgb("#4a8fe0")
SEA_LO = rgb("#164a8c")
SEA_DK = rgb("#103a70")


def cobbles(c, y0, y1, seed, base=COB_BASE, lo=COB_LO):
    """Fill rows y0..y1 (exclusive) with a cobblestone pattern."""
    rnd = random.Random(seed)
    c.rect(0, y0, T, y1 - y0, MORTAR)
    y = y0
    row = 0
    while y < y1:
        h = min(5 if row % 2 == 0 else 6, y1 - y)
        x = -rnd.randint(0, 3) if row % 2 else 0
        while x < T:
            w = rnd.choice((5, 6, 7))
            sx0, sx1 = max(x + 1, 0), min(x + w, T)
            if sx1 > sx0 and h > 1:
                c.rect(sx0, y, sx1 - sx0, h - 1, base)
                c.hline(sx0, y + h - 2, sx1 - sx0, lo)
                c.px(sx0, y, COB_MID)
            x += w
        y += h
        row += 1


def tile_solid_top(seed):
    c = Canvas(T, T)
    cobbles(c, 0, T, seed)
    c.hline(0, 0, T, COB_HI)
    c.hline(0, 1, T, COB_MID)
    return c


def tile_solid_mid(seed):
    c = Canvas(T, T)
    cobbles(c, 0, T, seed + 100, base=rgb("#4d4759"), lo=rgb("#3d3848"))
    return c


def tile_awning(first_red):
    """A one-way platform: bold, bright and outlined, so it reads against the muted
    awnings painted on the backdrop (which are dusky and have no outline)."""
    ink = rgb("#1b1426")
    bright_red = rgb("#ec4a3f")
    red_shade = rgb("#b32f2a")
    white = rgb("#ffffff")
    white_shade = rgb("#d9d2c4")
    c = Canvas(T, T)
    for x in range(T):
        red = ((x // 4) % 2 == 0) == first_red
        main, lo = (bright_red, red_shade) if red else (white, white_shade)
        c.rect(x, 1, 1, 4, main)      # the canopy
        c.px(x, 4, lo)                # shaded lower edge
        # Scalloped valance hanging below it.
        if x % 4 in (1, 2):
            c.px(x, 5, main)
            c.px(x, 6, lo)
    # Ink outline along the top and around the scallops (no side edges: tiles join up).
    c.hline(0, 0, T, ink)
    for x in range(T):
        c.px(x, 7 if x % 4 in (1, 2) else 5, ink)
    # A light line along the top edge: the surface you stand on.
    c.hline(1, 1, T - 2, rgb("#fff4d6"))
    # A soft shadow under the platform, so it floats in front of the wall.
    shadow = rgb("#120d1c", 110)
    for x in range(T):
        c.px(x, 8 if x % 4 in (1, 2) else 6, shadow)
    return c


def tile_water_top(frame):
    c = Canvas(T, T)
    c.rect(0, 2, T, T - 2, SEA)
    c.rect(0, 9, T, T - 9, SEA_LO)
    for x in range(T):
        wave = [0, 1, 1, 0][(x + frame * 2) % 4]
        c.px(x, 1 + wave, SEA_HI)
        c.px(x, 2 + wave, SEA_HI if (x + frame) % 3 == 0 else SEA)
    for k in range(3):
        c.px((k * 6 + frame * 3) % T, 5 + k % 2, SEA_HI)
    return c


def tile_water_deep(seed):
    c = Canvas(T, T)
    c.rect(0, 0, T, T, SEA_LO)
    rnd = random.Random(seed)
    c.rect(0, 8, T, 8, SEA_DK)
    for _ in range(4):
        c.px(rnd.randint(0, 15), rnd.randint(0, 14), SEA)
    return c


def tile_crate():
    c = Canvas(T, T)
    c.rect(0, 0, T, T, WOOD)
    c.rect(0, 0, T, 2, WOOD_HI)
    c.rect(0, T - 2, T, 2, WOOD_LO)
    c.rect(0, 0, 2, T, WOOD_HI)
    c.rect(T - 2, 0, 2, T, WOOD_LO)
    c.rect(0, 0, T, 1, WOOD_DK)
    c.rect(0, T - 1, T, 1, WOOD_DK)
    c.rect(0, 0, 1, T, WOOD_DK)
    c.rect(T - 1, 0, 1, T, WOOD_DK)
    # A stamped "?" mark.
    q = [(5, 4), (6, 3), (7, 3), (8, 3), (9, 4), (9, 5), (8, 6), (7, 7), (7, 8), (7, 10)]
    for x, y in q:
        c.px(x, y + 1, WOOD_DK)
        c.px(x, y, CREAM)
    return c


def tile_crate_used():
    c = Canvas(T, T)
    c.rect(0, 0, T, T, USED)
    c.rect(0, 0, T, 1, USED_LO)
    c.rect(0, T - 1, T, 1, USED_LO)
    c.rect(0, 0, 1, T, USED_LO)
    c.rect(T - 1, 0, 1, T, USED_LO)
    c.rect(3, 3, T - 6, T - 6, USED_LO)  # the empty hollow
    c.hline(3, 3, T - 6, rgb("#33271a"))
    return c


def tile_fragile():
    c = Canvas(T, T)
    c.rect(0, 0, T, T, rgb("#9e7340"))
    for y in (0, 5, 10, 15):
        c.hline(0, y, T, rgb("#5a3d1c"))
    c.hline(0, 1, T, rgb("#b98a54"))
    c.vline(7, 1, 14, rgb("#4a3015"))
    for x, y in ((3, 3), (11, 8), (5, 12)):
        c.px(x, y, rgb("#5a3d1c"))
    # A crack.
    for k in range(5):
        c.px(9 + k // 2, 2 + k * 2, rgb("#2a1a0a"))
    return c


def flag_frame(reached, frame):
    """A 16x32 flag: pole, base and a pennant (grey until reached, then green)."""
    c = Canvas(T, 2 * T)
    c.rect(5, 2, 2, 28, rgb("#d6d6e0"))
    c.rect(4, 29, 4, 3, rgb("#8a8a96"))
    c.rect(5, 0, 2, 2, GOLD)
    main = rgb("#3fcf6a") if reached else rgb("#8a8a96")
    lo = rgb("#27a04b") if reached else rgb("#6a6a76")
    wave = frame % 2
    for x in range(8):
        h = 7 - x // 2
        y0 = 3 + (wave if x > 3 else 0)
        c.rect(7 + x, y0, 1, h, main)
        c.px(7 + x, y0 + h - 1, lo)
    return c


GOLD = rgb("#ffd23f")


# ------------------------------------------------------------ backgrounds
def far_layer():
    """Sky, Mount Rainier, the Space Needle and a far skyline. 640x128, tiles horizontally."""
    w, h = 640, 128
    c = Canvas(w, h)
    # Dusk gradient in dithered bands.
    bands = [rgb("#1a243d"), rgb("#1e2b49"), rgb("#233355"), rgb("#2a3d62"), rgb("#33496f")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(7)
    # Rain clouds: soft dark blobs.
    for _ in range(14):
        cx, cy = rnd.randint(0, w), rnd.randint(4, 40)
        for dx in range(-22, 23):
            hh = max(0, 5 - abs(dx) // 5)
            c.rect(cx + dx, cy - hh // 2, 1, hh, rgb("#222c47"))
    # Mount Rainier: a big snow-capped mountain, far left.
    peak_x, peak_y, base_y = 150, 44, h - 18
    for y in range(peak_y, base_y):
        half = (y - peak_y) * 1.05
        c.rect(peak_x - half, y, half * 2, 1, rgb("#3a4c75") if y > peak_y + 18 else rgb("#d8e2f2"))
    for y in range(peak_y, peak_y + 18):
        half = (y - peak_y) * 1.05
        if (y - peak_y) % 5 == 4:
            c.rect(peak_x - half, y, half * 2, 1, rgb("#aebbd6"))
    # The Space Needle: stem, flying-saucer deck, and a spire.
    nx = 470
    base = h - 14
    c.rect(nx - 1, 40, 2, base - 40, rgb("#6c7a99"))
    for y in range(70, base):  # legs flare out
        flare = (y - 70) // 14
        c.px(nx - 2 - flare, y, rgb("#56637f"))
        c.px(nx + 1 + flare, y, rgb("#56637f"))
    c.ellipse(nx, 44, 11, 3.2, rgb("#8fa0c2"))
    c.ellipse(nx, 42, 7, 2.2, rgb("#a9b8d6"))
    c.rect(nx - 6, 43, 12, 1, rgb("#2b3550"))  # window band
    c.vline(nx, 26, 14, rgb("#6c7a99"))
    c.px(nx, 25, rgb("#ff6b6b"))  # beacon
    # Distant skyline.
    x = 0
    while x < w:
        bw = rnd.randint(10, 22)
        bh = rnd.randint(14, 40)
        if abs(x - nx) > 24 and abs(x - peak_x) > 30:
            c.rect(x, base - bh + 14, bw, bh + 6, rgb("#27324f"))
            for wy in range(base - bh + 18, base + 12, 6):
                for wx in range(x + 2, x + bw - 2, 5):
                    if rnd.random() < 0.35:
                        c.px(wx, wy, rgb("#f3d37a"))
        x += bw + rnd.randint(0, 3)
    # Water line at the bottom: the Sound.
    c.rect(0, h - 14, w, 14, rgb("#1c3358"))
    for x in range(0, w, 6):
        c.px(x + (x // 6) % 3, h - 12 + (x // 6) % 3 * 3, rgb("#3a5d8f"))
    return c


def mid_layer():
    """The market itself: stalls, signs and the Gum Wall. 480x112, tiles horizontally."""
    w, h = 480, 112
    c = Canvas(w, h)
    rnd = random.Random(21)
    wall = rgb("#2d2540")
    wall_lo = rgb("#241d33")
    x = 0
    while x < w:
        bw = rnd.choice((52, 64, 76))
        bh = rnd.randint(46, 76)
        top = h - bh
        c.rect(x, top, bw, bh, wall)
        c.rect(x, top, bw, 2, rgb("#3a3150"))
        c.vline(x + bw - 1, top, bh, wall_lo)
        # Lit windows and a striped awning band.
        for wy in range(top + 8, h - 30, 12):
            for wx in range(x + 6, x + bw - 8, 12):
                lit = rnd.random() < 0.55
                c.rect(wx, wy, 6, 7, rgb("#f3c969") if lit else rgb("#1b1628"))
                if lit:
                    c.hline(wx, wy + 3, 6, rgb("#c99a3a"))
        # A faded awning, far away: dusky plum and slate, no bright red or white, so it
        # never looks like the platforms you can stand on.
        for ax in range(x, x + bw, 4):
            dusk = (ax // 4) % 2 == 0
            c.rect(ax, h - 30, 4, 4, rgb("#4a2a3d") if dusk else rgb("#3c3a56"))
        x += bw + rnd.randint(2, 6)
    # Neon signs: a fish and a coffee cup (no words, no brands).
    fx = 64
    c.rect(fx - 2, 24, 26, 14, rgb("#15101f"))
    fish = rgb("#5be0ff")
    c.ellipse(fx + 10, 31, 8, 4, fish)
    c.rect(fx + 17, 27, 4, 8, fish)
    c.px(fx + 5, 30, rgb("#15101f"))
    kx = 296
    c.rect(kx - 2, 20, 20, 18, rgb("#15101f"))
    cup = rgb("#ff9ad0")
    c.rect(kx + 2, 27, 9, 8, cup)
    c.rect(kx + 11, 29, 3, 4, cup)
    c.px(kx + 4, 24, cup)
    c.px(kx + 6, 22, cup)
    c.px(kx + 8, 24, cup)
    # The Gum Wall: a stretch of wall studded with colourful blobs.
    gx, gw = 168, 84
    c.rect(gx, h - 62, gw, 62, rgb("#3b2f4f"))
    cols = ["#ff7ab6", "#7be07b", "#5bb8ff", "#ffe066", "#ff9a4a", "#c58bff", "#ffffff"]
    for _ in range(190):
        px = gx + rnd.randint(1, gw - 3)
        py = h - 62 + rnd.randint(1, 56)
        r = rnd.choice((1, 1, 2))
        col = rgb(rnd.choice(cols))
        c.rect(px, py, r + 1, r + 1, col)
    return c


def sheets():
    s = Sheet("tiles", T, T)
    s.add("tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("tile.awning", [tile_awning(True), tile_awning(False)], 1, True)
    s.add("tile.water_top", [tile_water_top(f) for f in range(4)], 4, True)
    s.add("tile.water_deep", [tile_water_deep(i) for i in range(2)], 1, True)
    s.add("tile.crate", [tile_crate()], 1, True)
    s.add("tile.crate_used", [tile_crate_used()], 1, True)
    s.add("tile.fragile", [tile_fragile()], 1, True)
    flags = Sheet("flags", T, 2 * T)
    flags.add("flag.off", [flag_frame(False, f) for f in range(2)], 3, True)
    flags.add("flag.on", [flag_frame(True, f) for f in range(2)], 4, True)
    far = Sheet("bg_far", 640, 128)
    far.add("bg.far", [far_layer()], 1, True)
    mid = Sheet("bg_mid", 480, 112)
    mid.add("bg.mid", [mid_layer()], 1, True)
    return [s, flags, far, mid]
