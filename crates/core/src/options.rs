//! Player options kept in the save: accessibility switches chosen on the pause screen.

/// What the player has switched on.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Replace blinking and strobing with steady cues, and switch the screen shake off.
    pub reduce_flash: bool,
    /// Make the on-screen touch buttons about a third bigger.
    pub big_touch: bool,
}

/// Every option bit that exists.
pub const ALL_BITS: u8 = 0b11;

impl Options {
    pub fn bits(self) -> u8 {
        u8::from(self.reduce_flash) | u8::from(self.big_touch) << 1
    }

    pub fn from_bits(bits: u8) -> Options {
        Options {
            reduce_flash: bits & 1 != 0,
            big_touch: bits & 2 != 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_round_trip_through_bits() {
        for bits in 0..=ALL_BITS {
            assert_eq!(Options::from_bits(bits).bits(), bits);
        }
        assert_eq!(Options::default().bits(), 0, "everything starts off");
        assert!(Options::from_bits(1).reduce_flash && !Options::from_bits(1).big_touch);
        assert!(Options::from_bits(2).big_touch && !Options::from_bits(2).reduce_flash);
    }
}
