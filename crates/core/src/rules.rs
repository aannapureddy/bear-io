//! Who hurts whom (GDD sections 7 and 8), in one place.
//!
//! Every enemy reports a [`Target`] (its class and current [`Stance`]); this
//! module decides what a contact or attack does. Individual enemies never
//! hard-code "stomp kills me", so the rules stay consistent and testable:
//!
//! * **Burpins die** when stomped, hit by an ability, or touched while the
//!   player is starred (Baby Binky).
//! * **Pedestrians are never killed**: the same things *bonk* them instead.
//! * **The boss** only takes damage from a head stomp during its vulnerable
//!   window; everything else bounces off or is ignored.
//! * Any other contact hurts the player.

use crate::collide::Aabb;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyClass {
    Burpin,
    Pedestrian,
    Boss,
}

/// What an enemy is currently susceptible to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stance {
    /// Normal behaviour: dangerous to touch and attackable.
    Active,
    /// Touching does nothing either way (e.g. a nodding junkie you can walk
    /// past). Attacks from a distance can still bonk it.
    Harmless,
    /// Bonked or defeated: ignored entirely.
    Out,
    /// The boss's recovery window: a head stomp now deals damage.
    Vulnerable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target {
    pub class: EnemyClass,
    pub stance: Stance,
}

impl Target {
    pub const fn new(class: EnemyClass, stance: Stance) -> Self {
        Self { class, stance }
    }
}

/// How the player (or something of theirs) hit an enemy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Attack {
    /// Landed on its head.
    Stomp,
    /// Touched it while invincible from a Baby Binky.
    Starred,
    /// A hero's X ability (zap, thrown binky, dash).
    Ability,
}

/// What happens to the enemy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetEffect {
    None,
    /// Burpins die.
    Defeat,
    /// Pedestrians are stunned and shuffle off.
    Bonk,
    /// The boss loses one of its three hit points.
    BossHit,
}

/// What a body-to-body overlap means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Contact {
    /// Nothing happens.
    Ignore,
    /// The player attacks the enemy.
    Attack(Attack),
    /// The enemy hurts the player.
    HurtPlayer,
}

/// Pixels of slack: a player whose feet were this far below an enemy's top
/// last step still counts as landing on it.
pub const STOMP_TOLERANCE: f32 = 4.0;

/// Is this overlap a stomp? The player must be moving down and have been
/// (roughly) above the enemy's head before this step's movement.
pub fn is_stomp(player_prev_bottom: f32, player_vel_y: f32, target: &Aabb) -> bool {
    player_vel_y > 0.0 && player_prev_bottom <= target.y + STOMP_TOLERANCE
}

/// Classify an overlap between the player and an enemy.
pub fn classify_contact(starred: bool, stomping: bool, target: Target) -> Contact {
    if matches!(target.stance, Stance::Out | Stance::Harmless) {
        Contact::Ignore
    } else if starred {
        Contact::Attack(Attack::Starred)
    } else if stomping {
        Contact::Attack(Attack::Stomp)
    } else {
        Contact::HurtPlayer
    }
}

/// What an attack does to the enemy.
pub fn resolve_attack(attack: Attack, target: Target) -> TargetEffect {
    use EnemyClass::*;
    use Stance::*;
    match (target.class, target.stance) {
        (_, Out) => TargetEffect::None,
        // The boss only ever takes a head stomp in its vulnerable window.
        (Boss, Vulnerable) if attack == Attack::Stomp => TargetEffect::BossHit,
        (Boss, _) => TargetEffect::None,
        // A harmless pedestrian cannot be stomped or touched (those contacts
        // are ignored) but can still be bonked by a ranged ability.
        (Pedestrian, Harmless) if attack == Attack::Ability => TargetEffect::Bonk,
        (_, Harmless) => TargetEffect::None,
        (Burpin, _) => TargetEffect::Defeat,
        (Pedestrian, _) => TargetEffect::Bonk,
    }
}

/// Does a stomp on this target bounce the player (even if it does no damage)?
pub fn stomp_bounces(target: Target) -> bool {
    !matches!(target.stance, Stance::Out | Stance::Harmless)
}

#[cfg(test)]
mod tests {
    use super::*;
    use Attack::*;
    use EnemyClass::*;
    use Stance::*;
    use TargetEffect as E;

    const CLASSES: [EnemyClass; 3] = [Burpin, Pedestrian, Boss];
    const STANCES: [Stance; 4] = [Active, Harmless, Out, Vulnerable];

    fn t(class: EnemyClass, stance: Stance) -> Target {
        Target::new(class, stance)
    }

    /// The whole attack table: attack x class x stance -> effect on the enemy.
    /// Written out longhand (not derived from the function) on purpose.
    #[test]
    fn attack_table_covers_every_combination() {
        #[rustfmt::skip]
        let table: [(Attack, EnemyClass, Stance, TargetEffect); 36] = [
            // ---- Stomp
            (Stomp, Burpin,     Active,     E::Defeat),
            (Stomp, Burpin,     Harmless,   E::None),
            (Stomp, Burpin,     Out,        E::None),
            (Stomp, Burpin,     Vulnerable, E::Defeat),
            (Stomp, Pedestrian, Active,     E::Bonk),
            (Stomp, Pedestrian, Harmless,   E::None),
            (Stomp, Pedestrian, Out,        E::None),
            (Stomp, Pedestrian, Vulnerable, E::Bonk),
            (Stomp, Boss,       Active,     E::None),
            (Stomp, Boss,       Harmless,   E::None),
            (Stomp, Boss,       Out,        E::None),
            (Stomp, Boss,       Vulnerable, E::BossHit),
            // ---- Starred (Baby Binky)
            (Starred, Burpin,     Active,     E::Defeat),
            (Starred, Burpin,     Harmless,   E::None),
            (Starred, Burpin,     Out,        E::None),
            (Starred, Burpin,     Vulnerable, E::Defeat),
            (Starred, Pedestrian, Active,     E::Bonk),
            (Starred, Pedestrian, Harmless,   E::None),
            (Starred, Pedestrian, Out,        E::None),
            (Starred, Pedestrian, Vulnerable, E::Bonk),
            (Starred, Boss,       Active,     E::None),
            (Starred, Boss,       Harmless,   E::None),
            (Starred, Boss,       Out,        E::None),
            (Starred, Boss,       Vulnerable, E::None),
            // ---- Ability (zap, binky toss, coffee dash)
            (Ability, Burpin,     Active,     E::Defeat),
            (Ability, Burpin,     Harmless,   E::None),
            (Ability, Burpin,     Out,        E::None),
            (Ability, Burpin,     Vulnerable, E::Defeat),
            (Ability, Pedestrian, Active,     E::Bonk),
            (Ability, Pedestrian, Harmless,   E::Bonk),
            (Ability, Pedestrian, Out,        E::None),
            (Ability, Pedestrian, Vulnerable, E::Bonk),
            (Ability, Boss,       Active,     E::None),
            (Ability, Boss,       Harmless,   E::None),
            (Ability, Boss,       Out,        E::None),
            (Ability, Boss,       Vulnerable, E::None),
        ];
        for (attack, class, stance, want) in table {
            assert_eq!(
                resolve_attack(attack, t(class, stance)),
                want,
                "{attack:?} on {class:?}/{stance:?}"
            );
        }
        // The table really is exhaustive.
        let combos = [Stomp, Starred, Ability].len() * CLASSES.len() * STANCES.len();
        assert_eq!(table.len(), combos);
    }

    #[test]
    fn pedestrians_are_never_defeated_and_only_burpins_die() {
        for attack in [Stomp, Starred, Ability] {
            for stance in STANCES {
                assert_ne!(resolve_attack(attack, t(Pedestrian, stance)), E::Defeat);
                assert_ne!(resolve_attack(attack, t(Boss, stance)), E::Defeat);
                assert_ne!(resolve_attack(attack, t(Burpin, stance)), E::Bonk);
            }
        }
    }

    #[test]
    fn the_boss_takes_damage_from_exactly_one_thing() {
        let mut damaging = Vec::new();
        for attack in [Stomp, Starred, Ability] {
            for stance in STANCES {
                if resolve_attack(attack, t(Boss, stance)) != E::None {
                    damaging.push((attack, stance));
                }
            }
        }
        assert_eq!(damaging, vec![(Stomp, Vulnerable)]);
    }

    #[test]
    fn contact_table() {
        // (starred, stomping, class, stance) -> contact
        #[rustfmt::skip]
        let rows = [
            // Plain walk into an active enemy from the side: it hurts you.
            (false, false, Burpin,     Active,     Contact::HurtPlayer),
            (false, false, Pedestrian, Active,     Contact::HurtPlayer),
            (false, false, Boss,       Active,     Contact::HurtPlayer),
            (false, false, Boss,       Vulnerable, Contact::HurtPlayer),
            // Landing on top.
            (false, true,  Burpin,     Active,     Contact::Attack(Stomp)),
            (false, true,  Pedestrian, Active,     Contact::Attack(Stomp)),
            (false, true,  Boss,       Active,     Contact::Attack(Stomp)),
            (false, true,  Boss,       Vulnerable, Contact::Attack(Stomp)),
            // Starred beats stomping and walking: you attack, never get hurt.
            (true,  false, Burpin,     Active,     Contact::Attack(Starred)),
            (true,  true,  Burpin,     Active,     Contact::Attack(Starred)),
            (true,  false, Pedestrian, Active,     Contact::Attack(Starred)),
            (true,  false, Boss,       Active,     Contact::Attack(Starred)),
            // Harmless and out-of-play enemies never interact on contact.
            (false, false, Pedestrian, Harmless,   Contact::Ignore),
            (false, true,  Pedestrian, Harmless,   Contact::Ignore),
            (true,  false, Pedestrian, Harmless,   Contact::Ignore),
            (false, false, Burpin,     Out,        Contact::Ignore),
            (false, true,  Pedestrian, Out,        Contact::Ignore),
            (true,  true,  Boss,       Out,        Contact::Ignore),
        ];
        for (starred, stomping, class, stance, want) in rows {
            assert_eq!(
                classify_contact(starred, stomping, t(class, stance)),
                want,
                "starred={starred} stomping={stomping} {class:?}/{stance:?}"
            );
        }
    }

    #[test]
    fn a_starred_player_is_never_hurt_by_contact() {
        for class in CLASSES {
            for stance in STANCES {
                for stomping in [false, true] {
                    assert_ne!(
                        classify_contact(true, stomping, t(class, stance)),
                        Contact::HurtPlayer
                    );
                }
            }
        }
    }

    #[test]
    fn stomping_bounces_off_anything_solid_even_an_armored_boss() {
        assert!(stomp_bounces(t(Burpin, Active)));
        assert!(stomp_bounces(t(Pedestrian, Active)));
        assert!(
            stomp_bounces(t(Boss, Active)),
            "bounces off an armored boss"
        );
        assert!(stomp_bounces(t(Boss, Vulnerable)));
        assert!(
            !stomp_bounces(t(Pedestrian, Harmless)),
            "walkable, no bounce"
        );
        assert!(!stomp_bounces(t(Burpin, Out)));
        // And a bounce off the armored boss does no damage.
        assert_eq!(resolve_attack(Stomp, t(Boss, Active)), E::None);
    }

    #[test]
    fn stomp_geometry() {
        let enemy = Aabb::new(100.0, 100.0, 14.0, 14.0);
        // Falling, feet were above the head: stomp.
        assert!(is_stomp(99.0, 120.0, &enemy));
        assert!(
            is_stomp(100.0 + STOMP_TOLERANCE, 50.0, &enemy),
            "boundary counts"
        );
        // Feet were already well inside the enemy: a side hit.
        assert!(!is_stomp(100.0 + STOMP_TOLERANCE + 0.5, 120.0, &enemy));
        // Rising or standing still is never a stomp, however high the feet.
        assert!(!is_stomp(80.0, -10.0, &enemy));
        assert!(!is_stomp(80.0, 0.0, &enemy));
    }
}
