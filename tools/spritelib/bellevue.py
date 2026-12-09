"""Bellevue (Level 6): glass towers, parking garages, office lobbies and a very clean sky.

Same drawing rules as the other places (one palette, a bold outlined platform tile so what you
can stand on never looks like backdrop). Poured garage concrete with a yellow parking stripe,
curtain-wall glass in the mid layer, a bright carpeted catwalk as the one-way platform, an
airy blue morning over a skyline of identical towers. Everything is generic: no logos, no
real company or building. Clips are named `bellevue.<market clip name>`; the game falls back
to the market's clip for any this file does not define.
"""
import random

from .canvas import Canvas, Rel, Sheet, rgb
from .enemies import WHITE, stars

T = 16
INK = rgb("#15202b")

# Garage concrete and steel
CONC = rgb("#9a9ea3")
CONC_HI = rgb("#c3c7cb")
CONC_LO = rgb("#6c7177")
CONC_DK = rgb("#4a4f55")
PARK = rgb("#f2f2ee")       # the parking-bay line
OIL = rgb("#52565c")
# Glass and trim
GLASS = rgb("#6fb7d4")
GLASS_HI = rgb("#b9e3f0")
GLASS_LO = rgb("#3f84a6")
FRAME = rgb("#2f3b46")
LEAF = rgb("#5fae5a")       # the lobby's one tasteful plant


def tile_solid_top(seed):
    """A garage slab edge: pale concrete, a painted bay line along the lip, a drip stain."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, CONC)
    rnd = random.Random(seed + 11)
    for _ in range(10):
        c.px(rnd.randint(0, 15), rnd.randint(4, 15), CONC_LO if rnd.random() < 0.6 else CONC_HI)
    c.rect(0, 0, T, 4, CONC_HI)
    c.hline(0, 0, T, rgb("#e3e6e8"))
    for x in range(T):
        if (x // 4 + seed) % 2 == 0:
            c.px(x, 2, PARK)
    c.hline(0, 4, T, CONC_DK)
    c.vline(15, 5, 11, CONC_LO)
    if seed == 1:
        c.rect(5, 8, 3, 2, OIL)
    return c


def tile_solid_mid(seed):
    """Below the slab: a curtain wall of tinted glass in dark mullions."""
    c = Canvas(T, T)
    c.rect(0, 0, T, T, GLASS_LO)
    c.rect(1, 1, 14, 14, GLASS)
    for k in range(6):  # a diagonal sheen
        c.px(3 + k + seed * 3, 3 + k, GLASS_HI)
        c.px(4 + k + seed * 3, 3 + k, GLASS_HI)
    c.vline(0, 0, T, FRAME)
    c.hline(0, 0, T, FRAME)
    c.vline(15, 0, T, rgb("#25303a"))
    return c


def tile_deck(variant):
    """A one-way platform: a bright lobby catwalk with a glass rail, outlined so it reads
    against the glassy backdrop."""
    c = Canvas(T, T)
    rug, rug_hi, rug_lo = rgb("#e0604f"), rgb("#f58f7c"), rgb("#9c3b30")
    c.rect(0, 1, T, 4, rug)
    c.hline(0, 1, T, rug_hi)
    c.hline(0, 4, T, rug_lo)
    for x in range(2 + variant * 4, T, 8):
        c.px(x, 2, rgb("#f6d9a0"))
        c.px(x + 1, 3, rgb("#f6d9a0"))
    c.hline(0, 0, T, INK)
    c.hline(0, 5, T, INK)
    for x in (1, 14):
        c.vline(x, 6, 6, rgb("#a9c7d4"))
        c.px(x, 6, rgb("#e4f4fa"))
    for x in range(T):
        c.px(x, 12, rgb("#0c141c", 80))
    return c


def mover_cart():
    """An office-park shuttle's roof, 48x8: white body, a blue stripe, a charging port."""
    c = Canvas(3 * T, 8)
    c.rect(0, 0, 3 * T, 8, rgb("#f2f4f4"))
    c.hline(0, 0, 3 * T, rgb("#ffffff"))
    c.rect(0, 3, 3 * T, 2, rgb("#2f7fc4"))
    c.hline(0, 5, 3 * T, rgb("#b8c2c6"))
    c.hline(0, 7, 3 * T, rgb("#2a3238"))
    for x in range(5, 3 * T - 5, 12):
        c.rect(x, 1, 6, 1, rgb("#c9d2d6"))
    return c


# ------------------------------------------------------------ backgrounds
def far_layer():
    """A skyline of identical glass towers under a clean blue morning. 640x128."""
    w, h = 640, 128
    c = Canvas(w, h)
    bands = [rgb("#7fb6dc"), rgb("#98c6e4"), rgb("#b2d6ec"), rgb("#cbe4f2"), rgb("#e1f0f8")]
    for y in range(h):
        i = min(y * len(bands) // h, len(bands) - 1)
        j = min(i + 1, len(bands) - 1)
        for x in range(w):
            c.px(x, y, bands[j] if (x + y) % 2 == 0 and (y * len(bands)) % h < len(bands) else bands[i])
    rnd = random.Random(62)
    base = h - 6
    x = 0
    while x < w:  # towers, each a little different and all the same
        tw = rnd.choice((22, 26, 30))
        th = rnd.randint(50, 100)
        tone = rnd.choice((rgb("#6f9bb8"), rgb("#7aa6c2"), rgb("#8bb2cb")))
        c.rect(x, base - th, tw, th, tone)
        c.vline(x, base - th, th, rgb("#587f99"))
        for wy in range(base - th + 4, base - 4, 6):
            for wx in range(x + 3, x + tw - 3, 5):
                c.px(wx, wy, rgb("#d8eef8") if (wx + wy) % 3 else rgb("#a9cde0"))
        if rnd.random() < 0.5:  # a crown
            c.rect(x + tw // 2 - 1, base - th - 6, 2, 6, rgb("#587f99"))
        x += tw + rnd.choice((2, 4, 6))
    c.rect(0, base, w, h - base, rgb("#5f8aa6"))
    return c


def mid_layer():
    """A parking garage with its ramps, a glass atrium, planters and a sculpture. 480x112."""
    w, h = 480, 112
    c = Canvas(w, h)
    # The garage: stacked decks with open sides and cars as coloured blocks.
    gx, gw = 20, 180
    c.rect(gx, h - 74, gw, 74, rgb("#7b8087"))
    for k in range(4):
        y = h - 74 + k * 18
        c.rect(gx, y, gw, 3, rgb("#a4a9ae"))
        c.rect(gx, y + 3, gw, 15, rgb("#585d64"))
        for cx in range(gx + 6, gx + gw - 14, 22):
            car = [rgb("#c4473d"), rgb("#3a6ea5"), rgb("#d8d8d2"), rgb("#2f343a")][(cx // 22 + k) % 4]
            c.rect(cx, y + 10, 14, 5, car)
            c.rect(cx + 3, y + 7, 8, 3, car)
    # The glass atrium, with a lone tasteful tree.
    ax = 250
    c.rect(ax, h - 62, 120, 62, rgb("#84c0da"))
    c.rect(ax, h - 62, 120, 3, FRAME)
    for gxx in range(ax, ax + 121, 20):
        c.vline(gxx, h - 62, 62, FRAME)
    for k in range(12):
        c.px(ax + 8 + k * 2, h - 56 + k * 2, rgb("#d8f0f8"))
    c.rect(ax + 56, h - 22, 8, 22, rgb("#6b4a35"))
    for k in range(14):
        c.rect(ax + 60 - k // 2 - 8, h - 38 + k, 16 + k // 2 * 1, 1, LEAF)
    # Planters and a bronze "Disruption" sphere on a plinth.
    for px_ in range(396, w - 10, 20):
        c.rect(px_, h - 14, 14, 14, rgb("#6e747a"))
        c.rect(px_ + 2, h - 22, 10, 8, LEAF)
    c.rect(432, h - 34, 20, 8, rgb("#444a50"))
    for k in range(9):
        c.rect(436 - k // 4 + 4, h - 48 + k, 12 + k // 2, 1, rgb("#d4a44c"))
        c.rect(436 - k // 4 + 4, h - 40 + k, 12 + (8 - k) // 2, 1, rgb("#b98a35"))
    return c


def ceo(pose, f):
    """The Tech CEO, 56x64; bottom-centre on its hitbox (28 wide, 46 tall; 26 slumped).

    A generic founder: a fleece vest over a plain tee, a headset mic, loafers, very white
    sneakers. It stands tall to burp its keynote and slumps over a dead laptop, stars
    circling, when it can be stomped. No logo, no real person."""
    c = Canvas(56, 64)
    r = Rel(c)
    vest, vest_lo = rgb("#3b5b86"), rgb("#2a4264")
    tee, skin, hair = rgb("#e8ecef"), rgb("#e3b48c"), rgb("#6b4a2e")
    pants = rgb("#4a4f57")
    if pose == "dormant":
        vest, vest_lo, tee = rgb("#2a3d57"), rgb("#1d2b3f"), rgb("#9aa2a8")
        skin, hair, pants = rgb("#a98466"), rgb("#4a3420"), rgb("#33373d")
    low = pose == "recover"
    swell = {"windup": 2 + (f % 2) * 2, "intro": 3}.get(pose, 0)
    if low:
        # Slumped forward over a dead laptop on a podium-height crate.
        r.rect(-12, -10, 24, 10, rgb("#8d939a"))
        r.rect(-12, -10, 24, 2, rgb("#c3c8cd"))
        r.rect(-8, -22, 16, 12, vest)
        r.rect(-8, -22, 4, 12, vest_lo)
        r.rect(-5, -23, 10, 3, tee)
        r.ellipse(8, -22, 6, 5, skin)
        r.rect(3, -27, 10, 3, hair)
        r.rect(9, -24, 1, 1, INK)
        r.rect(2, -8, 6, 6, rgb("#d9dde0"))   # the laptop, face down, one sad pixel
        stars(r, -30, f, 3)
        c.outline(INK)
        return c
    # Legs and sneakers.
    r.rect(-6, -16, 5, 16, pants)
    r.rect(1, -16, 5, 16, pants)
    r.rect(-8, -3, 8, 3, rgb("#f4f4f2"))
    r.rect(1, -3, 8, 3, rgb("#f4f4f2"))
    # Torso: tee under a fleece vest, arms wide as it keynotes.
    r.rect(-8, -34, 16, 20, tee)
    r.rect(-9, -34, 6, 20, vest)
    r.rect(3, -34, 6, 20, vest)
    r.rect(-9, -20, 18, 2, vest_lo)
    arm = 4 + swell
    r.rect(-8 - arm, -32, arm, 4, vest)
    r.rect(8, -32, arm, 4, vest)
    r.rect(-10 - arm, -32, 3, 4, skin)
    r.rect(8 + arm, -32, 3, 4, skin)
    # Head, hair, a headset mic and a mouth that opens to burp.
    r.ellipse(0, -41, 7, 7, skin)
    r.rect(-7, -49, 14, 4, hair)
    r.rect(-7, -46, 3, 4, hair)
    r.rect(4, -41, 1, 1, INK)
    r.rect(-4, -41, 1, 1, INK)
    r.rect(-7, -42, 1, 5, INK)
    r.rect(-7, -37, 6, 1, INK)             # the headset boom
    r.px(-1, -37, rgb("#d34a3d"))
    mw = {"windup": 5 + (f % 2) * 2, "intro": 7}.get(pose, 3)
    r.rect(-mw // 2, -37, mw, 2 + (1 if pose in ("windup", "intro") else 0), rgb("#4a1a14"))
    if pose == "hurt":
        stars(r, -52, f, 3)
    c.outline(INK)
    if pose == "hurt" and f % 2 == 0:
        c.tint(WHITE, 0.75)
    return c


def ceo_sheet():
    s = Sheet("ceo", 56, 64)
    s.add("boss.ceo.dormant", [ceo("dormant", 0)], 1, True)
    s.add("boss.ceo.intro", [ceo("intro", i) for i in range(2)], 6, True)
    s.add("boss.ceo.idle", [ceo("idle", i) for i in range(2)], 3, True)
    s.add("boss.ceo.windup", [ceo("windup", i) for i in range(2)], 8, True)
    s.add("boss.ceo.recover", [ceo("recover", i) for i in range(2)], 7, True)
    s.add("boss.ceo.hurt", [ceo("hurt", i) for i in range(2)], 12, True)
    s.add("boss.ceo.defeated", [ceo("defeated", 0)], 1, True)
    return s


def sheets():
    s = Sheet("bellevue_tiles", T, T)
    s.add("bellevue.tile.solid_top", [tile_solid_top(i) for i in range(2)], 1, True)
    s.add("bellevue.tile.solid_mid", [tile_solid_mid(i) for i in range(2)], 1, True)
    s.add("bellevue.tile.awning", [tile_deck(0), tile_deck(1)], 1, True)
    cart = Sheet("bellevue_cart", 3 * T, 8)
    cart.add("bellevue.tile.mover", [mover_cart()], 1, True)
    far = Sheet("bellevue_far", 640, 128)
    far.add("bellevue.bg.far", [far_layer()], 1, True)
    mid = Sheet("bellevue_mid", 480, 112)
    mid.add("bellevue.bg.mid", [mid_layer()], 1, True)
    return [s, cart, far, mid, ceo_sheet()]
