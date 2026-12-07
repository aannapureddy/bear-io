"""Pioneer Square (Level 3): old brick streets above, the buried city below.

One palette per place, as everywhere: weathered red brick and slate under an overcast
purple dusk, with the iron pergola and the totem pole standing in the backdrop. Below the
street the same tiles go to old wood and mossy stone, lit only by lanterns. Clips are named
`square.<market clip name>`; the underground ones are `square.tile.under_*`. The game falls
back to the market's clip for any this file does not define.
"""
import math
import random

from .canvas import Canvas, Sheet, rgb

T = 16
INK = rgb("#1a1220")

# Street brick and mortar
BRICK = rgb("#9a4a3a")
BRICK_HI = rgb("#b96651")
BRICK_LO = rgb("#74362c")
MORTAR = rgb("#4a3a3c")
CAP = rgb("#d3a98a")
CAP_LO = rgb("#a37e66")
# Wall below the street
WALL = rgb("#4a2c30")
WALL_LO = rgb("#331f24")
WALL_HI = rgb("#5e3a3c")
# Prism glass
GLASS = rgb("#7c4ec2")
GLASS_HI = rgb("#c9a3ff")
GLASS_LO = rgb("#4a2a86")
# Iron
IRON = rgb("#27382f")
IRON_HI = rgb("#4a6657")
GILT = rgb("#d9a441")
# The old city: boardwalk and stone
WOOD = rgb("#a2733d")
WOOD_HI = rgb("#cf9d5c")
WOOD_LO = rgb("#6c4824")
STONE = rgb("#3b3a4a")
STONE_HI = rgb("#55546a")
STONE_LO = rgb("#272634")
MOSS = rgb("#4f6b3a")
# Sewer sludge
SLUDGE = rgb("#4c6a32")
SLUDGE_HI = rgb("#8aa94a")
SLUDGE_LO = rgb("#38501f")
SLUDGE_DK = rgb("#26391a")


def courses(c, y0, y1, seed, base, hi, lo, mortar):
    """Running-bond brick: 4px courses, staggered joints, a few lighter and darker bricks."""
    rnd = random.Random(seed)
    y = y0
    row = 0
    while y < y1:
        h = min(4, y1 - y)
        c.rect(0, y, T, h, mortar)
        shift = 0 if row % 2 == 0 else 4
        for bx in range(-8 + shift, T, 8):
            tone = rnd.choice((base, base, base, hi, lo))
            c.rect(max(bx + 1, 0), y, min(bx + 8, T) - max(bx + 1, 0) - (1 if bx + 8 < T else 0), h - 1, tone)
        y += h
        row += 1


def tile_solid_top(variant):
    """The street: a stone kerb over brick. Variant 1 has prism-glass sidewalk lights set in
    the pavement, the purple squares Pioneer Square is famous for."""
    c = Canvas(T, T)
    courses(c, 0, T, 11 + variant, BRICK, BRICK_HI, BRICK_LO, MORTAR)
    c.rect(0, 0, T, 3, CAP)
    c.hline(0, 0, T, rgb("#ecd0b6"))
    c.hline(0, 2, T, CAP_LO)
    for x in range(3, T, 5 + variant):
        c.vline(x, 0, 2, CAP_LO)  # paving joints
    if variant == 1:
        for gx in (2, 9):
            c.rect(gx, 3, 5, 5, GLASS_LO)
            c.rect(gx, 3, 4, 4, GLASS)
            c.px(gx, 3, GLASS_HI)
            c.px(gx + 1, 4, GLASS_HI)
            c.hline(gx, 7, 5, IRON)
    return c


def tile_solid_mid(variant):
    """Below the pavement: darker brick, with the odd cracked or missing one."""
    c = Canvas(T, T)
    courses(c, 0, T, 30 + variant * 5, WALL, WALL_HI, WALL_LO, rgb("#241719"))
    if variant == 1:
        c.rect(5, 4, 4, 3, rgb("#15090d"))  # a missing brick
        c.px(6, 8, MORTAR)
    return c


def tile_balcony(variant):
    """A one-way platform: an iron balcony rail with a gilt top, bright against the dusk."""
    c = Canvas(T, T)
    c.rect(0, 1, T, 3, IRON)
    c.hline(0, 1, T, GILT)
    c.hline(0, 2, T, IRON_HI)
    c.hline(0, 0, T, INK)
    c.hline(0, 4, T, INK)
    # Fretwork scrolls hanging under the rail.
    for x in range(T):
        k = (x + variant * 4) % 8
        drop = [0, 1, 2, 3, 3, 2, 1, 0][k]
        c.px(x, 5 + drop, IRON_HI if k in (3, 4) else IRON)
    for x in (1 + variant * 3, 9 + variant * 3):
        c.px(x % T, 5, GILT)
    shadow = rgb("#0c0810", 110)
    for x in range(T):
        c.px(x, 10, shadow)
    return c


def tile_sludge_top(frame):
    c = Canvas(T, T)
    c.rect(0, 2, T, T - 2, SLUDGE)
    c.rect(0, 9, T, T - 9, SLUDGE_LO)
    for x in range(T):
        wave = [0, 1, 1, 0][(x + frame * 2) % 4]
        c.px(x, 1 + wave, SLUDGE_HI)
        c.px(x, 2 + wave, SLUDGE_HI if (x + frame) % 3 == 0 else SLUDGE)
    # Slow bubbles that pop.
    for k in range(2):
        bx = (k * 9 + frame * 2) % T
        by = 8 - (frame + k * 2) % 4
        c.px(bx, by, SLUDGE_HI)
        c.px(bx + 1, by, SLUDGE_HI)
    return c


def tile_sludge_deep(seed):
    c = Canvas(T, T)
    c.rect(0, 0, T, T, SLUDGE_LO)
    rnd = random.Random(seed + 13)
    c.rect(0, 8, T, 8, SLUDGE_DK)
    for _ in range(4):
        c.px(rnd.randint(0, 15), rnd.randint(0, 14), SLUDGE)
    return c


def tile_under_top(variant):
    """The buried boardwalk: warm planks you can see by lantern light."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, WOOD)
    c.hline(0, 0, T, WOOD_HI)
    c.hline(0, 1, T, WOOD_HI if variant else WOOD)
    for y in (5, 10, 15):
        c.hline(0, y, T, WOOD_LO)
    rnd = random.Random(70 + variant)
    for y in (2, 7, 12):
        j = rnd.randint(2, 12)
        c.vline(j, y + 1 if y == 2 else y, 4 if y != 2 else 3, WOOD_LO)
        c.px(j + 2, y + 1, rgb("#2a1c10"))  # a nail
    return c


def tile_under_mid(variant):
    """Old foundation stone: big dark blocks with moss in the joints."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, STONE)
    rnd = random.Random(90 + variant)
    for y in (0, 8):
        c.hline(0, y, T, STONE_LO)
    for x, y in ((6 + variant * 3, 0), (12 - variant * 3, 8)):
        c.vline(x, y, 8, STONE_LO)
    for _ in range(3):
        x, y = rnd.randint(0, 14), rnd.choice((1, 9))
        c.hline(x, y, 2, STONE_HI)
    for x in range(T):
        if (x * 3 + variant) % 7 == 0:
            c.px(x, 8, MOSS)
            c.px(x, 9, MOSS)
    return c


def tile_under_balcony(variant):
    """A one-way plank on a scaffold: pale timber with iron brackets."""
    c = Canvas(T, T)
    c.rect(0, 1, T, 4, rgb("#d6a763"))
    c.hline(0, 1, T, rgb("#f3d796"))
    c.hline(0, 4, T, WOOD_LO)
    c.hline(0, 0, T, INK)
    c.hline(0, 5, T, INK)
    for x in range(2 + variant * 3, T, 8):
        c.vline(x, 1, 4, WOOD_LO)
    c.rect(1, 6, 2, 3, IRON)
    c.rect(13, 6, 2, 3, IRON)
    return c


# ------------------------------------------------------------ backgrounds
def far_layer():
    """Overcast sky, the Smith Tower and a brick skyline. 640x128, tiles horizontally."""
    w, h = 640, 128
    c = Canvas(w, h)
    bands = [rgb("#241a30"), rgb("#2e2240"), rgb("#3a2c4e"), rgb("#4a3a5c"), rgb("#5c4a68")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(53)
    for _ in range(14):  # low cloud
        cx, cy = rnd.randint(0, w), rnd.randint(6, 50)
        for dx in range(-28, 29):
            hh = max(0, 5 - abs(dx) // 6)
            c.rect(cx + dx, cy - hh // 2, 1, hh, rgb("#3d3050"))
    base = h - 14
    # The skyline.
    x = 0
    while x < w:
        bw = rnd.randint(14, 26)
        bh = rnd.randint(16, 40)
        c.rect(x, base - bh + 10, bw, bh + 6, rgb("#3a2a40"))
        c.rect(x, base - bh + 10, bw, 2, rgb("#4a3850"))
        for wy in range(base - bh + 15, base + 6, 6):
            for wx in range(x + 3, x + bw - 3, 5):
                if rnd.random() < 0.3:
                    c.px(wx, wy, rgb("#e6b870"))
        x += bw + rnd.randint(0, 2)
    # The Smith Tower: a tall stepped shaft with a pyramid crown and a lit lantern.
    tx = 300
    body = rgb("#4c3a56")
    c.rect(tx - 16, base - 52, 32, 62, body)
    c.rect(tx - 12, base - 74, 24, 24, rgb("#54415f"))
    c.rect(tx - 8, base - 92, 16, 20, body)
    for k in range(10):  # the pyramid
        c.rect(tx - 7 + k // 2, base - 103 + k, 14 - k, 1, rgb("#6a8a86"))
    c.rect(tx - 1, base - 112, 2, 9, rgb("#6a8a86"))
    c.rect(tx - 2, base - 94, 4, 3, rgb("#f0c870"))
    for wy in range(base - 48, base + 4, 6):
        for wx in (tx - 12, tx - 6, tx, tx + 6, tx + 10):
            c.px(wx, wy, rgb("#e6b870") if (wx + wy) % 3 else rgb("#2c2038"))
    # The ground haze.
    c.rect(0, h - 14, w, 14, rgb("#2f2338"))
    for x in range(0, w, 6):
        c.px(x + (x // 6) % 3, h - 12 + (x // 6) % 3 * 3, rgb("#4a3a58"))
    return c


def arch_window(c, x, y, lit):
    """A round-topped window, 7 wide and 12 tall."""
    glass = rgb("#e6b870") if lit else rgb("#1c1424")
    c.rect(x, y + 3, 7, 9, glass)
    for k, hw in enumerate((2, 3, 3)):
        c.rect(x + 3 - hw, y + k, hw * 2 + 1, 1, glass)
    c.vline(x + 3, y, 12, rgb("#2a1a20"))
    c.hline(x, y + 6, 7, rgb("#2a1a20"))
    c.hline(x - 1, y + 12, 9, rgb("#b08a74"))  # the sill


def pigeon(c, x, y, rnd):
    body = rgb("#8d8a9a") if rnd.random() < 0.7 else rgb("#6e6a7c")
    c.rect(x, y - 3, 5, 3, body)
    c.rect(x + 4, y - 5, 3, 3, rgb("#4f4a63"))
    c.px(x + 6, y - 4, rgb("#e0a050"))
    c.px(x, y - 4, body)
    c.px(x + 1, y, rgb("#d08060"))
    c.px(x + 3, y, rgb("#d08060"))


def mid_layer():
    """Romanesque brick fronts, the iron pergola and the totem pole. 480x112, tiles."""
    w, h = 480, 112
    c = Canvas(w, h)
    rnd = random.Random(88)
    front = rgb("#6a3430")
    front_lo = rgb("#4f2628")
    x = 0
    while x < w:
        bw = rnd.choice((60, 72, 84))
        bh = rnd.randint(52, 76)
        if 214 < x + bw // 2 < 370:
            x += bw + 4  # leave the plaza clear for the pergola and the totem
            continue
        top = h - bh
        c.rect(x, top, bw, bh, front)
        c.rect(x, top, bw, 4, rgb("#8a5a4a"))  # the cornice
        c.hline(x, top + 4, bw, front_lo)
        for ry in range(top + 8, h, 4):
            c.hline(x, ry, bw, front_lo)  # brick courses, faint
        c.vline(x + bw - 1, top, bh, front_lo)
        for floor in range(top + 10, h - 26, 22):
            for wx in range(x + 7, x + bw - 9, 14):
                arch_window(c, wx, floor, rnd.random() < 0.4)
        # A ground-floor arcade of dark arches.
        for ax in range(x + 6, x + bw - 12, 16):
            c.rect(ax, h - 20, 10, 20, rgb("#1c1018"))
            for k, hw in enumerate((3, 4, 5)):
                c.rect(ax + 5 - hw, h - 23 + k, hw * 2, 1, rgb("#1c1018"))
        # Pigeons along the cornice.
        for _ in range(rnd.randint(0, 3)):
            pigeon(c, x + rnd.randint(3, bw - 10), top + 1, rnd)
        x += bw + rnd.randint(2, 6)
    # The iron pergola: a long open pavilion of slim columns, a lattice roof and green glass.
    px0, px1 = 220, 366
    roof = h - 58
    for cx in range(px0, px1 + 1, 24):
        c.rect(cx, roof, 3, h - roof, IRON)
        c.vline(cx, roof, h - roof, IRON_HI)
        c.rect(cx - 2, h - 5, 7, 5, IRON_HI)  # the base
        c.rect(cx - 1, roof + 6, 5, 1, GILT)  # a band of gilt
    c.rect(px0 - 6, roof - 4, px1 - px0 + 14, 5, IRON)
    c.hline(px0 - 6, roof - 4, px1 - px0 + 14, GILT)
    for lx in range(px0 - 4, px1 + 8, 4):  # lattice
        c.px(lx, roof + 1, IRON_HI)
        c.px(lx + 2, roof + 2, IRON_HI)
        c.px(lx, roof + 3, IRON)
    glass = rgb("#3f6a62")
    for gx in range(px0 + 3, px1, 24):  # glass panels between the columns
        c.rect(gx, roof - 9, 21, 5, glass)
        c.hline(gx, roof - 9, 21, rgb("#6ca094"))
        c.vline(gx + 10, roof - 9, 5, IRON)
    # The totem pole: a stack of painted faces under a thunderbird's spread wings.
    tx = 392
    pole_top = h - 80
    c.rect(tx, pole_top + 8, 12, 72, rgb("#6b4a2e"))
    faces = [rgb("#b8412f"), rgb("#2a2630"), rgb("#2f7f78"), rgb("#d8a844"), rgb("#b8412f")]
    for k, col in enumerate(faces):
        y = pole_top + 10 + k * 13
        c.rect(tx, y, 12, 12, col)
        c.rect(tx + 2, y + 3, 3, 3, rgb("#f0e6d0"))  # eyes
        c.rect(tx + 7, y + 3, 3, 3, rgb("#f0e6d0"))
        c.px(tx + 3, y + 4, rgb("#1a1220"))
        c.px(tx + 8, y + 4, rgb("#1a1220"))
        c.rect(tx + 3, y + 8, 6, 2, rgb("#1a1220"))  # a wide mouth
        c.hline(tx + 3, y + 8, 6, rgb("#f0e6d0") if k % 2 else col)
    c.rect(tx - 10, pole_top + 2, 32, 4, rgb("#2f7f78"))  # the wings
    c.rect(tx - 12, pole_top + 5, 4, 4, rgb("#b8412f"))
    c.rect(tx + 20, pole_top + 5, 4, 4, rgb("#b8412f"))
    c.rect(tx + 3, pole_top - 4, 6, 7, rgb("#d8a844"))  # head and beak
    c.rect(tx + 8, pole_top - 2, 4, 3, rgb("#b8412f"))
    c.rect(tx - 4, h - 4, 20, 4, rgb("#4a3a3c"))  # the plinth
    # A few pigeons on the pergola beam and the plinth.
    for bx in (px0 + 12, px0 + 70, px1 - 18):
        pigeon(c, bx, roof - 4, rnd)
    pigeon(c, tx + 14, h - 4, rnd)
    # Gas lamps with a glow along the street.
    for lx in (60, 190, 420, 468):
        c.vline(lx, h - 46, 30, IRON)
        c.rect(lx - 3, h - 50, 7, 5, rgb("#f3d37a"))
        for r, col in ((7, rgb("#5a4a4a")), (11, rgb("#3f3040"))):
            for deg in range(0, 360, 20):
                a = math.radians(deg)
                c.px(lx + r * math.cos(a), h - 48 + r * math.sin(a), col)
    return c


def sheets():
    s = Sheet("square_tiles", T, T)
    s.add("square.tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("square.tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("square.tile.awning", [tile_balcony(0), tile_balcony(1)], 1, True)
    s.add("square.tile.water_top", [tile_sludge_top(f) for f in range(4)], 4, True)
    s.add("square.tile.water_deep", [tile_sludge_deep(i) for i in range(2)], 1, True)
    s.add("square.tile.under_top", [tile_under_top(i) for i in range(2)], 1, True)
    s.add("square.tile.under_mid", [tile_under_mid(i) for i in range(2)], 1, True)
    s.add("square.tile.under_awning", [tile_under_balcony(0), tile_under_balcony(1)], 1, True)
    far = Sheet("square_far", 640, 128)
    far.add("square.bg.far", [far_layer()], 1, True)
    mid = Sheet("square_mid", 480, 112)
    mid.add("square.bg.mid", [mid_layer()], 1, True)
    return [s, far, mid]
