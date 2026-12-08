"""Beacon Hill / Judkins Park (Level 4): a hillside neighbourhood in the blue hour.

Same drawing rules as the other places (one palette, a bold outlined platform tile so what you
can stand on never looks like backdrop). Turf and retaining walls, terraced houses with lit
windows, a community garden, and the light-rail line on its pylons. Clips are named
`hill.<market clip name>`; the game falls back to the market's clip for any this file does
not define.
"""
import math
import random

from .canvas import Canvas, Sheet, rgb

T = 16
INK = rgb("#17212a")

# Turf and soil
GRASS = rgb("#4f8a3c")
GRASS_HI = rgb("#7bb852")
GRASS_LO = rgb("#356b2e")
SOIL = rgb("#6b4a33")
SOIL_LO = rgb("#4d3524")
SOIL_HI = rgb("#8a6445")
STONE = rgb("#7a7f86")
STONE_LO = rgb("#555a62")
# Houses and the line
SIDING = [rgb("#5d6f86"), rgb("#7a5a58"), rgb("#587a6a"), rgb("#8a7d5a")]
ROOF = rgb("#33404f")
RAIL = rgb("#9db3c4")
RAIL_LO = rgb("#6c8397")
CONCRETE = rgb("#6d7680")


def tile_solid_top(seed):
    """Turf over soil: a bright grass lip with the odd flower."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, SOIL)
    rnd = random.Random(seed + 3)
    for _ in range(14):
        c.px(rnd.randint(0, 15), rnd.randint(5, 15), SOIL_LO if rnd.random() < 0.6 else SOIL_HI)
    c.rect(0, 0, T, 5, GRASS)
    c.hline(0, 0, T, GRASS_HI)
    for x in range(T):
        if (x + seed) % 3 == 0:
            c.px(x, 5, GRASS)
            c.px(x, 6, GRASS_LO)
        c.px(x, 4, GRASS_LO)
    for _ in range(3):
        c.px(rnd.randint(0, 15), 1, GRASS_LO)
    if seed == 1:
        c.px(11, 0, rgb("#f4d35e"))  # a dandelion
        c.px(11, 1, GRASS_HI)
    return c


def tile_solid_mid(seed):
    """Below the turf: a stacked-stone retaining wall."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, STONE_LO)
    rnd = random.Random(seed + 40)
    y = 0
    while y < T:
        h = rnd.choice((5, 6))
        h = min(h, T - y)
        x = -rnd.randint(0, 6)
        while x < T:
            w = rnd.choice((6, 8, 10))
            c.rect(max(x, 0), y, min(x + w, T) - max(x, 0), h, STONE)
            c.hline(max(x, 0), y, min(x + w, T) - max(x, 0), rgb("#9ba0a8"))
            c.vline(x + w - 1, y, h, SOIL_LO)
            x += w
        c.hline(0, y + h - 1, T, SOIL_LO)
        y += h
    return c


def tile_deck(variant):
    """A one-way platform: a bright, outlined garden-bed plank on posts, so it reads against
    the muted houses and trees on the backdrop."""
    c = Canvas(T, T)
    top = rgb("#f2dca0")
    body = rgb("#d09a52")
    body_lo = rgb("#8d6330")
    c.rect(0, 1, T, 4, body)
    c.hline(0, 1, T, top)
    c.hline(0, 4, T, body_lo)
    for x in range(3 + variant * 3, T, 8):
        c.vline(x, 1, 4, body_lo)
    c.hline(0, 0, T, INK)
    c.hline(0, 5, T, INK)
    # Posts and a drift of green leaves hanging under the plank.
    for x in (2, 13):
        c.vline(x, 6, 4, rgb("#5a4026"))
    for x in range(T):
        drop = [0, 1, 2, 1, 0, 1, 2, 2][(x + variant * 3) % 8]
        c.px(x, 6 + drop, GRASS if x % 2 == 0 else GRASS_LO)
    for x in range(T):
        c.px(x, 10, rgb("#0c141c", 90))
    return c


def mover_train():
    """A light-rail car roof, 48x8: silver and teal with a lit window strip."""
    c = Canvas(3 * T, 8)
    c.rect(0, 0, 3 * T, 8, rgb("#cfd9e0"))
    c.hline(0, 0, 3 * T, rgb("#f4fbff"))
    c.hline(0, 1, 3 * T, rgb("#a8b8c4"))
    c.rect(0, 5, 3 * T, 2, rgb("#2c8f9a"))
    c.hline(0, 7, 3 * T, rgb("#35505e"))
    for x in range(3, 3 * T - 6, 12):
        c.rect(x, 2, 8, 3, rgb("#f6d982"))  # lit windows
        c.hline(x, 4, 8, rgb("#caa84c"))
    for x in range(0, 3 * T, 16):
        c.vline(x, 1, 6, rgb("#8aa0b0"))
    return c


# ------------------------------------------------------------ backgrounds
def far_layer():
    """A blue-hour city from the hill: the Needle, downtown, the Mountain. 640x128."""
    w, h = 640, 128
    c = Canvas(w, h)
    bands = [rgb("#26354f"), rgb("#2f4562"), rgb("#3b5575"), rgb("#4a6684"), rgb("#5c7b95")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(52)
    # The Mountain, big and pale on the horizon.
    mx, mw, mh = 470, 150, 58
    for dx in range(-mw // 2, mw // 2):
        hgt = int(mh * (1 - abs(dx) / (mw / 2)) ** 0.85)
        c.rect(mx + dx, 100 - hgt, 1, hgt + 8, rgb("#7d93ad"))
        if hgt > mh * 0.55:
            c.rect(mx + dx, 100 - hgt, 1, int((hgt - mh * 0.55) * 0.9), rgb("#dfe8f1"))
    base = h - 14
    # Downtown, softened by distance.
    x = 0
    while x < w:
        bw = rnd.randint(10, 18)
        bh = rnd.randint(12, 40)
        c.rect(x, base - bh + 10, bw, bh + 6, rgb("#33465e"))
        for wy in range(base - bh + 14, base + 6, 6):
            for wx in range(x + 2, x + bw - 2, 5):
                if rnd.random() < 0.24:
                    c.px(wx, wy, rgb("#efd08a"))
        x += bw + rnd.randint(0, 3)
    # The Needle: a slim shaft and a saucer.
    nx = 190
    c.rect(nx - 1, 44, 3, base - 44 + 8, rgb("#5b7088"))
    c.rect(nx - 9, 40, 19, 3, rgb("#8aa0b4"))
    c.rect(nx - 6, 37, 13, 3, rgb("#6d849a"))
    c.vline(nx, 26, 12, rgb("#8aa0b4"))
    c.px(nx, 25, rgb("#e57a5a"))
    # Low evening haze at the foot.
    c.rect(0, h - 14, w, 14, rgb("#3a5568"))
    for x in range(0, w, 7):
        c.px(x + (x // 7) % 3, h - 12 + (x // 7) % 3 * 3, rgb("#5f7f90"))
    return c


def mid_layer():
    """Terraced houses, fir trees, a garden fence and the light-rail line. 480x112."""
    w, h = 480, 112
    c = Canvas(w, h)
    rnd = random.Random(88)
    # Fir trees behind the houses.
    for tx in range(10, w, 38):
        th = rnd.randint(34, 58)
        for k in range(th):
            half = max(1, (k * 11) // th)
            c.rect(tx - half, h - 18 - th + k, 2 * half + 1, 1, rgb("#1f3a32") if k % 5 else rgb("#2a4a3e"))
        c.rect(tx - 1, h - 18, 3, 8, rgb("#3a2c22"))
    # Houses stepping up the hill, windows lit.
    x = 4
    n = 0
    while x < w - 40:
        bw = rnd.choice((34, 40, 46))
        bh = rnd.randint(26, 44)
        top = h - 14 - bh
        col = SIDING[n % len(SIDING)]
        c.rect(x, top, bw, bh, col)
        for lx in range(x + 2, x + bw - 1, 5):
            c.vline(lx, top, bh, rgb("#000000", 40))
        for k in range(10):  # a gable roof
            c.rect(x - 2 + k, top - 1 - k // 2 - (10 - k) // 3, bw + 4 - 2 * k, 1, ROOF)
        c.rect(x - 2, top - 2, bw + 4, 3, ROOF)
        for wx in range(x + 6, x + bw - 10, 14):
            lit = rnd.random() < 0.6
            c.rect(wx, top + 8, 7, 8, rgb("#f3d27a") if lit else rgb("#1b2631"))
            c.hline(wx, top + 12, 7, rgb("#000000", 44))
        c.rect(x + bw // 2 - 3, top + bh - 14, 6, 14, rgb("#2b3a46"))  # a door
        x += bw + rnd.randint(4, 12)
        n += 1
    # Garden fence with a few bright raised beds.
    for fx in range(0, w, 5):
        c.rect(fx, h - 22, 2, 8, rgb("#6e5a46"))
    c.hline(0, h - 20, w, rgb("#85705a"))
    for bx in range(30, w, 120):
        c.rect(bx, h - 17, 22, 5, rgb("#5a4026"))
        for k in range(0, 22, 3):
            c.rect(bx + k, h - 21 + (k // 3) % 2, 2, 5, rgb("#3f7a3a"))
            c.px(bx + k, h - 22 + (k // 3) % 2, [rgb("#e0675a"), rgb("#f4d35e"), rgb("#c58ae0")][(k // 3) % 3])
    # The light-rail line on its pylons, a car gliding along it.
    ry = 34
    c.rect(0, ry, w, 4, CONCRETE)
    c.hline(0, ry, w, rgb("#98a2ac"))
    c.hline(0, ry + 3, w, rgb("#4b535c"))
    c.hline(0, ry - 2, w, RAIL_LO)  # overhead wire
    for px in range(24, w, 80):
        c.rect(px, ry + 4, 6, h - ry - 4 - 14, CONCRETE)
        c.rect(px, ry + 4, 2, h - ry - 4 - 14, rgb("#868f99"))
    cx0 = 250
    c.rect(cx0, ry - 11, 92, 11, rgb("#b9c6d0"))
    c.rect(cx0, ry - 5, 92, 2, rgb("#2c8f9a"))
    for k in range(9):
        c.rect(cx0 + 4 + k * 10, ry - 9, 6, 3, rgb("#f3d27a"))
    c.rect(cx0 - 4, ry - 9, 4, 9, rgb("#b9c6d0"))
    return c


def sheets():
    s = Sheet("hill_tiles", T, T)
    s.add("hill.tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("hill.tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("hill.tile.awning", [tile_deck(0), tile_deck(1)], 1, True)
    train = Sheet("hill_train", 3 * T, 8)
    train.add("hill.tile.mover", [mover_train()], 1, True)
    far = Sheet("hill_far", 640, 128)
    far.add("hill.bg.far", [far_layer()], 1, True)
    mid = Sheet("hill_mid", 480, 112)
    mid.add("hill.bg.mid", [mid_layer()], 1, True)
    return [s, train, far, mid]
