//! Sprite sheets: decode once at startup, then draw clips by index.
//!
//! Sheets are embedded in the binary (no async asset loading, so native and wasm
//! behave the same). A clip that is missing from the manifest, or whose sheet
//! failed to decode, simply returns `false` from [`Sprites::draw`] and the caller
//! draws its greybox rectangle instead: the game is always playable without art.
//! Lookups are by index resolved at load, so drawing allocates nothing.

use bear_core::{tier_key, Hero, HeroPose, Manifest, Tier};
use macroquad::prelude::*;

/// One embedded sheet: (file name, PNG bytes).
macro_rules! sheet {
    ($file:literal) => {
        (
            $file,
            include_bytes!(concat!("../../../assets/sprites/", $file)) as &[u8],
        )
    };
}

/// Every sheet the manifest may name, embedded.
const SHEETS: &[(&str, &[u8])] = &[
    sheet!("murpin.png"),
    sheet!("spawn.png"),
    sheet!("bear.png"),
    sheet!("tiles.png"),
    sheet!("flags.png"),
    sheet!("bg_far.png"),
    sheet!("bg_mid.png"),
];

const MANIFEST: &str = include_str!("../../../assets/sprites/manifest.txt");

const TIERS: [Tier; 3] = [Tier::Small, Tier::Big, Tier::Powered];

/// Clips for the level itself, resolved once. Each is `None` if the art is missing.
/// Static variants (fps 1) are chosen by passing `ticks = 60 * variant`.
#[derive(Default, Clone, Copy)]
pub struct WorldArt {
    pub solid_top: Option<usize>,
    pub solid_mid: Option<usize>,
    pub awning: Option<usize>,
    pub water_top: Option<usize>,
    pub water_deep: Option<usize>,
    pub crate_full: Option<usize>,
    pub crate_used: Option<usize>,
    pub fragile: Option<usize>,
    pub flag_off: Option<usize>,
    pub flag_on: Option<usize>,
    pub bg_far: Option<usize>,
    pub bg_mid: Option<usize>,
}

pub struct Sprites {
    pub art: WorldArt,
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
        let find = |n: &str| manifest.anim_index(n);
        let art = WorldArt {
            solid_top: find("tile.solid_top"),
            solid_mid: find("tile.solid_mid"),
            awning: find("tile.awning"),
            water_top: find("tile.water_top"),
            water_deep: find("tile.water_deep"),
            crate_full: find("tile.crate"),
            crate_used: find("tile.crate_used"),
            fragile: find("tile.fragile"),
            flag_off: find("flag.off"),
            flag_on: find("flag.on"),
            bg_far: find("bg.far"),
            bg_mid: find("bg.mid"),
        };
        Self {
            art,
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

    /// Frame size of a clip's sheet (for tiling backgrounds).
    pub fn frame_size(&self, clip: usize) -> Option<(f32, f32)> {
        let a = self.manifest.anims.get(clip)?;
        let s = self.manifest.sheets.get(a.sheet)?;
        Some((s.frame_w as f32, s.frame_h as f32))
    }

    /// Draw a clip with its top-left corner at `(x, y)`. False if the art is missing.
    pub fn draw_tl(&self, clip: usize, ticks: u64, x: f32, y: f32) -> bool {
        let Some((fw, fh)) = self.frame_size(clip) else {
            return false;
        };
        // draw() anchors bottom-centre; convert.
        self.draw(clip, ticks, x + fw / 2.0, y + fh, false, WHITE)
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
