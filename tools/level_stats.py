#!/usr/bin/env python3
"""Print the whole-game balance table: one row per level (size, checkpoints and the longest
stretch between them, the enemies that hurt, beans, hidden finds, bot par). TUNING.md carries the
output; rerun this after any level change: `python3 tools/level_stats.py`."""
import os, sys

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LEVELS = [
    ("Pike Place Market", "level1", "market"),
    ("The Docks", "level2", "docks"),
    ("Pioneer Square", "level3", "square"),
    ("Beacon Hill", "level4", "hill"),
    ("Ballard Locks", "level5", "locks"),
    ("Bellevue", "level6", "bellevue"),
    ("Mt. Rainier", "level7", "rainier"),
]
# Characters that hurt (enemies and hazards that spawn from the map).
FOES = set("CWOrZYNJTBMjkpcaeqfhXtinl12AoEKQR3SxyzuVD") - set("SxyzuVD")
BOSSES = set("KQR3EXH")
BEANS = set("*")


def grid(name):
    rows = [l for l in open(os.path.join(ROOT, "assets", "levels", name + ".txt")).read().split("\n")
            if l and not l.startswith(";")]
    return rows


def par_seconds(slug, hero):
    path = os.path.join(ROOT, "assets", "demos", f"{slug}_{hero}.bin")
    return os.path.getsize(path) * 8 / 60.0 if os.path.exists(path) else None


def stats():
    out = []
    for title, name, slug in LEVELS:
        rows = grid(name)
        flat = "".join(rows)
        flags = sorted(c for r in rows for c, ch in enumerate(r) if ch == "F")
        door = [c for r in rows for c, ch in enumerate(r) if ch == "G"]
        marks = [0] + flags + (door or [len(rows[0])])
        gap = max(b - a for a, b in zip(marks, marks[1:]))
        foes = sum(1 for ch in flat if ch in FOES and ch not in BOSSES)
        out.append({
            "title": title, "width": len(rows[0]), "flags": len(flags), "gap": gap,
            "foes": foes, "beans": sum(1 for ch in flat if ch in BEANS),
            "finds": flat.count("g"), "murpin": par_seconds(slug, "murpin"), "bear": par_seconds(slug, "bear"),
        })
    return out


def main():
    print("| Level | Cols | Flags | Longest gap | Foes (per 100 cols) | Beans | Finds | Par Murpin/Spawn | Par Bear | Gold / silver / bronze time |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    for s in stats():
        m = f"{s['murpin']:.0f} s" if s["murpin"] else "-"
        b = f"{s['bear']:.0f} s" if s["bear"] else "-"
        t = "/".join(f"{s['murpin'] * f / 60:.1f}" for f in (1.6, 2.4, 3.6)) + " min" if s["murpin"] else "-"
        dens = 100 * s["foes"] / s["width"]
        print(f"| {s['title']} | {s['width']} | {s['flags']} | {s['gap']} | {s['foes']} ({dens:.1f}) | {s['beans']} | {s['finds']} | {m} | {b} | {t} |")


if __name__ == "__main__":
    sys.exit(main())
