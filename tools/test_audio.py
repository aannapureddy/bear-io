#!/usr/bin/env python3
"""Checks on the generated audio: python3 tools/test_audio.py (also run by `make test`)."""
import os
import unittest
import wave

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets", "audio")


def load(name):
    with wave.open(os.path.join(OUT, name + ".wav"), "rb") as w:
        assert w.getnchannels() == 1 and w.getsampwidth() == 1, name
        raw = w.readframes(w.getnframes())
        return [(b - 128) / 127 for b in raw], w.getframerate()


def names():
    return sorted(f[:-4] for f in os.listdir(OUT) if f.endswith(".wav"))


class AudioTests(unittest.TestCase):
    def test_everything_is_mono_8bit_and_audible(self):
        for n in names():
            s, sr = load(n)
            peak = max(abs(v) for v in s)
            self.assertGreater(peak, 0.5, f"{n} is too quiet")
            self.assertLessEqual(peak, 1.0)
            rms = (sum(v * v for v in s) / len(s)) ** 0.5
            self.assertGreater(rms, 0.03, f"{n} is nearly silent")

    def test_effects_are_short_and_start_and_end_without_a_click(self):
        for n in names():
            if n.startswith("music_"):
                continue
            s, sr = load(n)
            dur = len(s) / sr
            self.assertLess(dur, 2.2, f"{n} is {dur:.2f}s")
            self.assertGreater(dur, 0.05, f"{n} is too short")
            self.assertLess(abs(s[0]), 0.15, f"{n} starts with a click")
            self.assertLess(abs(s[-1]), 0.15, f"{n} ends with a click")

    def test_music_loops_are_whole_bars_and_close_at_the_seam(self):
        for n, bpm in (("music_level", 124), ("music_level_fast", 124 * 1.3), ("music_boss", 150),
                       ("music_docks", 100), ("music_docks_fast", 100 * 1.3), ("music_geoduck", 138),
                       ("music_square", 112), ("music_square_fast", 112 * 1.3), ("music_underground", 76),
                       ("music_ratking", 148), ("music_hill", 118), ("music_hill_fast", 118 * 1.3),
                       ("music_waves", 144), ("music_locks", 104), ("music_locks_fast", 104 * 1.3),
                       ("music_lockmaster", 140), ("music_bellevue", 126), ("music_bellevue_fast", 126 * 1.3),
                       ("music_ceo", 152), ("music_rainier", 112), ("music_rainier_fast", 112 * 1.3),
                       ("music_mountain", 132)):
            s, sr = load(n)
            bar = round(4 * 60.0 / bpm * sr)
            self.assertEqual(len(s), bar * 8, f"{n} must be exactly 8 bars")
            # The last sample and the first should be near each other (no pop on loop).
            self.assertLess(abs(s[-1] - s[0]), 0.35, f"{n} pops at the loop point")
            self.assertGreater(len(s) / sr, 8.0)

    def test_music_loops_are_levelled_to_one_loudness(self):
        rms = {}
        for n in names():
            if n.startswith("music_"):
                s, _ = load(n)
                rms[n] = (sum(v * v for v in s) / len(s)) ** 0.5
        lo, hi = min(rms.values()), max(rms.values())
        self.assertLess(hi / lo, 1.1, f"loudest/quietest music differ by {hi / lo:.2f}x: {rms}")

    def test_the_whole_set_is_under_a_megabyte(self):
        total = sum(os.path.getsize(os.path.join(OUT, f + ".wav")) for f in names())
        self.assertLess(total, 4_700_000)

    def test_generation_is_deterministic(self):
        import importlib.util
        spec = importlib.util.spec_from_file_location("gen_audio", os.path.join(HERE, "gen_audio.py"))
        g = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(g)
        a = g.build_sfx()
        b = g.build_sfx()
        for k in ("jump", "burp_boss", "won"):
            self.assertEqual(a[k], b[k], k)


if __name__ == "__main__":
    unittest.main()
