//! What each event sounds like, which music plays, and the volume rules.
//!
//! Pure data and logic: the frontend owns the actual playback. Every cue names a WAV
//! in `assets/audio/` that `tools/gen_audio.py` writes, and a test checks the two lists
//! agree, so a cue without a file fails the build.

use crate::{BossState, EnemyKind, Event, Hero, Source, World};

macro_rules! cues {
    ($($variant:ident => $file:literal),* $(,)?) => {
        /// A sound effect.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Cue { $($variant),* }

        impl Cue {
            pub const ALL: &'static [Cue] = &[$(Cue::$variant),*];

            /// The file stem in `assets/audio/` (without `.wav`).
            pub fn file(self) -> &'static str {
                match self { $(Cue::$variant => $file),* }
            }
        }
    };
}

cues! {
    Jump => "jump",
    Stomp => "stomp",
    Defeat => "defeat",
    Bean => "bean",
    Zap => "zap",
    ZapPowered => "zap_powered",
    Toss => "toss",
    TossPowered => "toss_powered",
    Dash => "dash",
    DashPowered => "dash_powered",
    Webbed => "webbed",
    BurpCrab => "burp_crab",
    BurpOctopus => "burp_octopus",
    BurpSpider => "burp_spider",
    Throw => "throw",
    BurpBoss => "burp_boss",
    TellSmall => "tell_small",
    TellSpider => "tell_spider",
    TellWake => "tell_wake",
    TellBoss => "tell_boss",
    Bonk => "bonk",
    PickupDurpin => "pickup_durpin",
    PickupMilk => "pickup_milk",
    PickupBinky => "pickup_binky",
    Hurt => "hurt",
    BinkyEnded => "binky_ended",
    Died => "died",
    Respawn => "respawn",
    CrateOpen => "crate_open",
    CrateBreak => "crate_break",
    BossHit => "boss_hit",
    BossPhase => "boss_phase",
    BossDefeated => "boss_defeated",
    Won => "won",
    Checkpoint => "checkpoint",
    DoorClosed => "door_closed",
    UiConfirm => "ui_confirm",
    UiPause => "ui_pause",
    UiResume => "ui_resume",
}

/// The sound for a gameplay event, if it has one.
pub fn cue_for(event: &Event) -> Option<Cue> {
    use crate::ItemKind;
    Some(match *event {
        Event::Jump => Cue::Jump,
        Event::Stomp => Cue::Stomp,
        Event::Defeat => Cue::Defeat,
        Event::Bean => Cue::Bean,
        Event::Ability { hero, powered } => match (hero, powered) {
            (Hero::Murpin, false) => Cue::Zap,
            (Hero::Murpin, true) => Cue::ZapPowered,
            (Hero::Spawn, false) => Cue::Toss,
            (Hero::Spawn, true) => Cue::TossPowered,
            (Hero::Bear, false) => Cue::Dash,
            (Hero::Bear, true) => Cue::DashPowered,
        },
        Event::Webbed => Cue::Webbed,
        Event::Burp(Source::Boss) => Cue::BurpBoss,
        Event::Burp(Source::Enemy(kind)) => match kind {
            EnemyKind::Crab => Cue::BurpCrab,
            EnemyKind::Octopus => Cue::BurpOctopus,
            EnemyKind::Spider => Cue::BurpSpider,
            _ => Cue::Throw,
        },
        Event::Tell(Source::Boss) => Cue::TellBoss,
        Event::Tell(Source::Enemy(kind)) => match kind {
            EnemyKind::Spider => Cue::TellSpider,
            EnemyKind::Junkie => Cue::TellWake,
            _ => Cue::TellSmall,
        },
        Event::Bonk => Cue::Bonk,
        Event::PowerUp(ItemKind::Durpin) => Cue::PickupDurpin,
        Event::PowerUp(ItemKind::Milk) => Cue::PickupMilk,
        Event::PowerUp(_) => Cue::PickupBinky,
        Event::Hurt => Cue::Hurt,
        Event::CrateOpened => Cue::CrateOpen,
        Event::CrateBroken => Cue::CrateBreak,
        Event::BinkyEnded => Cue::BinkyEnded,
        Event::Died => Cue::Died,
        Event::Respawn => Cue::Respawn,
        Event::BossHit => Cue::BossHit,
        Event::BossPhase(_) => Cue::BossPhase,
        Event::BossDefeated => Cue::BossDefeated,
        Event::Won => Cue::Won,
        Event::Checkpoint => Cue::Checkpoint,
        Event::DoorClosed => Cue::DoorClosed,
    })
}

/// Which music loop should be playing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Music {
    Silence,
    Level,
    /// The Baby Binky mix: faster and brighter.
    LevelFast,
    Boss,
}

impl Music {
    pub const TRACKS: [Music; 3] = [Music::Level, Music::LevelFast, Music::Boss];

    /// The file stem, or `None` for silence.
    pub fn file(self) -> Option<&'static str> {
        match self {
            Music::Silence => None,
            Music::Level => Some("music_level"),
            Music::LevelFast => Some("music_level_fast"),
            Music::Boss => Some("music_boss"),
        }
    }
}

/// The track for the world as it is now.
pub fn music_for(world: &World) -> Music {
    if let Some(boss) = world.boss() {
        match boss.state {
            BossState::Dormant => {}
            BossState::Defeated(_) => return Music::Silence,
            _ => return Music::Boss,
        }
    }
    if world.is_won() {
        Music::Silence
    } else if world.player().is_starred() {
        Music::LevelFast
    } else {
        Music::Level
    }
}

/// Master volume and mute, adjusted in tenths. Starts fairly quiet: chiptune is loud.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Volume {
    tenths: u8,
    muted: bool,
}

impl Default for Volume {
    fn default() -> Self {
        Self {
            tenths: 6,
            muted: false,
        }
    }
}

impl Volume {
    pub fn up(&mut self) {
        self.tenths = (self.tenths + 1).min(10);
        self.muted = false; // turning it up means you want to hear it
    }

    pub fn down(&mut self) {
        self.tenths = self.tenths.saturating_sub(1);
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }

    pub fn is_muted(&self) -> bool {
        self.muted || self.tenths == 0
    }

    /// 0.0 to 1.0, the level to play at (0 when muted).
    pub fn level(&self) -> f32 {
        if self.is_muted() {
            0.0
        } else {
            f32::from(self.tenths) / 10.0
        }
    }

    pub fn tenths(&self) -> u8 {
        self.tenths
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn wav_stems() -> HashSet<String> {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio");
        std::fs::read_dir(dir)
            .expect("assets/audio exists (run `make audio`)")
            .filter_map(|e| {
                let p = e.ok()?.path();
                if p.extension()? != "wav" {
                    return None;
                }
                Some(p.file_stem()?.to_string_lossy().into_owned())
            })
            .collect()
    }

    #[test]
    fn every_cue_and_track_has_a_wav_and_every_wav_is_used() {
        let have = wav_stems();
        let mut want: HashSet<String> = Cue::ALL.iter().map(|c| c.file().to_string()).collect();
        want.extend(
            Music::TRACKS
                .iter()
                .filter_map(|m| m.file().map(String::from)),
        );
        for w in &want {
            assert!(
                have.contains(w),
                "no assets/audio/{w}.wav: run `make audio`"
            );
        }
        for h in &have {
            assert!(
                want.contains(h),
                "assets/audio/{h}.wav is not used by any cue"
            );
        }
        assert_eq!(
            Cue::ALL.len(),
            Cue::ALL
                .iter()
                .map(|c| c.file())
                .collect::<HashSet<_>>()
                .len()
        );
    }

    #[test]
    fn the_wavs_stay_under_a_megabyte_in_total() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio");
        let total: u64 = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok()?.metadata().ok().map(|m| m.len()))
            .sum();
        assert!(total < 1_000_000, "{total} bytes");
    }

    #[test]
    fn events_pick_the_cue_that_matches_who_made_them() {
        let crab = Event::Burp(Source::Enemy(EnemyKind::Crab));
        assert_eq!(cue_for(&crab), Some(Cue::BurpCrab));
        assert_eq!(cue_for(&Event::Burp(Source::Boss)), Some(Cue::BurpBoss));
        assert_eq!(cue_for(&Event::Tell(Source::Boss)), Some(Cue::TellBoss));
        assert_eq!(
            cue_for(&Event::Tell(Source::Enemy(EnemyKind::Spider))),
            Some(Cue::TellSpider)
        );
        assert_eq!(
            cue_for(&Event::Ability {
                hero: Hero::Bear,
                powered: true
            }),
            Some(Cue::DashPowered)
        );
        assert_eq!(
            cue_for(&Event::Ability {
                hero: Hero::Murpin,
                powered: false
            }),
            Some(Cue::Zap)
        );
        assert_eq!(
            cue_for(&Event::PowerUp(crate::ItemKind::Binky)),
            Some(Cue::PickupBinky)
        );
    }

    #[test]
    fn burps_are_distinct_per_burper() {
        let kinds = [EnemyKind::Crab, EnemyKind::Octopus, EnemyKind::Spider];
        let cues: HashSet<_> = kinds
            .iter()
            .map(|k| cue_for(&Event::Burp(Source::Enemy(*k))).unwrap())
            .collect();
        assert_eq!(cues.len(), 3);
    }

    #[test]
    fn volume_steps_clamp_and_mute_silences() {
        let mut v = Volume::default();
        assert!((v.level() - 0.6).abs() < 1e-6);
        for _ in 0..20 {
            v.up();
        }
        assert!((v.level() - 1.0).abs() < 1e-6);
        v.toggle_mute();
        assert_eq!(v.level(), 0.0);
        assert!(v.is_muted());
        v.up();
        assert!(!v.is_muted(), "turning it up unmutes");
        for _ in 0..20 {
            v.down();
        }
        assert_eq!(v.level(), 0.0, "all the way down is silent");
        assert!(v.is_muted());
    }
}
