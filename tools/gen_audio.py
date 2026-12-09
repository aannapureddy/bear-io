#!/usr/bin/env python3
"""Regenerate assets/audio/*.wav: every sound effect and the music loops (stdlib only).

    python3 tools/gen_audio.py        # or: make audio

A tiny chiptune synthesizer: square/pulse, triangle, saw, sine and noise oscillators with
pitch sweeps and envelopes. Everything is deterministic (fixed noise seed), so the committed
WAVs reproduce exactly. Burps are pitch-swept saw plus noise. 8-bit mono keeps the whole set
a couple of MB. The cue names here must match crates/core/src/sound.rs (a Rust test
checks that every cue has a file).
"""
import math
import os
import random
import struct
import wave

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "..", "assets", "audio")
SR = 22050          # sound effects
MUSIC_SR = 11025    # music (lo-fi on purpose, and small)
TAU = math.tau


# ------------------------------------------------------------------ oscillators
class Osc:
    """Phase-accumulating oscillator so frequency sweeps stay click-free."""

    def __init__(self, kind, duty=0.5, seed=1):
        self.kind, self.duty, self.phase = kind, duty, 0.0
        self.rng = random.Random(seed)
        self.held = 0.0
        self.count = 0

    def sample(self, freq, sr):
        self.phase = (self.phase + freq / sr) % 1.0
        p = self.phase
        k = self.kind
        if k == "square":
            return 1.0 if p < self.duty else -1.0
        if k == "tri":
            return 4 * abs(p - 0.5) - 1
        if k == "saw":
            return 2 * p - 1
        if k == "sine":
            return math.sin(TAU * p)
        if k == "noise":
            # Sample-and-hold white noise; freq is the hold rate (lower = rougher).
            self.count += freq
            if self.count >= sr or self.count == freq:
                self.count = self.count % sr if self.count >= sr else self.count
                self.held = self.rng.uniform(-1, 1)
            return self.held
        raise ValueError(k)


def lerp_exp(a, b, t):
    """Exponential interpolation (pitch sweeps sound even this way)."""
    if a <= 0 or b <= 0:
        return a + (b - a) * t
    return a * (b / a) ** t


def tone(kind, f0, f1=None, dur=0.2, vol=1.0, duty=0.5, vib=0.0, vib_hz=8.0,
         attack=0.004, release=0.04, curve=1.5, sr=SR, seed=1, tremolo=0.0, trem_hz=14.0):
    """A swept tone with an attack/decay envelope. Returns a list of floats."""
    f1 = f0 if f1 is None else f1
    n = int(dur * sr)
    osc = Osc(kind, duty, seed)
    out = []
    for i in range(n):
        t = i / max(n - 1, 1)
        f = lerp_exp(f0, f1, t)
        if vib:
            f *= 1 + vib * math.sin(TAU * vib_hz * i / sr)
        s = osc.sample(f, sr)
        a = min(1.0, i / max(attack * sr, 1))
        r = min(1.0, (n - 1 - i) / max(release * sr, 1))
        env = a * r * (1 - t) ** (curve - 1) if curve else a * r
        if tremolo:
            env *= 1 - tremolo * (0.5 + 0.5 * math.sin(TAU * trem_hz * i / sr))
        out.append(s * env * vol)
    return out


def noise(dur, rate=6000, vol=1.0, curve=2.0, attack=0.002, sr=SR, seed=7, sweep=None):
    """A burst of noise; `sweep=(r0, r1)` slides the hold rate (a whoosh)."""
    n = int(dur * sr)
    osc = Osc("noise", seed=seed)
    out = []
    for i in range(n):
        t = i / max(n - 1, 1)
        r = lerp_exp(sweep[0], sweep[1], t) if sweep else rate
        s = osc.sample(r, sr)
        a = min(1.0, i / max(attack * sr, 1))
        env = (1 - t) ** (curve - 1) if curve else 1.0
        r = min(1.0, (n - 1 - i) / max(0.012 * sr, 1))   # short fade-out: no click at the end
        out.append(s * a * r * env * vol)
    return out


def mix(*tracks, offsets=None):
    offsets = offsets or [0] * len(tracks)
    n = max(len(t) + o for t, o in zip(tracks, offsets))
    out = [0.0] * n
    for t, o in zip(tracks, offsets):
        for i, v in enumerate(t):
            out[i + o] += v
    return out


def seq(*tracks, gap=0.0, sr=SR):
    out = []
    for t in tracks:
        out += t + [0.0] * int(gap * sr)
    return out


def at(seconds, sr=SR):
    return int(seconds * sr)


def midi(name):
    """'C4' / 'F#3' / 'Bb2' -> MIDI number."""
    base = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}[name[0]]
    i = 1
    if name[i] == "#":
        base += 1
        i += 1
    elif name[i] == "b":
        base -= 1
        i += 1
    return 12 * (int(name[i:]) + 1) + base


def hz(m):
    return 440.0 * 2 ** ((m - 69) / 12)


def note(kind, name, dur, vol=0.8, **k):
    return tone(kind, hz(midi(name)), None, dur, vol, **k)


def normalize(samples, peak=0.85):
    m = max((abs(s) for s in samples), default=1.0) or 1.0
    return [s * peak / m for s in samples]


MUSIC_RMS = 0.155   # every music loop is levelled to this loudness (the mix pass)


def level_music(samples, rms=MUSIC_RMS):
    """Scale a loop to a common RMS so no level or boss is louder than another; never clip."""
    cur = (sum(s * s for s in samples) / len(samples)) ** 0.5 or 1.0
    k = rms / cur
    peak = max(abs(s) for s in samples) or 1.0
    k = min(k, 0.95 / peak)
    return [s * k for s in samples]


def write_wav(name, samples, sr=SR):
    os.makedirs(OUT, exist_ok=True)
    frames = bytearray()
    for s in samples:
        v = max(-1.0, min(1.0, s))
        frames.append(int(round(v * 127)) + 128)   # unsigned 8-bit
    with wave.open(os.path.join(OUT, name + ".wav"), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(1)
        w.setframerate(sr)
        w.writeframes(bytes(frames))


# ------------------------------------------------------------------ the sound effects
def burp(f0, f1, dur, vib=0.06, grit=0.35, seed=3):
    """A burp: a pitch-swept saw with wobble, a sub-octave, and a puff of noise."""
    body = tone("saw", f0, f1, dur, 1.0, vib=vib, vib_hz=15, curve=1.2, release=0.08)
    sub = tone("square", f0 / 2, f1 / 2, dur, 0.5, duty=0.3, vib=vib, vib_hz=15, curve=1.2, release=0.08)
    puff = noise(min(0.12, dur / 2), rate=2200, vol=grit, curve=2.5, seed=seed)
    gurgle = noise(dur, rate=900, vol=0.18, curve=1.0, seed=seed + 1)
    return mix(body, sub, puff, gurgle)


def arpeggio(names, step, kind="square", vol=0.7, dur=None, duty=0.5):
    dur = dur or step * 1.4
    out = []
    for n in names:
        out += note(kind, n, step, vol, release=0.02, duty=duty, curve=1.3) + []
    return out


def seq_notes(names, step, kind="square", vol=0.7, duty=0.5):
    """Notes back to back, `step` seconds each."""
    out = []
    for n in names:
        out += note(kind, n, step, vol, release=0.015, curve=1.2, duty=duty)
    return out


def build_sfx():
    s = {}
    s["jump"] = tone("square", 300, 640, 0.17, 0.7, duty=0.4, curve=1.8)
    s["stomp"] = mix(noise(0.08, rate=5000, vol=0.6, seed=2), tone("square", 220, 70, 0.14, 0.8, duty=0.25))
    s["defeat"] = seq_notes(["C6", "E6", "G6", "C7"], 0.045, "square", 0.6)
    s["bean"] = seq(note("square", "B5", 0.05, 0.6, curve=1.2), note("square", "E6", 0.11, 0.6, curve=1.6))
    s["zap"] = mix(tone("saw", 1900, 260, 0.24, 0.8, curve=1.4), noise(0.12, rate=9000, vol=0.35, seed=4))
    s["zap_powered"] = mix(tone("saw", 2400, 180, 0.4, 0.85, curve=1.3),
                           tone("square", 1200, 150, 0.4, 0.45, duty=0.25, curve=1.3),
                           noise(0.2, rate=9000, vol=0.4, seed=4))
    s["toss"] = tone("tri", 380, 980, 0.13, 0.9, curve=1.6)
    s["toss_powered"] = seq(tone("tri", 380, 980, 0.1, 0.9, curve=1.6), tone("tri", 440, 1100, 0.1, 0.9, curve=1.6),
                            tone("tri", 520, 1250, 0.12, 0.9, curve=1.6), gap=0.01)
    s["dash"] = mix(noise(0.22, vol=0.7, sweep=(1500, 9000), curve=1.6, seed=5), tone("saw", 320, 120, 0.2, 0.4))
    s["dash_powered"] = mix(noise(0.34, vol=0.8, sweep=(1200, 10000), curve=1.5, seed=5),
                            tone("saw", 380, 90, 0.34, 0.55), tone("square", 760, 180, 0.3, 0.25, duty=0.2))
    s["webbed"] = mix(noise(0.28, rate=3500, vol=0.55, curve=1.4, seed=9),
                      tone("sine", 520, 190, 0.3, 0.6, vib=0.08, vib_hz=22))
    s["burp_crab"] = burp(150, 62, 0.36)
    s["burp_octopus"] = burp(105, 44, 0.5, vib=0.07, seed=5)
    s["burp_spider"] = mix(noise(0.2, rate=2600, vol=0.7, curve=2.0, seed=11), tone("square", 920, 360, 0.11, 0.5, duty=0.25))
    s["throw"] = mix(tone("tri", 300, 640, 0.11, 0.8, curve=1.6), noise(0.1, vol=0.35, sweep=(2000, 7000), seed=12))
    s["burp_boss"] = mix(burp(78, 30, 0.95, vib=0.09, grit=0.5, seed=21), tone("sine", 52, 26, 0.95, 0.7, curve=1.1))
    s["tell_small"] = tone("square", 330, 880, 0.3, 0.55, duty=0.3, vib=0.05, vib_hz=18, curve=0.0)
    s["tell_spider"] = noise(0.32, rate=1800, vol=0.55, curve=1.0, seed=13)
    s["tell_wake"] = seq(tone("square", 420, 700, 0.1, 0.6, duty=0.35), tone("square", 700, 1000, 0.1, 0.6, duty=0.35), gap=0.01)
    s["tell_boss"] = mix(tone("saw", 40, 170, 0.8, 0.75, tremolo=0.5, trem_hz=16, curve=0.0, release=0.06),
                         noise(0.8, rate=700, vol=0.3, curve=0.0, seed=14))
    # --- the Docks
    s["tell_gull"] = mix(tone("saw", 1500, 2300, 0.34, 0.7, vib=0.1, vib_hz=19, curve=0.0, release=0.05),
                         tone("square", 760, 1150, 0.34, 0.3, duty=0.2, vib=0.1, vib_hz=19, curve=0.0))
    s["tell_seal"] = seq(mix(tone("saw", 180, 330, 0.16, 0.7, curve=1.2), noise(0.1, rate=1800, vol=0.3, seed=71)),
                         mix(tone("saw", 150, 280, 0.2, 0.7, curve=1.2), noise(0.12, rate=1800, vol=0.3, seed=72)), gap=0.05)
    s["burp_puffer"] = mix(noise(0.22, vol=0.7, sweep=(3500, 1200), curve=1.5, seed=73), tone("sine", 700, 260, 0.16, 0.5, curve=1.4))
    s["tell_rat"] = seq(tone("square", 1800, 2600, 0.05, 0.55, duty=0.2, curve=0.0), tone("square", 2000, 2900, 0.05, 0.55, duty=0.2, curve=0.0),
                        tone("square", 2200, 3200, 0.07, 0.55, duty=0.2, curve=0.0), gap=0.015)
    # --- Pioneer Square
    s["scurry"] = []
    for i in range(16):
        s["scurry"] += noise(0.03, rate=5200 + 900 * (i % 3), vol=0.55, curve=2.2, seed=40 + i)
        s["scurry"] += [0.0] * at(0.012 + 0.004 * (i % 2))
    s["drip"] = seq(tone("sine", 1700, 760, 0.1, 0.8, curve=1.6), tone("sine", 1500, 700, 0.12, 0.35, curve=1.6), gap=0.07)
    s["clink"] = mix(tone("square", 2480, 2480, 0.16, 0.45, duty=0.25, curve=2.4),
                     tone("square", 3320, 3320, 0.12, 0.3, duty=0.25, curve=2.8),
                     noise(0.03, rate=9000, vol=0.3, curve=2.5, seed=48))
    s["roar_ratking"] = mix(burp(92, 34, 1.05, vib=0.1, grit=0.55, seed=51),
                            tone("saw", 700, 1900, 0.5, 0.28, vib=0.12, vib_hz=26, curve=1.0, release=0.15),
                            noise(1.0, rate=1500, vol=0.25, curve=1.3, seed=52))
    s["throw_anchor"] = mix(noise(0.2, vol=0.7, sweep=(900, 3500), curve=1.4, seed=31), tone("saw", 150, 70, 0.22, 0.6, curve=1.3),
                            tone("square", 2100, 900, 0.05, 0.4, duty=0.15))
    s["spout"] = mix(noise(0.55, vol=0.9, sweep=(700, 6000), curve=1.1, seed=32), tone("sine", 90, 260, 0.4, 0.7, curve=1.2),
                     tone("sine", 600, 1500, 0.25, 0.25, vib=0.1, vib_hz=25))
    s["bonk"] = mix(tone("tri", 520, 150, 0.2, 0.95, curve=1.7), tone("square", 1600, 600, 0.04, 0.4, duty=0.2))
    s["pickup_durpin"] = seq_notes(["C5", "E5", "G5", "C6"], 0.07, "square", 0.6, duty=0.35)
    s["pickup_milk"] = seq(tone("sine", 260, 520, 0.09, 0.9), tone("sine", 300, 600, 0.09, 0.9),
                           mix(note("square", "G5", 0.2, 0.5), note("square", "C6", 0.2, 0.4)), gap=0.015)
    s["pickup_umbrella"] = seq_notes(["G5", "B5", "D6", "G6"], 0.06, "tri", 0.8)
    s["find"] = seq(note("square", "E6", 0.07, 0.6, duty=0.25), note("square", "G6", 0.07, 0.6, duty=0.25), note("square", "C7", 0.07, 0.6, duty=0.25), mix(note("square", "E7", 0.3, 0.55, duty=0.25), note("tri", "E6", 0.3, 0.5)), gap=0.0)
    s["splash"] = mix(noise(0.3, vol=0.8, sweep=(1200, 5200), curve=1.5, seed=61), tone("sine", 300, 90, 0.18, 0.5, curve=1.6))
    s["stroke"] = mix(noise(0.14, vol=0.45, sweep=(2400, 900), curve=1.6, seed=62), tone("sine", 360, 520, 0.12, 0.3, curve=1.3))
    s["glide"] = mix(noise(0.2, vol=0.5, sweep=(2500, 900), curve=1.4, seed=33), tone("sine", 700, 420, 0.18, 0.3, curve=1.5))
    s["pickup_binky"] = mix(seq_notes(["E6", "G6", "B6", "E7", "G7", "B7"], 0.05, "square", 0.5, duty=0.25),
                            tone("tri", 1320, 1760, 0.35, 0.3, vib=0.04, vib_hz=26))
    s["hurt"] = mix(tone("saw", 420, 85, 0.3, 0.9, curve=1.4), noise(0.14, rate=4000, vol=0.4, seed=15))
    s["binky_ended"] = tone("tri", 880, 220, 0.4, 0.8, vib=0.06, vib_hz=12, curve=1.3)
    s["died"] = seq_notes(["G4", "E4", "C4", "G3", "C3"], 0.13, "square", 0.6, duty=0.4) + tone("saw", 110, 38, 0.3, 0.6)
    s["respawn"] = seq_notes(["C5", "G5", "C6"], 0.07, "square", 0.5, duty=0.3)
    s["crate_open"] = seq(tone("sine", 160, 80, 0.07, 0.9, curve=2), mix(note("square", "E6", 0.14, 0.55)), gap=0.0)
    s["crate_break"] = mix(noise(0.24, rate=7000, vol=0.9, curve=2.0, seed=16), tone("square", 300, 90, 0.1, 0.5, duty=0.2))
    s["pound"] = mix(tone("sine", 120, 34, 0.26, 1.0, curve=1.8), noise(0.12, rate=3500, vol=0.8, seed=31),
                     tone("square", 200, 60, 0.1, 0.45, duty=0.25))
    s["spring"] = mix(tone("sine", 220, 880, 0.22, 0.8, curve=1.0), tone("square", 440, 1320, 0.16, 0.35, duty=0.25))
    s["boss_hit"] = mix(tone("sine", 140, 38, 0.3, 1.0, curve=1.7), noise(0.15, rate=3000, vol=0.7, seed=17),
                        tone("saw", 1400, 300, 0.2, 0.4))
    s["boss_phase"] = mix(burp(130, 40, 0.7, vib=0.1, grit=0.45, seed=22), tone("saw", 70, 190, 0.6, 0.35, tremolo=0.5))
    s["boss_defeated"] = mix(tone("saw", 160, 24, 1.5, 0.9, vib=0.12, vib_hz=7, curve=1.0, release=0.2),
                             noise(1.4, rate=1200, vol=0.35, curve=1.1, seed=23))
    s["won"] = seq_notes(["C5", "E5", "G5", "C6", "G5", "C6", "E6", "G6"], 0.11, "square", 0.55, duty=0.4) + \
        mix(note("square", "C6", 0.5, 0.5, duty=0.4), note("square", "E6", 0.5, 0.4, duty=0.4), note("square", "G6", 0.5, 0.4, duty=0.4))
    # --- Beacon Hill's plaza: a bell for each wave, a jingle when it falls
    s["wave_start"] = mix(seq(note("square", "A4", 0.12, 0.6, duty=0.3), note("square", "E5", 0.12, 0.6, duty=0.3),
                              note("square", "A5", 0.3, 0.6, duty=0.3), gap=0.0),
                          tone("sine", 110, 60, 0.5, 0.7, curve=1.5))
    s["wave_clear"] = seq_notes(["G5", "B5", "D6", "G6", "B6"], 0.06, "square", 0.5, duty=0.35) + \
        mix(note("square", "G6", 0.25, 0.45, duty=0.35), note("tri", "G5", 0.25, 0.5))
    s["checkpoint"] = seq(note("square", "G5", 0.09, 0.55, duty=0.3), note("square", "D6", 0.2, 0.55, duty=0.3))
    s["door_closed"] = mix(tone("sine", 100, 36, 0.45, 1.0, curve=1.6), noise(0.3, rate=2500, vol=0.8, seed=24))
    s["ui_confirm"] = seq(note("square", "E5", 0.05, 0.5), note("square", "A5", 0.08, 0.5))
    s["ui_pause"] = note("tri", "A4", 0.07, 0.8)
    s["ui_resume"] = note("tri", "E5", 0.07, 0.8)
    return s


# ------------------------------------------------------------------ music
SCALE = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def render_track(bpm, bars, chords, lead, bass_style, drum_style, transpose=0, lead_kind="square",
                 lead_duty=0.5, sr=MUSIC_SR, lead_vol=0.5, arp_vol=0.12):
    """A looping track: lead melody, bass, arpeggio and drums, exactly `bars` long.

    chords: per bar (root MIDI, quality) with quality in {'maj','min','dom7'}.
    lead: per bar, 8 tokens (eighth notes): a note name, '-' to hold, '.' for a rest.
    """
    spb = 60.0 / bpm
    bar_samples = round(4 * spb * sr)
    total = bar_samples * bars
    buf = [0.0] * total

    def add(track, start):
        for i, v in enumerate(track):
            j = start + i
            if j < total:                # never spill past the loop point
                buf[j] += v

    def tr(name):
        return midi(name) + transpose

    for b in range(bars):
        base = b * bar_samples
        eighth = bar_samples // 8
        # Lead
        toks = lead[b].split()
        assert len(toks) == 8, (b, toks)
        i = 0
        while i < 8:
            t = toks[i]
            if t in (".", "-"):
                i += 1
                continue
            length = 1
            while i + length < 8 and toks[i + length] == "-":
                length += 1
            dur = length * eighth / sr
            add(tone(lead_kind, hz(tr(t)), None, dur * 0.95, lead_vol, duty=lead_duty, vib=0.012, vib_hz=6,
                     attack=0.006, release=0.03, curve=1.15, sr=sr), base + i * eighth)
            i += length
        # Bass and arpeggio from the chord
        root, quality = chords[b]
        root += transpose
        third = root + (3 if quality == "min" else 4)
        fifth = root + 7
        seventh = root + 10
        chord = [root + 12, third + 12, fifth + 12] + ([seventh + 12] if quality == "dom7" else [third + 24])
        for k in range(16):  # sixteenth-note arpeggio
            n = chord[k % len(chord)] + 12
            add(tone("square", hz(n), None, spb / 4 * 0.8, arp_vol, duty=0.25, attack=0.002, release=0.01,
                     curve=1.3, sr=sr), base + k * (bar_samples // 16))
        if bass_style == "drone":  # one long root per half bar, felt more than heard
            for half in range(2):
                add(tone("tri", hz(root - 12), None, eighth / sr * 3.9, 0.6, attack=0.02, release=0.08, curve=1.0, sr=sr),
                    base + half * 4 * eighth)
        for k in range(8 if bass_style != "drone" else 0):
            if bass_style == "walk":
                n = [root, root, fifth, root, root + 12, root, fifth, third][k] - 12
            else:  # drive: pounding eighths
                n = [root, root, root + 12, root, root, root + 12, fifth, root + 12][k] - 12
            add(tone("tri", hz(n), None, eighth / sr * 0.9, 0.55, attack=0.003, release=0.02, curve=1.2, sr=sr),
                base + k * eighth)
        # Drums: kick, snare, hats
        for beat in range(4):
            pos = base + beat * (bar_samples // 4)
            if drum_style == "sparse":  # a heartbeat on the bar, and nothing else
                if beat == 0:
                    add(tone("sine", 110, 38, 0.2, 0.55, curve=2.0, sr=sr), pos)
                continue
            if beat in (0, 2) or (drum_style == "boss" and beat == 3):
                add(tone("sine", 150, 45, 0.11, 0.9, curve=2.2, sr=sr), pos)
            if beat in (1, 3):
                add(noise(0.09, rate=5200, vol=0.5, curve=2.2, sr=sr, seed=b * 5 + beat), pos)
            add(noise(0.03, rate=5400, vol=0.18, curve=2.5, sr=sr, seed=100 + beat), pos)
            add(noise(0.03, rate=5400, vol=0.12, curve=2.5, sr=sr, seed=200 + beat), pos + bar_samples // 8)
    # A touch of headroom, then normalize.
    return normalize(buf, 0.8)


LEVEL_CHORDS = [(48, "maj"), (45, "min"), (41, "maj"), (43, "maj"), (48, "maj"), (40, "min"), (41, "maj"), (43, "dom7")]
LEVEL_LEAD = [
    "E5 -  G5 E5 C5 -  D5 E5",
    "C5 -  E5 C5 A4 -  C5 E5",
    "A4 -  C5 A4 F4 -  A4 C5",
    "B4 -  D5 B4 G4 -  B4 D5",
    "G5 -  E5 C5 E5 -  G5 E5",
    "G4 B4 E5 B4 G4 -  B4 -",
    "F5 -  C5 A4 C5 -  F5 C5",
    "D5 -  B4 G4 B4 D5 G5 -",
]
BOSS_CHORDS = [(40, "min"), (40, "min"), (36, "maj"), (38, "maj"), (40, "min"), (40, "min"), (36, "maj"), (35, "dom7")]
BOSS_LEAD = [
    "E5 E5 . E5 G5 -  F#5 -",
    "E5 . B4 . E5 -  . .",
    "G5 G5 . G5 E5 -  D5 -",
    "F#5 -  . A5 F#5 D5 . .",
    "E5 E5 . E5 B5 -  A5 -",
    "G5 -  E5 B4 E5 -  G5 -",
    "C6 -  G5 E5 G5 -  C6 -",
    "B5 A5 G5 F#5 E5 -  . .",
]


DOCKS_CHORDS = [(50, "min"), (46, "maj"), (53, "maj"), (48, "maj"), (50, "min"), (45, "dom7"), (46, "maj"), (45, "dom7")]
DOCKS_LEAD = [
    "D5 -  F5 A5 G5 -  F5 D5",
    "Bb4 - D5 F5 E5 -  D5 Bb4",
    "C5 -  F5 A5 C6 -  A5 F5",
    "E5 -  G5 E5 C5 -  E5 G5",
    "D5 -  A5 -  F5 D5 F5 A5",
    "A4 C#5 E5 A5 G5 -  E5 -",
    "F5 -  D5 Bb4 D5 -  F5 D5",
    "E5 -  C#5 A4 C#5 E5 A5 -",
]
GEODUCK_CHORDS = [(38, "min"), (38, "min"), (34, "maj"), (36, "maj"), (38, "min"), (41, "maj"), (34, "maj"), (33, "dom7")]
GEODUCK_LEAD = [
    "D5 D5 . D5 F5 -  E5 -",
    "D5 . A4 . D5 -  . .",
    "F5 F5 . F5 D5 -  C5 -",
    "E5 -  . G5 E5 C5 . .",
    "D5 D5 . D5 A5 -  G5 -",
    "F5 -  D5 A4 D5 -  F5 -",
    "Bb5 - F5 D5 F5 -  Bb5 -",
    "A5 G5 F5 E5 D5 -  . .",
]


HILL_CHORDS = [(43, "maj"), (40, "min"), (48, "maj"), (50, "maj"), (43, "maj"), (47, "min"), (48, "maj"), (50, "dom7")]
HILL_LEAD = [
    "B4 -  D5 G5 F#5 -  D5 B4",
    "G4 -  B4 E5 D5 -  B4 G4",
    "E5 -  G5 C6 B5 -  G5 E5",
    "F#5 - A5 -  D5 F#5 A5 -",
    "G5 -  B5 -  G5 D5 B4 D5",
    "D5 F#5 B5 - A5 F#5 D5 -",
    "E5 -  G5 E5 C5 E5 G5 -",
    "F#5 A5 C6 A5 F#5 D5 - .",
]
WAVES_CHORDS = [(45, "min"), (45, "min"), (41, "maj"), (43, "maj"), (45, "min"), (40, "maj"), (41, "maj"), (40, "dom7")]
WAVES_LEAD = [
    "A5 A5 . A5 C6 -  B5 -",
    "A5 .  E5 . A5 -  .  .",
    "A5 A5 . A5 F5 -  E5 -",
    "G5 -  . B5 G5 D5 .  .",
    "A5 A5 . A5 E6 -  D6 -",
    "C6 -  A5 E5 A5 - C6 -",
    "F6 -  C6 A5 C6 - F6 -",
    "E6 D6 C6 B5 A5 - .  .",
]
LOCKS_CHORDS = [(38, "min"), (34, "maj"), (41, "maj"), (36, "maj"), (38, "min"), (31, "min"), (34, "maj"), (33, "dom7")]
LOCKS_LEAD = [
    "A4 -  D5 F5 E5 -  D5 A4",
    "D5 -  F5 Bb5 A5 - F5 D5",
    "C5 -  F5 A5 G5 -  F5 C5",
    "E5 -  G5 C6 B5 -  G5 E5",
    "F5 -  A5 D6 C6 -  A5 F5",
    "D5 -  G5 Bb5 A5 - G5 D5",
    "Bb4 - D5 F5 E5 -  D5 Bb4",
    "A4 C#5 E5 A5 G5 - .  .",
]
LOCKMASTER_CHORDS = [(38, "min"), (38, "min"), (34, "maj"), (36, "maj"), (38, "min"), (31, "min"), (34, "maj"), (33, "dom7")]
LOCKMASTER_LEAD = [
    "D5 D5 .  D5 F5 -  E5 -",
    "D5 .  A4 .  D5 -  .  .",
    "D5 D5 .  D5 Bb5 - A5 -",
    "G5 -  .  C6 G5 E5 .  .",
    "D5 D5 .  D5 A5 -  G5 -",
    "F5 -  D5 Bb4 D5 - F5 -",
    "Bb5 - F5 D5 F5 -  Bb5 -",
    "A5 G5 F5 E5 D5 -  .  .",
]
BELLEVUE_CHORDS = [(41, "maj"), (36, "maj"), (38, "min"), (43, "dom7"), (41, "maj"), (45, "min"), (38, "min"), (43, "dom7")]
BELLEVUE_LEAD = [
    "A4 -  C5 F5 E5 -  C5 A4",
    "G4 -  C5 E5 G5 -  E5 C5",
    "A4 -  D5 F5 A5 -  F5 D5",
    "B4 -  D5 G5 F5 -  D5 B4",
    "C5 -  F5 A5 G5 F5 E5 -",
    "E5 -  A5 C6 B5 -  A5 E5",
    "F5 -  A5 D6 C6 -  A5 F5",
    "G5 F5 E5 D5 C5 -  .  .",
]
CEO_CHORDS = [(41, "min"), (41, "min"), (37, "maj"), (39, "maj"), (41, "min"), (36, "maj"), (37, "maj"), (36, "dom7")]
CEO_LEAD = [
    "F5 F5 .  F5 Ab5 - G5 -",
    "F5 .  C5 .  F5 -  .  .",
    "F5 F5 .  F5 Db6 - C6 -",
    "Bb5 - .  Eb6 Bb5 G5 . .",
    "F5 F5 .  F5 C6 -  Bb5 -",
    "Ab5 - F5 C5 F5 - Ab5 -",
    "Db6 - Ab5 F5 Ab5 - Db6 -",
    "C6 Bb5 Ab5 G5 F5 - .  .",
]
RAINIER_CHORDS = [(38, "maj"), (43, "maj"), (35, "min"), (40, "maj"), (38, "maj"), (31, "maj"), (43, "maj"), (45, "dom7")]
RAINIER_LEAD = [
    "D5 -  F#5 A5 B5 - A5 F#5",
    "G5 -  B5 D6 C#6 - B5 G5",
    "F#5 - B5 D6 F#6 - D6 B5",
    "E5 -  G#5 B5 E6 - B5 G#5",
    "F#5 - A5 D6 C#6 - A5 F#5",
    "G5 -  B5 D6 B5 -  G5 D5",
    "B5 -  D6 G6 F#6 - D6 B5",
    "A5 G5 F#5 E5 D5 - .  .",
]
MOUNTAIN_CHORDS = [(38, "min"), (38, "min"), (34, "maj"), (36, "maj"), (38, "min"), (31, "min"), (34, "maj"), (33, "dom7")]
MOUNTAIN_LEAD = [
    "D5 D5 .  D5 F5 -  E5 -",
    "D5 .  A4 .  D5 -  .  .",
    "D5 D5 .  D5 Bb5 - A5 -",
    "G5 -  .  C6 G5 E5 .  .",
    "D5 D5 .  D5 A5 -  G5 -",
    "F5 -  D5 Bb4 D5 - F5 -",
    "Bb5 - A5 G5 F5 -  D5 -",
    "A5 G5 F5 E5 D5 -  A4 .",
]
SQUARE_CHORDS = [(40, "min"), (36, "maj"), (38, "maj"), (35, "dom7"), (40, "min"), (45, "min"), (35, "dom7"), (40, "min")]
SQUARE_LEAD = [
    "E5 -  G5 B5 A5 G5 E5 -",
    "C5 -  E5 G5 E5 C5 E5 -",
    "D5 -  F#5 A5 G5 F#5 D5 -",
    "B4 D#5 F#5 A5 F#5 D#5 B4 -",
    "E5 G5 B5 -  B5 A5 G5 E5",
    "A4 C5 E5 -  E5 C5 A4 -",
    "B4 -  D#5 F#5 A5 -  F#5 D#5",
    "G5 F#5 E5 -  B4 -  E5 -",
]
UNDER_CHORDS = [(40, "min"), (41, "maj"), (40, "min"), (38, "min"), (40, "min"), (41, "maj"), (39, "maj"), (40, "min")]
UNDER_LEAD = [
    "E5 -  -  -  .  .  F5 -",
    "C5 -  -  -  .  .  .  .",
    "E5 -  -  -  G5 -  F#5 -",
    "D5 -  -  -  -  -  .  .",
    "B4 -  -  -  .  .  C5 -",
    "A4 -  -  -  .  .  .  .",
    "Eb5 - -  -  D5 -  -  -",
    "B4 -  -  -  -  -  -  .",
]
RATKING_CHORDS = [(40, "min"), (40, "min"), (41, "maj"), (40, "min"), (38, "min"), (40, "min"), (41, "maj"), (35, "dom7")]
RATKING_LEAD = [
    "E5 F5 E5 .  E5 F5 G5 F5",
    "E5 .  B4 .  E5 -  .  .",
    "F5 F5 .  F5 C6 -  B5 -",
    "A5 G5 F5 E5 .  .  E5 -",
    "D5 D5 .  F5 A5 -  G5 F5",
    "E5 -  G5 B5 E6 -  .  .",
    "F5 A5 C6 -  C6 B5 A5 F5",
    "B5 A5 G5 F#5 E5 - .  .",
]


def build_music():
    return {
        # Beacon Hill: a sunny G-major stroll, its Binky mix, and the plaza's wave fight in A minor.
        "music_hill": render_track(118, 8, HILL_CHORDS, HILL_LEAD, "walk", "level", lead_kind="square",
                                   lead_duty=0.5, lead_vol=0.45),
        "music_hill_fast": render_track(118 * 1.3, 8, HILL_CHORDS, HILL_LEAD, "walk", "level", transpose=2,
                                        lead_kind="square", lead_duty=0.4, lead_vol=0.5),
        "music_waves": render_track(144, 8, WAVES_CHORDS, WAVES_LEAD, "drive", "boss", lead_kind="saw",
                                    lead_vol=0.4),
        # Ballard Locks: a foggy D-minor harbour loop, its Binky mix and the Lockmaster's fight.
        # Bellevue: a bright, buffered F-major office-park loop, its Binky mix and the CEO's keynote drive.
        # Mt. Rainier: a wide-open D-major climb, its Binky mix and the Mountain's slow, heavy eruption.
        "music_rainier": render_track(112, 8, RAINIER_CHORDS, RAINIER_LEAD, "walk", "level", lead_kind="tri",
                                      lead_vol=0.8, arp_vol=0.1),
        "music_rainier_fast": render_track(112 * 1.3, 8, RAINIER_CHORDS, RAINIER_LEAD, "walk", "level",
                                           transpose=2, lead_kind="square", lead_duty=0.25, lead_vol=0.45),
        "music_mountain": render_track(132, 8, MOUNTAIN_CHORDS, MOUNTAIN_LEAD, "drive", "boss",
                                       lead_kind="saw", lead_vol=0.42),
        "music_bellevue": render_track(126, 8, BELLEVUE_CHORDS, BELLEVUE_LEAD, "walk", "level", lead_kind="square",
                                       lead_duty=0.5, lead_vol=0.42),
        "music_bellevue_fast": render_track(126 * 1.3, 8, BELLEVUE_CHORDS, BELLEVUE_LEAD, "walk", "level",
                                            transpose=2, lead_kind="square", lead_duty=0.3, lead_vol=0.48),
        "music_ceo": render_track(152, 8, CEO_CHORDS, CEO_LEAD, "drive", "boss", lead_kind="saw", lead_vol=0.4),
        "music_locks": render_track(104, 8, LOCKS_CHORDS, LOCKS_LEAD, "walk", "level", lead_kind="tri",
                                    lead_vol=0.75, arp_vol=0.1),
        "music_locks_fast": render_track(104 * 1.3, 8, LOCKS_CHORDS, LOCKS_LEAD, "walk", "level", transpose=2,
                                         lead_kind="square", lead_duty=0.25, lead_vol=0.45),
        "music_lockmaster": render_track(140, 8, LOCKMASTER_CHORDS, LOCKMASTER_LEAD, "drive", "boss",
                                         lead_kind="saw", lead_vol=0.4),
    } | build_square_music()


def build_square_music():
    return {
        # Pioneer Square: a brick-street lilt in E minor, an eerie sparse loop below it, and the
        # Rat King's frantic chromatic drive.
        "music_square": render_track(112, 8, SQUARE_CHORDS, SQUARE_LEAD, "walk", "level", lead_kind="square",
                                     lead_duty=0.25, lead_vol=0.45),
        "music_underground": render_track(76, 8, UNDER_CHORDS, UNDER_LEAD, "drone", "sparse", lead_kind="tri",
                                          lead_vol=0.75, arp_vol=0.05),
        "music_ratking": render_track(148, 8, RATKING_CHORDS, RATKING_LEAD, "drive", "boss", lead_kind="saw",
                                      lead_vol=0.4),
        "music_square_fast": render_track(112 * 1.3, 8, SQUARE_CHORDS, SQUARE_LEAD, "walk", "level", transpose=2,
                                          lead_kind="square", lead_duty=0.4, lead_vol=0.5),
    } | build_older_music()


def build_older_music():
    return {
        # The Docks: slower and saltier, a sea-shanty lilt in D minor.
        "music_docks": render_track(100, 8, DOCKS_CHORDS, DOCKS_LEAD, "walk", "level", lead_kind="tri", lead_vol=0.65),
        "music_docks_fast": render_track(100 * 1.3, 8, DOCKS_CHORDS, DOCKS_LEAD, "walk", "level", transpose=2,
                                         lead_kind="square", lead_duty=0.4, lead_vol=0.5),
        "music_geoduck": render_track(138, 8, GEODUCK_CHORDS, GEODUCK_LEAD, "drive", "boss", lead_kind="saw", lead_vol=0.4),
    } | build_market_music()


def build_market_music():
    return {
        "music_level": render_track(124, 8, LEVEL_CHORDS, LEVEL_LEAD, "walk", "level", lead_duty=0.5),
        # The Binky mix: faster and a major third's worth brighter.
        "music_level_fast": render_track(124 * 1.3, 8, LEVEL_CHORDS, LEVEL_LEAD, "walk", "level", transpose=2,
                                         lead_duty=0.4, lead_vol=0.55),
        "music_boss": render_track(150, 8, BOSS_CHORDS, BOSS_LEAD, "drive", "boss", lead_kind="saw", lead_vol=0.4),
    }


def main():
    sfx = build_sfx()
    for name, samples in sorted(sfx.items()):
        write_wav(name, normalize(samples))
    music = build_music()
    for name, samples in sorted(music.items()):
        write_wav(name, level_music(samples), MUSIC_SR)
    total = sum(os.path.getsize(os.path.join(OUT, f)) for f in os.listdir(OUT) if f.endswith(".wav"))
    print(f"wrote {len(sfx)} sound effects and {len(music)} music loops, {total} bytes ({total / 1024:.0f} KiB)")
    assert total < 4_700_000, "audio must stay under its budget (4.7 MB; see AUDIO_BUDGET in sound.rs)"


if __name__ == "__main__":
    main()
