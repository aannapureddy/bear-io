//! The three playable heroes (GDD section 5).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hero {
    Murpin,
    Spawn,
    Bear,
}

impl Hero {
    /// Selection order on the character-select screen.
    pub const ALL: [Hero; 3] = [Hero::Murpin, Hero::Spawn, Hero::Bear];

    pub fn name(self) -> &'static str {
        match self {
            Hero::Murpin => "Murpin",
            Hero::Spawn => "Spawn",
            Hero::Bear => "Bear",
        }
    }

    /// One-line description for the select screen.
    pub fn blurb(self) -> &'static str {
        match self {
            Hero::Murpin => "Pink axolotl alien with a probe",
            Hero::Spawn => "Sasquatch baby with a binky",
            Hero::Bear => "Hipster brown bear with a coffee",
        }
    }

    /// Name of the X ability.
    pub fn ability(self) -> &'static str {
        match self {
            Hero::Murpin => "Probe Zap",
            Hero::Spawn => "Binky Toss",
            Hero::Bear => "Coffee Dash",
        }
    }

    fn index(self) -> usize {
        Hero::ALL.iter().position(|h| *h == self).unwrap_or(0)
    }

    pub fn next(self) -> Hero {
        Hero::ALL[(self.index() + 1) % Hero::ALL.len()]
    }

    pub fn prev(self) -> Hero {
        Hero::ALL[(self.index() + Hero::ALL.len() - 1) % Hero::ALL.len()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_wraps_in_both_directions() {
        assert_eq!(Hero::Murpin.next(), Hero::Spawn);
        assert_eq!(Hero::Bear.next(), Hero::Murpin);
        assert_eq!(Hero::Murpin.prev(), Hero::Bear);
        for h in Hero::ALL {
            assert_eq!(h.next().prev(), h);
        }
    }

    #[test]
    fn every_hero_has_text() {
        for h in Hero::ALL {
            assert!(!h.name().is_empty() && !h.blurb().is_empty() && !h.ability().is_empty());
        }
    }
}
