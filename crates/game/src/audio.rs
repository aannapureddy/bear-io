//! Sound playback: the one place that touches macroquad's audio.
//!
//! Browsers refuse to play audio before a user gesture, so nothing is decoded or played
//! until [`Audio::unlock`] runs on the Start press. Until then every call is a no-op.
//! The WAVs are embedded in the binary (like the sprites) so native and wasm behave alike.
//! What plays and when is decided in `bear_core::sound`; this file only plays it.

use std::collections::HashMap;

use bear_core::{Cue, Music, Volume};
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};

/// Music sits under the effects.
const MUSIC_GAIN: f32 = 0.45;

macro_rules! wav {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!("../../../assets/audio/", $name, ".wav")) as &[u8],
        )
    };
}

/// Every WAV the cues and tracks may name, embedded. A test keeps this in step with
/// `Cue::ALL` and `Music::TRACKS`.
const WAVS: &[(&str, &[u8])] = &[
    wav!("jump"),
    wav!("stomp"),
    wav!("defeat"),
    wav!("bean"),
    wav!("zap"),
    wav!("zap_powered"),
    wav!("toss"),
    wav!("toss_powered"),
    wav!("dash"),
    wav!("dash_powered"),
    wav!("webbed"),
    wav!("burp_crab"),
    wav!("burp_octopus"),
    wav!("burp_spider"),
    wav!("throw"),
    wav!("burp_boss"),
    wav!("tell_small"),
    wav!("tell_spider"),
    wav!("tell_wake"),
    wav!("tell_boss"),
    wav!("bonk"),
    wav!("pickup_durpin"),
    wav!("pickup_milk"),
    wav!("pickup_binky"),
    wav!("pickup_umbrella"),
    wav!("glide"),
    wav!("splash"),
    wav!("stroke"),
    wav!("find"),
    wav!("hurt"),
    wav!("binky_ended"),
    wav!("died"),
    wav!("respawn"),
    wav!("crate_open"),
    wav!("crate_break"),
    wav!("pound"),
    wav!("spring"),
    wav!("boss_hit"),
    wav!("boss_phase"),
    wav!("boss_defeated"),
    wav!("tell_gull"),
    wav!("tell_rat"),
    wav!("tell_seal"),
    wav!("burp_puffer"),
    wav!("scurry"),
    wav!("drip"),
    wav!("clink"),
    wav!("roar_ratking"),
    wav!("throw_anchor"),
    wav!("spout"),
    wav!("won"),
    wav!("wave_start"),
    wav!("wave_clear"),
    wav!("checkpoint"),
    wav!("door_closed"),
    wav!("ui_confirm"),
    wav!("ui_pause"),
    wav!("ui_resume"),
    wav!("music_level"),
    wav!("music_level_fast"),
    wav!("music_boss"),
    wav!("music_docks"),
    wav!("music_docks_fast"),
    wav!("music_geoduck"),
    wav!("music_square"),
    wav!("music_underground"),
    wav!("music_square_fast"),
    wav!("music_ratking"),
    wav!("music_hill"),
    wav!("music_hill_fast"),
    wav!("music_waves"),
    wav!("music_locks"),
    wav!("music_locks_fast"),
    wav!("music_lockmaster"),
    wav!("music_bellevue"),
    wav!("music_bellevue_fast"),
    wav!("music_ceo"),
    wav!("music_rainier"),
    wav!("music_rainier_fast"),
    wav!("music_mountain"),
];

pub struct Audio {
    unlocked: bool,
    sfx: HashMap<Cue, Sound>,
    music: HashMap<Music, Sound>,
    playing: Music,
    pub volume: Volume,
    /// Frames left to show the volume toast.
    toast: u16,
}

impl Audio {
    /// Silent and empty: nothing is loaded until [`Audio::unlock`].
    pub fn new() -> Self {
        Self {
            unlocked: false,
            sfx: HashMap::new(),
            music: HashMap::new(),
            playing: Music::Silence,
            volume: Volume::default(),
            toast: 0,
        }
    }

    /// Call from the first key press or click (the Start press). Decodes the sounds.
    /// A sound that fails to decode is skipped: the game is playable without it.
    pub async fn unlock(&mut self) {
        if self.unlocked {
            return;
        }
        self.unlocked = true;
        for (name, bytes) in WAVS {
            let Ok(sound) = load_sound_from_bytes(bytes).await else {
                continue;
            };
            if let Some(cue) = Cue::ALL.iter().find(|c| c.file() == *name) {
                self.sfx.insert(*cue, sound);
            } else if let Some(m) = Music::TRACKS.iter().find(|m| m.file() == Some(*name)) {
                self.music.insert(*m, sound);
            }
        }
    }

    /// Play a sound effect once (does nothing before the unlock, or while muted).
    pub fn play(&self, cue: Cue) {
        let level = self.volume.level();
        if !self.unlocked || level <= 0.0 {
            return;
        }
        if let Some(sound) = self.sfx.get(&cue) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: false,
                    volume: level,
                },
            );
        }
    }

    /// Switch the looping music (a no-op if it is already the current track).
    pub fn set_music(&mut self, track: Music) {
        if !self.unlocked || track == self.playing {
            return;
        }
        if let Some(old) = self.music.get(&self.playing) {
            stop_sound(old);
        }
        self.playing = track;
        if let Some(sound) = self.music.get(&track) {
            play_sound(
                sound,
                PlaySoundParams {
                    looped: true,
                    volume: self.volume.level() * MUSIC_GAIN,
                },
            );
        }
    }

    /// Handle the mute and volume keys. Returns true if the volume changed.
    pub fn adjust(&mut self, mute: bool, up: bool, down: bool) -> bool {
        if !(mute || up || down) {
            return false;
        }
        if mute {
            self.volume.toggle_mute();
        }
        if up {
            self.volume.up();
        }
        if down {
            self.volume.down();
        }
        if let Some(sound) = self.music.get(&self.playing) {
            set_sound_volume(sound, self.volume.level() * MUSIC_GAIN);
        }
        self.toast = 90;
        if up || down {
            // A blip at the new level, so the change can be heard.
            self.play(Cue::UiConfirm);
        }
        true
    }

    /// Count the toast down; returns the text to show while it is up.
    pub fn toast(&mut self) -> Option<String> {
        if self.toast == 0 {
            return None;
        }
        self.toast -= 1;
        Some(if self.volume.is_muted() {
            "SOUND OFF  (M)".to_string()
        } else {
            let t = usize::from(self.volume.tenths());
            format!("VOLUME {}{}", "|".repeat(t), ".".repeat(10 - t))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_and_track_has_an_embedded_wav() {
        let have = |n: &str| WAVS.iter().any(|(name, _)| *name == n);
        for c in Cue::ALL {
            assert!(have(c.file()), "{} is not embedded", c.file());
        }
        for m in Music::TRACKS {
            assert!(have(m.file().unwrap()));
        }
        assert_eq!(WAVS.len(), Cue::ALL.len() + Music::TRACKS.len());
    }

    #[test]
    fn nothing_plays_before_the_unlock() {
        // No sounds are loaded and no audio calls are made until `unlock`.
        let mut a = Audio::new();
        assert!(!a.unlocked);
        a.play(Cue::Jump);
        a.set_music(Music::Level);
        assert_eq!(
            a.playing,
            Music::Silence,
            "music request ignored while locked"
        );
    }

    #[test]
    fn the_mute_key_shows_a_toast_for_a_moment() {
        let mut a = Audio::new();
        assert!(a.toast().is_none());
        assert!(a.adjust(true, false, false));
        assert!(a.volume.is_muted());
        assert_eq!(a.toast().as_deref(), Some("SOUND OFF  (M)"));
        for _ in 0..100 {
            a.toast();
        }
        assert!(a.toast().is_none());
    }
}
