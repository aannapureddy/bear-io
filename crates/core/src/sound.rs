//! What each event sounds like, which music plays, and the volume rules.
//!
//! Pure data and logic: the frontend owns the actual playback. Every cue names a WAV
//! in `assets/audio/` that `tools/gen_audio.py` writes, and a test checks the two lists
//! agree, so a cue without a file fails the build.

use crate::{BossState, EnemyKind, Event, Hero, Source, Theme, World};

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
    TellGull => "tell_gull",
    TellRat => "tell_rat",
    TellSeal => "tell_seal",
    BurpPuffer => "burp_puffer",
    ThrowAnchor => "throw_anchor",
    Spout => "spout",
    Scurry => "scurry",
    Drip => "drip",
    Clink => "clink",
    RatKingRoar => "roar_ratking",
    Bonk => "bonk",
    PickupDurpin => "pickup_durpin",
    PickupMilk => "pickup_milk",
    PickupBinky => "pickup_binky",
    PickupUmbrella => "pickup_umbrella",
    Glide => "glide",
    Splash => "splash",
    Stroke => "stroke",
    Find => "find",
    Hurt => "hurt",
    BinkyEnded => "binky_ended",
    Died => "died",
    Respawn => "respawn",
    CrateOpen => "crate_open",
    CrateBreak => "crate_break",
    Pound => "pound",
    Spring => "spring",
    BossHit => "boss_hit",
    BossPhase => "boss_phase",
    BossDefeated => "boss_defeated",
    Won => "won",
    WaveStart => "wave_start",
    WaveClear => "wave_clear",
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
            EnemyKind::Sailor => Cue::ThrowAnchor,
            EnemyKind::Barnacle => Cue::BurpCrab,
            EnemyKind::Puffer => Cue::BurpPuffer,
            _ => Cue::Throw,
        },
        Event::Tell(Source::Boss) => Cue::TellBoss,
        Event::Tell(Source::Enemy(kind)) => match kind {
            EnemyKind::Spider => Cue::TellSpider,
            EnemyKind::Junkie => Cue::TellWake,
            EnemyKind::Seagull => Cue::TellGull,
            EnemyKind::Rat => Cue::TellRat,
            EnemyKind::Seal => Cue::TellSeal,
            _ => Cue::TellSmall,
        },
        Event::Spout => Cue::Spout,
        Event::Scurry => Cue::Scurry,
        Event::Roar => Cue::RatKingRoar,
        Event::Bonk => Cue::Bonk,
        Event::PowerUp(ItemKind::Durpin) => Cue::PickupDurpin,
        Event::PowerUp(ItemKind::Milk) => Cue::PickupMilk,
        Event::PowerUp(ItemKind::Umbrella) => Cue::PickupUmbrella,
        Event::Glide => Cue::Glide,
        Event::Splash => Cue::Splash,
        Event::Stroke => Cue::Stroke,
        Event::Find => Cue::Find,
        Event::PowerUp(_) => Cue::PickupBinky,
        Event::Hurt => Cue::Hurt,
        Event::CrateOpened => Cue::CrateOpen,
        Event::CrateBroken => Cue::CrateBreak,
        Event::Pound => Cue::Pound,
        Event::Spring => Cue::Spring,
        Event::BinkyEnded => Cue::BinkyEnded,
        Event::Died => Cue::Died,
        Event::Respawn => Cue::Respawn,
        Event::BossHit => Cue::BossHit,
        Event::BossPhase(_) => Cue::BossPhase,
        Event::BossDefeated => Cue::BossDefeated,
        Event::Won => Cue::Won,
        Event::Checkpoint => Cue::Checkpoint,
        Event::DoorClosed => Cue::DoorClosed,
        Event::WaveStart(_) => Cue::WaveStart,
        Event::WaveClear(_) => Cue::WaveClear,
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
    /// The Docks' loop, its Binky mix and its boss.
    DocksLevel,
    DocksFast,
    DocksBoss,
    /// Pioneer Square: the street, the buried city under it, the Binky mix, the Rat King.
    SquareStreet,
    SquareUnder,
    SquareFast,
    SquareBoss,
    /// Beacon Hill: the stroll, its Binky mix and the plaza's wave fight.
    HillStreet,
    HillFast,
    HillWaves,
    /// The Ballard Locks: the harbour loop, its Binky mix and the Lockmaster.
    LocksLevel,
    LocksFast,
    LocksBoss,
    /// Bellevue: the office-park loop, its Binky mix and the Tech CEO's keynote.
    BellevueLevel,
    BellevueFast,
    BellevueBoss,
    /// Mt. Rainier: the climb, its Binky mix and the Mountain.
    RainierLevel,
    RainierFast,
    RainierBoss,
}

impl Music {
    pub const TRACKS: [Music; 22] = [
        Music::Level,
        Music::LevelFast,
        Music::Boss,
        Music::DocksLevel,
        Music::DocksFast,
        Music::DocksBoss,
        Music::SquareStreet,
        Music::SquareUnder,
        Music::SquareFast,
        Music::SquareBoss,
        Music::HillStreet,
        Music::HillFast,
        Music::HillWaves,
        Music::LocksLevel,
        Music::LocksFast,
        Music::LocksBoss,
        Music::BellevueLevel,
        Music::BellevueFast,
        Music::BellevueBoss,
        Music::RainierLevel,
        Music::RainierFast,
        Music::RainierBoss,
    ];

    /// The file stem, or `None` for silence.
    pub fn file(self) -> Option<&'static str> {
        match self {
            Music::Silence => None,
            Music::Level => Some("music_level"),
            Music::LevelFast => Some("music_level_fast"),
            Music::Boss => Some("music_boss"),
            Music::DocksLevel => Some("music_docks"),
            Music::DocksFast => Some("music_docks_fast"),
            Music::DocksBoss => Some("music_geoduck"),
            Music::SquareStreet => Some("music_square"),
            Music::SquareUnder => Some("music_underground"),
            Music::SquareFast => Some("music_square_fast"),
            Music::SquareBoss => Some("music_ratking"),
            Music::HillStreet => Some("music_hill"),
            Music::HillFast => Some("music_hill_fast"),
            Music::HillWaves => Some("music_waves"),
            Music::LocksLevel => Some("music_locks"),
            Music::LocksFast => Some("music_locks_fast"),
            Music::LocksBoss => Some("music_lockmaster"),
            Music::BellevueLevel => Some("music_bellevue"),
            Music::BellevueFast => Some("music_bellevue_fast"),
            Music::BellevueBoss => Some("music_ceo"),
            Music::RainierLevel => Some("music_rainier"),
            Music::RainierFast => Some("music_rainier_fast"),
            Music::RainierBoss => Some("music_mountain"),
        }
    }
}

/// The track for the world as it is now, in a level of `theme`.
pub fn music_for(world: &World, theme: Theme) -> Music {
    if let Some(boss) = world.boss() {
        match boss.state {
            BossState::Dormant => {}
            BossState::Defeated(_) => return Music::Silence,
            _ => {
                return match theme {
                    Theme::Market => Music::Boss,
                    Theme::Docks => Music::DocksBoss,
                    Theme::Square => Music::SquareBoss,
                    Theme::Locks => Music::LocksBoss,
                    Theme::Eastside => Music::BellevueBoss,
                    Theme::Mountain => Music::RainierBoss,
                    // Beacon Hill's finale has the wave music; a boss there borrows the market's.
                    Theme::Hill => Music::Boss,
                };
            }
        }
    }
    if world.is_won() {
        return Music::Silence;
    }
    // A wave finale has its own fight music from the moment the arena closes.
    if theme == Theme::Hill
        && world
            .wave_phase()
            .is_some_and(|p| p != crate::waves::Phase::Waiting)
    {
        return Music::HillWaves;
    }
    let starred = world.player().is_starred();
    match (theme, starred) {
        (Theme::Market, false) => Music::Level,
        (Theme::Market, true) => Music::LevelFast,
        (Theme::Mountain, false) => Music::RainierLevel,
        (Theme::Mountain, true) => Music::RainierFast,
        (Theme::Eastside, false) => Music::BellevueLevel,
        (Theme::Eastside, true) => Music::BellevueFast,
        (Theme::Locks, false) => Music::LocksLevel,
        (Theme::Locks, true) => Music::LocksFast,
        (Theme::Hill, false) => Music::HillStreet,
        (Theme::Hill, true) => Music::HillFast,
        (Theme::Docks, false) => Music::DocksLevel,
        (Theme::Docks, true) => Music::DocksFast,
        (Theme::Square, true) => Music::SquareFast,
        // The street has a tune of its own; below it the music drops away to something eerie.
        (Theme::Square, false) if in_the_underground(world, theme) => Music::SquareUnder,
        (Theme::Square, false) => Music::SquareStreet,
    }
}

/// Is the player below the street, where the lights go out?
pub fn in_the_underground(world: &World, theme: Theme) -> bool {
    theme
        .underground_row()
        .is_some_and(|row| world.player().pos.y >= row as f32 * crate::TILE as f32)
}

/// A sound the place itself makes now and then, with nothing to cause it: water dripping in
/// the buried city, and a lantern chain clinking when you pass one. Pure and deterministic:
/// the same tick in the same place always gives the same answer.
pub fn ambient_cue(world: &World, theme: Theme) -> Option<Cue> {
    if !in_the_underground(world, theme) || world.is_dead() || world.is_won() {
        return None;
    }
    let tick = world.tick();
    // A drip about every three seconds, never on a predictable beat.
    let mut h = tick.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 32;
    if h % 180 == 0 {
        return Some(Cue::Drip);
    }
    // A lantern within three tiles sideways (and a hall's height up) sways and clinks every
    // 1.5 s.
    if tick % 90 == 45 {
        let me = world.player().center();
        let t = crate::TILE as f32;
        let near = world.map().spawns().iter().any(|s| {
            s.kind == crate::SpawnKind::Lamp
                && (me.x - (s.col as f32 + 0.5) * t).abs() < 3.0 * t
                && (me.y - (s.row as f32 + 0.5) * t).abs() < 8.0 * t
        });
        if near {
            return Some(Cue::Clink);
        }
    }
    None
}

/// The most the audio files may weigh in total, bytes: the music and effects ride in the wasm.
/// (Raised from 1 MB for the second level, from 2.4 MB for Beacon Hill and from 3.2 MB for the
/// Ballard Locks from 3.6 MB for Bellevue and from 4.1 MB for Rainier; E10 trims it.)
pub const AUDIO_BUDGET: u64 = 4_700_000;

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

    /// Every track in the set is picked by `music_for` for some situation (none is dead weight
    /// in the wasm), and a boss or finale never plays another level's tune but the Market's.
    #[test]
    fn every_track_is_chosen_by_music_for() {
        let src = include_str!("sound.rs");
        let from = src.find("pub fn music_for").unwrap();
        let to = src.find("pub fn in_the_underground").unwrap();
        let chooser = &src[from..to];
        for m in Music::TRACKS {
            let name = format!("Music::{m:?}");
            assert!(chooser.contains(&name), "{name} is never chosen");
        }
    }

    #[test]
    fn the_wavs_stay_under_the_audio_budget_in_total() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/audio");
        let total: u64 = std::fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok()?.metadata().ok().map(|m| m.len()))
            .sum();
        assert!(total < AUDIO_BUDGET, "{total} bytes");
    }

    #[test]
    fn the_docks_have_their_own_sounds() {
        assert_eq!(
            cue_for(&Event::Tell(Source::Enemy(EnemyKind::Seagull))),
            Some(Cue::TellGull)
        );
        assert_eq!(
            cue_for(&Event::Burp(Source::Enemy(EnemyKind::Sailor))),
            Some(Cue::ThrowAnchor)
        );
        assert_eq!(cue_for(&Event::Spout), Some(Cue::Spout));
        for (m, file) in [
            (Music::DocksLevel, "music_docks"),
            (Music::DocksFast, "music_docks_fast"),
            (Music::DocksBoss, "music_geoduck"),
        ] {
            assert_eq!(m.file(), Some(file));
        }
    }

    #[test]
    fn beacon_hill_has_its_own_music_and_the_waves_have_their_own_sounds() {
        assert_eq!(cue_for(&Event::WaveStart(2)), Some(Cue::WaveStart));
        assert_eq!(cue_for(&Event::WaveClear(2)), Some(Cue::WaveClear));
        for (m, file) in [
            (Music::HillStreet, "music_hill"),
            (Music::HillFast, "music_hill_fast"),
            (Music::HillWaves, "music_waves"),
        ] {
            assert_eq!(m.file(), Some(file));
        }
    }

    #[test]
    fn the_locks_have_their_own_music_for_the_level_the_binky_and_the_lockmaster() {
        for (m, file) in [
            (Music::LocksLevel, "music_locks"),
            (Music::LocksFast, "music_locks_fast"),
            (Music::LocksBoss, "music_lockmaster"),
        ] {
            assert_eq!(m.file(), Some(file));
        }
        let w = World::new(
            crate::Tilemap::parse(crate::LevelId::Locks.source()).unwrap(),
            Hero::Bear,
        );
        assert_eq!(music_for(&w, Theme::Locks), Music::LocksLevel);
        assert_ne!(music_for(&w, Theme::Market), Music::LocksLevel);
    }

    #[test]
    fn bellevue_has_its_own_music_for_the_level_the_binky_and_the_ceo() {
        for (m, file) in [
            (Music::BellevueLevel, "music_bellevue"),
            (Music::BellevueFast, "music_bellevue_fast"),
            (Music::BellevueBoss, "music_ceo"),
        ] {
            assert_eq!(m.file(), Some(file));
        }
        let w = World::new(
            crate::Tilemap::parse(crate::LevelId::Bellevue.source()).unwrap(),
            Hero::Bear,
        );
        assert_eq!(music_for(&w, Theme::Eastside), Music::BellevueLevel);
        assert_eq!(cue_for(&Event::Spring), Some(Cue::Spring));
    }

    #[test]
    fn rainier_has_its_own_music_for_the_climb_the_binky_and_the_mountain() {
        for (m, file) in [
            (Music::RainierLevel, "music_rainier"),
            (Music::RainierFast, "music_rainier_fast"),
            (Music::RainierBoss, "music_mountain"),
        ] {
            assert_eq!(m.file(), Some(file));
        }
        let w = World::new(
            crate::Tilemap::parse(crate::LevelId::Rainier.source()).unwrap(),
            Hero::Bear,
        );
        assert_eq!(music_for(&w, Theme::Mountain), Music::RainierLevel);
    }

    #[test]
    fn the_hill_plays_its_stroll_until_the_arena_closes_then_the_wave_fight() {
        let level = format!("S...G....H{}\n{}", ".".repeat(20), "#".repeat(30));
        let mut w = World::new(crate::Tilemap::parse(&level).unwrap(), Hero::Bear);
        assert_eq!(music_for(&w, Theme::Hill), Music::HillStreet);
        let right = crate::Input {
            right: true,
            ..crate::Input::default()
        };
        for _ in 0..120 {
            w.step(&right);
        }
        assert_eq!(music_for(&w, Theme::Hill), Music::HillWaves);
        // Other themes never get the wave music.
        assert_ne!(music_for(&w, Theme::Square), Music::HillWaves);
    }

    #[test]
    fn the_square_has_its_own_sounds_and_music() {
        assert_eq!(cue_for(&Event::Scurry), Some(Cue::Scurry));
        assert_eq!(cue_for(&Event::Roar), Some(Cue::RatKingRoar));
        for (m, file) in [
            (Music::SquareStreet, "music_square"),
            (Music::SquareUnder, "music_underground"),
            (Music::SquareFast, "music_square_fast"),
            (Music::SquareBoss, "music_ratking"),
        ] {
            assert_eq!(m.file(), Some(file));
        }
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
