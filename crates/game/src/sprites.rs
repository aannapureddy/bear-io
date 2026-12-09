//! Sprite sheets: decode once at startup, then draw clips by index.
//!
//! Sheets are embedded in the binary (no async asset loading, so native and wasm
//! behave the same). A clip that is missing from the manifest, or whose sheet
//! failed to decode, simply returns `false` from [`Sprites::draw`] and the caller
//! draws its greybox rectangle instead: the game is always playable without art.
//! Lookups are by index resolved at load, so drawing allocates nothing.

use bear_core::{
    enemy_key, item_key, proj_key, tier_key, BossKind, EnemyKind, EnemyPose, Hero, HeroPose,
    ItemKind, Manifest, ProjKind, Theme, Tier, BOSS_POSE_KEYS, ENEMY_KINDS, ITEM_KINDS, PROJ_KINDS,
};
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
    sheet!("docks_tiles.png"),
    sheet!("docks_barge.png"),
    sheet!("docks_far.png"),
    sheet!("docks_mid.png"),
    sheet!("hill_tiles.png"),
    sheet!("hill_train.png"),
    sheet!("hill_far.png"),
    sheet!("hill_mid.png"),
    sheet!("locks_tiles.png"),
    sheet!("locks_boat.png"),
    sheet!("locks_far.png"),
    sheet!("locks_mid.png"),
    sheet!("bellevue_tiles.png"),
    sheet!("bellevue_cart.png"),
    sheet!("bellevue_far.png"),
    sheet!("bellevue_mid.png"),
    sheet!("rainier_tiles.png"),
    sheet!("rainier_ice.png"),
    sheet!("rainier_far.png"),
    sheet!("rainier_mid.png"),
    sheet!("mountain.png"),
    sheet!("ceo.png"),
    sheet!("seal.png"),
    sheet!("barnacle.png"),
    sheet!("puffer.png"),
    sheet!("lockmaster.png"),
    sheet!("square_tiles.png"),
    sheet!("square_far.png"),
    sheet!("square_mid.png"),
    sheet!("crab.png"),
    sheet!("octopus.png"),
    sheet!("spider.png"),
    sheet!("junkie.png"),
    sheet!("techbro.png"),
    sheet!("barista.png"),
    sheet!("fishmonger.png"),
    sheet!("seagull.png"),
    sheet!("sailor.png"),
    sheet!("rat.png"),
    sheet!("boss.png"),
    sheet!("items.png"),
    sheet!("fx.png"),
    sheet!("spout.png"),
    sheet!("geoduck.png"),
    sheet!("ratking.png"),
    sheet!("decor.png"),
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
    /// The deck of a moving platform (barge or lift).
    pub mover: Option<usize>,
    /// Below the street (the Square's old city): its own ground, wall and one-way plank.
    /// `None` where a theme has no underground; the street's clips are used instead.
    pub under_top: Option<usize>,
    pub under_mid: Option<usize>,
    pub under_awning: Option<usize>,
}

impl WorldArt {
    /// The clips for `theme`: its own art where the manifest has it (`docks.tile.awning`),
    /// the Market's for anything it lacks, so a theme can be built up one tile at a time.
    pub fn resolve(manifest: &Manifest, theme: Theme) -> WorldArt {
        let find = |name: &str| {
            theme
                .prefix()
                .and_then(|p| manifest.anim_index(&format!("{p}.{name}")))
                .or_else(|| manifest.anim_index(name))
        };
        WorldArt {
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
            mover: find("tile.mover"),
            under_top: find("tile.under_top"),
            under_mid: find("tile.under_mid"),
            under_awning: find("tile.under_awning"),
        }
    }
}

/// Every clip index the renderer looks up, resolved once from the manifest. Sized by the
/// game's own lists, so a new enemy, boss or projectile kind can never index past an array
/// (a fixed size once panicked the game at start-up).
struct ClipTables {
    hero_clips: [[[Option<usize>; HeroPose::ALL.len()]; 3]; 3],
    enemy_clips: [[Option<usize>; EnemyPose::ALL.len()]; ENEMY_KINDS.len()],
    boss_clips: [[Option<usize>; 7]; BossKind::ALL.len()],
    boss_own_art: [bool; BossKind::ALL.len()],
    item_clips: [Option<usize>; ITEM_KINDS.len()],
    fx_clips: [Option<usize>; PROJ_KINDS.len()],
    pig: Option<usize>,
    gull: Option<usize>,
    gull_fish: Option<usize>,
}

impl ClipTables {
    fn build(manifest: &Manifest) -> Self {
        let mut hero_clips = [[[None; HeroPose::ALL.len()]; 3]; 3];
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
        let mut enemy_clips = [[None; EnemyPose::ALL.len()]; ENEMY_KINDS.len()];
        for (ki, kind) in ENEMY_KINDS.iter().enumerate() {
            for (pi, pose) in EnemyPose::ALL.iter().enumerate() {
                let name = format!("enemy.{}.{}", enemy_key(*kind), pose.key());
                enemy_clips[ki][pi] = manifest.anim_index(&name);
            }
        }
        let mut boss_clips = [[None; 7]; BossKind::ALL.len()];
        let mut boss_own_art = [false; BossKind::ALL.len()];
        for (ki, kind) in BossKind::ALL.iter().enumerate() {
            for (i, k) in BOSS_POSE_KEYS.iter().enumerate() {
                let name = match kind {
                    BossKind::Octopus => format!("boss.{k}"),
                    other => format!("boss.{}.{k}", other.key()),
                };
                boss_clips[ki][i] = manifest.anim_index(&name);
            }
            boss_own_art[ki] = boss_clips[ki].iter().any(Option::is_some);
        }
        let mut item_clips = [None; ITEM_KINDS.len()];
        for (i, k) in ITEM_KINDS.iter().enumerate() {
            item_clips[i] = manifest.anim_index(&format!("item.{}", item_key(*k)));
        }
        let mut fx_clips = [None; PROJ_KINDS.len()];
        for (i, k) in PROJ_KINDS.iter().enumerate() {
            fx_clips[i] = manifest.anim_index(&format!("fx.{}", proj_key(*k)));
        }
        let (pig, gull, gull_fish) = (
            manifest.anim_index("decor.pig"),
            manifest.anim_index("decor.gull"),
            manifest.anim_index("decor.gull_fish"),
        );
        Self {
            hero_clips,
            enemy_clips,
            boss_clips,
            boss_own_art,
            item_clips,
            fx_clips,
            pig,
            gull,
            gull_fish,
        }
    }
}

pub struct Sprites {
    /// World art per theme, indexed by position in `Theme::ALL`.
    art: [WorldArt; Theme::ALL.len()],
    manifest: Manifest,
    /// One per manifest sheet; `None` if the PNG is not embedded or fails to decode.
    textures: Vec<Option<Texture2D>>,
    /// `hero_clips[hero][tier][pose]`, resolved once.
    hero_clips: [[[Option<usize>; HeroPose::ALL.len()]; 3]; 3],
    enemy_clips: [[Option<usize>; EnemyPose::ALL.len()]; ENEMY_KINDS.len()],
    /// Per boss kind (octopus, geoduck, Rat King), per pose; a kind with no art of its
    /// own uses the octopus's.
    boss_clips: [[Option<usize>; 7]; BossKind::ALL.len()],
    boss_own_art: [bool; BossKind::ALL.len()],
    item_clips: [Option<usize>; ITEM_KINDS.len()],
    fx_clips: [Option<usize>; PROJ_KINDS.len()],
    pub pig: Option<usize>,
    pub gull: Option<usize>,
    pub gull_fish: Option<usize>,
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
        let ClipTables {
            hero_clips,
            enemy_clips,
            boss_clips,
            boss_own_art,
            item_clips,
            fx_clips,
            pig,
            gull,
            gull_fish,
        } = ClipTables::build(&manifest);
        let art = Theme::ALL.map(|t| WorldArt::resolve(&manifest, t));
        Self {
            art,
            manifest,
            textures,
            hero_clips,
            enemy_clips,
            boss_clips,
            boss_own_art,
            item_clips,
            fx_clips,
            pig,
            gull,
            gull_fish,
        }
    }

    /// The level art for `theme`.
    pub fn art(&self, theme: Theme) -> WorldArt {
        let i = Theme::ALL.iter().position(|t| *t == theme).unwrap_or(0);
        self.art[i]
    }

    /// An enemy's clip for a pose, falling back to its walk clip, then to nothing.
    pub fn enemy_clip(&self, kind: EnemyKind, pose: EnemyPose) -> Option<usize> {
        let ki = ENEMY_KINDS.iter().position(|k| *k == kind)?;
        let pi = EnemyPose::ALL.iter().position(|p| *p == pose)?;
        self.enemy_clips[ki][pi].or(self.enemy_clips[ki][0])
    }

    /// The clip for a boss in the pose named by `key` (from `boss_pose_key`), and whether
    /// it is the boss's own art (false: borrowed from the octopus, so tint it).
    pub fn boss_clip(&self, kind: BossKind, key: &str) -> Option<(usize, bool)> {
        let i = BOSS_POSE_KEYS.iter().position(|k| *k == key)?;
        let ki = BossKind::ALL.iter().position(|k| *k == kind)?;
        if self.boss_own_art[ki] {
            return self.boss_clips[ki][i].map(|c| (c, true));
        }
        self.boss_clips[0][i].map(|c| (c, kind == BossKind::Octopus))
    }

    pub fn item_clip(&self, kind: ItemKind) -> Option<usize> {
        self.item_clips[ITEM_KINDS.iter().position(|k| *k == kind)?]
    }

    pub fn fx_clip(&self, kind: ProjKind) -> Option<usize> {
        self.fx_clips[PROJ_KINDS.iter().position(|k| *k == kind)?]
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
    /// A clip at a whole-number `scale` in window space (for the menus), bottom-centred on
    /// (x, y). Returns false if the clip has no art, so the caller can draw a placeholder.
    pub fn draw_scaled(&self, clip: usize, ticks: u64, x: f32, y: f32, scale: f32) -> bool {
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
            (x - fw * scale / 2.0).round(),
            (y - fh * scale).round(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(fw * scale, fh * scale)),
                source: Some(Rect::new(frame * fw, anim.row as f32 * fh, fw, fh)),
                ..Default::default()
            },
        );
        true
    }

    /// A hero's portrait for the menus: their idle pose, big, at about `height` pixels tall.
    /// False if there is no art.
    pub fn draw_portrait(&self, hero: Hero, ticks: u64, x: f32, bottom: f32, height: f32) -> bool {
        let Some(clip) = self.hero_clip(hero, Tier::Big, HeroPose::Idle) else {
            return false;
        };
        let scale = (height / 32.0).floor().max(1.0);
        self.draw_scaled(clip, ticks, x, bottom, scale)
    }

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

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(extra: &str) -> Manifest {
        let base = "sheet t t.png 16 16\nanim tile.awning t 0 1 1 loop\nanim tile.solid_top t 1 1 1 loop\n";
        Manifest::parse(&format!("{base}{extra}")).unwrap()
    }

    #[test]
    fn a_theme_without_its_own_art_uses_the_markets() {
        let m = manifest("");
        let market = WorldArt::resolve(&m, Theme::Market);
        for theme in [Theme::Docks, Theme::Square] {
            let art = WorldArt::resolve(&m, theme);
            assert_eq!(art.awning, market.awning);
            assert_eq!(art.solid_top, market.solid_top);
        }
        assert!(market.awning.is_some());
        assert!(
            market.water_top.is_none(),
            "missing everywhere stays missing"
        );
    }

    #[test]
    fn a_theme_overrides_only_the_clips_it_defines() {
        let m = manifest("anim docks.tile.awning t 2 1 1 loop\n");
        let docks = WorldArt::resolve(&m, Theme::Docks);
        let market = WorldArt::resolve(&m, Theme::Market);
        assert_ne!(docks.awning, market.awning);
        assert_eq!(docks.awning, m.anim_index("docks.tile.awning"));
        assert_eq!(docks.solid_top, market.solid_top, "falls back per clip");
        assert_eq!(WorldArt::resolve(&m, Theme::Square).awning, market.awning);
    }

    #[test]
    fn the_docks_have_their_own_tiles_backdrop_and_barge() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let (docks, market) = (
            WorldArt::resolve(&m, Theme::Docks),
            WorldArt::resolve(&m, Theme::Market),
        );
        for (name, d, mk) in [
            ("solid_top", docks.solid_top, market.solid_top),
            ("solid_mid", docks.solid_mid, market.solid_mid),
            ("awning", docks.awning, market.awning),
            ("water_top", docks.water_top, market.water_top),
            ("water_deep", docks.water_deep, market.water_deep),
            ("bg_far", docks.bg_far, market.bg_far),
            ("bg_mid", docks.bg_mid, market.bg_mid),
        ] {
            assert!(d.is_some() && d != mk, "docks {name} has its own art");
        }
        assert!(docks.mover.is_some(), "a barge to ride");
        assert!(market.mover.is_none());
    }

    #[test]
    fn pioneer_square_has_its_own_street_underground_and_backdrop() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let (sq, market) = (
            WorldArt::resolve(&m, Theme::Square),
            WorldArt::resolve(&m, Theme::Market),
        );
        for (name, s, mk) in [
            ("solid_top", sq.solid_top, market.solid_top),
            ("solid_mid", sq.solid_mid, market.solid_mid),
            ("awning", sq.awning, market.awning),
            ("water_top", sq.water_top, market.water_top),
            ("water_deep", sq.water_deep, market.water_deep),
            ("bg_far", sq.bg_far, market.bg_far),
            ("bg_mid", sq.bg_mid, market.bg_mid),
        ] {
            assert!(s.is_some() && s != mk, "square {name} has its own art");
        }
        assert!(sq.under_top.is_some() && sq.under_mid.is_some() && sq.under_awning.is_some());
        assert!(
            market.under_top.is_none(),
            "only the Square goes underground"
        );
    }

    #[test]
    fn beacon_hill_has_its_own_tiles_backdrop_and_light_rail() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let (hill, market) = (
            WorldArt::resolve(&m, Theme::Hill),
            WorldArt::resolve(&m, Theme::Market),
        );
        for (name, h, mk) in [
            ("solid_top", hill.solid_top, market.solid_top),
            ("solid_mid", hill.solid_mid, market.solid_mid),
            ("awning", hill.awning, market.awning),
            ("bg_far", hill.bg_far, market.bg_far),
            ("bg_mid", hill.bg_mid, market.bg_mid),
        ] {
            assert!(h.is_some() && h != mk, "hill {name} has its own art");
        }
        assert!(hill.mover.is_some(), "a light-rail car to ride");
    }

    #[test]
    fn rainier_has_its_own_tiles_backdrop_and_ice_shelf() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let (rainier, market) = (
            WorldArt::resolve(&m, Theme::Mountain),
            WorldArt::resolve(&m, Theme::Market),
        );
        for (name, l, mk) in [
            ("solid_top", rainier.solid_top, market.solid_top),
            ("solid_mid", rainier.solid_mid, market.solid_mid),
            ("awning", rainier.awning, market.awning),
            ("bg_far", rainier.bg_far, market.bg_far),
            ("bg_mid", rainier.bg_mid, market.bg_mid),
        ] {
            assert!(l.is_some() && l != mk, "rainier {name} has its own art");
        }
        assert!(rainier.mover.is_some(), "an ice shelf to ride");
    }

    #[test]
    fn bellevue_has_its_own_tiles_backdrop_and_shuttle() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let (bellevue, market) = (
            WorldArt::resolve(&m, Theme::Eastside),
            WorldArt::resolve(&m, Theme::Market),
        );
        for (name, l, mk) in [
            ("solid_top", bellevue.solid_top, market.solid_top),
            ("solid_mid", bellevue.solid_mid, market.solid_mid),
            ("awning", bellevue.awning, market.awning),
            ("bg_far", bellevue.bg_far, market.bg_far),
            ("bg_mid", bellevue.bg_mid, market.bg_mid),
        ] {
            assert!(l.is_some() && l != mk, "bellevue {name} has its own art");
        }
        assert!(bellevue.mover.is_some(), "a shuttle roof to ride");
    }

    #[test]
    fn the_locks_have_their_own_tiles_backdrop_and_boat() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let (locks, market) = (
            WorldArt::resolve(&m, Theme::Locks),
            WorldArt::resolve(&m, Theme::Market),
        );
        for (name, l, mk) in [
            ("solid_top", locks.solid_top, market.solid_top),
            ("solid_mid", locks.solid_mid, market.solid_mid),
            ("awning", locks.awning, market.awning),
            ("bg_far", locks.bg_far, market.bg_far),
            ("bg_mid", locks.bg_mid, market.bg_mid),
        ] {
            assert!(l.is_some() && l != mk, "locks {name} has its own art");
        }
        assert!(locks.mover.is_some(), "a boat deck to ride");
    }

    #[test]
    fn the_shipped_manifest_resolves_a_full_market_set() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let art = WorldArt::resolve(&m, Theme::Market);
        assert!(art.solid_top.is_some() && art.awning.is_some() && art.flag_on.is_some());
        assert!(art.bg_far.is_some() && art.bg_mid.is_some());
    }

    /// Building the clip tables from the real manifest must not panic for any enemy, boss or
    /// projectile kind (it once did, at start-up, when kinds outgrew fixed array sizes), and
    /// every kind should find its art.
    #[test]
    fn the_clip_tables_cover_every_kind_in_the_real_manifest() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let t = ClipTables::build(&m);
        for (ki, row) in t.enemy_clips.iter().enumerate() {
            assert!(
                row.iter().any(Option::is_some),
                "enemy kind {ki} has no art"
            );
        }
        assert!(
            t.fx_clips.iter().all(Option::is_some),
            "a projectile has no art"
        );
        assert!(
            t.boss_own_art.iter().skip(1).all(|b| *b),
            "a boss has no art of its own"
        );
        assert!(t.item_clips.iter().all(Option::is_some));
    }
}
