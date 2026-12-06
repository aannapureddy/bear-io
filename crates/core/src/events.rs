//! Things that happened during a step. The renderer and audio consume these;
//! the simulation never calls them.

/// A gameplay event emitted by [`crate::World::step`].
///
/// Variants are added as the systems that raise them land; the set below is the
/// list agreed in the GDD (section 10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    Jump,
    Stomp,
    Burp,
    Bonk,
    PowerUp,
    Hurt,
}

/// Events from one step, in the order they occurred.
pub type Events = Vec<Event>;
