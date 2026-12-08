//! The player's accessibility options as the frontend sees them: set once from the save (and
//! again whenever they are toggled on the pause screen), read anywhere that draws.

use std::sync::atomic::{AtomicU8, Ordering};

use bear_core::options::Options;

static BITS: AtomicU8 = AtomicU8::new(0);

pub fn set(options: Options) {
    BITS.store(options.bits(), Ordering::Relaxed);
}

pub fn get() -> Options {
    Options::from_bits(BITS.load(Ordering::Relaxed))
}

/// Steady cues instead of blinking and strobing, and no screen shake.
pub fn reduce_flash() -> bool {
    get().reduce_flash
}

/// Bigger on-screen touch buttons.
pub fn big_touch() -> bool {
    get().big_touch
}
