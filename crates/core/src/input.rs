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
}
