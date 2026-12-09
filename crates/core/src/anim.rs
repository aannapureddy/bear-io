//! Sprite sheet frame tables and state-driven animation (pure, no renderer).
//!
//! `assets/sprites/manifest.txt` (written by `tools/gen_sprites.py`) names every
//! sheet and animation. A pose is *derived from simulation state* each step; the
//! [`Animator`] restarts the clip whenever the pose changes, so animation never
//! needs its own ad-hoc timers. The frontend only maps a clip to pixels, and falls
//! back to the greybox rectangle when a clip is missing.

use crate::abilities::cooldown_frames;
use crate::{
    AbilityState, BossState, EnemyKind, EnemyState, Hero, ItemKind, Player, ProjKind, Tier, SIM_HZ,
};

/// One sprite sheet: equally sized frames, one animation per row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SheetDef {
    pub name: String,
    pub file: String,
    pub frame_w: u32,
    pub frame_h: u32,
}

/// A clip: a row of a sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnimDef {
    pub name: String,
    /// Index into [`Manifest::sheets`].
    pub sheet: usize,
    pub row: u32,
    pub frames: u32,
    pub fps: u32,
    pub looping: bool,
}

impl AnimDef {
    /// Which frame to show `ticks` simulation steps after the clip started.
    pub fn frame_at(&self, ticks: u64) -> u32 {
        let n = u64::from(self.frames.max(1));
        let f = ticks * u64::from(self.fps) / u64::from(SIM_HZ);
        (if self.looping { f % n } else { f.min(n - 1) }) as u32
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Manifest {
    pub sheets: Vec<SheetDef>,
    pub anims: Vec<AnimDef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestError {
    pub line: usize,
    pub message: String,
}

impl std::fmt::Display for ManifestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "manifest line {}: {}", self.line, self.message)
    }
}

impl Manifest {
    /// Parse the text manifest. `#` starts a comment; blank lines are ignored.
    pub fn parse(src: &str) -> Result<Self, ManifestError> {
        let mut m = Manifest::default();
        for (i, raw) in src.lines().enumerate() {
            let line = i + 1;
            let text = raw.trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let err = |message: &str| ManifestError {
                line,
                message: message.to_string(),
            };
            let words: Vec<&str> = text.split_whitespace().collect();
            let num = |s: &str| s.parse::<u32>().map_err(|_| err("expected a number"));
            match words.as_slice() {
                ["sheet", name, file, w, h] => {
                    let (frame_w, frame_h) = (num(w)?, num(h)?);
                    if frame_w == 0 || frame_h == 0 {
                        return Err(err("frame size must be positive"));
                    }
                    m.sheets.push(SheetDef {
                        name: (*name).to_string(),
                        file: (*file).to_string(),
                        frame_w,
                        frame_h,
                    });
                }
                ["anim", name, sheet, row, frames, fps, mode] => {
                    let sheet = m
                        .sheets
                        .iter()
                        .position(|s| s.name == *sheet)
                        .ok_or_else(|| err("unknown sheet"))?;
                    let looping = match *mode {
                        "loop" => true,
                        "once" => false,
                        _ => return Err(err("mode must be loop or once")),
                    };
                    let frames = num(frames)?;
                    if frames == 0 {
                        return Err(err("an animation needs at least one frame"));
                    }
                    if m.anim_index(name).is_some() {
                        return Err(err("duplicate animation name"));
                    }
                    m.anims.push(AnimDef {
                        name: (*name).to_string(),
                        sheet,
                        row: num(row)?,
                        frames,
                        fps: num(fps)?,
                        looping,
                    });
                }
                _ => return Err(err("expected `sheet` or `anim` with the right arguments")),
            }
        }
        Ok(m)
    }

    pub fn anim_index(&self, name: &str) -> Option<usize> {
        self.anims.iter().position(|a| a.name == name)
    }
}

/// Tracks how long the current pose has been showing, restarting on a change.
#[derive(Debug, Clone, Copy)]
pub struct Animator<P: Copy + PartialEq> {
    pose: Option<P>,
    since: u64,
}

impl<P: Copy + PartialEq> Default for Animator<P> {
    fn default() -> Self {
        Self {
            pose: None,
            since: 0,
        }
    }
}

impl<P: Copy + PartialEq> Animator<P> {
    /// Feed the pose for world step `tick`; returns steps since the pose began.
    pub fn update(&mut self, pose: P, tick: u64) -> u64 {
        if self.pose != Some(pose) {
            self.pose = Some(pose);
            self.since = tick;
        }
        tick.saturating_sub(self.since)
    }
}

/// What the hero is doing, for choosing a clip.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeroPose {
    Idle,
    Run,
    Rise,
    Fall,
    Hurt,
    Dash,
    Cast,
    Duck,
}

impl HeroPose {
    pub const ALL: [HeroPose; 8] = [
        HeroPose::Idle,
        HeroPose::Run,
        HeroPose::Rise,
        HeroPose::Fall,
        HeroPose::Hurt,
        HeroPose::Dash,
        HeroPose::Cast,
        HeroPose::Duck,
    ];

    /// The clip-name suffix used in the manifest.
    pub fn key(self) -> &'static str {
        match self {
            HeroPose::Idle => "idle",
            HeroPose::Run => "run",
            HeroPose::Rise => "rise",
            HeroPose::Fall => "fall",
            HeroPose::Hurt => "hurt",
            HeroPose::Dash => "dash",
            HeroPose::Cast => "cast",
            HeroPose::Duck => "duck",
        }
    }
}

/// Steps after using X that the casting pose shows.
pub const CAST_FRAMES: u16 = 14;
/// Steps after a hit that the flinch pose shows.
pub const FLINCH_FRAMES: u16 = 24;

/// What an enemy is doing, for choosing a clip (mirrors [`EnemyState`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyPose {
    Walk,
    Windup,
    Rest,
    Shake,
    Drop,
    Climb,
    Nod,
    Wake,
    Lunge,
    Charge,
    Skid,
    Bonked,
    Shuffle,
    Squashed,
}

impl EnemyPose {
    pub const ALL: [EnemyPose; 14] = [
        EnemyPose::Walk,
        EnemyPose::Windup,
        EnemyPose::Rest,
        EnemyPose::Shake,
        EnemyPose::Drop,
        EnemyPose::Climb,
        EnemyPose::Nod,
        EnemyPose::Wake,
        EnemyPose::Lunge,
        EnemyPose::Charge,
        EnemyPose::Skid,
        EnemyPose::Bonked,
        EnemyPose::Shuffle,
        EnemyPose::Squashed,
    ];

    pub fn key(self) -> &'static str {
        match self {
            EnemyPose::Walk => "walk",
            EnemyPose::Windup => "windup",
            EnemyPose::Rest => "rest",
            EnemyPose::Shake => "shake",
            EnemyPose::Drop => "drop",
            EnemyPose::Climb => "climb",
            EnemyPose::Nod => "nod",
            EnemyPose::Wake => "wake",
            EnemyPose::Lunge => "lunge",
            EnemyPose::Charge => "charge",
            EnemyPose::Skid => "skid",
            EnemyPose::Bonked => "bonked",
            EnemyPose::Shuffle => "shuffle",
            EnemyPose::Squashed => "squashed",
        }
    }
}

/// The clip pose for an enemy state.
pub fn enemy_pose(state: &EnemyState) -> EnemyPose {
    match state {
        EnemyState::Patrol => EnemyPose::Walk,
        EnemyState::Windup(_) => EnemyPose::Windup,
        EnemyState::Cooldown(_) => EnemyPose::Rest,
        EnemyState::Shake(_) => EnemyPose::Shake,
        EnemyState::Dropping => EnemyPose::Drop,
        EnemyState::Climbing => EnemyPose::Climb,
        EnemyState::Nod(_) => EnemyPose::Nod,
        EnemyState::Wake(_) => EnemyPose::Wake,
        EnemyState::Lunge(_) | EnemyState::Spray(_) => EnemyPose::Lunge,
        EnemyState::Charge => EnemyPose::Charge,
        EnemyState::Skid(_) => EnemyPose::Skid,
        EnemyState::Bonked(_) => EnemyPose::Bonked,
        EnemyState::Shuffle(_) => EnemyPose::Shuffle,
        EnemyState::Squashed(_) => EnemyPose::Squashed,
    }
}

/// The kind part of an enemy clip name.
pub fn enemy_key(kind: EnemyKind) -> &'static str {
    match kind {
        EnemyKind::Crab => "crab",
        EnemyKind::Octopus => "octopus",
        EnemyKind::Spider => "spider",
        EnemyKind::Junkie => "junkie",
        EnemyKind::TechBro => "techbro",
        EnemyKind::Barista => "barista",
        EnemyKind::Fishmonger => "fishmonger",
        EnemyKind::Seagull => "seagull",
        EnemyKind::Sailor => "sailor",
        EnemyKind::Rat => "rat",
        EnemyKind::Seal => "seal",
        EnemyKind::Barnacle => "barnacle",
        EnemyKind::Puffer => "puffer",
    }
}

pub const ENEMY_KINDS: [EnemyKind; 13] = [
    EnemyKind::Crab,
    EnemyKind::Octopus,
    EnemyKind::Spider,
    EnemyKind::Junkie,
    EnemyKind::TechBro,
    EnemyKind::Barista,
    EnemyKind::Fishmonger,
    EnemyKind::Seagull,
    EnemyKind::Sailor,
    EnemyKind::Rat,
    EnemyKind::Seal,
    EnemyKind::Barnacle,
    EnemyKind::Puffer,
];

/// The boss clip for its state.
pub fn boss_pose_key(state: &BossState) -> &'static str {
    match state {
        BossState::Dormant => "dormant",
        BossState::Intro(_) => "intro",
        BossState::Idle(_) => "idle",
        BossState::Windup(_) => "windup",
        BossState::Recover(_) => "recover",
        BossState::Hurt(_) => "hurt",
        BossState::Defeated(_) => "defeated",
    }
}

pub const BOSS_POSE_KEYS: [&str; 7] = [
    "dormant", "intro", "idle", "windup", "recover", "hurt", "defeated",
];

pub fn item_key(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Durpin => "durpin",
        ItemKind::Milk => "milk",
        ItemKind::Binky => "binky",
        ItemKind::Bean => "bean",
        ItemKind::Umbrella => "umbrella",
        ItemKind::GoldenBean => "golden_bean",
    }
}

pub const ITEM_KINDS: [ItemKind; 6] = [
    ItemKind::Durpin,
    ItemKind::Milk,
    ItemKind::Binky,
    ItemKind::Bean,
    ItemKind::Umbrella,
    ItemKind::GoldenBean,
];

pub fn proj_key(kind: ProjKind) -> &'static str {
    match kind {
        ProjKind::Bubble => "bubble",
        ProjKind::Ink => "ink",
        ProjKind::Web => "web",
        ProjKind::Scooter => "scooter",
        ProjKind::Latte => "latte",
        ProjKind::Puddle => "puddle",
        ProjKind::Fish => "fish",
        ProjKind::FishFlop => "flop",
        ProjKind::WebGlob => "webglob",
        ProjKind::WebPuddle => "webpuddle",
        ProjKind::Anchor => "anchor",
        ProjKind::Spout => "spout",
        ProjKind::Scurrier => "scurrier",
        ProjKind::Stink => "stink",
        ProjKind::Slide => "slide",
        ProjKind::Rider => "rider",
        ProjKind::Rock => "rock",
    }
}

pub const PROJ_KINDS: [ProjKind; 17] = [
    ProjKind::Slide,
    ProjKind::Rock,
    ProjKind::Rider,
    ProjKind::Bubble,
    ProjKind::Ink,
    ProjKind::Web,
    ProjKind::Scooter,
    ProjKind::Latte,
    ProjKind::Puddle,
    ProjKind::Fish,
    ProjKind::FishFlop,
    ProjKind::WebGlob,
    ProjKind::WebPuddle,
    ProjKind::Anchor,
    ProjKind::Spout,
    ProjKind::Scurrier,
    ProjKind::Stink,
];

/// The tier part of a clip name.
pub fn tier_key(t: Tier) -> &'static str {
    match t {
        Tier::Small => "small",
        Tier::Big => "big",
        Tier::Powered => "powered",
    }
}

/// Pick the pose from live state, most specific first.
pub fn hero_pose(p: &Player, ability: &AbilityState, hero: Hero, hurt_invuln: u16) -> HeroPose {
    let since_hit = hurt_invuln.saturating_sub(p.invuln_frames());
    if p.invuln_frames() > 0 && since_hit < FLINCH_FRAMES {
        HeroPose::Hurt
    } else if p.is_dashing() {
        HeroPose::Dash
    } else if cooldown_frames(hero).saturating_sub(ability.remaining()) < CAST_FRAMES
        && !ability.is_ready()
    {
        HeroPose::Cast
    } else if p.is_ducking() || p.is_pounding() {
        // A pound drops tucked into a ball, the same squashed pose as a duck.
        HeroPose::Duck
    } else if !p.on_ground {
        if p.vel.y < 0.0 {
            HeroPose::Rise
        } else {
            HeroPose::Fall
        }
    } else if p.vel.x.abs() > 8.0 {
        HeroPose::Run
    } else {
        HeroPose::Idle
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Tuning;

    const SRC: &str = "
# comment
sheet murpin murpin.png 28 32
anim murpin.big.idle murpin 0 2 2 loop
anim murpin.big.rise murpin 1 3 12 once
";

    #[test]
    fn parses_sheets_and_clips() {
        let m = Manifest::parse(SRC).unwrap();
        assert_eq!(m.sheets.len(), 1);
        assert_eq!(m.sheets[0].frame_w, 28);
        assert_eq!(m.anims.len(), 2);
        let idle = &m.anims[m.anim_index("murpin.big.idle").unwrap()];
        assert_eq!(
            (idle.row, idle.frames, idle.fps, idle.looping),
            (0, 2, 2, true)
        );
        assert!(m.anim_index("nope").is_none());
    }

    #[test]
    fn bad_manifests_say_which_line() {
        let e = Manifest::parse("sheet a a.png 8 8\nanim x missing 0 1 1 loop\n").unwrap_err();
        assert_eq!(e.line, 2);
        assert!(e.message.contains("unknown sheet"));
        assert!(Manifest::parse("wat").is_err());
        assert!(Manifest::parse("sheet a a.png 0 8").is_err());
        assert!(Manifest::parse("sheet a a.png 8 8\nanim x a 0 0 1 loop").is_err());
        assert!(Manifest::parse("sheet a a.png 8 8\nanim x a 0 1 1 sometimes").is_err());
        let dup = "sheet a a.png 8 8\nanim x a 0 1 1 loop\nanim x a 1 1 1 loop";
        assert!(Manifest::parse(dup).is_err());
    }

    #[test]
    fn looping_clips_wrap_and_once_clips_hold_the_last_frame() {
        let m = Manifest::parse(SRC).unwrap();
        let idle = &m.anims[0]; // 2 frames at 2 fps: 30 steps each
        assert_eq!(idle.frame_at(0), 0);
        assert_eq!(idle.frame_at(29), 0);
        assert_eq!(idle.frame_at(30), 1);
        assert_eq!(idle.frame_at(60), 0, "wraps");
        let rise = &m.anims[1]; // 3 frames at 12 fps: 5 steps each
        assert_eq!(rise.frame_at(5), 1);
        assert_eq!(rise.frame_at(10), 2);
        assert_eq!(rise.frame_at(1_000), 2, "holds");
    }

    #[test]
    fn the_shipped_manifest_parses_and_has_every_hero_clip() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        for hero in Hero::ALL {
            for tier in [Tier::Small, Tier::Big, Tier::Powered] {
                for pose in HeroPose::ALL {
                    let name = format!(
                        "{}.{}.{}",
                        hero.name().to_lowercase(),
                        tier_key(tier),
                        pose.key()
                    );
                    assert!(m.anim_index(&name).is_some(), "missing clip {name}");
                }
            }
        }
    }

    #[test]
    fn every_enemy_kind_has_a_walk_clip_and_every_state_it_can_enter_has_art() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        let has = |kind: EnemyKind, pose: EnemyPose| {
            m.anim_index(&format!("enemy.{}.{}", enemy_key(kind), pose.key()))
                .is_some()
        };
        for kind in ENEMY_KINDS {
            assert!(has(kind, EnemyPose::Walk), "{kind:?} has no walk clip");
        }
        // The states each kind really enters (GDD sections 7 and 8) all have art,
        // so no tell falls back to the default pose.
        let needs: &[(EnemyKind, &[EnemyPose])] = &[
            (
                EnemyKind::Crab,
                &[EnemyPose::Windup, EnemyPose::Rest, EnemyPose::Squashed],
            ),
            (
                EnemyKind::Octopus,
                &[EnemyPose::Windup, EnemyPose::Rest, EnemyPose::Squashed],
            ),
            (
                EnemyKind::Spider,
                &[
                    EnemyPose::Shake,
                    EnemyPose::Drop,
                    EnemyPose::Windup,
                    EnemyPose::Climb,
                    EnemyPose::Squashed,
                ],
            ),
            (
                EnemyKind::Junkie,
                &[
                    EnemyPose::Nod,
                    EnemyPose::Wake,
                    EnemyPose::Lunge,
                    EnemyPose::Bonked,
                    EnemyPose::Shuffle,
                ],
            ),
            (
                EnemyKind::TechBro,
                &[
                    EnemyPose::Charge,
                    EnemyPose::Skid,
                    EnemyPose::Bonked,
                    EnemyPose::Shuffle,
                ],
            ),
            (
                EnemyKind::Barista,
                &[
                    EnemyPose::Windup,
                    EnemyPose::Rest,
                    EnemyPose::Bonked,
                    EnemyPose::Shuffle,
                ],
            ),
            (
                EnemyKind::Fishmonger,
                &[
                    EnemyPose::Windup,
                    EnemyPose::Rest,
                    EnemyPose::Bonked,
                    EnemyPose::Shuffle,
                ],
            ),
            (
                EnemyKind::Sailor,
                &[
                    EnemyPose::Windup,
                    EnemyPose::Rest,
                    EnemyPose::Bonked,
                    EnemyPose::Shuffle,
                ],
            ),
            (
                EnemyKind::Rat,
                &[
                    EnemyPose::Windup,
                    EnemyPose::Lunge,
                    EnemyPose::Rest,
                    EnemyPose::Squashed,
                ],
            ),
            (
                EnemyKind::Seal,
                &[
                    EnemyPose::Windup,
                    EnemyPose::Lunge,
                    EnemyPose::Rest,
                    EnemyPose::Squashed,
                ],
            ),
            (
                EnemyKind::Barnacle,
                &[EnemyPose::Windup, EnemyPose::Rest, EnemyPose::Squashed],
            ),
            (
                EnemyKind::Puffer,
                &[
                    EnemyPose::Windup,
                    EnemyPose::Lunge,
                    EnemyPose::Rest,
                    EnemyPose::Squashed,
                ],
            ),
            (
                EnemyKind::Seagull,
                &[
                    EnemyPose::Shake,
                    EnemyPose::Drop,
                    EnemyPose::Rest,
                    EnemyPose::Climb,
                    EnemyPose::Squashed,
                ],
            ),
        ];
        for (kind, poses) in needs {
            for pose in *poses {
                assert!(has(*kind, *pose), "{kind:?} is missing its {pose:?} clip");
            }
        }
    }

    #[test]
    fn the_boss_pickups_and_projectiles_all_have_clips() {
        let m = Manifest::parse(include_str!("../../../assets/sprites/manifest.txt")).unwrap();
        for k in BOSS_POSE_KEYS {
            assert!(m.anim_index(&format!("boss.{k}")).is_some(), "boss.{k}");
        }
        for k in ITEM_KINDS {
            assert!(m.anim_index(&format!("item.{}", item_key(k))).is_some());
        }
        for k in PROJ_KINDS {
            assert!(m.anim_index(&format!("fx.{}", proj_key(k))).is_some());
        }
        // The geoduck and the Rat King have a full set of their own.
        for boss in ["geoduck", "ratking", "lockmaster", "ceo", "mountain"] {
            for k in BOSS_POSE_KEYS {
                assert!(
                    m.anim_index(&format!("boss.{boss}.{k}")).is_some(),
                    "boss.{boss}.{k}"
                );
            }
        }
    }

    #[test]
    fn enemy_states_map_to_the_poses_that_show_their_tells() {
        assert_eq!(enemy_pose(&EnemyState::Patrol), EnemyPose::Walk);
        assert_eq!(enemy_pose(&EnemyState::Windup(5)), EnemyPose::Windup);
        assert_eq!(enemy_pose(&EnemyState::Cooldown(5)), EnemyPose::Rest);
        assert_eq!(enemy_pose(&EnemyState::Nod(5)), EnemyPose::Nod);
        assert_eq!(enemy_pose(&EnemyState::Wake(5)), EnemyPose::Wake);
        assert_eq!(enemy_pose(&EnemyState::Skid(5)), EnemyPose::Skid);
        assert_eq!(enemy_pose(&EnemyState::Bonked(5)), EnemyPose::Bonked);
        assert_eq!(enemy_pose(&EnemyState::Squashed(5)), EnemyPose::Squashed);
    }

    #[test]
    fn boss_states_map_to_their_clips() {
        assert_eq!(boss_pose_key(&BossState::Recover(10)), "recover");
        assert_eq!(boss_pose_key(&BossState::Windup(10)), "windup");
        assert_eq!(boss_pose_key(&BossState::Dormant), "dormant");
        for k in BOSS_POSE_KEYS {
            assert!(!k.is_empty());
        }
    }

    #[test]
    fn the_animator_restarts_when_the_pose_changes() {
        let mut a = Animator::default();
        assert_eq!(a.update(HeroPose::Idle, 10), 0);
        assert_eq!(a.update(HeroPose::Idle, 25), 15);
        assert_eq!(a.update(HeroPose::Run, 26), 0, "new pose starts at 0");
        assert_eq!(a.update(HeroPose::Run, 30), 4);
        assert_eq!(a.update(HeroPose::Idle, 31), 0);
    }

    fn pose_of(p: &Player) -> HeroPose {
        hero_pose(
            p,
            &AbilityState::new(),
            Hero::Murpin,
            Tuning::default().hurt_invuln_frames,
        )
    }

    #[test]
    fn poses_follow_movement_state() {
        let mut p = Player::at_tile(2, 2);
        p.on_ground = true;
        assert_eq!(pose_of(&p), HeroPose::Idle);
        p.vel.x = 60.0;
        assert_eq!(pose_of(&p), HeroPose::Run);
        p.vel.x = 3.0;
        assert_eq!(pose_of(&p), HeroPose::Idle, "creeping is still idle");
        p.on_ground = false;
        p.vel.y = -100.0;
        assert_eq!(pose_of(&p), HeroPose::Rise);
        p.vel.y = 50.0;
        assert_eq!(pose_of(&p), HeroPose::Fall);
        p.start_dash(1, 64.0, 15);
        assert_eq!(pose_of(&p), HeroPose::Dash);
    }

    #[test]
    fn a_fresh_hit_flinches_then_recovers_while_still_blinking() {
        let t = Tuning::default();
        let mut p = Player::at_tile(2, 2);
        p.on_ground = true;
        p.set_tier(Tier::Big);
        assert_eq!(p.hurt(&t), crate::Hurt::Shrunk);
        assert_eq!(pose_of(&p), HeroPose::Hurt, "just after the hit");
        // Burn invulnerability down past the flinch window.
        let mut left = p.invuln_frames();
        assert!(left > FLINCH_FRAMES);
        while left > 0 && pose_of(&p) == HeroPose::Hurt {
            p.step(
                &crate::Tilemap::parse("S...\n####").unwrap(),
                &crate::Input::default(),
                &crate::Input::default(),
                &t,
            );
            left = p.invuln_frames();
        }
        assert!(p.invuln_frames() > 0, "still invulnerable after the flinch");
        assert_ne!(pose_of(&p), HeroPose::Hurt);
    }

    #[test]
    fn using_x_shows_the_cast_pose_briefly() {
        let mut p = Player::at_tile(2, 2);
        p.on_ground = true;
        let mut a = AbilityState::new();
        assert_eq!(hero_pose(&p, &a, Hero::Murpin, 90), HeroPose::Idle);
        assert!(a.try_start(Hero::Murpin));
        assert_eq!(hero_pose(&p, &a, Hero::Murpin, 90), HeroPose::Cast);
        for _ in 0..CAST_FRAMES {
            a.tick();
        }
        assert_eq!(hero_pose(&p, &a, Hero::Murpin, 90), HeroPose::Idle);
    }
}
