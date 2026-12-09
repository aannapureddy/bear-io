//! The wave director: a deterministic spawner for arena finales that are fought in waves
//! instead of against a boss. It knows nothing about the world; each step it is told how many
//! hostile enemies are still up, and it answers with what to spawn and what just happened.

use crate::enemies::Variant;
use crate::items::ItemKind;

/// Frames between the arena closing and the first wave (2 s): time to take a breath.
pub const INTRO: u16 = 120;
/// Frames between a cleared wave and the next (2.5 s).
pub const BREAK: u16 = 150;

/// One enemy of a wave: what it is, how far from the arena's left edge it appears (in tiles),
/// and how many frames after the wave starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveSpawn {
    pub variant: Variant,
    pub col: i32,
    pub delay: u16,
}

/// A wave: its enemies, and an item that drops when it is cleared (a refill).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wave {
    pub spawns: Vec<WaveSpawn>,
    pub drop: Option<ItemKind>,
}

/// What the director is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The arena is still open: nothing has started.
    Waiting,
    /// The arena just closed; the first wave comes in this many frames.
    Intro(u16),
    /// A wave is on (frames since it started).
    Fighting(u16),
    /// A wave was cleared; the next comes in this many frames.
    Break(u16),
    /// The last wave was cleared.
    Done,
}

/// Something that happened this step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveEvent {
    /// Wave `wave` (1-based) of `total` began.
    Started { wave: u8, total: u8 },
    /// Wave `wave` was cleared; `drop` is the refill to drop, if any.
    Cleared { wave: u8, drop: Option<ItemKind> },
    /// The last wave was cleared: the level is won.
    AllCleared,
}

/// What one step asks of the world.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Directive {
    pub events: Vec<WaveEvent>,
    /// Enemies to put into the arena now.
    pub spawn: Vec<WaveSpawn>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaveDirector {
    waves: Vec<Wave>,
    /// Index of the wave in play (or the next one to start).
    index: usize,
    phase: Phase,
    /// Spawns of the current wave not yet released.
    pending: Vec<WaveSpawn>,
}

impl WaveDirector {
    pub fn new(waves: Vec<Wave>) -> Self {
        Self {
            waves,
            index: 0,
            phase: Phase::Waiting,
            pending: Vec::new(),
        }
    }

    /// The arena closed: the fight begins after the intro.
    pub fn start(&mut self) {
        if self.phase == Phase::Waiting {
            self.phase = Phase::Intro(INTRO);
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// (wave number, how many waves): the wave in play, or the one coming next.
    pub fn progress(&self) -> (u8, u8) {
        let total = self.waves.len() as u8;
        (((self.index + 1) as u8).min(total), total)
    }

    pub fn is_done(&self) -> bool {
        self.phase == Phase::Done
    }

    fn begin_wave(&mut self, out: &mut Directive) {
        self.pending = self.waves[self.index].spawns.clone();
        self.phase = Phase::Fighting(0);
        out.events.push(WaveEvent::Started {
            wave: (self.index + 1) as u8,
            total: self.waves.len() as u8,
        });
    }

    /// Advance one step. `alive` is how many hostile enemies are still up in the arena.
    pub fn step(&mut self, alive: usize) -> Directive {
        let mut out = Directive::default();
        if self.waves.is_empty() {
            return out;
        }
        match self.phase {
            Phase::Waiting | Phase::Done => {}
            Phase::Intro(left) | Phase::Break(left) => {
                if left > 1 {
                    self.phase = match self.phase {
                        Phase::Intro(_) => Phase::Intro(left - 1),
                        _ => Phase::Break(left - 1),
                    };
                } else {
                    self.begin_wave(&mut out);
                }
            }
            Phase::Fighting(clock) => {
                // Release what is due, then see whether the wave is over.
                let (due, later): (Vec<_>, Vec<_>) =
                    self.pending.drain(..).partition(|s| s.delay <= clock);
                self.pending = later;
                out.spawn = due;
                self.phase = Phase::Fighting(clock + 1);
                if self.pending.is_empty() && out.spawn.is_empty() && alive == 0 {
                    let wave = (self.index + 1) as u8;
                    out.events.push(WaveEvent::Cleared {
                        wave,
                        drop: self.waves[self.index].drop,
                    });
                    if self.index + 1 == self.waves.len() {
                        self.phase = Phase::Done;
                        out.events.push(WaveEvent::AllCleared);
                    } else {
                        self.index += 1;
                        self.phase = Phase::Break(BREAK);
                    }
                }
            }
        }
        out
    }
}

/// The plaza finale on Beacon Hill: five waves of Sleepies, escalating, with a Milk Bottle
/// when the third falls. Columns are tiles from the arena's left edge (the plaza is about
/// twenty wide); the Sleepies come in from the right.
pub fn plaza_waves() -> Vec<Wave> {
    use Variant::*;
    let w = |spawns: &[(Variant, i32, u16)], drop| Wave {
        spawns: spawns
            .iter()
            .map(|&(variant, col, delay)| WaveSpawn {
                variant,
                col,
                delay,
            })
            .collect(),
        drop,
    };
    vec![
        w(&[(Standard, 14, 0), (Standard, 18, 60)], None),
        w(
            &[(Jogger, 16, 0), (Standard, 19, 30), (Pajama, 12, 60)],
            None,
        ),
        w(
            &[
                (Standard, 13, 0),
                (Caffeinated, 17, 40),
                (Jogger, 19, 40),
                (Pajama, 15, 80),
            ],
            Some(ItemKind::Milk),
        ),
        w(
            &[
                (Caffeinated, 14, 0),
                (Jogger, 16, 20),
                (Caffeinated, 18, 40),
                (Standard, 20, 60),
                (Pajama, 12, 90),
            ],
            None,
        ),
        w(
            &[
                (Jogger, 13, 0),
                (Caffeinated, 15, 30),
                (Jogger, 17, 60),
                (Caffeinated, 19, 90),
                (Pajama, 11, 100),
                (Standard, 20, 120),
            ],
            None,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spawn(col: i32, delay: u16) -> WaveSpawn {
        WaveSpawn {
            variant: Variant::Standard,
            col,
            delay,
        }
    }

    fn two_waves() -> WaveDirector {
        WaveDirector::new(vec![
            Wave {
                spawns: vec![spawn(5, 0), spawn(7, 10)],
                drop: None,
            },
            Wave {
                spawns: vec![spawn(6, 0)],
                drop: Some(ItemKind::Milk),
            },
        ])
    }

    /// Step until something is asked of the world (or `max` steps pass).
    fn until_event(d: &mut WaveDirector, alive: usize, max: usize) -> (usize, Directive) {
        for i in 0..max {
            let out = d.step(alive);
            if !out.events.is_empty() || !out.spawn.is_empty() {
                return (i + 1, out);
            }
        }
        panic!("nothing happened in {max} steps");
    }

    #[test]
    fn nothing_happens_until_the_arena_closes() {
        let mut d = two_waves();
        for _ in 0..500 {
            assert_eq!(d.step(0), Directive::default());
        }
        assert_eq!(d.phase(), Phase::Waiting);
    }

    #[test]
    fn the_first_wave_comes_after_the_intro_and_releases_spawns_on_their_delays() {
        let mut d = two_waves();
        d.start();
        let (steps, out) = until_event(&mut d, 0, 1000);
        assert_eq!(steps, usize::from(INTRO), "the intro is the stated length");
        assert_eq!(out.events, [WaveEvent::Started { wave: 1, total: 2 }]);
        assert!(out.spawn.is_empty());
        // The first enemy appears at once (delay 0), the second ten steps in.
        let (_, first) = until_event(&mut d, 1, 5);
        assert_eq!(first.spawn, [spawn(5, 0)]);
        let (n, second) = until_event(&mut d, 1, 30);
        assert_eq!(second.spawn, [spawn(7, 10)]);
        assert!((9..=10).contains(&n), "released on its delay, got {n}");
    }

    #[test]
    fn a_wave_is_not_clear_while_anyone_is_up_or_still_to_arrive() {
        let mut d = two_waves();
        d.start();
        until_event(&mut d, 0, 1000);
        for _ in 0..100 {
            let out = d.step(2);
            assert!(!out
                .events
                .iter()
                .any(|e| matches!(e, WaveEvent::Cleared { .. })));
        }
        // Everyone has been released by now; with none up the wave is cleared.
        let out = d.step(0);
        assert_eq!(
            out.events,
            [WaveEvent::Cleared {
                wave: 1,
                drop: None
            }]
        );
        assert!(matches!(d.phase(), Phase::Break(_)));
    }

    #[test]
    fn nobody_alive_before_the_late_spawn_does_not_clear_the_wave_early() {
        let mut d = two_waves();
        d.start();
        until_event(&mut d, 0, 1000);
        // alive = 0 right after the first spawn was released but a later one is pending.
        let out = d.step(0);
        assert!(out.events.is_empty(), "the 10-step spawn is still to come");
    }

    #[test]
    fn waves_follow_each_other_with_a_break_and_the_last_clear_wins() {
        let mut d = two_waves();
        d.start();
        let mut log = Vec::new();
        for _ in 0..2000 {
            let out = d.step(0);
            log.extend(out.events);
            if d.is_done() {
                break;
            }
        }
        assert_eq!(
            log,
            [
                WaveEvent::Started { wave: 1, total: 2 },
                WaveEvent::Cleared {
                    wave: 1,
                    drop: None
                },
                WaveEvent::Started { wave: 2, total: 2 },
                WaveEvent::Cleared {
                    wave: 2,
                    drop: Some(ItemKind::Milk)
                },
                WaveEvent::AllCleared,
            ]
        );
        assert_eq!(d.progress(), (2, 2));
        assert_eq!(d.step(0), Directive::default(), "done stays done");
    }

    #[test]
    fn the_break_between_waves_has_the_stated_length() {
        let mut d = two_waves();
        d.start();
        let mut cleared_at = None;
        for i in 0..2000usize {
            let out = d.step(0);
            if out
                .events
                .iter()
                .any(|e| matches!(e, WaveEvent::Cleared { wave: 1, .. }))
            {
                cleared_at = Some(i);
            }
            if cleared_at.is_some()
                && out
                    .events
                    .contains(&WaveEvent::Started { wave: 2, total: 2 })
            {
                assert_eq!(i - cleared_at.unwrap(), usize::from(BREAK));
                return;
            }
        }
        panic!("wave 2 never started");
    }

    #[test]
    fn the_plaza_waves_escalate_and_refill_once() {
        let w = plaza_waves();
        assert_eq!(w.len(), 5);
        let sizes: Vec<_> = w.iter().map(|x| x.spawns.len()).collect();
        assert!(
            sizes.windows(2).all(|p| p[0] < p[1] || p[1] >= 5),
            "{sizes:?}"
        );
        assert!(sizes[4] > sizes[0] + 2);
        assert_eq!(w.iter().filter(|x| x.drop.is_some()).count(), 1);
        for wave in &w {
            for s in &wave.spawns {
                assert!((6..=20).contains(&s.col), "inside the plaza: {s:?}");
            }
        }
    }
}
