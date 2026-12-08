"""Murpin, Spawn and Bear: three tiers (small/big/powered) by eight poses.

Frames are 24x32, anchored bottom-centre on the hitbox (14 wide). Sprites face
right; the game mirrors them for left. Everything is drawn from one skeleton so
the three heroes animate identically, with personality layered on top.
"""
from .canvas import Canvas, Sheet, rgb

FW, FH = 28, 32
CX = 14
INK = rgb("#1b1426")       # outline / pupils
WHITE = rgb("#ffffff")
GOLD = rgb("#ffd23f")
GOLD_HI = rgb("#fff3a8")
HURT_RED = rgb("#ff5a5a")
RIM = (238, 234, 255, 120)

TIERS = ("small", "big", "powered")
POSES = ("idle", "run", "rise", "fall", "hurt", "dash", "cast", "duck")


def dims(tier):
    """(head_h, torso_h, leg_h)"""
    return (9, 4, 3) if tier == "small" else (11, 8, 5)


def pose_frames(pose):
    """A list of frame parameter dicts for a pose."""
    base = dict(bob=0, up=0, ll=(0, 0), rl=(0, 0), af=(0, 0), ab=(0, 0), lean=0, eyes="open", mouth="smile", glow=0, crouch=0)
    def f(**k):
        d = dict(base)
        d.update(k)
        return d
    if pose == "idle":
        return [f(), f(bob=1)]
    if pose == "run":
        return [
            f(ll=(2, 0), rl=(-2, -1), af=(-1, 1), ab=(1, 0)),
            f(up=1, ll=(0, -1), rl=(0, -1)),
            f(ll=(-2, -1), rl=(2, 0), af=(1, 0), ab=(-1, 1)),
            f(up=1, ll=(0, -1), rl=(0, -1)),
        ]
    if pose == "rise":
        return [f(ll=(-1, -2), rl=(2, -2), af=(0, -3), ab=(0, -3), mouth="o")]
    if pose == "fall":
        return [f(ll=(-1, 0), rl=(2, 0), af=(1, -2), ab=(-1, -2), mouth="o")]
    if pose == "hurt":
        return [f(ll=(-1, 0), rl=(2, 0), af=(2, -1), ab=(-2, -1), eyes="x", mouth="o", lean=-1)]
    if pose == "dash":
        return [f(ll=(-3, -1), rl=(-1, -2), af=(3, 0), ab=(-1, 0), lean=3, mouth="flat")]
    if pose == "cast":
        return [f(af=(3, -2), lean=1), f(af=(4, -2), lean=1, glow=1)]
    if pose == "duck":
        return [f(crouch=1, ll=(-1, 0), rl=(2, 0), af=(2, 0), ab=(-1, 0), mouth="flat"), f(crouch=1, bob=1, ll=(-1, 0), rl=(2, 0), af=(2, 0), ab=(-1, 0), mouth="flat")]
    raise ValueError(pose)


def leg(c, x, y_top, h, dx, dy, col, foot, wide=2):
    """One leg: a column from y_top, shifted by (dx, dy), with a foot."""
    x, y_top = x + dx, y_top + dy
    c.rect(x, y_top, wide, h - dy if dy < 0 else h - 0, col)
    c.rect(x, y_top + h - 1 - (dy if dy < 0 else 0) + 0, wide + 1, 1, foot)


def paint(hero, tier, pose, p):
    c = Canvas(FW, FH)
    head_h, torso_h, leg_h = dims(tier)
    big = tier != "small"
    if p["crouch"]:
        # Squashed to fit the 12 px ducking hitbox: a shorter head, torso and legs.
        head_h, torso_h, leg_h = (8, 3, 2) if big else (7, 2, 2)
    palette = PAL[hero]
    lean = p["lean"]
    y_leg = FH - leg_h
    y_torso = y_leg - torso_h + 1
    ytop_body = y_torso - p["up"]
    head_cy = ytop_body - head_h / 2 + 2 + p["bob"]
    hx = CX + lean
    hw = 6.0 if big else 5.5

    # Back arm, legs, torso, front arm, head: back to front.
    ax = CX - 5 + lean
    c.rect(ax + p["ab"][0] - 1, ytop_body + 1 + p["ab"][1] + 1, 2, 3 if big else 2, palette["limb"])
    leg_col, foot = palette["leg"], palette["foot"]
    for base_x, off in ((CX - 4, p["ll"]), (CX + 1, p["rl"])):
        lx = base_x + off[0]
        top = y_leg + min(off[1], 0)
        c.rect(lx, top - p["up"] * 0, 3, FH - top - 1, leg_col)
        c.rect(lx, FH - 1 - (0 if off[1] >= 0 else 0), 4, 1, foot)
    c.rect(CX - 5 + lean, ytop_body, 10, torso_h + p["up"], palette["torso"])
    palette["torso_fx"](c, CX + lean, ytop_body, torso_h + p["up"], big)
    # Head
    c.ellipse(hx, head_cy, hw, head_h / 2, palette["head"])
    palette["head_fx"](c, hx, head_cy, hw, head_h / 2, big, p)
    # Face
    face_fx(c, hx, head_cy, big, p, palette)
    # Front arm, in front of the torso.
    fx = CX + 4 + lean + p["af"][0]
    fy = ytop_body + 1 + p["af"][1]
    c.rect(fx, fy + 1, 2 + (1 if p["af"][0] >= 3 else 0), 2 if not big else 3, palette["limb"])
    palette["hand_fx"](c, fx, fy, p, big, tier)
    if tier == "powered":
        sparkle(c, p, head_cy)
    outline = GOLD if tier == "powered" else INK
    c.outline(outline)
    # A pale rim so a dark hero (Bear) never vanishes into the dusk backdrop.
    c.rim(RIM)
    if p["eyes"] == "x":
        c.tint(HURT_RED, 0.25)
    return c


def sparkle(c, p, head_cy):
    for (x, y) in ((5, 6), (22, 9), (7, 20), (21, 24)):
        c.px(x, y + p["bob"], GOLD_HI)


def face_fx(c, hx, cy, big, p, pal):
    ex = hx + 1.5
    ey = cy - 1
    if p["eyes"] == "x":
        for dx in (-3, 2):
            for k in range(3):
                c.px(ex + dx + k, ey + k, INK)
                c.px(ex + dx + 2 - k, ey + k, INK)
        mouth = (hx + 0, cy + 3)
    else:
        for dx in (-3, 1):
            c.rect(ex + dx, ey - 1, 3, 4 if big else 3, WHITE)
            c.rect(ex + dx + 1, ey, 2, 2 if big else 2, INK)
            c.px(ex + dx + 2, ey, WHITE)
        mouth = (hx - 0, cy + 3)
    mx, my = mouth
    if p["mouth"] == "smile":
        c.hline(mx - 1, my, 3, INK)
        c.px(mx - 2, my - 1, INK)
        c.px(mx + 2, my - 1, INK)
    elif p["mouth"] == "o":
        c.rect(mx, my - 1, 2, 2, INK)
    else:
        c.hline(mx - 1, my, 3, INK)


def nothing(c, *a, **k):
    pass


# ---------------------------------------------------------------- Murpin
def murpin_head(c, hx, cy, hw, hh, big, p):
    gill = rgb("#c2457f")
    gill_hi = rgb("#e96aa4")
    # Three feathery gill stalks on each side, behind the face.
    for side in (-1, 1):
        for k, dy in enumerate((-2, 0, 2)):
            x0 = hx + side * (hw - 0.5)
            ln = 3 + (1 if k == 1 else 0)
            for i in range(ln):
                c.px(x0 + side * i, cy + dy - (1 if i > 1 else 0), gill)
            c.px(x0 + side * (ln - 1), cy + dy - 1, gill_hi)
    # The probe: a thin silver rod with a glowing tip.
    top = int(cy - hh)
    for i in range(1, 4 if not big else 5):
        c.px(hx + 1, top - i + 1, rgb("#aab4c0"))
    tip = GOLD_HI if p.get("glow") else rgb("#7df3ff")
    c.rect(hx, top - (3 if not big else 4), 3, 2, tip)
    if p.get("glow"):
        c.px(hx - 1, top - 3, tip)
        c.px(hx + 3, top - 3, tip)


def murpin_torso(c, cx, y, h, big):
    c.rect(cx - 3, y + 1, 6, max(h - 2, 1), rgb("#f9c3d9"))  # belly


def murpin_hand(c, x, y, p, big, tier):
    if p.get("glow"):
        # The zap flash at the tip of the probe-arm.
        c.rect(x + 3, y, 3, 3, rgb("#7df3ff"))
        c.px(x + 6, y + 1, WHITE)


# ---------------------------------------------------------------- Spawn
def spawn_head(c, hx, cy, hw, hh, big, p):
    fur = rgb("#5e3b20")
    # Shaggy hair tufts on top and a face patch.
    top = int(cy - hh)
    for dx in (-3, -1, 1, 3):
        c.px(hx + dx, top, fur)
        c.px(hx + dx, top - 1, fur)
    c.px(hx, top - 2, fur)
    c.ellipse(hx + 1.5, cy + 1, hw - 2.5, hh - 2, rgb("#e0b98a"))
    # The binky: a pink shield and a blue ring in the mouth.
    bx, by = hx + 2, cy + 3
    c.rect(bx, by - 1, 4, 3, rgb("#ff7ab6"))
    c.px(bx + 4, by, rgb("#4fc3f7"))
    c.px(bx + 5, by + 1, rgb("#4fc3f7"))
    c.px(bx + 4, by + 2, rgb("#4fc3f7"))


def spawn_torso(c, cx, y, h, big):
    # Diaper over the lower half, with a safety pin.
    dh = max(2, h // 2 + 1)
    c.rect(cx - 5, y + h - dh, 10, dh, rgb("#f4f4f4"))
    c.hline(cx - 5, y + h - dh, 10, rgb("#cfd8dc"))
    c.px(cx + 3, y + h - dh + 1, GOLD)


def spawn_hand(c, x, y, p, big, tier):
    if p.get("glow") or p["af"][0] >= 3:
        # A binky mid-throw.
        c.rect(x + 3, y, 3, 3, rgb("#ff7ab6"))
        c.px(x + 6, y + 1, rgb("#4fc3f7"))


# ---------------------------------------------------------------- Bear
def bear_head(c, hx, cy, hw, hh, big, p):
    brown = rgb("#6b4423")
    # Round ears.
    for dx in (-4, 4):
        c.ellipse(hx + dx, cy - hh + 1, 2.2, 2.2, brown)
        c.px(hx + dx, cy - hh + 1, rgb("#c98f6a"))
    # Muzzle and nose.
    c.ellipse(hx + 2.5, cy + 2, 3.2, 2.4, rgb("#c9a27a"))
    c.rect(hx + 3, cy + 1, 2, 1, INK)
    # Beanie with a small fold, sitting above the brow.
    top = int(cy - hh)
    c.rect(hx - 5, top, 11, 3, rgb("#d9a21b"))
    c.hline(hx - 5, top + 2, 11, rgb("#a97b10"))
    c.px(hx, top - 1, rgb("#d9a21b"))
    # Round glasses: dark frames around each eye (the eyes are drawn inside).
    ey = int(cy - 1)
    rim = rgb("#2b1a0e")
    for ex in (int(hx + 1.5 - 3), int(hx + 1.5 + 1)):
        c.rect(ex - 1, ey - 2, 5, 6 if big else 5, rim)
    c.hline(int(hx + 1.5 - 3) + 3, ey, 1, rim)


def bear_torso(c, cx, y, h, big):
    # Flannel: red with dark plaid lines.
    c.rect(cx - 5, y, 10, h, rgb("#b5382f"))
    for k in range(0, h, 2):
        c.hline(cx - 5, y + k, 10, rgb("#7a211b"))
    for k in range(-4, 5, 3):
        c.vline(cx + k, y, h, rgb("#7a211b"))


def bear_hand(c, x, y, p, big, tier):
    # The coffee cup, always in hand; steam when casting.
    c.rect(x + 1, y - 2, 4, 5, rgb("#f2efe8"))
    c.rect(x + 1, y, 4, 2, rgb("#a8743c"))
    if p.get("glow") or p["af"][0] >= 3:
        c.px(x + 2, y - 4, rgb("#e8f4ff"))
        c.px(x + 3, y - 5, rgb("#e8f4ff"))


PAL = {
    "murpin": dict(
        head=rgb("#f08fb8"), torso=rgb("#f08fb8"), limb=rgb("#e87aa8"),
        leg=rgb("#e87aa8"), foot=rgb("#c2457f"),
        head_fx=murpin_head, torso_fx=murpin_torso, hand_fx=murpin_hand,
    ),
    "spawn": dict(
        head=rgb("#8a5a34"), torso=rgb("#8a5a34"), limb=rgb("#8a5a34"),
        leg=rgb("#8a5a34"), foot=rgb("#5e3b20"),
        head_fx=spawn_head, torso_fx=spawn_torso, hand_fx=spawn_hand,
    ),
    "bear": dict(
        head=rgb("#6b4423"), torso=rgb("#b5382f"), limb=rgb("#6b4423"),
        leg=rgb("#4a2f18"), foot=rgb("#2b1a0e"),
        head_fx=bear_head, torso_fx=bear_torso, hand_fx=bear_hand,
    ),
}

# How fast each pose plays (frames per second) and whether it loops.
TIMING = {
    "idle": (2, True), "run": (10, True), "rise": (1, False), "fall": (1, False),
    "hurt": (1, False), "dash": (1, False), "cast": (12, False), "duck": (2, True),
}


def sheet(hero):
    s = Sheet(hero, FW, FH)
    for tier in TIERS:
        for pose in POSES:
            fps, loop = TIMING[pose]
            frames = [paint(hero, tier, pose, p) for p in pose_frames(pose)]
            s.add(f"{hero}.{tier}.{pose}", frames, fps, loop)
    return s


def all_sheets():
    return [sheet(h) for h in ("murpin", "spawn", "bear")]
