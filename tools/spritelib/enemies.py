"""Burpins, pedestrians, the boss, pickups and projectiles.

Every clip is bottom-centre anchored on the hitbox. Poses mirror the enemy state
machines in crates/core/src/enemies.rs; each windup has a readable tell (flash, puff,
open mouth, cocked arm) so it reads at 1x.
"""
import math

from .canvas import Canvas, Rel, Sheet, rgb

INK = rgb("#1b1426")
WHITE = rgb("#ffffff")
GOLD = rgb("#ffd23f")
SKIN = rgb("#e6b88f")
SKIN_LO = rgb("#c0916a")


def stars(r, dy, frame, n=3, cx=0):
    """Stars circling a head (bonked, or the boss's stomp-me cue)."""
    for k in range(n):
        a = frame * 0.9 + k * 2.1
        r.rect(cx + round(math.cos(a) * 6) - 1, dy + round(math.sin(a) * 2), 2, 2, GOLD)


def eyes(r, dx, dy, spread, size=2, look=1, col=WHITE):
    for sx in (-spread, spread - size + 1):
        r.rect(dx + sx, dy, size + 1, size + 1, col)
        r.px(dx + sx + 1 + (1 if look > 0 else 0), dy + 1, INK)


# ---------------------------------------------------------------- crab
def crab(pose, f):
    c = Canvas(24, 20)
    r = Rel(c)
    red, lo = rgb("#e0412f"), rgb("#a82b20")
    gold = GOLD
    puff = 1 if pose == "windup" else 0
    col = gold if pose == "windup" and f % 2 == 1 else red
    if pose == "squashed":
        r.ellipse(0, -3, 8, 3, red)
        r.rect(-3, -4, 2, 1, INK)
        r.rect(2, -4, 2, 1, INK)
        c.outline(INK)
        return c
    r.ellipse(0, -7, 7 + puff, 5 + puff, col)
    for i, x in enumerate((-6, -3, 2, 5)):
        dy = -3 + ((i + f) % 2 if pose == "walk" else 0)
        r.rect(x, dy, 1, 3 - ((i + f) % 2 if pose == "walk" else 0), lo)
    up = -13 if pose in ("walk", "windup") else -9
    for s in (-1, 1):
        cx = s * 9 - (1 if s < 0 else 0) - (2 if s < 0 else 0)
        r.rect(s * 8 - (3 if s < 0 else 0), up + (f % 2 if pose == "walk" else 0), 4, 5, col)
        r.px(s * 8 + (0 if s > 0 else -1), up, INK)  # the pincer notch
        r.rect(s * 6 - (1 if s < 0 else 0), up + 4, 1, 3, lo)
    # Eyes on little stalks.
    for sx in (-4, 2):
        r.rect(sx, -13, 3, 4, WHITE)
        r.px(sx + 1, -12, INK)
        r.rect(sx + 1, -10, 1, 2, lo)
    if pose == "windup":
        r.rect(-3, -7, 6, 4, rgb("#4a0d0d"))
    elif pose == "rest":
        r.rect(-1, -5, 2, 2, rgb("#4a0d0d"))
    else:
        r.hline(-2, -5, 4, rgb("#6b1a14"))
    c.outline(INK)
    return c


def crab_sheet():
    s = Sheet("crab", 24, 20)
    s.add("enemy.crab.walk", [crab("walk", i) for i in range(2)], 4, True)
    s.add("enemy.crab.windup", [crab("windup", i) for i in range(2)], 10, True)
    s.add("enemy.crab.rest", [crab("rest", 0)], 1, True)
    s.add("enemy.crab.squashed", [crab("squashed", 0)], 1, True)
    return s


# ---------------------------------------------------------------- octopus (small)
def octopus(pose, f):
    c = Canvas(24, 24)
    r = Rel(c)
    body, hi = rgb("#8c4fc0"), rgb("#b184dc")
    flash = pose == "windup" and f % 2 == 1
    col = rgb("#d9a4ff") if flash else body
    if pose == "squashed":
        r.ellipse(0, -3, 9, 3, body)
        c.outline(INK)
        return c
    puff = 2 if pose == "windup" else 0
    droop = 1 if pose == "recover" else 0
    r.ellipse(0, -9 + droop, 7 + puff, 6, col)
    r.rect(-5 - puff, -8 + droop, 10 + puff * 2, 3, col)
    r.px(-3, -13 + droop, hi)
    r.px(-2, -13 + droop, hi)
    # Tentacles: four, swaying.
    for i, x in enumerate((-6, -3, 0, 3)):
        sway = ((i + f) % 2) if pose != "recover" else 0
        r.rect(x, -5 + droop, 3, 5 - droop, col)
        r.rect(x + sway, -2, 2, 2, col)
    # Cheeks puff out on the windup; eyes droop on recover.
    if pose == "windup":
        r.rect(-9, -8, 3, 5, col)
        r.rect(6, -8, 3, 5, col)
    ey = -10 + droop
    for sx in (-5, 1):
        r.rect(sx, ey, 4, 4 if pose != "recover" else 2, WHITE)
        r.rect(sx + 2, ey + 1, 1, 2 if pose != "recover" else 1, INK)
    if pose == "windup":
        r.rect(-2, -5, 4, 2, rgb("#3a0f55"))
    c.outline(INK)
    return c


def octopus_sheet():
    s = Sheet("octopus", 24, 24)
    s.add("enemy.octopus.walk", [octopus("walk", i) for i in range(2)], 3, True)
    s.add("enemy.octopus.windup", [octopus("windup", i) for i in range(2)], 10, True)
    s.add("enemy.octopus.rest", [octopus("recover", 0)], 1, True)
    s.add("enemy.octopus.squashed", [octopus("squashed", 0)], 1, True)
    return s


# ---------------------------------------------------------------- spider
def spider(pose, f):
    c = Canvas(24, 20)
    r = Rel(c)
    body, lo = rgb("#3a3450"), rgb("#2a2540")
    flash = pose == "windup" and f % 2 == 0
    col = rgb("#a9a5c4") if flash else body
    if pose == "squashed":
        r.ellipse(0, -2, 7, 2, body)
        c.outline(INK)
        return c
    j = (f % 2) if pose == "shake" else 0
    r.ellipse(j, -6, 5, 4, col)
    r.ellipse(j, -3, 3, 2, col)
    # Eight legs: four a side, bent, kicking when climbing/dropping.
    for side in (-1, 1):
        for i in range(4):
            lift = -(2 if pose in ("drop",) else 0) + ((i + f) % 2 if pose == "climb" else 0)
            x0 = side * 4
            r.px(j + x0, -7 + i + lift, lo)
            r.px(j + x0 + side, -8 + i + lift, lo)
            r.px(j + x0 + side * 2, -8 + i + lift, lo)
            r.px(j + x0 + side * 3, -6 + i * 1 + lift, lo)
            r.px(j + x0 + side * 4, -4 + lift, lo)
    for sx in (-3, 1):
        r.rect(j + sx, -8, 2, 2, rgb("#ff4d4d"))
    if pose == "windup":
        r.rect(-3, -4, 6, 3, WHITE)  # a web-ball in its open mouth
    else:
        r.px(j - 1, -3, WHITE)
        r.px(j + 1, -3, WHITE)
    c.outline(INK)
    return c


def spider_sheet():
    s = Sheet("spider", 24, 20)
    s.add("enemy.spider.walk", [spider("walk", 0)], 1, True)
    s.add("enemy.spider.shake", [spider("shake", i) for i in range(2)], 20, True)
    s.add("enemy.spider.drop", [spider("drop", 0)], 1, True)
    s.add("enemy.spider.climb", [spider("climb", i) for i in range(2)], 8, True)
    s.add("enemy.spider.windup", [spider("windup", i) for i in range(2)], 10, True)
    s.add("enemy.spider.squashed", [spider("squashed", 0)], 1, True)
    return s


# ---------------------------------------------------------------- pedestrians
def head_and_torso(r, lean, hair, coat, coat_lo, hy):
    r.rect(-5 + lean, hy + 6, 10, 9, coat)
    r.hline(-5 + lean, hy + 6, 10, coat_lo)
    r.ellipse(lean, hy + 3, 4.5, 4.5, SKIN)
    r.rect(-4 + lean, hy - 1, 9, 3, hair)


def junkie(pose, f):
    """The sleepy, coffee-crashed pedestrian: rumpled coat, bed-head, eye bags, a cold cup."""
    c = Canvas(24, 28)
    r = Rel(c)
    coat, coat_lo = rgb("#7a6a4a"), rgb("#574a33")
    hair = rgb("#4a3626")
    pose_dy = 0
    lean = 0
    if pose == "nod":
        lean = 2  # head tipped forward
        pose_dy = 3
    if pose == "lunge":
        lean = 3
    hy = -16 + pose_dy
    # Legs
    walk = pose in ("walk", "shuffle")
    for i, x in enumerate((-4, 1)):
        off = ((i + f) % 2) if walk else 0
        r.rect(x, -4 + off, 3, 4 - off, rgb("#3b3a52"))
        r.rect(x, -1, 4, 1, INK)
    head_and_torso(r, lean, hair, coat, coat_lo, hy)
    # Bed-head tufts.
    r.px(-3 + lean, hy - 2, hair)
    r.px(1 + lean, hy - 2, hair)
    r.px(3 + lean, hy - 1, hair)
    # Face: heavy-lidded, with eye bags.
    ex = 1 + lean
    if pose == "wake":
        for sx in (-2, 2):
            r.rect(ex + sx, hy + 2, 2, 3, WHITE)
            r.px(ex + sx + 1, hy + 3, INK)
    elif pose == "bonked":
        for sx in (-2, 2):
            r.px(ex + sx, hy + 2, INK)
            r.px(ex + sx + 1, hy + 3, INK)
            r.px(ex + sx + 1, hy + 2, INK)
            r.px(ex + sx, hy + 3, INK)
    else:
        for sx in (-2, 2):
            r.hline(ex + sx, hy + 3, 2, INK)  # lids half shut
            r.px(ex + sx, hy + 4, rgb("#9a7a8a"))  # eye bags
            r.px(ex + sx + 1, hy + 4, rgb("#9a7a8a"))
    r.hline(ex - 1, hy + 6 - 1, 3, rgb("#7a4a3a"))
    # A cold paper coffee cup in one hand.
    arm_y = hy + 9 + (1 if pose == "nod" else 0)
    cup_x = 4 + lean + (2 if pose == "lunge" else 0)
    r.rect(cup_x, arm_y - 1, 4, 5, rgb("#f2efe8"))
    r.rect(cup_x, arm_y + 1, 4, 2, rgb("#a8743c"))
    if pose == "lunge":
        r.rect(cup_x - 3, arm_y, 4, 2, SKIN)
    if pose == "nod":
        z = (f % 2) * 2
        r.hline(5, hy - 6 - z, 4, WHITE)
        r.px(7, hy - 5 - z, WHITE)
        r.hline(5, hy - 4 - z, 4, WHITE)
    if pose == "wake":
        r.rect(-1, hy - 9, 2, 5, GOLD)
        r.rect(-1, hy - 3, 2, 2, GOLD)
    if pose == "bonked":
        stars(r, hy - 3, f)
    c.outline(INK)
    return c


def junkie_sheet():
    s = Sheet("junkie", 24, 28)
    s.add("enemy.junkie.walk", [junkie("walk", i) for i in range(2)], 4, True)
    s.add("enemy.junkie.nod", [junkie("nod", i) for i in range(2)], 2, True)
    s.add("enemy.junkie.wake", [junkie("wake", 0)], 1, True)
    s.add("enemy.junkie.lunge", [junkie("lunge", i) for i in range(2)], 8, True)
    s.add("enemy.junkie.bonked", [junkie("bonked", i) for i in range(2)], 8, True)
    s.add("enemy.junkie.shuffle", [junkie("walk", i) for i in range(2)], 4, True)
    return s


def techbro(pose, f):
    c = Canvas(32, 28)
    r = Rel(c)
    vest, shirt = rgb("#2f4a73"), rgb("#dfe6ef")
    hair = rgb("#1d1510")
    riding = pose in ("charge", "skid", "walk")
    lean = 2 if pose == "charge" else (-2 if pose == "skid" else 0)
    steel = rgb("#aab0bc")
    if riding:
        r.rect(-9, -3, 18, 2, steel)
        r.rect(-9, -2, 4, 2, INK)
        r.rect(6, -2, 4, 2, INK)
        r.rect(7 if pose != "skid" else -9, -15, 1, 13, steel)  # handlebar post
        r.rect(5 if pose != "skid" else -9, -16, 5, 1, steel)
        r.rect(-3, -9, 3, 6, rgb("#33324a"))  # legs on the deck
        r.rect(2, -9, 3, 6, rgb("#33324a"))
    else:
        for i, x in enumerate((-4, 1)):
            off = ((i + f) % 2) if pose in ("shuffle",) else 0
            r.rect(x, -5 + off, 3, 5 - off, rgb("#33324a"))
    r.rect(-5 + lean, -18, 10, 9, vest)
    r.rect(-2 + lean, -18, 4, 5, shirt)
    r.ellipse(lean, -21, 4.5, 4.5, SKIN)
    r.rect(-4 + lean, -26, 9, 3, hair)
    r.rect(-3 + lean, -27, 6, 1, hair)  # gelled up
    r.px(5 + lean, -21, rgb("#ffffff"))  # an earbud
    ex = 1 + lean
    if pose == "bonked":
        for sx in (-2, 2):
            r.px(ex + sx, -22, INK)
            r.px(ex + sx + 1, -21, INK)
        stars(r, -29, f)
    else:
        for sx in (-2, 2):
            r.rect(ex + sx, -22, 2, 2, INK)
    if pose == "charge":
        for k in range(3):
            r.hline(-14 - k * 3, -8 - k * 3, 5, rgb("#ffffff"))  # speed lines
    if pose == "skid":
        sp = (f % 3)
        r.rect(9 + sp, -3 - sp, 2, 2, GOLD)
        r.rect(12 + sp, -1, 2, 1, WHITE)
    c.outline(INK)
    return c


def techbro_sheet():
    s = Sheet("techbro", 32, 28)
    s.add("enemy.techbro.walk", [techbro("walk", 0)], 1, True)
    s.add("enemy.techbro.charge", [techbro("charge", i) for i in range(2)], 8, True)
    s.add("enemy.techbro.skid", [techbro("skid", i) for i in range(3)], 12, True)
    s.add("enemy.techbro.bonked", [techbro("bonked", i) for i in range(2)], 8, True)
    s.add("enemy.techbro.shuffle", [techbro("shuffle", i) for i in range(2)], 4, True)
    return s


def thrower(kind, pose, f):
    """Barista (green apron, cap, latte) or fishmonger (yellow slicker, hat, fish)."""
    c = Canvas(24, 28)
    r = Rel(c)
    barista = kind == "barista"
    sailor = kind == "sailor"
    apron = {"barista": rgb("#2f7a4f"), "sailor": rgb("#23406b")}.get(kind, rgb("#e8c93a"))
    apron_lo = {"barista": rgb("#1f5a38"), "sailor": rgb("#172c4c")}.get(kind, rgb("#b89a22"))
    cap = {"barista": rgb("#3a2a1c"), "sailor": rgb("#f4f4f4")}.get(kind, rgb("#f2d84a"))
    shirt = {"barista": rgb("#e9e6df"), "sailor": rgb("#e9eef5")}.get(kind, rgb("#5a8fb5"))
    walk = pose == "shuffle"  # they stand their ground; only a bonked one shuffles off
    for i, x in enumerate((-4, 1)):
        off = ((i + f) % 2) if walk else 0
        r.rect(x, -5 + off, 3, 5 - off, rgb("#33324a") if barista else rgb("#6b5a2a"))
        r.rect(x, -1, 4, 1, INK)
    r.rect(-5, -16, 10, 11, shirt)
    r.rect(-5, -13, 10, 8, apron)
    r.hline(-5, -13, 10, apron_lo)
    if sailor:
        for k in range(0, 10, 2):
            r.rect(-5 + k, -16, 1, 3, rgb("#3a64a8"))  # a striped shirt above the jacket
    r.ellipse(0, -19, 4.5, 4.5, SKIN)
    r.rect(-5, -24, 10, 3, cap)
    r.rect(-5 if not barista else -4, -22, 11, 1, cap)  # a brim
    ex = 1
    if pose == "bonked":
        for sx in (-2, 2):
            r.px(ex + sx, -20, INK)
            r.px(ex + sx + 1, -19, INK)
        stars(r, -27, f)
    else:
        for sx in (-2, 2):
            r.rect(ex + sx, -20, 2, 2, INK)
    # The throwing arm: cocked up on the windup, forward on the rest/throw, else down.
    hold_up = pose == "windup"
    hx, hy = (4, -26) if hold_up else (5, -11)
    if pose == "rest":
        hx, hy = (8, -15)
    r.rect(4, hy + 2 if hold_up else -14, 2, 8 if not hold_up else 8, shirt)
    if pose != "rest" or True:
        if sailor:
            # An anchor: ring, shaft, stock and flukes.
            steel = rgb("#4b5563")
            r.rect(hx + 1, hy - 3, 3, 1, steel)
            r.rect(hx + 2, hy - 2, 1, 8, steel)
            r.rect(hx - 1, hy - 1, 7, 1, steel)
            r.rect(hx - 1, hy + 5, 7, 1, steel)
            r.rect(hx - 1, hy + 3, 1, 3, steel)
            r.rect(hx + 5, hy + 3, 1, 3, steel)
        elif barista:
            r.rect(hx, hy - 1, 5, 6, WHITE)
            r.rect(hx, hy - 1, 5, 2, rgb("#7a4a22"))
            if hold_up:
                r.px(hx + 1, hy - 4, rgb("#e8f4ff"))
                r.px(hx + 3, hy - 3, rgb("#e8f4ff"))
        else:
            fish = rgb("#8fb4d6")
            r.rect(hx - 1, hy, 9, 4, fish)
            r.rect(hx + 7, hy - 1, 3, 6, fish)
            r.px(hx + 1, hy + 1, INK)
            r.hline(hx + 1, hy + 3, 5, rgb("#d6e8f5"))
    c.outline(INK)
    return c


def thrower_sheet(kind):
    s = Sheet(kind, 24, 28)
    s.add(f"enemy.{kind}.walk", [thrower(kind, "walk", i) for i in range(2)], 3, True)
    s.add(f"enemy.{kind}.windup", [thrower(kind, "windup", i) for i in range(2)], 8, True)
    s.add(f"enemy.{kind}.rest", [thrower(kind, "rest", 0)], 1, True)
    s.add(f"enemy.{kind}.bonked", [thrower(kind, "bonked", i) for i in range(2)], 8, True)
    s.add(f"enemy.{kind}.shuffle", [thrower(kind, "shuffle", i) for i in range(2)], 4, True)
    return s


# ---------------------------------------------------------------- the boss
def boss(pose, f):
    """Giant Burping Octopus, 72x64; bottom-centre on its hitbox (48 wide)."""
    c = Canvas(72, 64)
    r = Rel(c)
    body, hi, lo = rgb("#9e3a9c"), rgb("#c46bc0"), rgb("#6e2470")
    if pose == "recover":
        body, hi, lo = rgb("#cf84cc"), rgb("#e6b0e2"), rgb("#9e5a9c")
    if pose == "dormant":
        body, hi, lo = rgb("#4a2350"), rgb("#5a2d62"), rgb("#34173a")
    low = pose == "recover"
    swell = {"windup": 3 + (f % 2), "intro": 3, "burp": 5}.get(pose, 0)
    cy = -16 if low else -28
    rx, ry = (25, 12) if low else (22 + swell, 17 + swell)
    # Tentacle feet along the floor, splayed when slumped.
    n = 6
    for i in range(n):
        x = -24 + i * 9
        sway = ((i + f) % 2) if pose in ("idle", "dormant") else 0
        h = 8 if not low else 5
        r.rect(x - (2 if low and i < 3 else 0) + (2 if low and i >= 3 else 0), -h, 7, h, body)
        r.rect(x + sway, -2, 6, 2, body)
        r.px(x + 2, -h + 1, hi)
    r.ellipse(0, cy, rx, ry, body)
    r.ellipse(-6, cy - ry // 2, rx // 3, ry // 4, hi)  # a shine
    r.hline(-rx + 4, cy + ry - 3, rx * 2 - 8, lo)
    # Eyes: wide and glaring while awake, droopy while slumped.
    ey = cy - 4 if not low else cy - 3
    for sx in (-13, 3):
        if pose == "hurt":
            for k in range(6):
                r.px(sx + k, ey + k, INK)
                r.px(sx + 5 - k, ey + k, INK)
        elif pose == "defeated":
            for k in range(5):
                r.px(sx + 2 + round(math.cos(k) * 3), ey + 3 + round(math.sin(k) * 3), INK)
            r.rect(sx + 1, ey + 2, 3, 3, WHITE)
            r.px(sx + 2, ey + 3, INK)
        else:
            h = 5 if low else 10
            r.rect(sx, ey, 10, h, WHITE)
            r.rect(sx + 4, ey + (1 if low else 3), 3, h - (2 if low else 5), INK)
            if low:
                r.hline(sx, ey - 1, 10, lo)  # heavy lids
    # Mouth: opens through the windup, wide on burp/intro, a small wobble when slumped.
    mouth_w, mouth_h = {"windup": (12, 4 + 3 * (f % 2) + 4), "intro": (16, 9), "burp": (18, 12)}.get(
        pose, (10, 3) if not low else (8, 2)
    )
    r.rect(-mouth_w // 2, cy + ry - 6 - mouth_h, mouth_w, mouth_h, rgb("#2a0620"))
    if pose in ("windup", "intro", "burp"):
        r.rect(-mouth_w // 2 + 2, cy + ry - 6 - mouth_h + mouth_h - 3, mouth_w - 4, 2, rgb("#ff6b8a"))
    if pose == "recover":
        stars(r, cy - ry - 4, f, 3)
    c.outline(INK)
    if pose == "hurt" and f % 2 == 0:
        c.tint(WHITE, 0.75)
    return c


def boss_sheet():
    s = Sheet("boss", 72, 64)
    s.add("boss.dormant", [boss("dormant", 0)], 1, True)
    s.add("boss.intro", [boss("intro", i) for i in range(2)], 6, True)
    s.add("boss.idle", [boss("idle", i) for i in range(2)], 3, True)
    s.add("boss.windup", [boss("windup", i) for i in range(2)], 8, True)
    s.add("boss.recover", [boss("recover", i) for i in range(2)], 7, True)
    s.add("boss.hurt", [boss("hurt", i) for i in range(2)], 12, True)
    s.add("boss.defeated", [boss("defeated", 0)], 1, True)
    return s


# ---------------------------------------------------------------- pickups
def item(kind, f):
    c = Canvas(16, 16)
    r = Rel(c)
    if kind == "durpin":  # a spotted market mushroom
        r.ellipse(0, -9, 6, 4, rgb("#d9533a"))
        r.rect(-6, -9, 12, 2, rgb("#d9533a"))
        r.rect(-3, -7, 6, 5, rgb("#f1e6d2"))
        r.rect(-3, -3, 6, 2, rgb("#d2c3a8"))
        for x, y in ((-4, -10), (1, -11), (3, -9)):
            r.rect(x, y, 2, 2, WHITE)
    elif kind == "milk":
        r.rect(-2, -12, 4, 3, rgb("#3f6fe0"))
        r.rect(-4, -9, 8, 9, rgb("#f6f8ff"))
        r.rect(-4, -9, 8, 1, rgb("#cfd8ee"))
        r.rect(-2, -5, 4, 3, rgb("#7fb0ff"))
        r.px(-3, -7, WHITE)
    elif kind == "binky":
        r.ellipse(0, -8, 5.5, 3.5, rgb("#ff7ab6"))
        r.rect(-2, -5, 4, 4, rgb("#ffd23f"))
        r.rect(-1, -12, 2, 3, rgb("#ffd23f"))
        r.px(-3, -9, WHITE)
        if f % 2:
            r.px(5, -12, WHITE)
            r.px(-6, -5, WHITE)
    elif kind == "golden_bean":  # a bean that glints gold
        r.ellipse(0, -7, 3.6, 5.5, rgb("#e0a615"))
        r.ellipse(0, -7, 2.4, 4.2, rgb("#ffd23f"))
        for k in range(8):
            r.px(-1 + round(math.sin(k / 2) * 1.2), -11 + k, rgb("#a8700a"))
        r.px(-2, -10, WHITE)
        if f % 2:
            r.px(4, -12, WHITE)
            r.px(-5, -4, WHITE)
            r.px(5, -5, rgb("#fff3b0"))
    elif kind == "umbrella":  # a teal brolly with a hooked handle
        for dx in range(-7, 8):
            top = -13 + round((dx * dx) / 9)
            r.rect(dx, top, 1, -6 - top + 0, rgb("#2fa8b8") if (dx // 3) % 2 == 0 else rgb("#1d7f8e"))
        r.rect(0, -7, 1, 7, rgb("#e8e1d0"))
        r.rect(-2, -1, 2, 1, rgb("#e8e1d0"))
        r.rect(-2, -2, 1, 1, rgb("#e8e1d0"))
        if f % 2:
            r.px(-4, -12, WHITE)
    else:  # bean
        r.ellipse(0, -7, 3.2, 5, rgb("#6b4223"))
        for k in range(8):
            r.px(-1 + round(math.sin(k / 2) * 1.2), -11 + k, rgb("#d9b48a"))
        if f % 2:
            r.px(2, -11, WHITE)
    c.outline(INK)
    return c


def item_sheet():
    s = Sheet("items", 16, 16)
    s.add("item.durpin", [item("durpin", 0)], 1, True)
    s.add("item.milk", [item("milk", 0)], 1, True)
    s.add("item.binky", [item("binky", i) for i in range(2)], 4, True)
    s.add("item.bean", [item("bean", i) for i in range(2)], 2, True)
    s.add("item.golden_bean", [item("golden_bean", i) for i in range(2)], 3, True)
    s.add("item.umbrella", [item("umbrella", i) for i in range(2)], 3, True)
    return s


# ---------------------------------------------------------------- projectiles
def fx(kind, f):
    c = Canvas(32, 24)
    r = Rel(c)
    if kind == "bubble":
        r.ellipse(0, -5, 5, 5, rgb("#9fd8ff"))
        r.ellipse(0, -5, 3, 3, rgb("#d6f0ff"))
        r.px(-2, -8, WHITE)
        r.px(-1, -8, WHITE)
        c.outline(rgb("#3a7fbf"))
        return c
    if kind == "ink":
        r.ellipse(0, -4, 4, 4, rgb("#1e0c38"))
        r.px(-1, -6, rgb("#8c4fc0"))
        c.outline(rgb("#0c0418"))
        return c
    if kind == "web":
        col = rgb("#f0f2ff")
        r.ellipse(0, -8, 8, 8, (240, 242, 255, 90))
        r.hline(-8, -8, 16, col)
        r.vline(0, -16, 16, col)
        for k in range(-5, 6):
            r.px(k, -8 + k, col)
            r.px(k, -8 - k, col)
        return c
    if kind == "scooter":
        steel = rgb("#aab0bc")
        r.rect(-7, -3, 14, 2, steel)
        r.rect(-7, -3, 3, 3, INK)
        r.rect(4, -3, 3, 3, INK)
        r.rect(3, -9 + (f % 2), 1, 6, steel)
        c.outline(INK)
        return c
    if kind == "rock":
        rock, hi, lo = rgb("#7c7a84"), rgb("#a5a3ae"), rgb("#4e4c56")
        r.ellipse(0, -6, 6, 6, rock)
        r.rect(-5, -9, 4, 2, hi)
        r.rect(1, -4, 4, 3, lo)
        r.px(-2 + (f % 2), -2, lo)
        c.outline(INK)
        return c
    if kind == "rider":
        r.rect(-6, -3, 12, 2, rgb("#aab0bc"))
        r.rect(-6, -3, 3, 3, INK)
        r.rect(3, -3, 3, 3, INK)
        r.rect(0, -8, 4, 5, rgb("#3a6ea5"))
        r.rect(1, -11, 3, 3, rgb("#e8b98a"))
        r.rect(1 + (f % 2), -12, 3, 1, rgb("#2f343a"))
        c.outline(INK)
        return c
    if kind == "slide":
        r.rect(-5, -8, 10, 8, WHITE)
        r.rect(-4, -4, 2, 3, rgb("#2f7fc4"))
        r.rect(-1, -6, 2, 5, rgb("#e0604f"))
        r.rect(2, -3, 2, 2, rgb("#5fae5a"))
        c.outline(INK)
        return c
    if kind == "latte":
        r.rect(-4, -7, 8, 7, WHITE)
        r.rect(-4, -7, 8, 2, rgb("#7a4a22"))
        r.px(-2, -10, (240, 248, 255, 200))
        r.px(0, -9 - (f % 2), (240, 248, 255, 200))
        c.outline(INK)
        return c
    if kind == "puddle":
        r.rect(-8, -4, 16, 4, rgb("#6b4223"))
        r.hline(-5, -4, 6, rgb("#b98a5a"))
        r.px(-8, -4, (0, 0, 0, 0))
        return c
    if kind == "fish":
        fish = rgb("#8fb4d6")
        r.rect(-6, -6, 9, 5, fish)
        r.rect(3, -7, 4, 7, fish)
        r.px(-5, -5, INK)
        r.hline(-4, -2, 6, rgb("#d6e8f5"))
        c.outline(INK)
        return c
    if kind == "flop":
        # A big fish, flopping: 24 wide to match the platform hitbox.
        fish = rgb("#8fb4d6")
        arch = (f % 2)
        r.ellipse(-2, -4 - arch, 10, 3.5, fish)
        r.rect(7, -8 + arch * 2, 5, 8 - arch * 2, fish)
        r.px(-9, -5 - arch, INK)
        r.hline(-7, -2 - arch, 11, rgb("#d6e8f5"))
        r.rect(-2, -9 - arch, 5, 2, rgb("#5a86ad"))  # dorsal fin
        c.outline(INK)
        return c
    if kind == "anchor":
        steel, lo = rgb("#6b7686"), rgb("#3b4350")
        r.rect(-1, -10, 2, 9, steel)  # shaft
        r.rect(-3, -9, 6, 1, steel)  # stock
        r.rect(-2, -11, 4, 1, lo)  # ring
        r.px(-2, -10, lo)
        r.px(1, -10, lo)
        r.rect(-5, -4, 2, 2, lo)  # flukes
        r.rect(3, -4, 2, 2, lo)
        r.rect(-4, -2, 9, 1, steel)
        c.outline(INK)
        return c
    if kind == "scurrier":
        # A rat in full flight, facing right: stretched out, tail streaming, legs a blur.
        fur, shade, pink = rgb("#7d6b60"), rgb("#54463f"), rgb("#e8909a")
        r.ellipse(-1, -3, 5, 2.5, fur)
        r.ellipse(4, -3, 2.5, 2, fur)
        r.px(6, -3, pink)
        r.px(5, -4, INK)
        r.rect(3, -6, 2, 2, fur)
        r.rect(-9 + (f % 2), -2, 4, 1, pink)
        r.rect(-3 + (f % 2) * 3, -1, 3, 1, shade)
        r.rect(2 - (f % 2) * 3, -1, 2, 1, shade)
        c.outline(INK)
        return c
    if kind == "stink":
        # A fat green cloud with wavy fumes and a sour face.
        gas, gas_lo, gas_hi = rgb("#8bbd3c"), rgb("#5f8a28"), rgb("#c3e66e")
        wob = f % 2
        for dx, dy, rad in ((-4, -7, 5), (3, -8, 5), (0, -5, 6), (-6, -4, 3.5), (6, -4, 3.5)):
            r.ellipse(dx, dy - wob * (1 if dx > 0 else 0), rad, rad - 1, gas)
        r.ellipse(-2, -9, 3, 2, gas_hi)
        r.hline(-7, -2, 14, gas_lo)
        r.px(-2, -7, INK)
        r.px(2, -7, INK)
        r.hline(-2, -4, 4, INK)
        for k in (-5, 0, 5):
            r.px(k, -12 - ((k + f) % 3), gas_hi)
        c.outline(rgb("#2f4a14"))
        return c
    if kind == "webglob":
        r.ellipse(0, -4, 4, 4, rgb("#f0f2ff"))
        r.rect(-1, -5, 3, 3, rgb("#a8b0f0"))
        c.outline(rgb("#6a70b0"))
        return c
    if kind == "webpuddle":
        col = rgb("#e6e8ff")
        r.rect(-12, -3, 24, 3, (230, 232, 255, 200))
        for k in range(5):
            r.rect(-10 + k * 5, -5, 1, 3, col)
        return c
    raise ValueError(kind)


def fx_sheet():
    s = Sheet("fx", 32, 24)
    for name, n, fps in (("bubble", 1, 1), ("ink", 1, 1), ("web", 1, 1), ("scooter", 2, 10), ("latte", 2, 6),
                         ("puddle", 1, 1), ("fish", 1, 1), ("flop", 2, 6), ("webglob", 1, 1), ("webpuddle", 1, 1),
                         ("anchor", 1, 1), ("scurrier", 2, 10), ("stink", 2, 5), ("slide", 1, 1), ("rider", 2, 10), ("rock", 2, 8)):
        s.add(f"fx.{name}", [fx(name, i) for i in range(n)], fps, True)
    return s


# ---------------------------------------------------------------- rat (Pioneer Square)
def rat(pose, f):
    """A sewer rat facing right, 12x8 hitbox, bottom-centre anchored."""
    c = Canvas(24, 14)
    r = Rel(c)
    fur, shade = rgb("#7d6b60"), rgb("#54463f")
    belly, pink = rgb("#b9a79a"), rgb("#e8909a")
    if pose == "squashed":
        r.ellipse(0, -2, 7, 2, fur)
        r.rect(-11, -1, 5, 1, pink)  # the tail, flat out
        r.rect(3, -3, 2, 1, INK)
        c.outline(INK)
        return c
    run = pose == "lunge"
    # Body: long and low; stretched out when running.
    if run:
        r.ellipse(-1, -4, 7, 3, fur)
        r.rect(-12 + (f % 2), -3, 6, 1, pink)  # tail streaming
    else:
        r.ellipse(-1, -4, 6, 3, fur)
        r.rect(-11, -3 - (f % 2 if pose == "walk" else 0), 5, 1, pink)
    r.rect(-5, -2, 7, 1, belly)
    # Head with a pointed snout on the right.
    r.ellipse(6, -5, 3, 2, fur)
    r.rect(9, -5, 2, 1, pink)  # the nose
    r.px(7, -6, INK)  # the eye
    if pose == "windup":
        # Ears straight up and mouth open: the squeak.
        r.rect(4, -10, 2, 4, fur)
        r.px(5, -9, pink)
        r.rect(7, -9, 2, 3, fur)
        r.px(8, -8, pink)
        r.rect(8, -4, 3, 1, INK)
        r.rect(12, -8, 1, 1, WHITE)  # a squeak mark
        r.rect(13, -6, 1, 1, WHITE)
    else:
        r.rect(4, -8, 2, 2, fur)
        r.px(5, -7, pink)
    # Legs: a scurry cycle, or splayed and flat when running.
    if run:
        r.rect(-5 + (f % 2) * 3, -1, 3, 1, shade)
        r.rect(2 - (f % 2) * 3, -1, 3, 1, shade)
    elif pose == "walk":
        r.rect(-4 + (f % 2) * 2, -1, 1, 1, shade)
        r.rect(2 - (f % 2) * 2, -1, 1, 1, shade)
        r.rect(-1, -1, 1, 1, shade)
    else:
        r.rect(-3, -1, 1, 1, shade)
        r.rect(2, -1, 1, 1, shade)
    c.outline(INK)
    return c


def rat_sheet():
    s = Sheet("rat", 24, 14)
    s.add("enemy.rat.walk", [rat("walk", i) for i in range(2)], 5, True)
    s.add("enemy.rat.windup", [rat("windup", i) for i in range(2)], 10, True)
    s.add("enemy.rat.lunge", [rat("lunge", i) for i in range(2)], 4, True)
    s.add("enemy.rat.rest", [rat("rest", 0)], 1, True)
    s.add("enemy.rat.squashed", [rat("squashed", 0)], 1, True)
    return s


# ---------------------------------------------------------------- seagull (Docks)
def seagull(pose, f):
    """The dive-bomber, facing right. Its hitbox is 14x10, bottom-centre anchored."""
    c = Canvas(30, 24)
    r = Rel(c)
    body, shade = rgb("#f4f6f8"), rgb("#c3cad3")
    wing, wing_tip = rgb("#9aa6b4"), rgb("#4b5563")
    beak, foot = rgb("#f2a22d"), rgb("#e0742a")
    if pose == "squashed":
        r.ellipse(0, -2, 8, 2, body)
        r.rect(-9, -3, 5, 1, wing)
        r.rect(5, -3, 3, 1, beak)
        r.px(2, -3, INK)
        c.outline(INK)
        return c
    diving = pose == "drop"
    # Body: a plump teardrop with a tail on the left and a head on the right.
    if diving:
        r.ellipse(1, -5, 6, 3, body)
        r.rect(-8, -7, 4, 2, shade)  # tail streaming behind
        r.ellipse(6, -4, 3, 3, body)
        r.rect(8, -3, 4, 2, beak)  # beak pointed down and forward
        r.px(6, -5, INK)
    else:
        r.ellipse(0, -5, 6, 4, body)
        r.rect(-8, -6, 4, 2, shade)
        r.ellipse(5, -8, 3, 3, body)
        r.rect(7, -8, 4, 2, beak)
        r.px(6, -9, INK)
        r.rect(-1, -1, 1, 2, foot)
        r.rect(2, -1, 1, 2, foot)
    # Wings: flapping up and down; swept back in the dive; spread flat when skimming.
    if diving:
        r.rect(-7, -9, 9, 2, wing)
        r.rect(-9, -10, 3, 1, wing_tip)
    elif pose == "rest":
        r.rect(-11, -7, 10, 2, wing)
        r.rect(2, -7, 10, 2, wing)
        r.rect(-13, -7, 2, 2, wing_tip)
        r.rect(12, -7, 2, 2, wing_tip)
    else:
        up = f % 2 == 0
        wy = -14 if up else -3
        r.rect(-9, wy, 7, 2, wing)
        r.rect(-11, wy + (1 if up else -1), 3, 1, wing_tip)
        r.rect(-3, wy + (3 if up else -2), 2, 6 if up else 3, wing)
    if pose == "shake":
        # The screech: beak wide open, an angry brow.
        r.rect(7, -9, 4, 1, beak)
        r.rect(7, -7, 4, 1, beak)
        r.hline(4, -11, 3, INK)
    c.outline(INK)
    return c


def seagull_sheet():
    s = Sheet("seagull", 30, 24)
    s.add("enemy.seagull.walk", [seagull("walk", i) for i in range(2)], 6, True)
    s.add("enemy.seagull.shake", [seagull("shake", i) for i in range(2)], 20, True)
    s.add("enemy.seagull.drop", [seagull("drop", 0)], 1, True)
    s.add("enemy.seagull.rest", [seagull("rest", 0)], 1, True)
    s.add("enemy.seagull.climb", [seagull("climb", i) for i in range(2)], 8, True)
    s.add("enemy.seagull.squashed", [seagull("squashed", 0)], 1, True)
    return s


# ---------------------------------------------------------------- the Geoduck (Docks boss)
def geoduck(pose, f):
    """Giant Burping Geoduck, 64x72; bottom-centre on its hitbox (40 wide, 56 tall; 32 slumped).

    A clam the size of a bus with a very long neck: the shell sits on the deck and the siphon
    rises from it. It stands tall to burp and flops its neck over, head low, when it is
    stompable."""
    c = Canvas(64, 72)
    r = Rel(c)
    shell, shell_lo, ridge = rgb("#d9c7a0"), rgb("#a8946a"), rgb("#8c7a52")
    neck, neck_lo, neck_hi = rgb("#e0a98f"), rgb("#b9806a"), rgb("#f2c7ae")
    if pose == "dormant":
        shell, shell_lo, ridge = rgb("#7d7358"), rgb("#5f5640"), rgb("#4a4332")
        neck, neck_lo, neck_hi = rgb("#7a5a50"), rgb("#5a4038"), rgb("#8a6a5e")
    low = pose == "recover"
    swell = {"windup": 2 + (f % 2) * 2, "intro": 3}.get(pose, 0)
    # The shell: two ridged valves.
    r.ellipse(0, -9, 20, 10, shell)
    r.ellipse(0, -7, 20, 8, shell_lo)
    r.ellipse(0, -10, 19, 9, shell)
    r.vline(0, -19, 17, ridge)
    for k in (-14, -9, -4, 4, 9, 14):
        r.vline(k, -17 + abs(k) // 5, 12 - abs(k) // 4, ridge)
    r.hline(-18, -3, 36, shell_lo)
    # The neck, as a chain of discs along a path from the shell to the head.
    if pose == "dormant":
        path = [(0, -17), (1, -21)]
        thick = 4
    elif low:
        path = [(0, -17), (2, -24), (7, -29), (14, -30), (19, -26), (21, -21)]
        thick = 4
    else:
        top = 48 if pose != "hurt" else 46
        path = [(0, -17 - k) for k in range(0, top - 17, 3)]
        if pose == "hurt":
            path = [(1 if (k // 3) % 2 else -1, y) for k, (_, y) in enumerate(path)]
        thick = 4
    for i, (x, y) in enumerate(path):
        t = i / max(1, len(path) - 1)
        bulge = swell * (1 - abs(t - 0.8) * 2.5) if pose in ("windup", "intro") and t > 0.4 else 0
        w = thick + max(0, round(bulge)) + (1 if i % 3 == 0 else 0)
        r.ellipse(x, y, w, 3, neck)
        r.hline(x - w + 1, y + 1, 2 * w - 2, neck_lo)  # wrinkles
        r.px(x - w + 2, y - 1, neck_hi)
    hx, hy = path[-1]
    if pose != "dormant":
        # The head at the tip: googly eyes and the siphon mouth.
        r.ellipse(hx, hy - 2, 7, 6, neck)
        r.ellipse(hx - 1, hy - 4, 3, 2, neck_hi)
        for sx in (-5, 1):
            if pose == "hurt":
                for k in range(4):
                    r.px(hx + sx + k, hy - 6 + k, INK)
                    r.px(hx + sx + 3 - k, hy - 6 + k, INK)
            elif pose == "defeated":
                r.rect(hx + sx, hy - 6, 4, 4, WHITE)
                r.px(hx + sx + 1, hy - 5, INK)
                r.px(hx + sx + 2, hy - 4, INK)
            else:
                lid = 2 if low else 0
                r.rect(hx + sx, hy - 6 + lid, 4, 5 - lid, WHITE)
                r.px(hx + sx + 2, hy - 4, INK)
                if low:
                    r.hline(hx + sx, hy - 6 + lid, 4, neck_lo)
        mw, mh = {"windup": (8, 5 + (f % 2) * 2), "intro": (10, 7), "burp": (10, 8)}.get(pose, (6, 2) if not low else (5, 1))
        r.rect(hx - mw // 2, hy + 1, mw, mh, rgb("#2a0620"))
        if pose in ("windup", "intro"):
            r.rect(hx - mw // 2 + 1, hy + mh - 1, mw - 2, 1, rgb("#ff6b8a"))
    if low:
        stars(r, path[-1][1] - 10, f, 3, cx=hx)
    c.outline(INK)
    if pose == "hurt" and f % 2 == 0:
        c.tint(WHITE, 0.75)
    return c


def geoduck_sheet():
    s = Sheet("geoduck", 64, 72)
    s.add("boss.geoduck.dormant", [geoduck("dormant", 0)], 1, True)
    s.add("boss.geoduck.intro", [geoduck("intro", i) for i in range(2)], 6, True)
    s.add("boss.geoduck.idle", [geoduck("idle", i) for i in range(2)], 3, True)
    s.add("boss.geoduck.windup", [geoduck("windup", i) for i in range(2)], 8, True)
    s.add("boss.geoduck.recover", [geoduck("recover", i) for i in range(2)], 7, True)
    s.add("boss.geoduck.hurt", [geoduck("hurt", i) for i in range(2)], 12, True)
    s.add("boss.geoduck.defeated", [geoduck("defeated", 0)], 1, True)
    return s


def ratking(pose, f):
    """The Rat King, 72x56; bottom-centre on its hitbox (52 wide, 40 tall; 26 slumped).

    A heap of rats under a crooked gold crown, tails hanging off it like a skirt. It rears up
    to burp and slumps its crown low (stars) when it can be stomped."""
    c = Canvas(72, 56)
    r = Rel(c)
    fur, fur_lo, fur_hi = rgb("#7d6b60"), rgb("#54463f"), rgb("#9d8b7e")
    pink, belly = rgb("#e8909a"), rgb("#b9a79a")
    gold, gold_lo = rgb("#f2c23a"), rgb("#b8861c")
    if pose == "dormant":
        fur, fur_lo, fur_hi = rgb("#5e5149"), rgb("#403632"), rgb("#6e6159")
        pink = rgb("#8a5a60")
    low = pose == "recover"
    swell = {"windup": 2 + (f % 2) * 2, "intro": 3}.get(pose, 0)
    top = 25 if low else 38
    # The heap: overlapping rat bodies, big at the bottom.
    r.ellipse(0, -12, 25, 12, fur)
    r.ellipse(0, -top // 2 - 2, 20 + swell, top // 2 - 2 + swell // 2, fur)
    for dx, dy, rx, ry in ((-17, -10, 8, 5), (16, -9, 9, 5), (-7, -5, 9, 4), (9, -4, 8, 4)):
        r.ellipse(dx, dy, rx, ry, fur_hi if (dx + dy) % 2 else fur)
    r.ellipse(0, -8, 22, 3, fur_lo)  # the shaded underside
    for dx in (-22, -14, -5, 6, 15, 23):  # tails hanging off the heap
        sway = 1 if (f + dx) % 2 else 0
        r.rect(dx + sway, -5, 1, 5, pink)
    # Snouts and ears poking out of the heap.
    for dx, dy in ((-20, -16), (19, -15), (-12, -22), (13, -24)):
        if dy < -top + 6:
            continue
        r.ellipse(dx, dy, 3, 2.5, fur_hi)
        r.px(dx + (2 if dx > 0 else -3), dy, pink)
        r.px(dx, dy - 1, INK)
        r.rect(dx - 1, dy - 5, 2, 2, fur_hi)
    # The face: two glowing red eyes, big front teeth.
    ey = -top + 12 - (3 if low else 0)
    if pose in ("dormant",):
        r.hline(-9, ey + 1, 5, INK)
        r.hline(4, ey + 1, 5, INK)
    elif pose == "hurt":
        for sx in (-8, 4):
            for k in range(4):
                r.px(sx + k, ey - 1 + k, INK)
                r.px(sx + 3 - k, ey - 1 + k, INK)
    elif pose == "defeated":
        for sx in (-8, 4):
            r.rect(sx, ey - 1, 4, 4, WHITE)
            r.px(sx + 1, ey, INK)
            r.px(sx + 2, ey + 1, INK)
    else:
        eye = rgb("#ff3b3b") if pose in ("windup", "intro") else rgb("#e0463a")
        lid = 2 if low else 0
        for sx in (-8, 4):
            r.rect(sx, ey - 1 + lid, 5, 4 - lid, eye)
            r.px(sx + 2, ey + lid, rgb("#ffe0a0"))
            if low:
                r.hline(sx, ey - 1 + lid, 5, fur_lo)
    mw, mh = {"windup": (10, 5 + (f % 2) * 2), "intro": (12, 7)}.get(pose, (8, 3) if not low else (6, 2))
    if pose != "dormant":
        r.rect(-mw // 2, ey + 6, mw, mh, rgb("#2a0620"))
        r.rect(-3, ey + 6, 2, 3, WHITE)  # the front teeth
        r.rect(1, ey + 6, 2, 3, WHITE)
        if pose in ("windup", "intro"):
            r.rect(-mw // 2 + 1, ey + 6 + mh - 1, mw - 2, 1, rgb("#ff6b8a"))
    # The crown, crooked and a size too small.
    cy = -top - 1 + (3 if low else 0)
    r.rect(-8, cy, 16, 4, gold)
    r.hline(-8, cy + 3, 16, gold_lo)
    for k, h in ((-8, 4), (-4, 6), (0, 5), (4, 6), (7, 4)):
        r.rect(k, cy - h, 2, h, gold)
        r.px(k, cy - h, rgb("#fff0a0"))
    r.px(-3, cy + 1, rgb("#e0463a"))
    r.px(2, cy + 1, rgb("#2f9aa0"))
    if low:
        stars(r, cy - 8, f, 3, cx=0)
    c.outline(INK)
    if pose == "hurt" and f % 2 == 0:
        c.tint(WHITE, 0.75)
    return c


def ratking_sheet():
    s = Sheet("ratking", 72, 56)
    s.add("boss.ratking.dormant", [ratking("dormant", 0)], 1, True)
    s.add("boss.ratking.intro", [ratking("intro", i) for i in range(2)], 6, True)
    s.add("boss.ratking.idle", [ratking("idle", i) for i in range(2)], 3, True)
    s.add("boss.ratking.windup", [ratking("windup", i) for i in range(2)], 8, True)
    s.add("boss.ratking.recover", [ratking("recover", i) for i in range(2)], 7, True)
    s.add("boss.ratking.hurt", [ratking("hurt", i) for i in range(2)], 12, True)
    s.add("boss.ratking.defeated", [ratking("defeated", 0)], 1, True)
    return s


def spout_frame(f):
    """A burst of water 12 wide and 36 tall in a 16x40 frame, anchored bottom-centre."""
    c = Canvas(16, 40)
    r = Rel(c)
    deep, mid, foam = rgb("#3f8fc4"), rgb("#7cc4e8"), rgb("#e8f6ff")
    top = 34 - 2 * (f % 2)
    r.rect(-5, -top, 10, top, mid)
    r.rect(-5, -top, 3, top, deep)
    r.rect(3, -top, 2, top, foam)
    r.ellipse(0, -top, 6, 3, foam)
    for k, y in enumerate((8, 15, 22, 29)):
        r.px(-2 + (k + f) % 4, -y, foam)
    r.rect(-7, -3, 14, 3, foam)  # splash at the foot
    c.outline(rgb("#1f4f78"))
    return c


def spout_sheet():
    s = Sheet("spout", 16, 40)
    s.add("fx.spout", [spout_frame(i) for i in range(2)], 8, True)
    return s


def sheets():
    return [
        crab_sheet(), octopus_sheet(), spider_sheet(), junkie_sheet(), techbro_sheet(),
        thrower_sheet("barista"), thrower_sheet("fishmonger"), thrower_sheet("sailor"), seagull_sheet(), rat_sheet(), boss_sheet(), geoduck_sheet(), ratking_sheet(), item_sheet(), fx_sheet(), spout_sheet(),
    ]
