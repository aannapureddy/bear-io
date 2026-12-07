"""Seattle gags: the bronze market pig and the seagull that steals your lunch.

Frames are 32x24, drawn relative to the bottom-centre like every other character.
"""
from .canvas import Canvas, Rel, Sheet, rgb

INK = rgb("#1b1426")
WHITE = rgb("#ffffff")
BRONZE = rgb("#b07a3c")
BRONZE_DK = rgb("#7a4f24")
BRONZE_LT = rgb("#e0b062")
STONE = rgb("#6f7585")
STONE_LT = rgb("#8d94a6")
GULL = rgb("#eef1f6")
GULL_SHADE = rgb("#b9c0cf")
GULL_WING = rgb("#7f8799")
BEAK = rgb("#f0b429")


def pig(f):
    """A life-size bronze pig on a plinth: it faces left, and a coin slot catches the light."""
    c = Canvas(32, 24)
    r = Rel(c)
    r.rect(-10, -4, 20, 4, STONE)
    r.rect(-10, -4, 20, 1, STONE_LT)
    r.ellipse(0, -11, 9, 5, BRONZE)
    r.ellipse(-8, -11, 4, 4, BRONZE)
    r.rect(-13, -11, 3, 3, BRONZE_DK)          # snout
    r.px(-12, -10, INK)
    r.rect(-9, -16, 3, 3, BRONZE_DK)           # ear
    r.rect(-7, -7, 3, 3, BRONZE_DK)            # legs
    r.rect(4, -7, 3, 3, BRONZE_DK)
    r.rect(8, -14, 2, 2, BRONZE_DK)            # curly tail
    r.px(10, -15, BRONZE_DK)
    r.px(-9, -12, INK)                         # eye
    r.rect(-1, -16, 4, 1, INK)                 # coin slot
    r.rect(-4, -14, 6, 1, BRONZE_LT)           # the shine that rubbed off from petting
    if f % 2:
        r.px(-3, -17, WHITE)
        r.px(-4, -18, WHITE)
        r.px(-2, -18, WHITE)
        r.px(-3, -19, WHITE)
    c.outline(INK)
    return c


def gull(f, fish=False):
    """A seagull, flapping, facing left. With `fish`, a fish dangles from its beak."""
    c = Canvas(32, 24)
    r = Rel(c)
    up = f % 2 == 0
    r.ellipse(0, -12, 6, 3.5, GULL)            # body
    r.rect(-3, -10, 8, 1, GULL_SHADE)
    r.ellipse(-6, -14, 3, 2.5, GULL)           # head
    r.rect(-10, -14, 3, 1, BEAK)               # beak
    r.px(-7, -15, INK)                         # eye (a little smug)
    r.rect(6, -13, 4, 2, GULL_SHADE)           # tail
    if up:
        r.rect(-2, -20, 3, 7, GULL_WING)
        r.rect(1, -22, 3, 8, GULL)
    else:
        r.rect(-2, -12, 3, 6, GULL_WING)
        r.rect(1, -11, 3, 7, GULL)
    if fish:
        r.rect(-13, -12, 5, 2, rgb("#7fc4ff"))
        r.rect(-15, -13, 2, 4, rgb("#4f8fd1"))
        r.px(-9, -12, INK)
    c.outline(INK)
    return c


def sheets():
    s = Sheet("decor", 32, 24)
    s.add("decor.pig", [pig(0), pig(1)], 1, True)
    s.add("decor.gull", [gull(0), gull(1)], 8, True)
    s.add("decor.gull_fish", [gull(0, True), gull(1, True)], 8, True)
    return [s]
