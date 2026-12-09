"""The Ballard Locks (Level 5): concrete lock walls, painted steel gates and the water between.

Same drawing rules as the other places (one palette, a bold outlined platform tile so what you
can stand on never looks like backdrop). Poured concrete with a painted bollard stripe, the
steel and timber of the lock gates, a gull-grey day over the ship canal. Clips are named
`locks.<market clip name>`; the game falls back to the market's clip for any this file does
not define.
"""
import random

from .canvas import Canvas, Sheet, rgb

T = 16
INK = rgb("#15202b")

# Concrete and steel
CONC = rgb("#8d9399")
CONC_HI = rgb("#b4bac0")
CONC_LO = rgb("#5f666d")
CONC_DK = rgb("#454c53")
STAIN = rgb("#4f6a66")
PAINT = rgb("#e0b030")      # the yellow safety stripe
STEEL = rgb("#4d6173")
STEEL_HI = rgb("#7893a8")
RUST = rgb("#9a5a3a")
# Water
SEA = rgb("#2f6f8f")
SEA_HI = rgb("#6fb0c8")
SEA_LO = rgb("#1f4d68")


def tile_solid_top(seed):
    """A poured-concrete coping stone with a yellow safety stripe along its lip."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, CONC)
    rnd = random.Random(seed + 7)
    for _ in range(12):
        c.px(rnd.randint(0, 15), rnd.randint(4, 15), CONC_LO if rnd.random() < 0.6 else CONC_HI)
    c.rect(0, 0, T, 4, CONC_HI)
    c.hline(0, 0, T, rgb("#d9dde0"))
    for x in range(T):  # the painted edge, chipped here and there
        if (x // 2 + seed) % 2 == 0:
            c.px(x, 1, PAINT)
            c.px(x, 2, rgb("#b08a20"))
    c.hline(0, 4, T, CONC_DK)
    c.vline(15, 5, 11, CONC_LO)   # a formwork seam
    if seed == 1:
        c.vline(7, 5, 11, CONC_LO)
    return c


def tile_solid_mid(seed):
    """The wall below the coping: board-formed concrete, green with old water at the foot."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, CONC_LO)
    rnd = random.Random(seed + 70)
    for y in (0, 8):
        c.hline(0, y, T, CONC_DK)
        c.hline(0, y + 1, T, CONC)
    c.vline(0 if seed == 0 else 8, 0, T, CONC_DK)
    for _ in range(10):
        c.px(rnd.randint(0, 15), rnd.randint(2, 15), CONC if rnd.random() < 0.5 else CONC_DK)
    for x in range(T):  # weed-stain drips
        if (x * 5 + seed * 3) % 7 < 2:
            for y in range(10, 16):
                c.px(x, y, STAIN)
    return c


def tile_deck(variant):
    """A one-way platform: a bright catwalk plank with a steel rail, outlined so it reads
    against the muted gates and cranes on the backdrop."""
    c = Canvas(T, T)
    plank = rgb("#e0c07a")
    plank_hi = rgb("#f7e3a8")
    plank_lo = rgb("#9a7440")
    c.rect(0, 1, T, 4, plank)
    c.hline(0, 1, T, plank_hi)
    c.hline(0, 4, T, plank_lo)
    for x in range(2 + variant * 3, T, 8):
        c.vline(x, 1, 4, plank_lo)
    c.hline(0, 0, T, INK)
    c.hline(0, 5, T, INK)
    for x in (1, 14):       # steel stanchions under it
        c.vline(x, 6, 5, STEEL)
        c.px(x, 6, STEEL_HI)
    c.hline(0, 7, T, STEEL)
    for x in range(T):
        c.px(x, 11, rgb("#0c141c", 90))
    return c


def mover_boat():
    """A tug's deck, 48x8: red hull, white wheelhouse top, a fender rope."""
    c = Canvas(3 * T, 8)
    c.rect(0, 0, 3 * T, 8, rgb("#c4473d"))
    c.hline(0, 0, 3 * T, rgb("#f2f2f0"))
    c.hline(0, 1, 3 * T, rgb("#dcdcd6"))
    c.rect(0, 5, 3 * T, 2, rgb("#7a2a26"))
    c.hline(0, 7, 3 * T, rgb("#2a1614"))
    for x in range(4, 3 * T - 4, 10):  # rope fenders
        c.rect(x, 3, 4, 2, rgb("#2a2420"))
        c.px(x + 1, 3, rgb("#5c5048"))
    return c


# ------------------------------------------------------------ backgrounds
def far_layer():
    """The ship canal under a gull-grey sky: far shore, the railway bridge, masts. 640x128."""
    w, h = 640, 128
    c = Canvas(w, h)
    bands = [rgb("#5d7a88"), rgb("#6f8b98"), rgb("#82a0ac"), rgb("#95b1bb"), rgb("#a9c2c9")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(61)
    base = h - 30
    # Firs on the far shore.
    for tx in range(0, w, 11):
        th = rnd.randint(14, 30)
        for k in range(th):
            half = max(1, (k * 5) // th)
            c.rect(tx - half, base - th + k, 2 * half + 1, 1, rgb("#2d4a44") if k % 4 else rgb("#3a5c54"))
    # The bascule bridge: two leaves tilted up.
    bx = 330
    c.rect(bx - 60, base - 8, 52, 4, rgb("#3c4a55"))
    c.rect(bx + 8, base - 8, 52, 4, rgb("#3c4a55"))
    for k in range(40):
        c.px(bx - 8 - k // 2, base - 8 - k, rgb("#3c4a55"))
        c.px(bx - 7 - k // 2, base - 8 - k, rgb("#3c4a55"))
        c.px(bx + 8 + k // 2, base - 8 - k, rgb("#3c4a55"))
        c.px(bx + 9 + k // 2, base - 8 - k, rgb("#3c4a55"))
    # Masts of moored boats.
    for mx in range(40, w, 90):
        mh = rnd.randint(26, 44)
        c.vline(mx, base - mh, mh, rgb("#e8ece9"))
        c.vline(mx + 1, base - mh + 4, mh - 6, rgb("#c9d0cf"))
    # Water to the foot, lit by the sky.
    c.rect(0, base, w, h - base, rgb("#3f7590"))
    for x in range(0, w, 6):
        c.px(x + (x // 6) % 4, base + 2 + (x // 6) % 5 * 4, rgb("#9ccbdb"))
    return c


def mid_layer():
    """Lock gates, a gantry crane, bollards and a moored sailboat. 480x112."""
    w, h = 480, 112
    c = Canvas(w, h)
    rnd = random.Random(94)
    # The big lock walls in the distance, with a gantry crane.
    c.rect(0, h - 40, w, 40, rgb("#6e757c"))
    c.hline(0, h - 40, w, rgb("#9aa1a8"))
    for x in range(0, w, 24):
        c.vline(x, h - 39, 38, rgb("#5f666d"))
    for cx in (70, 300):
        c.rect(cx, h - 78, 4, 38, rgb("#c77b2f"))
        c.rect(cx + 24, h - 78, 4, 38, rgb("#c77b2f"))
        c.rect(cx - 6, h - 82, 40, 5, rgb("#d99246"))
        c.rect(cx + 10, h - 76, 2, 14, rgb("#26323c"))
        c.rect(cx + 7, h - 62, 8, 5, rgb("#26323c"))
    # A pair of mitre gates: dark steel leaves meeting in a V.
    gx = 180
    for k in range(34):
        c.rect(gx - 30 + k, h - 40 - 14 - k // 2, 2, 14 + k // 2, rgb("#3f5163"))
        c.rect(gx + 30 - k, h - 40 - 14 - k // 2, 2, 14 + k // 2, rgb("#3f5163"))
    c.rect(gx - 32, h - 58, 66, 3, rgb("#7893a8"))
    # Bollards along the wall top.
    for bx in range(10, w, 36):
        c.rect(bx, h - 46, 5, 6, rgb("#2d343a"))
        c.rect(bx - 1, h - 47, 7, 2, rgb("#444c54"))
    # A moored sailboat with a white sail.
    sx = 380
    c.rect(sx, h - 52, 46, 6, rgb("#f0efe8"))
    c.rect(sx + 2, h - 46, 42, 4, rgb("#3a5a8a"))
    c.vline(sx + 22, h - 96, 44, rgb("#d8dcd8"))
    for k in range(40):
        c.rect(sx + 23, h - 94 + k, 1 + k // 4, 1, rgb("#f6f5ee"))
    # Gulls on the wall, as little white ticks.
    for gx2 in range(30, w, 61):
        y = h - 49 - (gx2 // 61) % 2
        c.px(gx2, y, rgb("#f6f6f2"))
        c.px(gx2 + 1, y - 1, rgb("#f6f6f2"))
        c.px(gx2 + 2, y, rgb("#f6f6f2"))
    return c


def sheets():
    s = Sheet("locks_tiles", T, T)
    s.add("locks.tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("locks.tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("locks.tile.awning", [tile_deck(0), tile_deck(1)], 1, True)
    boat = Sheet("locks_boat", 3 * T, 8)
    boat.add("locks.tile.mover", [mover_boat()], 1, True)
    far = Sheet("locks_far", 640, 128)
    far.add("locks.bg.far", [far_layer()], 1, True)
    mid = Sheet("locks_mid", 480, 112)
    mid.add("locks.bg.mid", [mid_layer()], 1, True)
    return [s, boat, far, mid]
