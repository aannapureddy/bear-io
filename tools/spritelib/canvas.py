"""A tiny RGBA pixel canvas, a PNG writer and sprite-sheet packing. No dependencies."""
import struct
import zlib

CLEAR = (0, 0, 0, 0)


def rgb(h, a=255):
    """'#rrggbb' -> (r, g, b, a)."""
    h = h.lstrip("#")
    return (int(h[0:2], 16), int(h[2:4], 16), int(h[4:6], 16), a)


class Canvas:
    def __init__(self, w, h):
        self.w, self.h = w, h
        self.p = [[CLEAR] * w for _ in range(h)]

    def px(self, x, y, c):
        x, y = int(x), int(y)
        if 0 <= x < self.w and 0 <= y < self.h and c is not None:
            self.p[y][x] = c

    def get(self, x, y):
        if 0 <= x < self.w and 0 <= y < self.h:
            return self.p[y][x]
        return CLEAR

    def rect(self, x, y, w, h, c):
        for yy in range(int(y), int(y + h)):
            for xx in range(int(x), int(x + w)):
                self.px(xx, yy, c)

    def hline(self, x, y, w, c):
        self.rect(x, y, w, 1, c)

    def vline(self, x, y, h, c):
        self.rect(x, y, 1, h, c)

    def ellipse(self, cx, cy, rx, ry, c):
        """Filled ellipse centred at (cx, cy) (floats ok), pixel-centre sampled."""
        for y in range(int(cy - ry - 1), int(cy + ry + 2)):
            for x in range(int(cx - rx - 1), int(cx + rx + 2)):
                dx, dy = (x + 0.5 - cx) / rx, (y + 0.5 - cy) / ry
                if dx * dx + dy * dy <= 1.0:
                    self.px(x, y, c)

    def blit(self, other, ox, oy):
        for y in range(other.h):
            for x in range(other.w):
                c = other.p[y][x]
                if c[3]:
                    self.px(ox + x, oy + y, c)

    def outline(self, c):
        """Add a 1px outline in colour c around every opaque pixel (4-neighbour)."""
        add = []
        for y in range(self.h):
            for x in range(self.w):
                if self.p[y][x][3] == 0:
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        if self.get(x + dx, y + dy)[3] > 0:
                            add.append((x, y))
                            break
        for x, y in add:
            self.p[y][x] = c

    def rim(self, c):
        """A soft outer glow: colour c on every empty pixel touching the sprite."""
        add = []
        for y in range(self.h):
            for x in range(self.w):
                if self.p[y][x][3] == 0:
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        if self.get(x + dx, y + dy)[3] == 255:
                            add.append((x, y))
                            break
        for x, y in add:
            self.p[y][x] = c

    def tint(self, c, amount):
        """Blend every opaque pixel toward colour c by amount (0..1)."""
        for y in range(self.h):
            for x in range(self.w):
                r, g, b, a = self.p[y][x]
                if a:
                    self.p[y][x] = (
                        round(r + (c[0] - r) * amount),
                        round(g + (c[1] - g) * amount),
                        round(b + (c[2] - b) * amount),
                        a,
                    )


def write_png(path, canvas):
    raw = b"".join(
        b"\x00" + b"".join(bytes(px) for px in row) for row in canvas.p
    )

    def chunk(tag, data):
        body = tag + data
        return struct.pack(">I", len(data)) + body + struct.pack(">I", zlib.crc32(body) & 0xFFFFFFFF)

    png = b"\x89PNG\r\n\x1a\n"
    png += chunk(b"IHDR", struct.pack(">IIBBBBB", canvas.w, canvas.h, 8, 6, 0, 0, 0))
    png += chunk(b"IDAT", zlib.compress(raw, 9))
    png += chunk(b"IEND", b"")
    with open(path, "wb") as f:
        f.write(png)


class Sheet:
    """A grid of equally sized frames; each animation is one row."""

    def __init__(self, name, fw, fh):
        self.name, self.fw, self.fh = name, fw, fh
        self.rows = []  # (anim_name, fps, loop, [Canvas])

    def add(self, anim, frames, fps=8, loop=True):
        for f in frames:
            assert (f.w, f.h) == (self.fw, self.fh), (anim, f.w, f.h)
        self.rows.append((anim, fps, loop, frames))

    def render(self):
        cols = max(len(r[3]) for r in self.rows)
        sheet = Canvas(cols * self.fw, len(self.rows) * self.fh)
        for ri, (_, _, _, frames) in enumerate(self.rows):
            for ci, f in enumerate(frames):
                sheet.blit(f, ci * self.fw, ri * self.fh)
        return sheet

    def manifest_lines(self, png_name):
        lines = [f"sheet {self.name} {png_name} {self.fw} {self.fh}"]
        for ri, (anim, fps, loop, frames) in enumerate(self.rows):
            lines.append(
                f"anim {anim} {self.name} {ri} {len(frames)} {fps} {'loop' if loop else 'once'}"
            )
        return lines


class Rel:
    """Draw relative to a frame's bottom-centre (the hitbox's bottom-centre in game).

    dx is pixels right of centre, dy is pixels up (negative) from the bottom edge.
    """

    def __init__(self, c):
        self.c = c
        self.cx = c.w // 2
        self.by = c.h

    def px(self, dx, dy, col):
        self.c.px(self.cx + dx, self.by + dy, col)

    def rect(self, dx, dy, w, h, col):
        self.c.rect(self.cx + dx, self.by + dy, w, h, col)

    def ellipse(self, dx, dy, rx, ry, col):
        self.c.ellipse(self.cx + dx, self.by + dy, rx, ry, col)

    def hline(self, dx, dy, w, col):
        self.c.hline(self.cx + dx, self.by + dy, w, col)

    def vline(self, dx, dy, h, col):
        self.c.vline(self.cx + dx, self.by + dy, h, col)
