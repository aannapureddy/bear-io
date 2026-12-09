"""Mt. Rainier (Level 7): forest trail, meadow, glacier and the summit crater.

Same drawing rules as the other places (one palette, a bold outlined platform tile so what you
can stand on never looks like backdrop). Packed snow over grey volcanic rock for the ground, a
bright timber boardwalk as the one-way platform, a sled-shaped ice shelf as the mover, and a
big blue-white sky with the mountain itself far behind. Clips are named
`rainier.<market clip name>`; the game falls back to the market's clip for any this file does
not define.
"""
import random

from .canvas import Canvas, Rel, Sheet, rgb
from .enemies import WHITE, stars

T = 16
INK = rgb("#15202b")

ROCK = rgb("#6d6a72")
ROCK_HI = rgb("#8f8c96")
ROCK_LO = rgb("#4a4852")
ROCK_DK = rgb("#35333c")
SNOW = rgb("#f2f7fb")
SNOW_LO = rgb("#c3d6e6")
SNOW_DK = rgb("#9db8d0")
ICE = rgb("#9fd4ee")
PINE = rgb("#2f5d46")
PINE_HI = rgb("#437a5c")


def tile_solid_top(seed):
    """Packed snow over rock: a rounded white cap with blue shadows and a few rock specks."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, ROCK)
    rnd = random.Random(seed + 21)
    for _ in range(10):
        c.px(rnd.randint(0, 15), rnd.randint(6, 15), ROCK_HI if rnd.random() < 0.5 else ROCK_LO)
    c.rect(0, 0, T, 5, SNOW)
    c.hline(0, 4, T, SNOW_LO)
    for x in range(T):  # a scalloped lip hanging over the rock
        d = 1 + ((x + seed * 3) % 5 == 0) + ((x * 7 + seed) % 4 == 0)
        c.rect(x, 5, 1, d, SNOW_LO)
    c.hline(0, 0, T, rgb("#ffffff"))
    c.px(3 + seed * 5, 2, SNOW_DK)
    c.px(11 - seed * 4, 3, SNOW_DK)
    return c


def tile_solid_mid(seed):
    """The mountain below the snow: layered grey rock with ice veins."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, ROCK_LO)
    rnd = random.Random(seed + 210)
    for y in (0, 5, 10):
        c.hline(0, y + (seed % 2), T, ROCK_DK)
        c.hline(0, y + 1 + (seed % 2), T, ROCK)
    for _ in range(12):
        c.px(rnd.randint(0, 15), rnd.randint(0, 15), ROCK_HI if rnd.random() < 0.4 else ROCK_DK)
    for k in range(5):  # an ice vein through it
        c.px(3 + k + seed * 4, 3 + k, ICE)
    return c


def tile_deck(variant):
    """A one-way platform: a timber boardwalk plank with a snow dusting and a rope rail,
    outlined so it reads against the pale snow behind."""
    c = Canvas(T, T)
    plank, plank_hi, plank_lo = rgb("#b07a45"), rgb("#d39c64"), rgb("#6e4624")
    c.rect(0, 1, T, 4, plank)
    c.hline(0, 1, T, plank_hi)
    c.hline(0, 4, T, plank_lo)
    for x in range(3 + variant * 3, T, 8):
        c.vline(x, 1, 4, plank_lo)
    c.hline(0, 0, T, SNOW)
    for x in range(0, T, 3):
        c.px(x, 1, SNOW_LO)
    c.hline(0, 5, T, INK)
    for x in (1, 14):
        c.vline(x, 6, 5, rgb("#5a3a1e"))
    c.hline(0, 7, T, rgb("#8a8272"))
    for x in range(T):
        c.px(x, 11, rgb("#0c141c", 80))
    return c


def mover_ice():
    """An ice shelf, 48x8: glassy blue with a bright top and a few cracks."""
    c = Canvas(3 * T, 8)
    c.rect(0, 0, 3 * T, 8, ICE)
    c.hline(0, 0, 3 * T, SNOW)
    c.hline(0, 1, 3 * T, rgb("#cfeaf7"))
    c.rect(0, 5, 3 * T, 3, rgb("#5f9fc4"))
    c.hline(0, 7, 3 * T, rgb("#2d5f82"))
    for x in (9, 24, 38):
        c.px(x, 3, rgb("#ffffff"))
        c.px(x + 1, 4, rgb("#5f9fc4"))
    return c


# ------------------------------------------------------------ backgrounds
def far_layer():
    """A huge white mountain under a deep blue sky, with a halo of high cloud. 640x128."""
    w, h = 640, 128
    c = Canvas(w, h)
    bands = [rgb("#4f7fb4"), rgb("#6a97c6"), rgb("#86aed4"), rgb("#a3c4e0"), rgb("#c4daec")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(73)
    base = h - 4
    peak_x, peak_y = 330, 14
    for y in range(peak_y, base):
        half = int((y - peak_y) * 1.9) + 2
        c.rect(peak_x - half, y, 2 * half, 1, rgb("#e9f1f8") if (y - peak_y) % 9 else rgb("#d3e3f0"))
        # blue shadow flank on the right
        c.rect(peak_x + half // 3, y, half - half // 3, 1, rgb("#b5cde3"))
    # rock ribs
    for k in range(5):
        x0 = peak_x - 40 + k * 20
        for y in range(40, base):
            c.px(x0 + (y - 40) // 4 * (1 if k % 2 else -1), y, rgb("#7d8fa6"))
    # foothills
    for x in range(0, w, 3):
        hh = 18 + int(10 * ((x // 40) % 3)) + rnd.randint(0, 2)
        c.rect(x, base - hh, 3, hh, rgb("#5f7691"))
    # high cloud streaks
    for cx, cy in ((60, 22), (180, 40), (520, 28), (610, 52)):
        c.rect(cx, cy, 44, 3, rgb("#e8f0f8"))
        c.rect(cx + 8, cy - 2, 26, 2, rgb("#f6fafd"))
    return c


def mid_layer():
    """Pines in snow, a boulder field and a trail marker. 480x112."""
    w, h = 480, 112
    c = Canvas(w, h)
    rnd = random.Random(88)
    c.rect(0, h - 24, w, 24, rgb("#dfeaf3"))
    c.hline(0, h - 24, w, rgb("#ffffff"))
    for tx in range(10, w - 10, 26):
        th = rnd.randint(34, 64)
        top = h - 22 - th
        for k in range(th):
            half = 2 + (k * 9) // th
            col = PINE if (k // 5) % 2 == 0 else PINE_HI
            c.rect(tx - half, top + k, 2 * half + 1, 1, col)
            if k % 5 == 0:  # snow on each bough
                c.rect(tx - half, top + k, 2 * half + 1, 1, rgb("#eef5fa"))
        c.rect(tx - 1, h - 22, 3, 6, rgb("#4e3320"))
    for bx in range(30, w, 70):  # boulders
        bw = rnd.randint(10, 18)
        c.rect(bx, h - 30, bw, 8, ROCK)
        c.rect(bx, h - 30, bw, 2, SNOW)
    # a trail marker post with a red band
    c.rect(300, h - 40, 3, 16, rgb("#5a3a1e"))
    c.rect(300, h - 40, 3, 3, rgb("#d34a3d"))
    return c


def mountain(pose, f):
    """The Mountain, 88x72; bottom-centre on its hitbox (60 wide, 52 tall; 28 slumped).

    A great grey-blue peak in a snow cap, with a face: heavy brows, glowing eyes and a mouth
    that opens on the crater to burp steam. It rears up to erupt and slumps its summit low
    (stars circling) when it can be stomped."""
    c = Canvas(88, 72)
    r = Rel(c)
    rock, rock_hi, rock_lo = rgb("#6d6a78"), rgb("#8d8a9a"), rgb("#4a4856")
    snow, snow_lo = rgb("#f2f7fb"), rgb("#c3d6e6")
    lava = rgb("#ff7a2a")
    if pose == "dormant":
        rock, rock_hi, rock_lo = rgb("#55535f"), rgb("#6d6a78"), rgb("#3a3944")
        snow, snow_lo = rgb("#c9d3dc"), rgb("#a5b3c1")
    low = pose == "recover"
    top = 24 if low else 50
    swell = {"windup": 2 + (f % 2) * 2, "intro": 3}.get(pose, 0)
    # The body: a stack of ever-narrower bands, a mountain.
    for k in range(top):
        half = 30 - (k * 22) // top + (swell if k < top // 2 else 0)
        col = rock if (k // 6) % 2 == 0 else rock_lo
        r.rect(-half, -k - 1, 2 * half, 1, col)
        r.px(-half, -k - 1, rock_hi)
    # The snow cap and its ragged skirt.
    cap = top // 3
    for k in range(cap):
        half = 30 - ((top - k) * 22) // top
        r.rect(-half, -top + k, 2 * half, 1, snow)
    for x in range(-12, 13, 4):
        r.rect(x, -top + cap, 3, 2 + (x % 3), snow_lo)
    # The crater on top, glowing when it is about to erupt.
    glow = lava if pose in ("windup", "intro") else rgb("#7a3a2a")
    r.rect(-6, -top - 1, 12, 2, glow)
    if pose in ("windup", "intro"):
        for k in range(3):  # a plume of steam
            r.rect(-3 + (k + f) % 3, -top - 4 - k * 3, 6 - k, 2, rgb("#e8f0f8"))
    # The face: brow, eyes and the mouth that opens to burp.
    ey = -(top * 2) // 5
    eye = rgb("#ffcf5a") if pose not in ("dormant",) else rgb("#7d7358")
    r.rect(-14, ey - 3, 10, 3, rock_lo)
    r.rect(4, ey - 3, 10, 3, rock_lo)
    for sx in (-12, 6):
        r.rect(sx, ey, 6, 4 - (2 if low or pose == "dormant" else 0), eye)
        r.px(sx + 3, ey + 1, INK)
    mw, mh = {"windup": (14, 6 + (f % 2) * 2), "intro": (16, 8)}.get(pose, (8, 3) if not low else (6, 2))
    r.rect(-mw // 2, ey + 8, mw, mh, rgb("#2a0e10"))
    if pose in ("windup", "intro"):
        r.rect(-mw // 2 + 1, ey + 8 + mh - 1, mw - 2, 1, lava)
    if low or pose == "hurt":
        stars(r, -top - 6, f, 3)
    c.outline(INK)
    if pose == "hurt" and f % 2 == 0:
        c.tint(WHITE, 0.75)
    return c


def mountain_sheet():
    s = Sheet("mountain", 88, 72)
    s.add("boss.mountain.dormant", [mountain("dormant", 0)], 1, True)
    s.add("boss.mountain.intro", [mountain("intro", i) for i in range(2)], 6, True)
    s.add("boss.mountain.idle", [mountain("idle", i) for i in range(2)], 3, True)
    s.add("boss.mountain.windup", [mountain("windup", i) for i in range(2)], 8, True)
    s.add("boss.mountain.recover", [mountain("recover", i) for i in range(2)], 7, True)
    s.add("boss.mountain.hurt", [mountain("hurt", i) for i in range(2)], 12, True)
    s.add("boss.mountain.defeated", [mountain("defeated", 0)], 1, True)
    return s


def sheets():
    s = Sheet("rainier_tiles", T, T)
    s.add("rainier.tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("rainier.tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("rainier.tile.awning", [tile_deck(0), tile_deck(1)], 1, True)
    shelf = Sheet("rainier_ice", 3 * T, 8)
    shelf.add("rainier.tile.mover", [mover_ice()], 1, True)
    far = Sheet("rainier_far", 640, 128)
    far.add("rainier.bg.far", [far_layer()], 1, True)
    mid = Sheet("rainier_mid", 480, 112)
    mid.add("rainier.bg.mid", [mid_layer()], 1, True)
    return [s, shelf, far, mid, mountain_sheet()]
