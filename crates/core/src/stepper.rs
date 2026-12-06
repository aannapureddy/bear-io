//! Frame accumulator: turns variable render frame times into whole fixed steps.

use crate::SIM_HZ;

/// Most steps a single rendered frame may run. A longer stall (tab switch,
/// debugger pause) is dropped instead of replayed, avoiding the spiral of death.
pub const MAX_STEPS_PER_FRAME: u32 = 5;

const STEP_SECS: f64 = 1.0 / SIM_HZ as f64;
/// Absorbs floating-point error so e.g. 120 Hz frames sum to exactly one step.
const EPS: f64 = 1e-9;

#[derive(Debug, Clone, Default)]
pub struct FixedStepper {
    acc: f64,
}

impl FixedStepper {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one rendered frame's duration (seconds) and return how many fixed
    /// steps to run now (`0..=MAX_STEPS_PER_FRAME`).
    pub fn advance(&mut self, frame_secs: f64) -> u32 {
        if !frame_secs.is_finite() || frame_secs <= 0.0 {
            return 0;
        }
        self.acc += frame_secs.min(MAX_STEPS_PER_FRAME as f64 * STEP_SECS);
        let mut steps = 0;
        while self.acc + EPS >= STEP_SECS {
            self.acc -= STEP_SECS;
            steps += 1;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total_steps(frame_secs: f64, frames: usize) -> u32 {
        let mut s = FixedStepper::new();
        (0..frames).map(|_| s.advance(frame_secs)).sum()
    }

    #[test]
    fn sixty_hz_display_runs_one_step_per_frame() {
        assert_eq!(total_steps(1.0 / 60.0, 1000), 1000);
    }

    #[test]
    fn one_twenty_hz_display_runs_every_other_frame() {
        assert_eq!(total_steps(1.0 / 120.0, 1200), 600);
        let mut s = FixedStepper::new();
        let pattern: Vec<u32> = (0..6).map(|_| s.advance(1.0 / 120.0)).collect();
        assert_eq!(pattern, [0, 1, 0, 1, 0, 1]);
    }

    #[test]
    fn odd_refresh_rates_do_not_drift() {
        // 144 Hz for 100 s of frames: exactly 6000 steps (+-1 for the final partial).
        let n = total_steps(1.0 / 144.0, 14_400);
        assert!((5999..=6000).contains(&n), "got {n}");
        // 30 Hz display: two steps per frame.
        assert_eq!(total_steps(1.0 / 30.0, 300), 600);
    }

    #[test]
    fn long_stall_is_capped_and_dropped() {
        let mut s = FixedStepper::new();
        assert_eq!(s.advance(1.0), MAX_STEPS_PER_FRAME);
        // The stall was dropped, not replayed: the next normal frame is normal.
        assert!(s.advance(1.0 / 60.0) <= 1);
    }

    #[test]
    fn bad_frame_times_are_ignored() {
        let mut s = FixedStepper::new();
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(s.advance(bad), 0);
        }
        assert_eq!(s.advance(1.0 / 60.0), 1);
    }
}
