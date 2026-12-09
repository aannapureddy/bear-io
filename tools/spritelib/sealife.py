"""The Ballard Locks' creatures: a seal, a barnacle crab and a pufferfish.

Every clip is bottom-centre anchored on the hitbox, facing right (the game flips them), and
mirrors the state machines in crates/core/src/enemies.rs: each windup is a readable tell
(the seal rears up and barks, the barnacle opens its shell, the puffer swells).
"""
from .canvas import Canvas, Rel, Sheet, rgb

INK = rgb("#1b1426")
WHITE = rgb("#ffffff")


def seal(pose, f):
    """A harbour seal, 20x12 hitbox: a grey-brown slug with flippers and whiskers."""
    c = Canvas(30, 22)
    r = Rel(c)
    fur, shade, belly = rgb("#8a8f98"), rgb("#5f656e"), rgb("#c4c8cc")
    if pose == "squashed":
        r.ellipse(0, -2, 10, 2, fur)
        r.rect(-12, -1, 3, 1, shade)
        r.rect(6, -3, 2, 1, INK)
        c.outline(INK)
        return c
    if pose == "windup":
        # Reared up on its front flippers, head high and mouth open: the bark.
        r.ellipse(-3, -5, 8, 4, fur)
        r.rect(-12, -3 + (f % 2), 4, 2, shade)
        r.ellipse(4, -12, 4, 4, fur)           # the lifted head
        r.rect(7, -12, 3, 2, belly)            # the open snout
        r.rect(7, -10, 3, 1, INK)
        r.px(5, -13, INK)
        r.rect(2, -7, 2, 5, shade)             # propped on its flipper
        r.rect(11, -15, 1, 1, WHITE)           # bark marks
        r.rect(13, -13, 1, 1, WHITE)
        c.outline(INK)
        return c
    run = pose == "lunge"
    stretch = 2 if run else 0
    r.ellipse(-2, -4, 8 + stretch, 4, fur)
    r.rect(-6, -2, 10 + stretch, 1, belly)
    r.ellipse(7 + stretch, -5, 3, 3, fur)      # the head
    r.rect(9 + stretch, -5, 2, 2, belly)
    r.px(8 + stretch, -6, INK)
    r.px(11 + stretch, -5, INK)               # the nose
    r.px(11 + stretch, -3, WHITE)              # whisker
    # Flippers: a hump-and-slide shuffle, flung wide when charging.
    r.rect(-12 - stretch, -3, 4, 2, shade)
    if run:
        r.rect(-3 + (f % 2) * 3, -1, 5, 1, shade)
    else:
        r.rect(-2 + (f % 2) * 2, -1, 4, 1, shade)
    c.outline(INK)
    return c


def barnacle(pose, f):
    """A barnacle crab, 16x12 hitbox: a grey-white conical shell with a red crab inside."""
    c = Canvas(24, 20)
    r = Rel(c)
    shell, shell_lo = rgb("#cfd3d6"), rgb("#8a9096")
    red = rgb("#e0412f")
    if pose == "squashed":
        r.ellipse(0, -2, 8, 2, shell)
        r.rect(-3, -2, 6, 1, red)
        c.outline(INK)
        return c
    open_wide = pose == "windup"
    # The conical shell with ridges.
    for k in range(9):
        w = 7 - k // 2 if open_wide else 7 - k // 2
        r.rect(-w, -1 - k, 2 * w, 1, shell if k % 3 else shell_lo)
    if open_wide:
        # The plates swing open and the crab spits.
        r.rect(-4, -10, 8, 3, red)
        r.rect(-5, -12 - (f % 2), 2, 3, red)   # raised claws
        r.rect(3, -12 - (f % 2), 2, 3, red)
        r.px(-2, -9, WHITE)
        r.px(2, -9, WHITE)
        r.rect(6, -9, 3, 2, rgb("#bfe9ff"))    # the bubble forming
    else:
        r.rect(-3, -10, 6, 2, shell_lo)         # shut plates
        r.rect(-2, -8, 4, 1, red)               # a sliver of crab
    c.outline(INK)
    return c


def puffer(pose, f):
    """A pufferfish, 14x14 hitbox: a round tan fish that swells and bristles to spray."""
    c = Canvas(24, 24)
    r = Rel(c)
    body, belly, fin = rgb("#d9b46b"), rgb("#f2e3b8"), rgb("#8a6a3a")
    if pose == "squashed":
        r.ellipse(0, -2, 7, 2, body)
        r.rect(-2, -3, 1, 1, INK)
        c.outline(INK)
        return c
    swell = {"walk": 0, "rest": 0, "windup": 2, "lunge": 3}[pose]
    rx, ry = 6 + swell, 6 + swell
    cy = -7
    r.ellipse(0, cy, rx, ry, body)
    r.ellipse(0, cy + 2, rx - 2, max(1, ry - 3), belly)
    # A bobbing tail and little side fin.
    r.rect(-rx - 3, cy - 2 + (f % 2), 3, 4, fin)
    r.rect(-1, cy + 2, 3, 2 + (f % 2), fin)
    # The eye and a small pursed mouth (an open O when spraying).
    r.rect(rx - 5, cy - 3, 3, 3, WHITE)
    r.px(rx - 3, cy - 2, INK)
    r.rect(rx - 1, cy + 1, 2, 1 if pose != "lunge" else 3, INK)
    if pose in ("windup", "lunge"):
        # Spines all round: the tell.
        for dx, dy in ((-rx, cy), (rx, cy - 3), (0, cy - ry - 1), (-rx + 2, cy - ry + 2), (rx - 2, cy - ry + 1),
                       (0, cy + ry), (-rx + 2, cy + ry - 2), (rx - 2, cy + ry - 2)):
            r.rect(dx - 1, dy, 2, 2, rgb("#fff3c4"))
    if pose == "lunge":
        r.rect(rx + 2, cy - 1, 3, 1, rgb("#bfe9ff"))  # bubbles streaming out
        r.rect(rx + 4, cy + 1, 2, 1, rgb("#bfe9ff"))
    c.outline(INK)
    return c


def seal_sheet():
    s = Sheet("seal", 30, 22)
    s.add("enemy.seal.walk", [seal("walk", i) for i in range(2)], 4, True)
    s.add("enemy.seal.windup", [seal("windup", i) for i in range(2)], 8, True)
    s.add("enemy.seal.lunge", [seal("lunge", i) for i in range(2)], 6, True)
    s.add("enemy.seal.rest", [seal("rest", 0)], 1, True)
    s.add("enemy.seal.squashed", [seal("squashed", 0)], 1, True)
    return s


def barnacle_sheet():
    s = Sheet("barnacle", 24, 20)
    s.add("enemy.barnacle.walk", [barnacle("walk", i) for i in range(2)], 3, True)
    s.add("enemy.barnacle.windup", [barnacle("windup", i) for i in range(2)], 8, True)
    s.add("enemy.barnacle.rest", [barnacle("rest", 0)], 1, True)
    s.add("enemy.barnacle.squashed", [barnacle("squashed", 0)], 1, True)
    return s


def puffer_sheet():
    s = Sheet("puffer", 24, 24)
    s.add("enemy.puffer.walk", [puffer("walk", i) for i in range(2)], 4, True)
    s.add("enemy.puffer.windup", [puffer("windup", i) for i in range(2)], 8, True)
    s.add("enemy.puffer.lunge", [puffer("lunge", i) for i in range(2)], 6, True)
    s.add("enemy.puffer.rest", [puffer("rest", 0)], 1, True)
    s.add("enemy.puffer.squashed", [puffer("squashed", 0)], 1, True)
    return s


def sheets():
    return [seal_sheet(), barnacle_sheet(), puffer_sheet()]
