//! Sprite sheets: decode once at startup, then draw clips by index.
//!
//! Sheets are embedded in the binary (no async asset loading, so native and wasm
//! behave the same). A clip that is missing from the manifest, or whose sheet
//! failed to decode, simply returns `false` from [`Sprites::draw`] and the caller
//! draws its greybox rectangle instead: the game is always playable without art.
//! Lookups are by index resolved at load, so drawing allocates nothing.

use bear_core::{tier_key, Hero, HeroPose, Manifest, Tier};
use macroquad::prelude::*;

/// Every sheet the manifest may name, embedded: (file name, PNG bytes).
const SHEETS: &[(&str, &[u8])] = &[
    (
        "murpin.png",
        include_bytes!("../../../assets/sprites/murpin.png"),
    ),
    (
        "spawn.png",
        include_bytes!("../../../assets/sprites/spawn.png"),
    ),
    (
        "bear.png",
        include_bytes!("../../../assets/sprites/bear.png"),
    ),
];

const MANIFEST: &str = include_str!("../../../assets/sprites/manifest.txt");

const TIERS: [Tier; 3] = [Tier::Small, Tier::Big, Tier::Powered];

pub struct Sprites {
    manifest: Manifest,
    /// One per manifest sheet; `None` if the PNG is not embedded or fails to decode.
    textures: Vec<Option<Texture2D>>,
    /// `hero_clips[hero][tier][pose]`, resolved once.
    hero_clips: [[[Option<usize>; 7]; 3]; 3],
}

impl Sprites {
    /// Never fails: a broken manifest or sheet just means greybox fallbacks.
    pub fn load() -> Self {
        let manifest = Manifest::parse(MANIFEST).unwrap_or_else(|e| {
            eprintln!("sprites: {e}; using greybox art");
            Manifest::default()
        });
        let textures = manifest
            .sheets
            .iter()
            .map(|s| {
                let bytes = SHEETS.iter().find(|(f, _)| *f == s.file)?.1;
                let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Png));
                t.set_filter(FilterMode::Nearest);
                Some(t)
            })
            .collect();
        let mut hero_clips = [[[None; 7]; 3]; 3];
        for (hi, hero) in Hero::ALL.iter().enumerate() {
            for (ti, tier) in TIERS.iter().enumerate() {
                for (pi, pose) in HeroPose::ALL.iter().enumerate() {
                    let name = format!(
                        "{}.{}.{}",
                        hero.name().to_lowercase(),
                        tier_key(*tier),
                        pose.key()
                    );
                    hero_clips[hi][ti][pi] = manifest.anim_index(&name);
                }
            }
        }
        Self {
            manifest,
            textures,
            hero_clips,
        }
    }

    pub fn hero_clip(&self, hero: Hero, tier: Tier, pose: HeroPose) -> Option<usize> {
        let hi = Hero::ALL.iter().position(|h| *h == hero)?;
        let ti = TIERS.iter().position(|t| *t == tier)?;
        let pi = HeroPose::ALL.iter().position(|p| *p == pose)?;
        self.hero_clips[hi][ti][pi]
    }

    /// Draw frame `ticks` steps into clip `clip`, its bottom-centre at `(x, y)`.
    /// Returns false (drawing nothing) when the art is unavailable.
    pub fn draw(&self, clip: usize, ticks: u64, x: f32, y: f32, flip: bool, tint: Color) -> bool {
        let Some(anim) = self.manifest.anims.get(clip) else {
            return false;
        };
        let Some(Some(tex)) = self.textures.get(anim.sheet) else {
            return false;
        };
        let sheet = &self.manifest.sheets[anim.sheet];
        let (fw, fh) = (sheet.frame_w as f32, sheet.frame_h as f32);
        let frame = anim.frame_at(ticks) as f32;
        draw_texture_ex(
            tex,
            (x - fw / 2.0).round(),
            (y - fh).round(),
            tint,
            DrawTextureParams {
                dest_size: Some(vec2(fw, fh)),
                source: Some(Rect::new(frame * fw, anim.row as f32 * fh, fw, fh)),
                flip_x: flip,
                ..Default::default()
            },
        );
        true
    }
}
