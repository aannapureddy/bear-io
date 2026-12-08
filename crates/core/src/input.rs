//! Player input as seen by the simulation: plain held-state, no engine types.

/// Held state of the game keys for one simulation step.
///
/// Edges (just-pressed / just-released) are derived inside the simulation from
/// consecutive steps, so replaying the same `Input` sequence is deterministic.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    /// Jump (Space).
    pub jump: bool,
    /// Character ability (X).
    pub x: bool,
    /// Duck (S or Down).
    pub down: bool,
}

impl Input {
    /// Keys held in either input (used to latch short taps across render frames).
    pub fn merge(self, other: Input) -> Input {
        Input {
            left: self.left || other.left,
            right: self.right || other.right,
            jump: self.jump || other.jump,
            x: self.x || other.x,
            down: self.down || other.down,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_is_a_per_key_or() {
        let a = Input {
            left: true,
            ..Input::default()
        };
        let b = Input {
            jump: true,
            ..Input::default()
        };
        assert_eq!(
            a.merge(b),
            Input {
                left: true,
                jump: true,
                ..Input::default()
            }
        );
        assert_eq!(Input::default().merge(Input::default()), Input::default());
    }
}
