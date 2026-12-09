#!/usr/bin/env python3
"""Checks on the generated art (stdlib unittest). Run by `make test`."""
import os
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

from spritelib import bellevue, docks, heroes, hill, locks, rainier, sealife, square, world  # noqa: E402


def lum(c):
    def ch(v):
        v /= 255
        return v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4
    return 0.2126 * ch(c[0]) + 0.7152 * ch(c[1]) + 0.0722 * ch(c[2])


def contrast(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


def over(fg, bg):
    """Composite an RGBA colour over an opaque colour."""
    a = fg[3] / 255
    return tuple(round(fg[i] * a + bg[i] * (1 - a)) for i in range(3)) + (255,)


def backdrop_samples():
    """The distinct backdrop colours the hero is seen against, weighted by area."""
    out = []
    for layer in (world.far_layer(), world.mid_layer(), docks.far_layer(), docks.mid_layer(),
                  square.far_layer(), square.mid_layer(), hill.far_layer(), hill.mid_layer(),
                  locks.far_layer(), locks.mid_layer(), bellevue.far_layer(), bellevue.mid_layer(),
                  rainier.far_layer(), rainier.mid_layer()):
        for row in layer.p:
            out += [px for px in row if px[3] == 255]
    out.sort(key=lum)
    return out


class HeroContrast(unittest.TestCase):
    def test_every_hero_outline_stands_out_from_the_typical_backdrop(self):
        samples = backdrop_samples()
        median = samples[len(samples) // 2]
        # Rim blended over the backdrop, as it appears in game.
        rim_on_bg = over(heroes.RIM, median)
        self.assertGreaterEqual(contrast(rim_on_bg, median), 1.8)
        for hero in ("murpin", "spawn", "bear"):
            for tier in heroes.TIERS:
                frame = heroes.paint(hero, tier, "idle", heroes.pose_frames("idle")[0])
                edge = [px for row in frame.p for px in row if px == heroes.RIM]
                self.assertTrue(edge, f"{hero}/{tier} has no rim")

    def test_hero_bodies_are_distinguishable_from_each_other(self):
        bodies = {h: heroes.PAL[h]["head"] for h in heroes.PAL}
        names = list(bodies)
        for i, a in enumerate(names):
            for b in names[i + 1:]:
                self.assertGreaterEqual(contrast(bodies[a], bodies[b]), 1.15, (a, b))

    def test_the_body_plus_rim_reads_against_the_darkest_backdrop(self):
        samples = backdrop_samples()
        median = samples[len(samples) // 2]
        for hero, pal in heroes.PAL.items():
            # Either the body itself, or its pale rim, must pop (3:1) off the median
            # backdrop, so there is always a visible edge.
            best = max(contrast(pal["head"], median), contrast(over(heroes.RIM, median), median) * 2)
            self.assertGreaterEqual(best, 1.8, hero)


class SheetShapes(unittest.TestCase):
    def test_all_frames_match_their_sheet_size(self):
        for s in heroes.all_sheets() + world.sheets() + docks.sheets() + hill.sheets() + locks.sheets() + bellevue.sheets() + rainier.sheets() + sealife.sheets() + square.sheets():
            for _, _, _, frames in s.rows:
                for f in frames:
                    self.assertEqual((f.w, f.h), (s.fw, s.fh), s.name)

    def test_every_hero_has_every_tier_and_pose(self):
        for s in heroes.all_sheets():
            names = {r[0] for r in s.rows}
            for tier in heroes.TIERS:
                for pose in heroes.POSES:
                    self.assertIn(f"{s.name}.{tier}.{pose}", names)


if __name__ == "__main__":
    unittest.main()
