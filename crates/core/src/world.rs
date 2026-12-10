//! The deterministic game world.

use crate::{
    abilities::{self, AbilityState, Beam, Shot},
    boss::Boss,
    camera::Camera,
    collide::{move_and_collide, touches_pit, Aabb},
    enemies::{Enemy, EnemyState, Variant},
    events::{Event, Events, Source},
    hero::Hero,
    input::Input,
    items::{CrateState, Item, ItemKind},
    level::{SpawnKind, Tile, Tilemap},
    math::Vec2,
    movers::Mover,
    player::{Hurt, Player, Tier, Tuning},
    projectiles::{Effect, Projectile},
    rules::{self, Attack, Contact, EnemyClass, Stance, TargetEffect},
    TILE,
};

/// A checkpoint flag in the level (`F`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag {
    pub col: i32,
    pub row: i32,
    /// Has the player touched it?
    pub reached: bool,
}

impl Flag {
    /// The flag pole's touch area: its tile and the one above.
    pub fn area(&self) -> Aabb {
        let t = TILE as f32;
        Aabb::new(self.col as f32 * t, (self.row - 1) as f32 * t, t, 2.0 * t)
    }
}

/// The boss door (`G`): crossing it closes the arena and sets the last checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BossDoor {
    pub col: i32,
    pub row: i32,
    /// The player has gone through and the way back is shut.
    pub crossed: bool,
}

/// What a run came to, for the Results screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunStats {
    /// Steps from the start to the win (or to now, if not won yet).
    pub frames: u64,
    pub beans: u32,
    /// Pedestrians bonked.
    pub bonks: u32,
    pub deaths: u32,
    /// Golden finds picked up this run, one bit each.
    pub finds: u8,
    /// How many golden finds the level hides.
    pub finds_total: u8,
    /// Hits taken (a lost tier or death) before the boss's door was crossed, and inside the
    /// arena; and deaths either side (a pit is a death with no hit).
    pub hits_before_boss: u32,
    pub hits_in_boss: u32,
    pub deaths_before_boss: u32,
    pub deaths_in_boss: u32,
}

/// Beans a Golden Bean is worth, on top of being a find.
/// How hard a wind gust pushes whoever is inside it, px/s: enough to drift you off a jump,
/// not enough to stop you walking into it.
pub const GUST_SPEED: f32 = 40.0;

/// The avalanche's speed, px/s: well under a walk (100), so a clean run stays ahead and a
/// stumble does not instantly end it.
pub const AVALANCHE_SPEED: f32 = 68.0;
/// How far behind the player the wall starts when it is triggered, px.
pub const AVALANCHE_LEAD: f32 = 208.0;
/// A rockfall's whole cycle, steps (2.5 s), and how long its boulder shakes first.
pub const ROCK_CYCLE: u64 = 150;
pub const ROCK_TELL: u64 = 45;

/// A scrolling wall of snow chasing the player along a stretch of the level: touch it (be
/// behind its front) and you are buried.
#[derive(Debug, Clone, PartialEq)]
pub struct Avalanche {
    /// Where the run starts and ends, px (the two marker columns' left edges).
    from: f32,
    to: f32,
    /// The front's x while the wall is moving; `None` before it starts and after the run.
    front: Option<f32>,
    /// The run is over (the player got clear): it never starts again.
    cleared: bool,
}

impl Avalanche {
    fn from_map(map: &Tilemap) -> Option<Self> {
        let mut cols: Vec<i32> = map
            .spawns()
            .iter()
            .filter(|s| s.kind == SpawnKind::Avalanche)
            .map(|s| s.col)
            .collect();
        cols.sort_unstable();
        match cols[..] {
            [a, b] => Some(Self {
                from: a as f32 * TILE as f32,
                to: b as f32 * TILE as f32,
                front: None,
                cleared: false,
            }),
            _ => None,
        }
    }

    /// The front of the wall while it is moving, px.
    pub fn front(&self) -> Option<f32> {
        self.front
    }
}

/// A conveyor belt's speed, px/s: a stroll's worth, so walking against it is a slog.
pub const BELT_SPEED: f32 = 45.0;

/// A standing desk's launch speed, px/s: about 120 px of height (a full jump clears 56).
pub const SPRING_VELOCITY: f32 = 465.0;

pub const GOLDEN_BEANS: u32 = 5;

/// Most golden finds a level can hide (one bit each in the save).
pub const MAX_FINDS: usize = 4;

/// Beans awarded for a power-up that had no effect (already at max).
pub const BONUS_BEANS: u32 = 10;

/// All simulation state. Pure data: `Clone + PartialEq` so tests can compare
/// two runs, and no clocks, RNG-from-OS, or I/O anywhere inside.
#[derive(Debug, Clone, PartialEq)]
pub struct World {
    hero: Hero,
    tick: u64,
    prev_input: Input,
    map: Tilemap,
    player: Player,
    tuning: Tuning,
    camera: Camera,
    /// Tile (column, row) the player respawns at.
    checkpoint: (i32, i32),
    flags: Vec<Flag>,
    door: Option<BossDoor>,
    boss: Option<Boss>,
    /// The boss as the level placed it: a restarted fight begins from this.
    initial_boss: Option<Boss>,
    /// Where phase 2's Durpin drops (tile column, row).
    durpin_drop: Option<(i32, i32)>,
    /// A wave finale in place of a boss: the director and the row its enemies stand on.
    waves: Option<crate::waves::WaveDirector>,
    initial_waves: Option<crate::waves::WaveDirector>,
    finale_row: i32,
    /// The boss is beaten.
    won: bool,
    /// The step on which it was beaten (the clock stops there).
    win_tick: Option<u64>,
    bonks: u32,
    deaths: u32,
    /// Where each golden find sits (tile column, row), in map order: its index is its bit.
    golden: Vec<(i32, i32)>,
    /// Golden finds picked up, one bit each.
    finds: u8,
    /// Hits and deaths before and inside the boss arena (see [`RunStats`]).
    hits_split: [u32; 2],
    deaths_split: [u32; 2],
    /// Frames until respawn while dead.
    dead_timer: Option<u16>,
    crates: Vec<CrateState>,
    items: Vec<Item>,
    enemies: Vec<Enemy>,
    /// Lock chambers whose water rises and falls, and the gates that open in turns.
    tides: Vec<crate::lockworks::Tide>,
    /// The avalanche run, if the level has one (two `A` markers).
    avalanche: Option<Avalanche>,
    gates: Vec<(i32, i32)>,
    /// Every enemy as the level placed it: dying brings them all back.
    initial_enemies: Vec<Enemy>,
    projectiles: Vec<Projectile>,
    ability: AbilityState,
    beam: Option<Beam>,
    shots: Vec<Shot>,
    beans: u32,
    /// Moving platforms (barges, lifts), from the map's track markers.
    movers: Vec<Mover>,
}

impl World {
    /// A world for `map`, with `hero` at the map's spawn.
    pub fn new(map: Tilemap, hero: Hero) -> Self {
        let (col, row) = map.player_spawn();
        let player = Player::at_tile(col, row);
        let mut crates = Vec::new();
        let mut items = Vec::new();
        let mut enemies = Vec::new();
        let mut flags = Vec::new();
        let mut door = None;
        let mut boss = None;
        let mut durpin_drop = None;
        let mut finale_row = None;
        let mut golden: Vec<(i32, i32)> = Vec::new();
        for s in map.spawns() {
            match s.kind {
                SpawnKind::CrateDurpin
                | SpawnKind::CrateMilk
                | SpawnKind::CrateBinky
                | SpawnKind::CrateUmbrella => {
                    let content = match s.kind {
                        SpawnKind::CrateDurpin => ItemKind::Durpin,
                        SpawnKind::CrateMilk => ItemKind::Milk,
                        SpawnKind::CrateUmbrella => ItemKind::Umbrella,
                        _ => ItemKind::Binky,
                    };
                    crates.push(CrateState {
                        col: s.col,
                        row: s.row,
                        content,
                        opened: false,
                    });
                }
                SpawnKind::Durpin => items.push(Item::placed(ItemKind::Durpin, s.col, s.row)),
                SpawnKind::Crab => enemies.push(Enemy::crab(s.col, s.row)),
                SpawnKind::Octopus => enemies.push(Enemy::octopus(s.col, s.row)),
                SpawnKind::Spider => enemies.push(Enemy::spider(s.col, s.row)),
                SpawnKind::Seagull => enemies.push(Enemy::seagull(s.col, s.row)),
                SpawnKind::Sailor => enemies.push(Enemy::sailor(s.col, s.row)),
                SpawnKind::Rat => enemies.push(Enemy::rat(s.col, s.row)),
                SpawnKind::Seal => enemies.push(Enemy::seal(s.col, s.row)),
                SpawnKind::Barnacle => enemies.push(Enemy::barnacle(s.col, s.row)),
                SpawnKind::Puffer => enemies.push(Enemy::puffer(s.col, s.row)),
                SpawnKind::RatPack => enemies.extend(Enemy::rat_pack(s.col, s.row)),
                SpawnKind::TechSwarm => enemies.extend(Enemy::tech_swarm(s.col, s.row)),
                SpawnKind::Junkie => enemies.push(Enemy::junkie(s.col, s.row)),
                SpawnKind::Jogger => enemies.push(Enemy::sleepy(s.col, s.row, Variant::Jogger)),
                SpawnKind::Caffeinated => {
                    enemies.push(Enemy::sleepy(s.col, s.row, Variant::Caffeinated))
                }
                SpawnKind::Pajama => enemies.push(Enemy::sleepy(s.col, s.row, Variant::Pajama)),
                SpawnKind::Crow => enemies.push(Enemy::crow(s.col, s.row)),
                SpawnKind::Drone => enemies.push(Enemy::drone(s.col, s.row)),
                SpawnKind::Marmot => enemies.push(Enemy::marmot(s.col, s.row)),
                SpawnKind::Goat => enemies.push(Enemy::goat(s.col, s.row)),
                SpawnKind::Vent => enemies.push(Enemy::vent(s.col, s.row)),
                SpawnKind::Consultant => enemies.push(Enemy::consultant(s.col, s.row)),
                SpawnKind::TechBro => enemies.push(Enemy::techbro(s.col, s.row)),
                SpawnKind::Barista => enemies.push(Enemy::barista(s.col, s.row)),
                SpawnKind::Fishmonger => enemies.push(Enemy::fishmonger(s.col, s.row)),
                SpawnKind::Milk => items.push(Item::placed(ItemKind::Milk, s.col, s.row)),
                SpawnKind::Binky => items.push(Item::placed(ItemKind::Binky, s.col, s.row)),
                SpawnKind::Bean => items.push(Item::placed(ItemKind::Bean, s.col, s.row)),
                SpawnKind::Umbrella => items.push(Item::placed(ItemKind::Umbrella, s.col, s.row)),
                SpawnKind::GoldenBean => {
                    items.push(Item::placed(ItemKind::GoldenBean, s.col, s.row));
                    golden.push((s.col, s.row));
                }
                SpawnKind::Checkpoint => flags.push(Flag {
                    col: s.col,
                    row: s.row,
                    reached: false,
                }),
                SpawnKind::BossDoor => {
                    door = Some(BossDoor {
                        col: s.col,
                        row: s.row,
                        crossed: false,
                    })
                }
                SpawnKind::Boss(kind) => boss = Some(Boss::of(kind, s.col, s.row)),
                SpawnKind::DurpinDrop => durpin_drop = Some((s.col, s.row)),
                SpawnKind::WaveFinale => finale_row = Some(s.row),
                // Hints are drawn straight from the map; tracks become movers below.
                SpawnKind::Player
                | SpawnKind::Hint
                | SpawnKind::HintDuck
                | SpawnKind::HintPound
                | SpawnKind::HintGlide
                | SpawnKind::Spring
                | SpawnKind::BeltRight
                | SpawnKind::BeltLeft
                | SpawnKind::Ice
                | SpawnKind::GustLeft
                | SpawnKind::GustRight
                | SpawnKind::Avalanche
                | SpawnKind::Rockfall
                | SpawnKind::Track
                | SpawnKind::TideLeft
                | SpawnKind::TideRight
                | SpawnKind::SalmonRight
                | SpawnKind::SalmonLeft
                | SpawnKind::Lamp => {}
            }
        }
        let tides = crate::lockworks::Tide::all(&map);
        let avalanche = Avalanche::from_map(&map);
        let gates = (0..map.height() as i32)
            .flat_map(|r| (0..map.width() as i32).map(move |c| (c, r)))
            .filter(|&(c, r)| map.tile_at(c, r) == Tile::Gate)
            .collect();
        let mut world = Self {
            tides,
            avalanche,
            gates,
            hero,
            tick: 0,
            prev_input: Input::default(),
            camera: Camera::centered_on(player.center(), map.pixel_size()),
            player,
            tuning: Tuning::default(),
            checkpoint: (col, row),
            flags,
            door,
            initial_boss: boss.clone(),
            boss,
            durpin_drop,
            waves: finale_row.map(|_| crate::waves::WaveDirector::new(crate::waves::plaza_waves())),
            initial_waves: finale_row
                .map(|_| crate::waves::WaveDirector::new(crate::waves::plaza_waves())),
            finale_row: finale_row.unwrap_or(0),
            won: false,
            win_tick: None,
            bonks: 0,
            deaths: 0,
            dead_timer: None,
            crates,
            items,
            initial_enemies: enemies.clone(),
            enemies,
            projectiles: Vec::new(),
            ability: AbilityState::new(),
            beam: None,
            shots: Vec::new(),
            beans: 0,
            golden,
            finds: 0,
            hits_split: [0; 2],
            deaths_split: [0; 2],
            movers: map
                .tracks()
                .iter()
                .map(|&(a, b)| Mover::between(a, b))
                .chain(map.spawns().iter().filter_map(|s| match s.kind {
                    SpawnKind::SalmonRight => Some(Mover::leap(s.col, s.row, 1)),
                    SpawnKind::SalmonLeft => Some(Mover::leap(s.col, s.row, -1)),
                    _ => None,
                }))
                .collect(),
            map,
        };
        world.update_lockworks();
        world
    }

    pub fn hero(&self) -> Hero {
        self.hero
    }

    /// Number of steps taken so far.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Input from the previous step (used to derive press/release edges).
    pub fn prev_input(&self) -> Input {
        self.prev_input
    }

    pub fn map(&self) -> &Tilemap {
        &self.map
    }

    pub fn player(&self) -> &Player {
        &self.player
    }

    /// The level's moving platforms; each one's place is `mover.pos(world.tick())`.
    pub fn movers(&self) -> &[Mover] {
        &self.movers
    }

    pub fn tuning(&self) -> &Tuning {
        &self.tuning
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn crates(&self) -> &[CrateState] {
        &self.crates
    }

    /// Has the crate at this tile been opened?
    pub fn crate_opened(&self, col: i32, row: i32) -> bool {
        self.crates
            .iter()
            .any(|c| c.col == col && c.row == row && c.opened)
    }

    /// Pickups currently in the level (hovering or moving).
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    /// The X ability's cooldown clock (HUD meter, tests).
    pub fn ability(&self) -> &AbilityState {
        &self.ability
    }

    /// Use the hero's X ability if its cooldown is over.
    fn use_ability(&mut self, events: &mut Events) {
        // A second air dash before landing is refused without costing the cooldown.
        if self.hero == Hero::Bear && !self.player.can_dash() {
            return;
        }
        if !self.ability.try_start(self.hero) {
            return;
        }
        let powered = self.player.is_powered();
        events.push(Event::Ability {
            hero: self.hero,
            powered,
        });
        match self.hero {
            Hero::Murpin => self.zap(powered, events),
            Hero::Spawn => self.toss(powered),
            Hero::Bear => self.dash(powered),
        }
    }

    /// Beans collected (score).
    pub fn beans(&self) -> u32 {
        self.beans
    }

    /// The run so far; the clock stops when the boss is beaten.
    pub fn stats(&self) -> RunStats {
        RunStats {
            frames: self.win_tick.unwrap_or(self.tick),
            beans: self.beans,
            bonks: self.bonks,
            deaths: self.deaths,
            finds: self.finds,
            finds_total: self.golden.len() as u8,
            hits_before_boss: self.hits_split[0],
            hits_in_boss: self.hits_split[1],
            deaths_before_boss: self.deaths_split[0],
            deaths_in_boss: self.deaths_split[1],
        }
    }

    #[cfg(test)]
    pub(crate) fn enemies_mut_for_test(&mut self) -> &mut Vec<Enemy> {
        &mut self.enemies
    }

    /// Tests nudge the player directly (positions, binky) without a long run-up.
    #[cfg(test)]
    pub(crate) fn boss_mut_for_test(&mut self) -> &mut Boss {
        self.boss.as_mut().expect("a boss")
    }

    #[cfg(test)]
    pub(crate) fn player_mut_for_test(&mut self) -> &mut Player {
        &mut self.player
    }

    /// Tests: take every power-up out of the level (the ones lying about, what the crates hold
    /// and the boss's Durpin), so a bot has to manage as the plain small hero. The Umbrella can
    /// be kept, since a few acts are built around it.
    #[cfg(test)]
    pub(crate) fn strip_powerups_for_test(&mut self, keep_umbrella: bool) {
        let keep = |k: ItemKind| {
            matches!(k, ItemKind::Bean | ItemKind::GoldenBean)
                || (keep_umbrella && k == ItemKind::Umbrella)
        };
        self.items.retain(|i| keep(i.kind));
        for c in &mut self.crates {
            if !keep(c.content) {
                c.content = ItemKind::Bean;
            }
        }
        self.durpin_drop = None;
    }

    /// True between dying and respawning.
    pub fn is_dead(&self) -> bool {
        self.dead_timer.is_some()
    }

    /// Where the player will respawn (tile column, row).
    pub fn checkpoint(&self) -> (i32, i32) {
        self.checkpoint
    }

    /// Developer shortcut: hand the player an Umbrella (no level has one yet).
    pub fn debug_give_umbrella(&mut self) {
        self.player.give_umbrella();
    }

    /// Developer warp: stand the player on the floor of tile (`col`, `row`),
    /// keeping their power tier. Does not move the respawn point, but crossing
    /// the boss door afterwards works as usual.
    pub fn debug_warp(&mut self, col: i32, row: i32) {
        let (tier, umbrella) = (self.player.tier, self.player.has_umbrella());
        self.player = Player::at_tile(col, row);
        self.player.set_tier(tier);
        if umbrella {
            self.player.give_umbrella();
        }
        self.camera = Camera::centered_on(self.player.center(), self.map.pixel_size());
        self.projectiles.clear();
    }

    /// Checkpoint flags in the level.
    pub fn flags(&self) -> &[Flag] {
        &self.flags
    }

    /// The boss, if the level has one.
    pub fn boss(&self) -> Option<&Boss> {
        self.boss.as_ref()
    }

    /// Has the boss been beaten?
    pub fn is_won(&self) -> bool {
        self.won
    }

    /// How far to rattle the screen right now, in pixels (a boss hit).
    pub fn shake(&self) -> f32 {
        self.boss.as_ref().map_or(0.0, Boss::shake)
    }

    /// The boss door, if the level has one.
    pub fn door(&self) -> Option<&BossDoor> {
        self.door.as_ref()
    }

    /// Make (`col`, `row`) the respawn point, unless an earlier point in the
    /// level would be a step backwards: the furthest checkpoint reached wins.
    /// Returns whether it changed.
    fn reach_checkpoint(&mut self, col: i32, row: i32) -> bool {
        if col < self.checkpoint.0 {
            return false;
        }
        self.checkpoint = (col, row);
        true
    }

    /// Touch flags; cross the boss door.
    fn check_checkpoints(&mut self, events: &mut Events) {
        let body = self.player.aabb();
        for i in 0..self.flags.len() {
            let flag = self.flags[i];
            if !flag.reached && flag.area().overlaps(&body) {
                self.flags[i].reached = true;
                self.reach_checkpoint(flag.col, flag.row);
                events.push(Event::Checkpoint);
            }
        }
        if let Some(door) = self.door {
            if !door.crossed && body.x >= door.col as f32 * TILE as f32 {
                self.door = Some(BossDoor {
                    crossed: true,
                    ..door
                });
                self.reach_checkpoint(door.col, door.row);
                // Shut the way back: a wall in the column behind the door.
                for r in 0..self.map.height() as i32 {
                    if self.map.tile_at(door.col - 1, r) == Tile::Empty {
                        self.map.set_tile(door.col - 1, r, Tile::Solid);
                    }
                }
                events.push(Event::DoorClosed);
                self.camera.set_left_limit(door.col as f32 * TILE as f32);
                if let Some(waves) = &mut self.waves {
                    waves.start();
                }
                if let Some(boss) = &mut self.boss {
                    boss.start();
                    if boss.kind() == crate::BossKind::RatKing {
                        events.push(Event::Roar);
                    }
                }
            }
        }
    }

    /// Move the respawn point (checkpoint flags call this).
    pub fn set_checkpoint(&mut self, col: i32, row: i32) {
        self.checkpoint = (col, row);
    }

    /// Change the player's tier (pickups and debug keys).
    pub fn set_player_tier(&mut self, tier: Tier) {
        self.player.set_tier(tier);
    }

    /// Hit the player: lose a tier, or die if Small. Ignored while invulnerable or dead.
    pub fn hurt_player(&mut self) -> Events {
        let mut events = Events::new();
        if self.is_dead() {
            return events;
        }
        let arena = usize::from(self.door.is_some_and(|d| d.crossed));
        match self.player.hurt(&self.tuning) {
            Hurt::Ignored => {}
            Hurt::Shrunk => {
                self.hits_split[arena] += 1;
                events.push(Event::Hurt);
            }
            Hurt::Died => {
                self.hits_split[arena] += 1;
                events.push(Event::Hurt);
                let frames = self.tuning.death_frames;
                self.die(&mut events, frames);
            }
        }
        events
    }

    /// Open the crate the player's head just hit, if any (the one nearest the
    /// player's center when two are overlapped).
    fn bump_crate(&mut self, events: &mut Events) {
        let t = TILE as f32;
        let p = self.player.aabb();
        let row = ((p.y - 0.5) / t).floor() as i32;
        let (c0, c1) = (
            (p.x / t).floor() as i32,
            ((p.right() - 0.001) / t).floor() as i32,
        );
        let center = p.x + p.w / 2.0;
        let dist = |c: &CrateState| ((c.col as f32 + 0.5) * t - center).abs();
        let best = self
            .crates
            .iter_mut()
            .filter(|c| !c.opened && c.row == row && (c0..=c1).contains(&c.col))
            .min_by(|a, b| dist(a).total_cmp(&dist(b)));
        if let Some(c) = best {
            c.opened = true;
            self.items.push(Item::from_crate(c.content, c.col, c.row));
            events.push(Event::CrateOpened);
        }
    }

    /// Pick up every item the player is touching.
    fn collect_items(&mut self, events: &mut Events) {
        let body = self.player.aabb();
        let mut i = 0;
        while i < self.items.len() {
            if self.items[i].aabb().overlaps(&body) {
                let item = self.items.remove(i);
                if item.kind == ItemKind::GoldenBean {
                    self.pick_up_find(&item, events);
                } else {
                    self.apply_item(item.kind, events);
                }
            } else {
                i += 1;
            }
        }
    }

    /// A Golden Bean: remember which find it was, and pay a few beans.
    fn pick_up_find(&mut self, item: &Item, events: &mut Events) {
        let t = TILE as f32;
        let spot = (
            ((item.pos.x + crate::items::ITEM_SIZE / 2.0) / t).floor() as i32,
            ((item.pos.y + crate::items::ITEM_SIZE / 2.0) / t).floor() as i32,
        );
        if let Some(id) = self.golden.iter().position(|&g| g == spot) {
            self.finds |= 1 << id;
        }
        self.beans += GOLDEN_BEANS;
        events.push(Event::Find);
    }

    /// How many golden finds the level hides, and which this run has picked up (one bit each).
    pub fn finds(&self) -> (u8, u8) {
        (self.finds, self.golden.len() as u8)
    }

    fn apply_item(&mut self, kind: ItemKind, events: &mut Events) {
        match kind {
            // Durpin only ever makes a Small player Big; Milk climbs one tier.
            ItemKind::Durpin if self.player.tier == Tier::Small => {
                self.player.set_tier(Tier::Big);
            }
            ItemKind::Milk if self.player.tier != Tier::Powered => {
                self.player.set_tier(self.player.tier.up());
            }
            // Refreshes the timer; never stacks.
            ItemKind::Binky => self.player.start_binky(self.tuning.binky_frames),
            // A second umbrella is worth beans, like any power-up already had.
            ItemKind::Umbrella if self.player.has_umbrella() => self.beans += BONUS_BEANS,
            ItemKind::Umbrella => self.player.give_umbrella(),
            // Golden Beans are collected by `pick_up_find`.
            ItemKind::GoldenBean => return,
            // Beans are score only.
            ItemKind::Bean => {
                self.beans += 1;
                events.push(Event::Bean);
                return;
            }
            // Already at the top of what this item can give: bonus beans.
            ItemKind::Durpin | ItemKind::Milk => self.beans += BONUS_BEANS,
        }
        events.push(Event::PowerUp(kind));
    }

    /// Die, to respawn after `frames` steps.
    fn die(&mut self, events: &mut Events, frames: u16) {
        events.push(Event::Died);
        self.deaths += 1;
        self.deaths_split[usize::from(self.door.is_some_and(|d| d.crossed))] += 1;
        self.dead_timer = Some(frames);
    }

    /// Step enemies and their projectiles, then resolve every contact with
    /// the player through [`rules`].
    fn step_enemies(&mut self, prev_bottom: f32, input: &Input, events: &mut Events) {
        let body = self.player.aabb();
        for e in &mut self.enemies {
            let telegraphing = |e: &Enemy| {
                matches!(
                    e.state,
                    EnemyState::Windup(_) | EnemyState::Shake(_) | EnemyState::Wake(_)
                )
            };
            let was = telegraphing(e);
            if let Some(p) = e.step(&self.map, body) {
                self.projectiles.push(p);
                events.push(Event::Burp(Source::Enemy(e.kind)));
            }
            if !was && telegraphing(e) {
                events.push(Event::Tell(Source::Enemy(e.kind)));
            }
        }
        let mut spawned = Vec::new();
        for p in &mut self.projectiles {
            // A landing latte leaves a puddle, a landing fish a flopping platform.
            spawned.extend(p.step(&self.map));
        }
        self.projectiles.extend(spawned);
        let map = &self.map;
        self.enemies.retain(|e| !e.is_gone(map));
        self.projectiles.retain(|p| !p.is_expired());

        // Sleeping pedestrians can be stood on: land on one you fell onto.
        let body = self.player.aabb();
        let falling = self.player.vel.y >= 0.0;
        let landing = self
            .enemies
            .iter()
            .filter(|e| e.is_platform())
            .map(Enemy::aabb)
            .chain(
                self.projectiles
                    .iter()
                    .filter(|p| p.is_platform())
                    .map(Projectile::aabb),
            )
            .find(|b| falling && b.overlaps(&body) && prev_bottom <= b.y + 1.0)
            .map(|b| b.y);
        // Moving platforms (where they are at the end of this step).
        let landing = landing.or_else(|| {
            let body = self.player.aabb();
            let at = self.tick + 1;
            self.movers
                .iter()
                .filter(|m| m.is_active(at))
                .map(|m| m.aabb(at))
                .find(|b| falling && b.overlaps(&body) && prev_bottom <= b.y + 1.0)
                .map(|b| b.y)
        });
        if let Some(top) = landing {
            self.player.land_on(top);
        }

        // Enemy contact.
        let starred = self.player.is_starred();
        for i in 0..self.enemies.len() {
            let body = self.player.aabb();
            let enemy = &self.enemies[i];
            if !enemy.aabb().overlaps(&body) {
                continue;
            }
            let target = enemy.target();
            let stomping = rules::is_stomp(prev_bottom, self.player.vel.y, &enemy.aabb());
            // A dash plows through anything but the boss and what is already out.
            let contact = if self.player.is_dashing()
                && target.class != EnemyClass::Boss
                && target.stance != Stance::Out
            {
                Contact::Attack(Attack::Ability)
            } else {
                rules::classify_contact(starred, stomping, target)
            };
            match contact {
                Contact::Ignore => {}
                Contact::Attack(attack) => {
                    if attack == Attack::Stomp {
                        events.push(Event::Stomp);
                        if rules::stomp_bounces(target) {
                            self.player.stomp_bounce(input.jump, &self.tuning);
                        }
                    }
                    let effect = rules::resolve_attack(attack, target);
                    self.apply_effect(i, effect, body.x + body.w / 2.0, events);
                }
                Contact::HurtPlayer => {
                    events.extend(self.hurt_player());
                    if self.is_dead() {
                        return;
                    }
                }
            }
        }

        // Projectile contact.
        let body = self.player.aabb();
        let mut i = 0;
        while i < self.projectiles.len() {
            // Harmless scenery (a flipped scooter) passes straight through.
            let touching = self.projectiles[i].aabb().overlaps(&body)
                && self.projectiles[i].effect() != Effect::None;
            if touching {
                let effect = self.projectiles[i].effect();
                if self.projectiles[i].is_consumed_on_touch() {
                    self.projectiles.remove(i);
                } else {
                    // A puddle keeps hurting; leave it and move on.
                    i += 1;
                }
                match effect {
                    Effect::Hurt => {
                        events.extend(self.hurt_player());
                        if self.is_dead() {
                            return;
                        }
                    }
                    Effect::Slow => {
                        // A Baby Binky shrugs webs off like everything else.
                        if !self.player.is_starred() {
                            self.player.slow_for(self.tuning.slow_frames);
                            events.push(Event::Webbed);
                        }
                    }
                    Effect::None => {}
                }
            } else {
                i += 1;
            }
        }
    }

    /// Apply what an attack does to enemy `i`; `from_x` is where it came from
    /// (a bonked pedestrian shuffles away from it).
    fn apply_effect(&mut self, i: usize, effect: TargetEffect, from_x: f32, events: &mut Events) {
        match effect {
            TargetEffect::Defeat => {
                self.enemies[i].defeat();
                events.push(Event::Defeat);
            }
            TargetEffect::Bonk => {
                if self.enemies[i].bonk(from_x) {
                    events.push(Event::Bonk);
                    self.bonks += 1;
                    let at = self.enemies[i].center();
                    self.drop_beans(at);
                    if let Some(debris) = self.enemies[i].bonk_debris() {
                        self.projectiles.push(debris);
                    }
                }
            }
            TargetEffect::BossHit | TargetEffect::None => {}
        }
    }

    /// Murpin's Probe Zap.
    fn zap(&mut self, powered: bool, events: &mut Events) {
        let body = self.player.aabb();
        let (beam, hits) =
            abilities::fire_zap(&self.map, body, self.player.facing, powered, &self.enemies);
        self.beam = Some(beam);
        for i in hits {
            let effect = rules::resolve_attack(Attack::Ability, self.enemies[i].target());
            self.apply_effect(i, effect, body.x + body.w / 2.0, events);
        }
    }

    /// Bear's Coffee Dash: a flat, fast burst; twice as far when powered.
    fn dash(&mut self, powered: bool) {
        let distance = if powered {
            abilities::DASH_DISTANCE_POWERED
        } else {
            abilities::DASH_DISTANCE
        };
        let dir = self.player.facing;
        self.player
            .start_dash(dir, distance, abilities::DASH_FRAMES);
    }

    /// Smash any fragile crate in the way of a powered dash's next step.
    fn break_fragile_ahead(&mut self, events: &mut Events) {
        // Any dash opens a secret wall; only a Milk-powered one breaks a fragile crate.
        let powered = self.player.is_powered();
        let Some(sweep) = self.player.dash_sweep() else {
            return;
        };
        let t = TILE as f32;
        let eps = 0.01;
        let (c0, c1) = (
            (sweep.x / t).floor() as i32,
            ((sweep.right() - eps) / t).floor() as i32,
        );
        let (r0, r1) = (
            (sweep.y / t).floor() as i32,
            ((sweep.bottom() - eps) / t).floor() as i32,
        );
        for r in r0..=r1 {
            for c in c0..=c1 {
                let tile = self.map.tile_at(c, r);
                if tile == Tile::Secret || (tile == Tile::Fragile && powered) {
                    self.map.set_tile(c, r, Tile::Empty);
                    events.push(Event::CrateBroken);
                }
            }
        }
    }

    /// A ground-pound hits the floor: whatever is fragile under the feet breaks, and small
    /// things standing close by are stunned or knocked out (the boss is not shaken).
    fn pound_shockwave(&mut self, events: &mut Events) {
        events.push(Event::Pound);
        let body = self.player.aabb();
        let t = TILE as f32;
        let eps = 0.01;
        let row = ((body.bottom() + 0.5) / t).floor() as i32;
        let (c0, c1) = (
            (body.x / t).floor() as i32,
            ((body.right() - eps) / t).floor() as i32,
        );
        for c in c0..=c1 {
            if matches!(self.map.tile_at(c, row), Tile::Fragile | Tile::Secret) {
                self.map.set_tile(c, row, Tile::Empty);
                events.push(Event::CrateBroken);
            }
        }
        let centre = body.x + body.w / 2.0;
        for i in 0..self.enemies.len() {
            let e = self.enemies[i].aabb();
            let near = (e.x + e.w / 2.0 - centre).abs() <= abilities::POUND_REACH + e.w / 2.0;
            let on_the_floor = (e.bottom() - body.bottom()).abs() <= abilities::POUND_BAND;
            if near && on_the_floor {
                let effect = rules::resolve_attack(Attack::Ability, self.enemies[i].target());
                self.apply_effect(i, effect, centre, events);
            }
        }
    }

    /// Spawn's Binky Toss: one binky, or a fan of three when powered.
    fn toss(&mut self, powered: bool) {
        let shots = abilities::toss_shots(self.player.aabb(), self.player.facing, powered);
        self.shots.extend(shots);
    }

    /// Thrown binkies in flight.
    pub fn shots(&self) -> &[Shot] {
        &self.shots
    }

    /// Fly the thrown binkies; each one that reaches an enemy it can affect
    /// is used up and applies the effect.
    fn step_shots(&mut self, events: &mut Events) {
        for s in 0..self.shots.len() {
            self.shots[s].step(&self.map);
            let area = self.shots[s].aabb();
            let hit = self.enemies.iter().position(|e| {
                e.aabb().overlaps(&area)
                    && rules::resolve_attack(Attack::Ability, e.target()) != TargetEffect::None
            });
            if let Some(i) = hit {
                let effect = rules::resolve_attack(Attack::Ability, self.enemies[i].target());
                let from = area.x + area.w / 2.0;
                self.apply_effect(i, effect, from, events);
                self.shots[s].spend();
            }
        }
        self.shots.retain(|s| !s.is_expired());
    }

    /// The beam currently on screen, if any.
    pub fn beam(&self) -> Option<&Beam> {
        self.beam.as_ref()
    }

    /// Toss a few beans out of a bonked pedestrian's pockets.
    /// Step the boss, then resolve the player touching it through [`rules`]:
    /// only a head stomp during its slump hurts it; every other stomp just
    /// bounces; touching it any other time hurts the player.
    /// Move the tides and swing the gates for this tick. A gate never shuts on anyone: it waits
    /// until its tile is clear.
    fn update_lockworks(&mut self) {
        use crate::collide::Aabb;
        let tick = self.tick;
        for tide in &self.tides {
            tide.apply(&mut self.map, tick);
        }
        let t = TILE as f32;
        for i in 0..self.gates.len() {
            let (c, r) = self.gates[i];
            let open = crate::lockworks::gate_open(c, tick);
            match (open, self.map.tile_at(c, r)) {
                (true, Tile::Gate) => self.map.set_tile(c, r, Tile::GateOpen),
                (false, Tile::GateOpen) => {
                    let cell = Aabb::new(c as f32 * t, r as f32 * t, t, t);
                    let blocked = self.player.aabb().overlaps(&cell)
                        || self.enemies.iter().any(|e| e.aabb().overlaps(&cell));
                    if !blocked {
                        self.map.set_tile(c, r, Tile::Gate);
                    }
                }
                _ => {}
            }
        }
    }

    /// Run the wave director (if the level has a wave finale): spawn what it asks for, drop its
    /// refills, and win the level when the last wave is cleared.
    fn step_waves(&mut self, events: &mut Events) {
        if self.is_dead() || self.won {
            return;
        }
        let (Some(door), Some(waves)) = (self.door, self.waves.as_mut()) else {
            return;
        };
        let t = TILE as f32;
        let arena_left = door.col as f32 * t;
        let alive = self
            .enemies
            .iter()
            .filter(|e| e.pos.x >= arena_left && !e.is_defeated() && !e.is_bonked())
            .count();
        let out = waves.step(alive);
        let row = self.finale_row;
        for s in out.spawn {
            let mut e = Enemy::sleepy(door.col + s.col, row, s.variant);
            e.facing = -1;
            self.enemies.push(e);
        }
        for ev in out.events {
            match ev {
                crate::waves::WaveEvent::Started { wave, .. } => {
                    events.push(Event::WaveStart(wave))
                }
                crate::waves::WaveEvent::Cleared { wave, drop } => {
                    events.push(Event::WaveClear(wave));
                    if let Some(kind) = drop {
                        let at = Vec2::new(arena_left + 10.0 * t, (row as f32 - 3.0) * t);
                        self.items.push(Item::dropped(kind, at, 0.0));
                    }
                }
                crate::waves::WaveEvent::AllCleared => {
                    events.push(Event::Won);
                    self.won = true;
                    self.win_tick = Some(self.tick);
                }
            }
        }
    }

    /// Which wave is in play and how many there are, if this level ends in a wave finale
    /// and its arena has been entered.
    pub fn wave(&self) -> Option<(u8, u8)> {
        let waves = self.waves.as_ref()?;
        (waves.phase() != crate::waves::Phase::Waiting).then(|| waves.progress())
    }

    /// The wave director's phase, if there is one (for the HUD).
    pub fn wave_phase(&self) -> Option<crate::waves::Phase> {
        self.waves.as_ref().map(|w| w.phase())
    }

    fn step_boss(&mut self, prev_bottom: f32, input: &Input, events: &mut Events) {
        if self.is_dead() {
            return;
        }
        let body = self.player.aabb();
        let Some(boss) = self.boss.as_mut() else {
            return;
        };
        let was_winding = matches!(boss.state, crate::BossState::Windup(_));
        let tick = boss.step(body);
        if !was_winding && matches!(boss.state, crate::BossState::Windup(_)) {
            events.push(Event::Tell(Source::Boss));
        }
        if !tick.burp.is_empty() {
            events.push(Event::Burp(Source::Boss));
            if tick.burp.iter().any(|p| p.kind == crate::ProjKind::Spout) {
                events.push(Event::Spout);
            }
            if tick
                .burp
                .iter()
                .any(|p| matches!(p.kind, crate::ProjKind::Scurrier | crate::ProjKind::Rider))
            {
                events.push(Event::Scurry);
            }
            self.projectiles.extend(tick.burp);
        }
        if let Some(phase) = tick.new_phase {
            events.push(Event::BossPhase(phase));
            // Phase 2 brings a Durpin down from above, once.
            if phase == 2 {
                if let Some((col, row)) = self.durpin_drop {
                    let t = TILE as f32;
                    let at = Vec2::new((col as f32 + 0.5) * t, (row as f32 + 0.5) * t);
                    self.items.push(Item::dropped(ItemKind::Durpin, at, 0.0));
                }
            }
        }
        if tick.won {
            events.push(Event::Won);
            self.won = true;
            self.win_tick = Some(self.tick);
        }

        let (area, target) = (boss.aabb(), boss.target());
        if !area.overlaps(&body) {
            return;
        }
        let stomping = rules::is_stomp(prev_bottom, self.player.vel.y, &area);
        // Landing on its head always bounces you (it is a solid thing to jump
        // on) and counts as a stomp even while starred; only the slump hurts it.
        let contact = if stomping && target.stance != Stance::Out {
            Contact::Attack(Attack::Stomp)
        } else {
            rules::classify_contact(self.player.is_starred(), stomping, target)
        };
        match contact {
            Contact::Ignore => {}
            Contact::Attack(attack) => {
                if attack == Attack::Stomp {
                    events.push(Event::Stomp);
                    self.player.stomp_bounce(input.jump, &self.tuning);
                }
                if rules::resolve_attack(attack, target) == TargetEffect::BossHit {
                    let boss = self.boss.as_mut().expect("boss exists");
                    if boss.hit() {
                        events.push(Event::BossHit);
                        if boss.is_defeated() {
                            let at = boss.center();
                            events.push(Event::BossDefeated);
                            self.bean_shower(at);
                        }
                    }
                }
            }
            Contact::HurtPlayer => {
                events.extend(self.hurt_player());
            }
        }
    }

    /// The defeated boss showers the arena with beans.
    fn bean_shower(&mut self, from: Vec2) {
        const BEANS: usize = 30;
        for k in 0..BEANS {
            let spread = (k as f32 - (BEANS as f32 - 1.0) / 2.0) * 7.0;
            self.items.push(Item::dropped(ItemKind::Bean, from, spread));
        }
    }

    fn drop_beans(&mut self, from: crate::Vec2) {
        let n = crate::enemies::pedestrian::BEANS;
        for k in 0..n {
            let spread = (k as f32 - (n as f32 - 1.0) / 2.0) * 8.0;
            self.items.push(Item::dropped(ItemKind::Bean, from, spread));
        }
    }

    /// A player standing on a mover goes where it goes this step (walls still stop them).
    fn carry_player(&mut self) {
        self.apply_weather();
        if !self.player.on_ground {
            return;
        }
        let body = self.player.aabb();
        let rider = self
            .movers
            .iter()
            .filter(|m| m.is_active(self.tick + 1))
            .find(|m| {
                let b = m.aabb(self.tick);
                body.x < b.right() && body.right() > b.x && (body.bottom() - b.y).abs() <= 1.5
            });
        let Some(m) = rider else {
            self.carry_on_belt(body);
            return;
        };
        let (from, to) = (m.pos(self.tick), m.pos(self.tick + 1));
        let delta = Vec2::new(to.x - from.x, to.y - from.y);
        if delta.x != 0.0 || delta.y != 0.0 {
            let moved = move_and_collide(&self.map, body, delta);
            self.player.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        }
    }

    /// Ice underfoot and wind gusts around the player (the Mountain's weather).
    /// Advance the avalanche and bury whoever is behind its front.
    fn step_avalanche(&mut self, events: &mut Events) {
        let Some(av) = &mut self.avalanche else {
            return;
        };
        if av.cleared {
            return;
        }
        let body = self.player.aabb();
        match av.front {
            None if body.x >= av.from && body.x < av.to => {
                av.front = Some(body.x - AVALANCHE_LEAD);
            }
            Some(front) => {
                if body.x >= av.to {
                    av.front = None;
                    av.cleared = true;
                    return;
                }
                let front = front + AVALANCHE_SPEED * crate::DT;
                av.front = Some(front);
                if body.x < front && !self.is_dead() {
                    let frames = self.tuning.pit_respawn_frames;
                    self.die(events, frames);
                }
            }
            None => {}
        }
    }

    /// Release a boulder from every rockfall marker whose cycle comes round.
    fn step_rockfalls(&mut self) {
        let t = TILE as f32;
        for s in self.map.spawns() {
            if s.kind != SpawnKind::Rockfall {
                continue;
            }
            let offset = (s.col as u64 * 31 + s.row as u64 * 17) % ROCK_CYCLE;
            if (self.tick + offset) % ROCK_CYCLE == 0 {
                self.projectiles.push(Projectile::new(
                    crate::ProjKind::Rock,
                    Vec2::new((s.col as f32 + 0.5) * t, (s.row as f32 + 1.0) * t - 6.0),
                    Vec2::default(),
                ));
            }
        }
    }

    /// How far through its shake the rockfall at (`col`, `row`) is (0 to 1), or `None` when it
    /// is at rest: for the renderer.
    pub fn rock_tell(&self, col: i32, row: i32) -> Option<f32> {
        let offset = (col as u64 * 31 + row as u64 * 17) % ROCK_CYCLE;
        let phase = (self.tick + offset) % ROCK_CYCLE;
        (phase >= ROCK_CYCLE - ROCK_TELL)
            .then(|| (phase - (ROCK_CYCLE - ROCK_TELL)) as f32 / ROCK_TELL as f32)
    }

    /// The avalanche, if this level has one.
    pub fn avalanche(&self) -> Option<&Avalanche> {
        self.avalanche.as_ref()
    }

    fn apply_weather(&mut self) {
        let t = TILE as f32;
        let body = self.player.aabb();
        let c = self.player.center();
        let (ccol, crow) = ((c.x / t).floor() as i32, (c.y / t).floor() as i32);
        let mut wind = 0.0;
        let mut ice = false;
        for s in self.map.spawns() {
            match s.kind {
                SpawnKind::GustRight if (s.col, s.row) == (ccol, crow) => wind += GUST_SPEED,
                SpawnKind::GustLeft if (s.col, s.row) == (ccol, crow) => wind -= GUST_SPEED,
                SpawnKind::Ice => {
                    ice |= self.player.on_ground
                        && body.right() > s.col as f32 * t
                        && body.x < (s.col + 1) as f32 * t
                        && (body.bottom() - (s.row + 1) as f32 * t).abs() < 0.5;
                }
                _ => {}
            }
        }
        self.player.set_on_ice(ice);
        if wind != 0.0 {
            let moved = move_and_collide(&self.map, body, Vec2::new(wind * crate::DT, 0.0));
            self.player.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        }
    }

    /// A conveyor belt (`}` right, `{` left, on the tile above the floor it moves) carries
    /// whoever stands on it. Walking against it is slow, with it fast.
    fn carry_on_belt(&mut self, body: Aabb) {
        let t = TILE as f32;
        let dir = self.map.spawns().iter().find_map(|s| {
            let on = body.right() > s.col as f32 * t
                && body.x < (s.col + 1) as f32 * t
                && (body.bottom() - (s.row + 1) as f32 * t).abs() < 0.5;
            match s.kind {
                SpawnKind::BeltRight if on => Some(1.0),
                SpawnKind::BeltLeft if on => Some(-1.0),
                _ => None,
            }
        });
        if let Some(d) = dir {
            let moved =
                move_and_collide(&self.map, body, Vec2::new(d * BELT_SPEED * crate::DT, 0.0));
            self.player.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        }
    }

    fn respawn(&mut self, events: &mut Events) {
        // Classic rule: dying resets the enemies, so nothing you bonked or
        // defeated stays gone (and a gap that needs its fishmonger never
        // soft-locks).
        self.enemies = self.initial_enemies.clone();
        // Dying in the arena restarts the fight from the door, not the level.
        self.boss = self.initial_boss.clone();
        self.waves = self.initial_waves.clone();
        if self.door.is_some_and(|d| d.crossed) {
            if let Some(waves) = &mut self.waves {
                waves.start();
            }
            if let Some(boss) = &mut self.boss {
                boss.start();
            }
        }
        self.projectiles.clear();
        self.beam = None;
        self.shots.clear();
        self.ability.reset();
        let (col, row) = self.checkpoint;
        self.player = Player::at_tile(col, row);
        self.camera = Camera::centered_on(self.player.center(), self.map.pixel_size());
        if let Some(door) = self.door.filter(|d| d.crossed) {
            self.camera
                .lock_left_now(door.col as f32 * TILE as f32, self.map.pixel_size());
        }
        if let Some(av) = &mut self.avalanche {
            // A respawn inside the run starts the wall afresh behind the player.
            av.front = None;
            let x = self.player.pos.x;
            av.cleared = x >= av.to;
            if !av.cleared && x >= av.from && x < av.to {
                av.front = Some(x - AVALANCHE_LEAD);
            }
        }
        self.dead_timer = None;
        events.push(Event::Respawn);
    }

    /// Advance the world by exactly one fixed step of [`crate::DT`] seconds.
    ///
    /// Deterministic: the same starting `World` and `Input` always produce the
    /// same result and the same events.
    /// A standing desk (`m`) springs whoever stands on it: a launch well past a full jump.
    fn step_springs(&mut self, events: &mut Events) {
        if !self.player.on_ground || self.player.vel.y < 0.0 {
            return;
        }
        let b = self.player.aabb();
        let t = crate::TILE as f32;
        let launch = self.map.spawns().iter().any(|s| {
            s.kind == SpawnKind::Spring
                && b.right() > s.col as f32 * t
                && b.x < (s.col + 1) as f32 * t
                && (b.bottom() - (s.row + 1) as f32 * t).abs() < 0.5
        });
        if launch {
            self.player.vel.y = -SPRING_VELOCITY;
            self.player.on_ground = false;
            events.push(Event::Spring);
        }
    }

    pub fn step(&mut self, input: &Input) -> Events {
        let mut events = Events::new();
        if let Some(left) = self.dead_timer {
            // Frozen while dead: input is ignored until the respawn.
            if left <= 1 {
                self.respawn(&mut events);
            } else {
                self.dead_timer = Some(left - 1);
            }
        } else {
            self.ability.tick();
            if let Some(b) = &mut self.beam {
                b.ttl = b.ttl.saturating_sub(1);
            }
            if self.beam.is_some_and(|b| b.ttl == 0) {
                self.beam = None;
            }
            self.update_lockworks();
            self.carry_player();
            let prev_bottom = self.player.aabb().bottom();
            self.break_fragile_ahead(&mut events);
            let player = self
                .player
                .step(&self.map, input, &self.prev_input, &self.tuning);
            if player.jumped {
                events.push(Event::Jump);
            }
            if input.x && !self.prev_input.x {
                self.use_ability(&mut events);
            }
            if player.bumped_head {
                self.bump_crate(&mut events);
            }
            if player.glide_started {
                events.push(Event::Glide);
            }
            if player.splashed {
                events.push(Event::Splash);
            }
            if player.stroked {
                events.push(Event::Stroke);
            }
            if player.pound_landed {
                self.pound_shockwave(&mut events);
            }
            self.step_springs(&mut events);
            self.step_rockfalls();
            self.step_avalanche(&mut events);
            if player.binky_ended {
                events.push(Event::BinkyEnded);
            }
            for item in &mut self.items {
                item.step(&self.map);
            }
            let map = &self.map;
            self.items.retain(|i| !i.is_lost(map));
            self.collect_items(&mut events);
            self.step_enemies(prev_bottom, input, &mut events);
            self.step_boss(prev_bottom, input, &mut events);
            self.step_waves(&mut events);
            self.step_shots(&mut events);
            self.check_checkpoints(&mut events);
            self.camera
                .follow(self.player.center(), self.map.pixel_size());
            // Pits kill instantly (even when Powered or invulnerable); so does
            // falling out of the bottom of the level.
            let fell = self.player.pos.y > self.map.pixel_size().y + 32.0;
            if !self.is_dead() && (fell || touches_pit(&self.map, self.player.aabb())) {
                let frames = self.tuning.pit_respawn_frames;
                self.die(&mut events, frames);
            }
        }
        self.prev_input = *input;
        self.tick += 1;
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world() -> World {
        let level = "........\n........\nS.......\n########\n";
        World::new(Tilemap::parse(level).unwrap(), Hero::Bear)
    }

    /// Tiny LCG so tests need no RNG dependency.
    fn scripted_input(seed: &mut u64) -> Input {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let b = (*seed >> 33) as u32;
        Input {
            left: b & 1 != 0,
            right: b & 2 != 0,
            jump: b & 4 != 0,
            x: b & 8 != 0,
            down: b & 16 != 0,
        }
    }

    fn run(steps: usize) -> (World, Vec<Events>) {
        let mut world = world();
        let mut seed = 42;
        let mut all = Vec::new();
        for _ in 0..steps {
            let input = scripted_input(&mut seed);
            all.push(world.step(&input));
        }
        (world, all)
    }

    #[test]
    fn same_inputs_give_same_world_and_events() {
        let (a, ea) = run(2_000);
        let (b, eb) = run(2_000);
        assert_eq!(a, b);
        assert_eq!(ea, eb);
        assert!(
            ea.iter().flatten().any(|e| *e == Event::Jump),
            "script should have jumped at least once"
        );
    }

    #[test]
    fn an_avalanche_starts_when_you_cross_its_marker_and_buries_a_player_who_stands_still() {
        // The run is columns 8 to 40; the player starts left of it, the floor is long.
        let level = format!(
            "{}\nS{}\n{}\n",
            ".".repeat(60),
            ".".repeat(59),
            "#".repeat(60)
        );
        let mut row: Vec<char> = level.lines().nth(1).unwrap().chars().collect();
        row[8] = 'A';
        row[40] = 'A';
        let level = level.replace(
            level.lines().nth(1).unwrap(),
            &row.iter().collect::<String>(),
        );
        let right = Input {
            right: true,
            ..Input::default()
        };
        let mut w = World::new(Tilemap::parse(&level).unwrap(), Hero::Bear);
        assert!(w.avalanche().is_some());
        for _ in 0..20 {
            w.step(&Input::default());
        }
        assert!(w.avalanche().unwrap().front().is_none(), "not started yet");
        // Run in and stop: the wall comes up from behind and buries us.
        while w.avalanche().unwrap().front().is_none() {
            w.step(&right);
        }
        let mut died = false;
        for _ in 0..400 {
            if w.step(&Input::default()).contains(&Event::Died) {
                died = true;
                break;
            }
        }
        assert!(died, "standing still in an avalanche run is fatal");
        // A runner outpaces it and is clear at the far marker.
        let mut w = World::new(Tilemap::parse(&level).unwrap(), Hero::Bear);
        for _ in 0..600 {
            let ev = w.step(&right);
            assert!(
                !ev.contains(&Event::Died),
                "running keeps ahead of the wall"
            );
            if w.player().pos.x > 41.0 * 16.0 {
                break;
            }
        }
        assert!(w.player().pos.x > 41.0 * 16.0);
        assert!(w.avalanche().unwrap().front().is_none(), "the run is over");
    }

    #[test]
    fn a_rockfall_shakes_then_drops_a_boulder_every_cycle_that_hurts_and_falls() {
        let level = "..o.......\n..........\n..........\nS.........\n##########\n";
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        let mut dropped = Vec::new();
        for _ in 0..(ROCK_CYCLE * 3) {
            w.step(&Input::default());
            if w.projectiles()
                .iter()
                .any(|p| p.kind == crate::ProjKind::Rock)
                && dropped.last() != Some(&w.tick())
            {
                dropped.push(w.tick());
            }
        }
        assert!(!dropped.is_empty(), "boulders fall");
        assert_eq!(crate::ProjKind::Rock.effect(), crate::Effect::Hurt);
        // It shakes for the last ROCK_TELL steps of every cycle, and only then.
        let tells = (0..ROCK_CYCLE)
            .filter(|&t| {
                let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
                for _ in 0..t {
                    w.step(&Input::default());
                }
                w.rock_tell(2, 0).is_some()
            })
            .count() as u64;
        assert_eq!(tells, ROCK_TELL);
    }

    #[test]
    fn ice_makes_you_slide_a_long_way_and_plain_floor_does_not() {
        let slide = |level: &str| {
            let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
            for _ in 0..20 {
                w.step(&Input::default());
            }
            let right = Input {
                right: true,
                ..Input::default()
            };
            for _ in 0..30 {
                w.step(&right);
            }
            let x = w.player().pos.x;
            for _ in 0..60 {
                w.step(&Input::default());
            }
            (w.player().pos.x - x, w.player().is_on_ice())
        };
        let plain = format!(
            "{}\nS{}\n{}\n",
            ".".repeat(34),
            ".".repeat(33),
            "#".repeat(34)
        );
        let icy = format!(
            "{}\nS{}\n{}\n",
            ".".repeat(34),
            "I".repeat(33),
            "#".repeat(34)
        );
        let (plain_slide, plain_ice) = slide(&plain);
        let (ice_slide, on_ice) = slide(&icy);
        assert!(!plain_ice && on_ice);
        assert!(
            plain_slide < 10.0,
            "plain floor stops quickly: {plain_slide}"
        );
        assert!(
            ice_slide > 3.0 * plain_slide.max(2.0),
            "ice slides on: {ice_slide} vs {plain_slide}"
        );
    }

    #[test]
    fn a_wind_gust_pushes_whoever_is_inside_it() {
        let level = "..........\n..........\nS..)))....\n##########\n";
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        for _ in 0..20 {
            w.step(&Input::default());
        }
        // Standing in the gust tile (col 3): shoved right even with no keys held.
        let right = Input {
            right: true,
            ..Input::default()
        };
        while w.player().center().x < 3.0 * 16.0 + 4.0 {
            w.step(&right);
        }
        w.step(&Input::default());
        let x = w.player().pos.x;
        for _ in 0..10 {
            w.step(&Input::default());
        }
        assert!(
            w.player().pos.x > x + 2.0,
            "pushed along: {}",
            w.player().pos.x - x
        );
        // The same gust blowing the other way pushes back.
        let flipped = level.replace(')', "(");
        let mut w = World::new(Tilemap::parse(&flipped).unwrap(), Hero::Bear);
        for _ in 0..20 {
            w.step(&Input::default());
        }
        while w.player().center().x < 3.0 * 16.0 + 4.0 {
            w.step(&right);
        }
        for _ in 0..12 {
            w.step(&Input::default());
        }
        let x = w.player().pos.x;
        for _ in 0..10 {
            w.step(&Input::default());
        }
        assert!(w.player().pos.x < x, "a left gust pushes left");
    }

    #[test]
    fn a_conveyor_belt_carries_whoever_stands_on_it_and_only_them() {
        let level = "..........\n..........\nS..}}}....\n##########\n";
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        // Standing still on the floor before the belt: no drift.
        let x0 = w.player().pos.x;
        for _ in 0..30 {
            w.step(&Input::default());
        }
        assert_eq!(w.player().pos.x, x0, "plain floor does not carry you");
        // Walk onto the belt, stop, and it carries you on.
        let right = Input {
            right: true,
            ..Input::default()
        };
        while w.player().pos.x < 3.0 * 16.0 + 2.0 {
            w.step(&right);
        }
        for _ in 0..4 {
            w.step(&Input::default());
        }
        let on = w.player().pos.x;
        for _ in 0..60 {
            w.step(&Input::default());
        }
        let drift = w.player().pos.x - on;
        assert!(drift > 25.0, "carried a second's worth: {drift}");
        // The same belt reversed carries you the other way.
        let flipped = level.replace('}', "{");
        let mut w = World::new(Tilemap::parse(&flipped).unwrap(), Hero::Bear);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        let right_walk = Input {
            right: true,
            ..Input::default()
        };
        while w.player().pos.x < 4.0 * 16.0 {
            w.step(&right_walk);
        }
        let on = w.player().pos.x;
        for _ in 0..30 {
            w.step(&Input::default());
        }
        assert!(w.player().pos.x < on, "a left belt carries you left");
    }

    #[test]
    fn a_standing_desk_springs_you_well_past_a_jump_and_only_when_you_stand_on_it() {
        let level =
            "..........\n..........\n..........\n..........\n..........\nS..m......\n##########\n";
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        // Settle, then walk onto the desk.
        for _ in 0..30 {
            w.step(&Input::default());
        }
        let floor = w.player().pos.y;
        let right = Input {
            right: true,
            ..Input::default()
        };
        let mut sprang = false;
        let mut peak = floor;
        for _ in 0..200 {
            let ev = w.step(&right);
            sprang |= ev.contains(&Event::Spring);
            peak = peak.min(w.player().pos.y);
            if w.player().pos.x > 8.0 * 16.0 {
                break;
            }
        }
        assert!(sprang, "stepping onto the desk springs you");
        assert!(floor - peak > 100.0, "well past a jump: {}", floor - peak);
        // Jumping over it never springs.
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        let hop = Input {
            right: true,
            jump: true,
            ..Input::default()
        };
        let mut any = false;
        for _ in 0..24 {
            any |= w.step(&hop).contains(&Event::Spring);
        }
        assert!(!any, "a jump is not standing on it");
    }

    #[test]
    fn each_step_advances_exactly_one_tick() {
        let mut w = world();
        assert_eq!(w.tick(), 0);
        for n in 1..=10 {
            w.step(&Input::default());
            assert_eq!(w.tick(), n);
        }
    }

    #[test]
    fn remembers_previous_input_for_edge_detection() {
        let mut w = world();
        let held = Input {
            jump: true,
            ..Input::default()
        };
        w.step(&held);
        assert_eq!(w.prev_input(), held);
        w.step(&Input::default());
        assert_eq!(w.prev_input(), Input::default());
    }

    #[test]
    fn player_starts_at_the_map_spawn_and_falls_to_the_floor() {
        let mut w = world();
        let x0 = w.player().pos.x;
        for _ in 0..30 {
            w.step(&Input::default());
        }
        assert!(w.player().on_ground);
        assert_eq!(w.player().pos.x, x0);
        assert_eq!(w.player().pos.y + w.player().size.y, 48.0);
    }

    #[test]
    fn right_key_moves_the_player_right_and_jump_raises_an_event() {
        let mut w = world();
        for _ in 0..10 {
            w.step(&Input::default());
        }
        let x0 = w.player().pos.x;
        let ev = w.step(&Input {
            right: true,
            jump: true,
            ..Input::default()
        });
        assert_eq!(ev, vec![Event::Jump]);
        for _ in 0..20 {
            w.step(&Input {
                right: true,
                ..Input::default()
            });
        }
        assert!(w.player().pos.x > x0 + 20.0);
    }

    // ---- damage, death, respawn

    const RIGHT: Input = Input {
        left: false,
        right: true,
        jump: false,
        x: false,
        down: false,
    };

    fn world_from(rows: &[&str]) -> World {
        World::new(Tilemap::parse(&rows.join("\n")).unwrap(), Hero::Bear)
    }

    /// Floor for cols 0-1, then a pit (cols 2-4), then floor again.
    fn pit_world() -> World {
        world_from(&["S.......", "##~~~###", "##~~~###"])
    }

    fn settled(mut w: World) -> World {
        for _ in 0..10 {
            w.step(&Input::default());
        }
        w
    }

    /// Step with `input` until `event` appears; returns the step index.
    fn step_until(w: &mut World, input: &Input, event: Event, max: usize) -> usize {
        for i in 0..max {
            if w.step(input).contains(&event) {
                return i;
            }
        }
        panic!("{event:?} never happened within {max} steps");
    }

    #[test]
    fn walking_into_a_pit_kills_instantly() {
        let mut w = settled(pit_world());
        step_until(&mut w, &RIGHT, Event::Died, 200);
        assert!(w.is_dead());
    }

    #[test]
    fn pits_kill_even_when_powered_and_invulnerable() {
        let mut w = settled(pit_world());
        w.set_player_tier(Tier::Powered);
        w.hurt_player(); // Powered -> Big, now invulnerable
        assert!(w.player().invuln_frames() > 0);
        step_until(&mut w, &RIGHT, Event::Died, 200);
    }

    #[test]
    fn falling_out_of_the_level_kills() {
        let mut w = world_from(&["S...", "...."]);
        step_until(&mut w, &Input::default(), Event::Died, 300);
    }

    #[test]
    fn respawn_comes_exactly_death_frames_later_as_small_at_spawn() {
        let mut w = settled(pit_world());
        w.set_player_tier(Tier::Big);
        step_until(&mut w, &RIGHT, Event::Died, 200);
        let respawned = step_until(&mut w, &RIGHT, Event::Respawn, 200);
        assert_eq!(respawned + 1, w.tuning().pit_respawn_frames as usize);
        assert!(!w.is_dead());
        assert_eq!(w.player().tier, Tier::Small, "always back as Small");
        assert_eq!(w.player().pos, Player::at_tile(0, 0).pos);
        assert_eq!(w.player().invuln_frames(), 0);
    }

    #[test]
    fn respawns_at_the_checkpoint() {
        let mut w = settled(world_from(&["S.......", "########"]));
        w.set_checkpoint(5, 0);
        assert_eq!(w.checkpoint(), (5, 0));
        w.hurt_player(); // Small: dies
        step_until(&mut w, &Input::default(), Event::Respawn, 200);
        assert_eq!(w.player().pos, Player::at_tile(5, 0).pos);
    }

    #[test]
    fn input_is_ignored_while_dead() {
        let mut w = settled(world_from(&["S.......", "########"]));
        let ev = w.hurt_player();
        assert_eq!(ev, vec![Event::Hurt, Event::Died]);
        let x = w.player().pos.x;
        let jump = Input {
            right: true,
            jump: true,
            ..Input::default()
        };
        for _ in 0..20 {
            assert!(w.step(&jump).is_empty());
        }
        assert_eq!(w.player().pos.x, x);
        assert!(w.is_dead());
        assert!(w.hurt_player().is_empty(), "cannot die twice");
    }

    #[test]
    fn world_hurt_sequence_powered_to_big_to_small_to_dead() {
        let mut w = settled(world_from(&["S.......", "########"]));
        w.set_player_tier(Tier::Powered);
        assert_eq!(w.hurt_player(), vec![Event::Hurt]);
        assert_eq!(w.player().tier, Tier::Big);
        assert!(w.hurt_player().is_empty(), "invulnerable right after a hit");
        for _ in 0..w.tuning().hurt_invuln_frames {
            w.step(&Input::default());
        }
        assert_eq!(w.hurt_player(), vec![Event::Hurt]);
        assert_eq!(w.player().tier, Tier::Small);
        for _ in 0..w.tuning().hurt_invuln_frames {
            w.step(&Input::default());
        }
        assert_eq!(w.hurt_player(), vec![Event::Hurt, Event::Died]);
    }

    // ---- crates and the Durpin

    const JUMP: Input = Input {
        left: false,
        right: false,
        jump: true,
        x: false,
        down: false,
    };

    /// Player directly under a `?` crate; floor below.
    fn crate_world() -> World {
        world_from(&["........", "..?.....", "........", "..S.....", "########"])
    }

    #[test]
    fn bumping_a_crate_opens_it_once_and_releases_a_durpin() {
        let mut w = settled(crate_world());
        assert!(!w.crate_opened(2, 1));
        assert_eq!(w.crates().len(), 1);
        let mut opened = 0;
        for _ in 0..90 {
            opened += w
                .step(&JUMP)
                .iter()
                .filter(|e| **e == Event::CrateOpened)
                .count();
        }
        assert_eq!(opened, 1, "second bump must not open it again");
        assert!(w.crate_opened(2, 1));
        assert_eq!(w.items().len(), 1);
        assert_eq!(w.items()[0].kind, ItemKind::Durpin);
    }

    #[test]
    fn jumping_near_but_not_under_a_crate_does_nothing() {
        let mut w = world_from(&["........", "..?.....", "........", "S.......", "########"]);
        w = settled(w);
        for _ in 0..60 {
            w.step(&JUMP);
        }
        assert!(!w.crate_opened(2, 1));
        assert!(w.items().is_empty());
    }

    #[test]
    fn a_crate_straddled_by_two_picks_the_nearest_one() {
        // Two crates side by side; the player is centered under the right one.
        let mut w = world_from(&["........", "..??....", "........", "...S....", "########"]);
        w = settled(w);
        for _ in 0..60 {
            w.step(&JUMP);
        }
        assert!(w.crate_opened(3, 1));
        assert!(!w.crate_opened(2, 1));
    }

    fn durpin_world(tier: Tier) -> World {
        let mut w = settled(world_from(&["S..D....", "########"]));
        w.set_player_tier(tier);
        w
    }

    #[test]
    fn touching_a_durpin_grows_a_small_player() {
        let mut w = durpin_world(Tier::Small);
        assert_eq!(w.items().len(), 1);
        let ev = step_until_events(&mut w, &RIGHT, 100);
        assert!(ev.iter().any(|e| matches!(e, Event::PowerUp(_))));
        assert_eq!(w.player().tier, Tier::Big);
        assert!(w.items().is_empty(), "consumed");
        assert_eq!(w.beans(), 0);
    }

    #[test]
    fn a_power_up_event_says_which_item_it_was() {
        let mut w = durpin_world(Tier::Small);
        let ev = step_until_events(&mut w, &RIGHT, 100);
        assert!(ev.contains(&Event::PowerUp(ItemKind::Durpin)));
    }

    /// The shipped Square, with the player standing at tile (`col`, `row`).
    fn square_at(col: i32, row: i32) -> World {
        let map = Tilemap::parse(crate::LevelId::Square.source()).unwrap();
        let mut w = World::new(map, Hero::Bear);
        w.debug_warp(col, row);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        w
    }

    #[test]
    fn the_square_music_drops_to_something_eerie_below_the_street() {
        use crate::{music_for, Music, Theme};
        let street = square_at(5, 13);
        assert_eq!(music_for(&street, Theme::Square), Music::SquareStreet);
        let mut below = square_at(160, 23);
        assert_eq!(music_for(&below, Theme::Square), Music::SquareUnder);
        below.player_mut_for_test().start_binky(600);
        assert_eq!(music_for(&below, Theme::Square), Music::SquareFast);
    }

    #[test]
    fn the_rat_king_roars_as_the_door_shuts_and_looses_its_scurriers() {
        use crate::{music_for, Music, Theme};
        let mut w = square_at(469, 23);
        let right = Input {
            right: true,
            ..Input::default()
        };
        let mut roared = false;
        let mut scurried = false;
        for i in 0..400 {
            let ev = w.step(&if i < 40 { right } else { Input::default() });
            roared |= ev.contains(&Event::Roar);
            scurried |= ev.contains(&Event::Scurry);
        }
        assert!(roared, "a roar when the door shuts");
        assert!(scurried, "and the first scurriers are loosed");
        assert_eq!(music_for(&w, Theme::Square), Music::SquareBoss);
    }

    #[test]
    fn below_the_street_the_place_drips_and_clinks_and_above_it_is_quiet() {
        use crate::{ambient_cue, Cue, Theme};
        let mut street = square_at(5, 13);
        let mut hall = square_at(147, 23); // under a hanging lamp
                                           // The rats of the hall would find a player standing still for a minute: star power.
        hall.player_mut_for_test().start_binky(10_000);
        let (mut street_cues, mut drips, mut clinks) = (0, 0, 0);
        for _ in 0..3600 {
            street.step(&Input::default());
            hall.step(&Input::default());
            street_cues += usize::from(ambient_cue(&street, Theme::Square).is_some());
            match ambient_cue(&hall, Theme::Square) {
                Some(Cue::Drip) => drips += 1,
                Some(Cue::Clink) => clinks += 1,
                _ => {}
            }
        }
        assert_eq!(street_cues, 0, "nothing drips on the street");
        assert!((10..=40).contains(&drips), "{drips} drips in a minute");
        assert!(clinks >= 20, "{clinks} lantern clinks near a lamp");
        // And it is deterministic.
        assert_eq!(
            ambient_cue(&hall, Theme::Square),
            ambient_cue(&hall.clone(), Theme::Square)
        );
    }

    #[test]
    fn a_rat_squeaks_as_it_hears_you() {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[1] = 'S';
        top[8] = 'r';
        let top: String = top.into_iter().collect();
        // Not `settled`: the squeak can come within the first few steps.
        let mut w = world_from(&[&top, &"#".repeat(30)]);
        let rat = Source::Enemy(crate::EnemyKind::Rat);
        let mut squeaked = false;
        for _ in 0..30 {
            squeaked |= w.step(&Input::default()).contains(&Event::Tell(rat));
        }
        assert!(squeaked, "the rat squeaks when it hears you");
        assert_eq!(crate::cue_for(&Event::Tell(rat)), Some(crate::Cue::TellRat));
    }

    #[test]
    fn a_crab_telegraphs_then_burps_and_both_events_name_the_crab() {
        // Start out of sight, then walk into its range.
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[1] = 'S';
        top[16] = 'C'; // 15 tiles away, beyond its 10-tile sight
        let top: String = top.into_iter().collect();
        let mut w = settled(world_from(&[&top, &"#".repeat(30)]));
        let crab = Source::Enemy(crate::EnemyKind::Crab);
        let (mut tell_at, mut burp_at) = (None, None);
        for i in 0..300 {
            let ev = w.step(&if i < 60 { RIGHT } else { Input::default() });
            if ev.contains(&Event::Tell(crab)) && tell_at.is_none() {
                tell_at = Some(i);
            }
            if ev.contains(&Event::Burp(crab)) && burp_at.is_none() {
                burp_at = Some(i);
            }
            if burp_at.is_some() {
                break;
            }
        }
        let (tell, burp) = (tell_at.expect("a tell"), burp_at.expect("a burp"));
        assert!(tell < burp, "the warning comes first ({tell} < {burp})");
        // The windup is half a second: the tell leads the burp by about that long.
        assert!((25..=35).contains(&(burp - tell)), "{}", burp - tell);
    }

    #[test]
    fn the_music_follows_the_game() {
        use crate::{music_for, Music, Theme};
        let mut w = durpin_world(Tier::Small);
        assert_eq!(music_for(&w, Theme::Market), Music::Level);
        w.player_mut_for_test().start_binky(600);
        assert_eq!(
            music_for(&w, Theme::Market),
            Music::LevelFast,
            "Binky lifts the tempo and pitch"
        );
        let mut arena = arena();
        assert_eq!(
            music_for(&arena, Theme::Market),
            Music::Level,
            "the boss sleeps behind its door"
        );
        start_fight(&mut arena);
        assert_eq!(music_for(&arena, Theme::Market), Music::Boss);
        arena.player_mut_for_test().start_binky(600);
        assert_eq!(
            music_for(&arena, Theme::Market),
            Music::Boss,
            "the boss track wins over Binky"
        );
    }

    #[test]
    fn the_docks_have_their_own_music_with_the_same_rules() {
        use crate::{music_for, Music, Theme};
        let mut w = durpin_world(Tier::Small);
        assert_eq!(music_for(&w, Theme::Docks), Music::DocksLevel);
        w.player_mut_for_test().start_binky(600);
        assert_eq!(music_for(&w, Theme::Docks), Music::DocksFast);
        let mut arena = arena();
        assert_eq!(music_for(&arena, Theme::Docks), Music::DocksLevel);
        start_fight(&mut arena);
        assert_eq!(music_for(&arena, Theme::Docks), Music::DocksBoss);
        arena.player_mut_for_test().start_binky(600);
        assert_eq!(music_for(&arena, Theme::Docks), Music::DocksBoss);
    }

    #[test]
    fn the_boss_tells_before_each_burp() {
        let mut w = arena();
        start_fight(&mut w);
        let (mut tell_at, mut burp_at) = (None, None);
        for i in 0..400 {
            let ev = w.step(&Input::default());
            if ev.contains(&Event::Tell(Source::Boss)) && tell_at.is_none() {
                tell_at = Some(i);
            }
            if ev.contains(&Event::Burp(Source::Boss)) && burp_at.is_none() {
                burp_at = Some(i);
            }
            if burp_at.is_some() {
                break;
            }
        }
        let (tell, burp) = (tell_at.expect("a tell"), burp_at.expect("a burp"));
        assert_eq!(
            burp - tell,
            usize::from(crate::boss::WINDUP),
            "the whole windup"
        );
    }

    #[test]
    fn a_durpin_at_max_tier_gives_bonus_beans_instead() {
        for tier in [Tier::Big, Tier::Powered] {
            let mut w = durpin_world(tier);
            let ev = step_until_events(&mut w, &RIGHT, 100);
            assert!(ev.iter().any(|e| matches!(e, Event::PowerUp(_))));
            assert_eq!(w.player().tier, tier, "no change");
            assert_eq!(w.beans(), BONUS_BEANS);
            assert!(w.items().is_empty());
        }
    }

    /// Steps until some step raises a `PowerUp`; returns that step's events.
    fn step_until_events(w: &mut World, input: &Input, max: usize) -> Events {
        for _ in 0..max {
            let ev = w.step(input);
            if ev.iter().any(|e| matches!(e, Event::PowerUp(_))) {
                return ev;
            }
        }
        panic!("no pickup within {max} steps");
    }

    #[test]
    fn items_released_by_a_crate_are_eventually_collectable() {
        // Open the crate, then chase the sliding Durpin to the right.
        let mut w = settled(world_from(&[
            "..........................",
            "..?.......................",
            "..........................",
            "..S.......................",
            "##########################",
        ]));
        w.set_player_tier(Tier::Small);
        for _ in 0..30 {
            w.step(&JUMP);
        }
        assert_eq!(w.items().len(), 1);
        let ev = step_until_events(&mut w, &RIGHT, 600);
        assert!(ev.iter().any(|e| matches!(e, Event::PowerUp(_))));
        assert_eq!(w.player().tier, Tier::Big);
    }

    // ---- Milk Bottle

    fn milk_world(tier: Tier) -> World {
        let mut w = settled(world_from(&["S..V....", "########"]));
        w.set_player_tier(tier);
        w
    }

    #[test]
    fn milk_climbs_one_tier_per_bottle() {
        for (from, to) in [(Tier::Small, Tier::Big), (Tier::Big, Tier::Powered)] {
            let mut w = milk_world(from);
            let ev = step_until_events(&mut w, &RIGHT, 100);
            assert!(ev.iter().any(|e| matches!(e, Event::PowerUp(_))));
            assert_eq!(w.player().tier, to, "from {from:?}");
            assert_eq!(w.beans(), 0);
        }
    }

    #[test]
    fn milk_while_powered_gives_bonus_beans() {
        let mut w = milk_world(Tier::Powered);
        step_until_events(&mut w, &RIGHT, 100);
        assert_eq!(w.player().tier, Tier::Powered);
        assert_eq!(w.beans(), BONUS_BEANS);
        assert!(w.items().is_empty());
    }

    #[test]
    fn powered_flag_is_exposed_for_abilities() {
        let mut w = milk_world(Tier::Big);
        assert!(!w.player().is_powered());
        step_until_events(&mut w, &RIGHT, 100);
        assert!(w.player().is_powered());
        w.hurt_player();
        assert!(!w.player().is_powered(), "a hit costs the power");
    }

    #[test]
    fn a_milk_crate_releases_a_milk_bottle() {
        let mut w = settled(world_from(&[
            "........", "..!.....", "........", "..S.....", "########",
        ]));
        for _ in 0..60 {
            w.step(&JUMP);
        }
        assert_eq!(w.items().len(), 1);
        assert_eq!(w.items()[0].kind, ItemKind::Milk);
    }

    // ---- Baby Binky

    fn binky_world() -> World {
        settled(world_from(&["S..P....", "########"]))
    }

    fn grab_binky(w: &mut World) {
        step_until_events(w, &RIGHT, 100);
    }

    #[test]
    fn binky_blocks_every_hit_for_exactly_ten_seconds() {
        let mut w = binky_world();
        grab_binky(&mut w);
        let total = w.tuning().binky_frames as usize;
        assert_eq!(w.player().binky_frames() as usize, total);
        assert!(w.player().is_starred());
        w.set_player_tier(Tier::Powered);
        // Hits bounce off while it lasts...
        assert!(w.hurt_player().is_empty());
        assert_eq!(w.player().tier, Tier::Powered);
        // ...and it expires exactly `total` steps after the pickup step.
        let mut ended_at = None;
        for i in 1..=total + 5 {
            if w.step(&Input::default()).contains(&Event::BinkyEnded) {
                assert!(ended_at.is_none(), "BinkyEnded must fire once");
                ended_at = Some(i);
            }
        }
        assert_eq!(ended_at, Some(total));
        assert!(!w.player().is_starred());
        assert_eq!(w.hurt_player(), vec![Event::Hurt], "vulnerable again");
    }

    #[test]
    fn picking_up_another_binky_refreshes_instead_of_stacking() {
        let mut w = settled(world_from(&["S..P..P.....", "############"]));
        grab_binky(&mut w);
        for _ in 0..200 {
            w.step(&Input::default());
        }
        let before = w.player().binky_frames();
        assert!(before < w.tuning().binky_frames);
        grab_binky(&mut w);
        assert_eq!(
            w.player().binky_frames(),
            w.tuning().binky_frames,
            "reset to full, not 800"
        );
    }

    #[test]
    fn a_binky_does_not_save_you_from_a_pit() {
        let mut w = settled(world_from(&["S.P.....", "##~~~###", "##~~~###"]));
        grab_binky(&mut w);
        step_until(&mut w, &RIGHT, Event::Died, 300);
        assert!(w.is_dead());
        step_until(&mut w, &RIGHT, Event::Respawn, 100);
        assert!(!w.player().is_starred(), "respawn starts fresh");
    }

    #[test]
    fn a_binky_crate_releases_a_hopping_binky() {
        let mut w = settled(world_from(&[
            "........", "..&.....", "........", "..S.....", "########",
        ]));
        for _ in 0..60 {
            w.step(&JUMP);
        }
        assert_eq!(w.items().len(), 1);
        assert_eq!(w.items()[0].kind, ItemKind::Binky);
    }

    // ---- crab

    const FLOOR9: &str = "#########################";

    /// Crab at col 10 on a long floor; the player starts at col `px`.
    fn crab_world(px: usize) -> World {
        let mut top: Vec<char> = ".".repeat(25).chars().collect();
        top[px] = 'S';
        top[10] = 'C';
        let top: String = top.into_iter().collect();
        settled(world_from(&[&top, FLOOR9]))
    }

    fn count(ev: &Events, e: Event) -> usize {
        ev.iter().filter(|x| **x == e).count()
    }

    #[test]
    fn a_crab_spawns_from_the_level() {
        let w = crab_world(2);
        assert_eq!(w.enemies().len(), 1);
        assert_eq!(w.enemies()[0].kind, crate::EnemyKind::Crab);
    }

    #[test]
    fn walking_into_a_crab_hurts_but_does_not_kill_it() {
        let mut w = crab_world(7);
        w.set_player_tier(Tier::Big);
        let mut hurt = false;
        for _ in 0..200 {
            if w.step(&RIGHT).contains(&Event::Hurt) {
                hurt = true;
                break;
            }
        }
        assert!(hurt);
        assert_eq!(w.player().tier, Tier::Small);
        assert!(!w.enemies()[0].is_defeated());
    }

    #[test]
    fn a_small_player_dies_to_a_crab_exactly_once() {
        let mut w = crab_world(7);
        step_until(&mut w, &RIGHT, Event::Died, 200);
        // Frozen until the respawn: no second death, no second hurt.
        for _ in 0..w.tuning().death_frames - 1 {
            let ev = w.step(&RIGHT);
            assert!(!ev.contains(&Event::Died) && !ev.contains(&Event::Hurt));
        }
        assert!(w.is_dead());
    }

    /// Put the player directly above the crab, falling.
    fn drop_on_crab(w: &mut World, jump_held: bool) -> Events {
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 100.0);
        let mut all = Events::new();
        for i in 0..80 {
            // Let coyote time lapse before holding Space, so the hold isn't
            // spent on a mid-air jump.
            let input = Input {
                jump: jump_held && i >= 10,
                ..Input::default()
            };
            all.extend(w.step(&input));
            if all.contains(&Event::Stomp) {
                break;
            }
        }
        all
    }

    #[test]
    fn stomping_a_crab_defeats_it_and_bounces_the_player() {
        let mut w = crab_world(2);
        let ev = drop_on_crab(&mut w, false);
        assert_eq!(count(&ev, Event::Stomp), 1);
        assert_eq!(count(&ev, Event::Defeat), 1);
        assert!(!ev.contains(&Event::Hurt), "a stomp never hurts");
        assert!(w.enemies()[0].is_defeated());
        assert!(w.player().vel.y < 0.0, "bounced upward");
        assert_eq!(w.player().vel.y, -w.tuning().stomp_bounce);
    }

    #[test]
    fn holding_jump_makes_a_higher_stomp_bounce() {
        let mut w = crab_world(2);
        drop_on_crab(&mut w, true);
        assert_eq!(w.player().vel.y, -w.tuning().stomp_bounce_held);
    }

    #[test]
    fn a_stomped_crab_disappears_and_cannot_be_hit_again() {
        let mut w = crab_world(2);
        drop_on_crab(&mut w, false);
        for _ in 0..60 {
            w.step(&Input::default());
        }
        assert!(w.enemies().is_empty(), "squash finished");
        assert_eq!(w.player().tier, Tier::Small);
        assert!(!w.is_dead());
    }

    #[test]
    fn a_starred_player_defeats_a_crab_by_touch_and_is_never_hurt() {
        let mut w = crab_world(7);
        w.player_mut_for_test().start_binky(600);
        let mut defeated = 0;
        for _ in 0..200 {
            let ev = w.step(&RIGHT);
            assert!(!ev.contains(&Event::Hurt));
            assert!(!ev.contains(&Event::Stomp), "walked into it, not a stomp");
            defeated += count(&ev, Event::Defeat);
        }
        assert_eq!(defeated, 1);
        assert!(!w.is_dead());
    }

    #[test]
    fn a_crab_burps_when_you_are_near_and_the_bubble_hurts() {
        let mut w = crab_world(6); // 4 tiles away
        w.set_player_tier(Tier::Big);
        let mut burped = false;
        let mut hurt = false;
        // Stand still: the bubble drifts to the player and pops them.
        for _ in 0..400 {
            let ev = w.step(&Input::default());
            burped |= ev.iter().any(|e| matches!(e, Event::Burp(_)));
            if ev.contains(&Event::Hurt) {
                hurt = true;
                break;
            }
        }
        assert!(burped, "telegraphed burp happened");
        assert!(hurt, "bubble reached the player");
        assert!(w.projectiles().is_empty(), "bubble consumed on contact");
    }

    #[test]
    fn a_bubble_does_not_hurt_a_starred_player_but_still_pops() {
        let mut w = crab_world(6);
        w.player_mut_for_test().start_binky(600);
        for _ in 0..300 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Hurt));
        }
    }

    #[test]
    fn respawning_clears_bubbles_in_flight() {
        let mut w = crab_world(6);
        for _ in 0..200 {
            w.step(&Input::default());
            if !w.projectiles().is_empty() {
                break;
            }
        }
        assert!(!w.projectiles().is_empty());
        w.hurt_player(); // Small -> dies
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert!(w.projectiles().is_empty());
    }

    // ---- octopus

    fn octopus_world(px: usize) -> World {
        let mut top: Vec<char> = ".".repeat(25).chars().collect();
        top[px] = 'S';
        top[18] = 'O';
        let top: String = top.into_iter().collect();
        settled(world_from(&[&top, FLOOR9]))
    }

    #[test]
    fn an_octopus_glob_reaches_a_player_who_stands_still_and_hurts() {
        let mut w = octopus_world(8); // 10 tiles: out of sight range (8 tiles)
        for _ in 0..120 {
            assert!(!w
                .step(&Input::default())
                .iter()
                .any(|e| matches!(e, Event::Burp(_))));
        }
        let mut w = octopus_world(12); // 6 tiles: in range
        w.set_player_tier(Tier::Big);
        let mut burped = false;
        let mut hurt = false;
        for _ in 0..200 {
            let ev = w.step(&Input::default());
            burped |= ev.iter().any(|e| matches!(e, Event::Burp(_)));
            if ev.contains(&Event::Hurt) {
                hurt = true;
                break;
            }
        }
        assert!(burped && hurt, "burped={burped} hurt={hurt}");
    }

    #[test]
    fn running_away_during_the_windup_dodges_the_glob() {
        let mut w = octopus_world(12);
        w.set_player_tier(Tier::Big);
        let left = Input {
            left: true,
            ..Input::default()
        };
        for _ in 0..250 {
            let ev = w.step(&left);
            assert!(!ev.contains(&Event::Hurt), "the aim was where we *were*");
        }
    }

    #[test]
    fn stomping_an_octopus_defeats_it() {
        let mut w = octopus_world(2);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
        let mut all = Events::new();
        for _ in 0..60 {
            all.extend(w.step(&Input::default()));
            if all.contains(&Event::Stomp) {
                break;
            }
        }
        assert!(all.contains(&Event::Defeat));
        assert!(w.enemies()[0].is_defeated());
    }

    // ---- spider

    /// Ceiling over a floor, spider hanging at col 8, player below it.
    fn spider_world(player_col: usize) -> World {
        let mut ceil: Vec<char> = ".".repeat(20).chars().collect();
        ceil[8] = 'W';
        let ceil: String = ceil.into_iter().collect();
        let mut floor_row: Vec<char> = ".".repeat(20).chars().collect();
        floor_row[player_col] = 'S';
        let floor_row: String = floor_row.into_iter().collect();
        let blank = ".".repeat(20);
        settled(world_from(&[
            &"#".repeat(20),
            &ceil,
            &blank,
            &blank,
            &floor_row,
            &"#".repeat(20),
        ]))
    }

    #[test]
    fn standing_under_a_spider_gets_you_webbed_and_slowed_not_hurt() {
        let mut w = spider_world(8);
        w.set_player_tier(Tier::Big);
        let mut webbed = false;
        for _ in 0..300 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Hurt), "a web never hurts");
            if ev.contains(&Event::Webbed) {
                webbed = true;
                break;
            }
        }
        assert!(webbed);
        assert_eq!(w.player().slow_frames(), w.tuning().slow_frames);
        assert!(w.projectiles().is_empty(), "web consumed on contact");
    }

    #[test]
    fn webs_wear_off_and_do_not_stack() {
        let mut w = spider_world(8);
        let mut hits = 0;
        for _ in 0..900 {
            let ev = w.step(&Input::default());
            hits += count(&ev, Event::Webbed);
            assert!(
                w.player().slow_frames() <= w.tuning().slow_frames,
                "never stacks"
            );
        }
        assert!(hits >= 1);
    }

    #[test]
    fn a_starred_player_ignores_webs() {
        let mut w = spider_world(8);
        w.player_mut_for_test().start_binky(900);
        for _ in 0..300 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Webbed));
            assert!(!ev.contains(&Event::Hurt));
        }
        assert_eq!(w.player().slow_frames(), 0);
    }

    #[test]
    fn dodging_sideways_during_the_shake_avoids_the_web() {
        let mut w = spider_world(8);
        let left = Input {
            left: true,
            ..Input::default()
        };
        for _ in 0..300 {
            let ev = w.step(&left);
            assert!(!ev.contains(&Event::Webbed));
        }
    }

    #[test]
    fn respawning_removes_the_slow() {
        let mut w = spider_world(8);
        w.player_mut_for_test().slow_for(100);
        w.hurt_player(); // Small: dies
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert_eq!(w.player().slow_frames(), 0);
    }

    // ---- junkie and pedestrians in general

    /// A junkie at col 10 and the player at col `px`, on a long floor.
    fn junkie_level(px: usize) -> World {
        let mut top: Vec<char> = ".".repeat(25).chars().collect();
        top[px] = 'S';
        top[10] = 'J';
        let top: String = top.into_iter().collect();
        settled(world_from(&[&top, FLOOR9]))
    }

    fn set_junkie_state(w: &mut World, state: crate::EnemyState) {
        w.enemies_mut_for_test()[0].state = state;
    }

    #[test]
    fn walking_into_a_shambling_junkie_hurts() {
        let mut w = junkie_level(6);
        w.set_player_tier(Tier::Big);
        let mut hurt = false;
        for _ in 0..200 {
            hurt |= w.step(&RIGHT).contains(&Event::Hurt);
        }
        assert!(hurt);
    }

    #[test]
    fn a_nodding_junkie_can_be_walked_through_unharmed() {
        let mut w = junkie_level(6);
        set_junkie_state(&mut w, crate::EnemyState::Nod(10_000));
        for _ in 0..120 {
            let ev = w.step(&RIGHT);
            assert!(!ev.contains(&Event::Hurt) && !ev.contains(&Event::Bonk));
        }
        assert!(
            w.player().pos.x > 10.0 * 16.0 + 14.0,
            "walked right past him"
        );
    }

    #[test]
    fn you_can_stand_on_a_nodding_junkie_and_jump_off() {
        let mut w = junkie_level(2);
        set_junkie_state(&mut w, crate::EnemyState::Nod(10_000));
        let top = w.enemies()[0].aabb().y;
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, top - 40.0);
        for _ in 0..90 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Hurt) && !ev.contains(&Event::Stomp));
        }
        assert!(w.player().on_ground, "standing on him");
        assert_eq!(w.player().pos.y + w.player().size.y, top);
        // And a jump from there works as from any ground.
        let mut rose = false;
        for _ in 0..10 {
            w.step(&JUMP);
            rose |= w.player().vel.y < 0.0;
        }
        assert!(rose);
    }

    #[test]
    fn if_he_wakes_and_lunges_under_you_it_is_a_bonk() {
        let mut w = junkie_level(2);
        set_junkie_state(&mut w, crate::EnemyState::Nod(10_000));
        let top = w.enemies()[0].aabb().y;
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, top - 20.0);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        set_junkie_state(&mut w, crate::EnemyState::Lunge(36));
        let mut all = Events::new();
        for _ in 0..30 {
            all.extend(w.step(&Input::default()));
        }
        assert!(!all.contains(&Event::Hurt), "no cheap shot");
    }

    #[test]
    fn stomping_a_junkie_bonks_him_drops_beans_and_never_kills() {
        let mut w = junkie_level(2);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
        let mut all = Events::new();
        for _ in 0..60 {
            all.extend(w.step(&Input::default()));
            if all.contains(&Event::Bonk) {
                break;
            }
        }
        assert!(all.contains(&Event::Stomp) && all.contains(&Event::Bonk));
        assert!(
            !all.contains(&Event::Defeat),
            "pedestrians are never defeated"
        );
        assert!(!all.contains(&Event::Hurt));
        assert!(w.enemies()[0].is_bonked());
        assert!(w.player().vel.y < 0.0, "bounced");
        let beans: Vec<_> = w
            .items()
            .iter()
            .filter(|i| i.kind == ItemKind::Bean)
            .collect();
        assert_eq!(beans.len(), crate::enemies::pedestrian::BEANS);
    }

    #[test]
    fn dropped_beans_can_be_collected_for_score() {
        let mut w = junkie_level(2);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
        for _ in 0..40 {
            w.step(&Input::default());
        }
        // Sweep across the drop area, left then right, to scoop everything up.
        let mut got = 0;
        let back = Input {
            left: true,
            ..Input::default()
        };
        for _ in 0..60 {
            got += count(&w.step(&back), Event::Bean);
        }
        for _ in 0..120 {
            got += count(&w.step(&RIGHT), Event::Bean);
        }
        assert_eq!(got, crate::enemies::pedestrian::BEANS);
        assert_eq!(w.beans() as usize, got);
    }

    #[test]
    fn a_baby_binky_bonks_pedestrians_instead_of_defeating_them() {
        let mut w = junkie_level(6);
        w.player_mut_for_test().start_binky(600);
        let mut all = Events::new();
        for _ in 0..200 {
            all.extend(w.step(&RIGHT));
        }
        assert!(all.contains(&Event::Bonk));
        assert!(!all.contains(&Event::Defeat) && !all.contains(&Event::Hurt));
    }

    #[test]
    fn a_bonked_junkie_leaves_the_level() {
        let mut w = junkie_level(2);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
        for _ in 0..40 {
            w.step(&Input::default());
        }
        assert!(w.enemies()[0].is_bonked());
        for _ in 0..200 {
            w.step(&Input::default());
        }
        assert!(w.enemies().is_empty(), "shuffled off");
    }

    // ---- tech-bro

    /// Tech-bro at col 20, player at col `px`; walls at both ends.
    fn bro_level(px: usize) -> World {
        let mut top: Vec<char> = ".".repeat(25).chars().collect();
        top[px] = 'S';
        top[20] = 'T';
        let top: String = top.into_iter().collect();
        settled(world_from(&[&top, FLOOR9]))
    }

    #[test]
    fn a_charging_tech_bro_runs_you_over() {
        let mut w = bro_level(12); // 8 tiles away: he notices you
        w.set_player_tier(Tier::Big);
        let mut hurt = false;
        for _ in 0..200 {
            hurt |= w.step(&Input::default()).contains(&Event::Hurt);
        }
        assert!(hurt, "he charges across the whole floor");
    }

    #[test]
    fn stomping_a_tech_bro_bonks_him_flips_his_scooter_and_drops_beans() {
        let mut w = bro_level(2);
        // Hold him mid-skid so he is still (and still dangerous) under the drop.
        w.enemies_mut_for_test()[0].state = crate::EnemyState::Skid(500);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
        let mut all = Events::new();
        for _ in 0..60 {
            all.extend(w.step(&Input::default()));
            if all.contains(&Event::Bonk) {
                break;
            }
        }
        assert!(all.contains(&Event::Bonk));
        assert!(!all.contains(&Event::Defeat) && !all.contains(&Event::Hurt));
        assert!(w
            .projectiles()
            .iter()
            .any(|p| p.kind == crate::ProjKind::Scooter));
        assert_eq!(
            w.items()
                .iter()
                .filter(|i| i.kind == ItemKind::Bean)
                .count(),
            crate::enemies::pedestrian::BEANS
        );
    }

    #[test]
    fn a_flipped_scooter_never_hurts_even_if_it_tumbles_through_you() {
        let mut w = bro_level(2);
        w.enemies_mut_for_test()[0].state = crate::EnemyState::Skid(500);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
        for _ in 0..60 {
            w.step(&Input::default());
            if w.enemies()[0].is_bonked() {
                break;
            }
        }
        // Stay right where the scooter flies; nothing should hurt or consume it.
        for _ in 0..90 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Hurt));
        }
    }

    // ---- throwers

    /// Thrower `ch` ('B' or 'M') at col 20, player at col `px`.
    fn thrower_level(ch: char, px: usize) -> World {
        let mut top: Vec<char> = ".".repeat(25).chars().collect();
        top[px] = 'S';
        top[20] = ch;
        let top: String = top.into_iter().collect();
        settled(world_from(&[&top, FLOOR9]))
    }

    fn has(w: &World, k: crate::ProjKind) -> bool {
        w.projectiles().iter().any(|p| p.kind == k)
    }

    #[test]
    fn a_latte_hurts_a_player_who_stands_in_its_path() {
        let mut w = thrower_level('B', 14);
        w.set_player_tier(Tier::Big);
        let mut hurt = false;
        for _ in 0..200 {
            hurt |= w.step(&Input::default()).contains(&Event::Hurt);
        }
        assert!(hurt);
    }

    #[test]
    fn a_missed_latte_leaves_a_puddle_that_keeps_hurting_for_three_seconds() {
        let mut w = thrower_level('B', 14);
        w.set_player_tier(Tier::Powered);
        let left = Input {
            left: true,
            ..Input::default()
        };
        // Run away during the windup so the latte lands where we were.
        for _ in 0..60 {
            w.step(&left);
        }
        // Find the puddle.
        let mut found = false;
        for _ in 0..120 {
            w.step(&Input::default());
            if has(&w, crate::ProjKind::Puddle) {
                found = true;
                break;
            }
        }
        assert!(found, "a puddle appeared where the latte landed");
        // It persists (not consumed by being walked over) and eventually dries.
        let puddle_x = w
            .projectiles()
            .iter()
            .find(|p| p.kind == crate::ProjKind::Puddle)
            .unwrap()
            .pos
            .x;
        w.player_mut_for_test().pos.x = puddle_x - 4.0;
        let mut hurts = 0;
        for _ in 0..40 {
            hurts += count(&w.step(&Input::default()), Event::Hurt);
        }
        assert!(hurts >= 1, "standing in it hurts");
        assert!(
            has(&w, crate::ProjKind::Puddle),
            "a puddle is not used up by hurting you"
        );
        let mut ticks_left = 0;
        for _ in 0..400 {
            w.step(&Input::default());
            ticks_left += 1;
            if !has(&w, crate::ProjKind::Puddle) {
                break;
            }
        }
        assert!(ticks_left < 400, "it dried up");
    }

    #[test]
    fn a_landed_fish_is_a_platform_for_two_seconds() {
        let mut w = thrower_level('M', 12);
        // Dodge the fish, then wait for it to flop.
        w.player_mut_for_test().pos.x = 4.0 * 16.0;
        let mut flop = None;
        for _ in 0..200 {
            w.step(&Input::default());
            if let Some(p) = w
                .projectiles()
                .iter()
                .find(|p| p.kind == crate::ProjKind::FishFlop)
            {
                flop = Some(p.aabb());
                break;
            }
        }
        let flop = flop.expect("the fish landed and is flopping");
        // Drop onto it.
        w.player_mut_for_test().pos = crate::Vec2::new(flop.x + 1.0, flop.y - 40.0);
        for _ in 0..30 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Hurt));
            if w.player().on_ground && (w.player().pos.y + w.player().size.y - flop.y).abs() < 0.01
            {
                break;
            }
        }
        assert!(w.player().on_ground);
        assert_eq!(
            w.player().pos.y + w.player().size.y,
            flop.y,
            "standing on the fish"
        );
        // When it is done flopping the player drops to the floor.
        for _ in 0..140 {
            w.step(&Input::default());
        }
        assert!(!has(&w, crate::ProjKind::FishFlop));
        let floor_top = 16.0;
        assert_eq!(w.player().pos.y + w.player().size.y, floor_top);
    }

    #[test]
    fn stomping_either_thrower_bonks_and_pays_out_beans() {
        for ch in ['B', 'M'] {
            let mut w = thrower_level(ch, 2);
            let c = w.enemies()[0].center();
            w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 60.0);
            // Keep it from throwing during the drop so the stomp is clean.
            w.enemies_mut_for_test()[0].state = crate::EnemyState::Cooldown(500);
            let mut all = Events::new();
            for _ in 0..60 {
                all.extend(w.step(&Input::default()));
                if all.contains(&Event::Bonk) {
                    break;
                }
            }
            assert!(all.contains(&Event::Bonk), "{ch}");
            assert!(
                !all.contains(&Event::Defeat) && !all.contains(&Event::Hurt),
                "{ch}"
            );
            assert_eq!(
                w.items()
                    .iter()
                    .filter(|i| i.kind == ItemKind::Bean)
                    .count(),
                crate::enemies::pedestrian::BEANS
            );
        }
    }

    // ---- X ability framework

    const X: Input = Input {
        left: false,
        right: false,
        jump: false,
        x: true,
        down: false,
    };

    fn ability_events(ev: &Events) -> Vec<(Hero, bool)> {
        ev.iter()
            .filter_map(|e| match e {
                Event::Ability { hero, powered } => Some((*hero, *powered)),
                _ => None,
            })
            .collect()
    }

    fn hero_world(hero: Hero) -> World {
        settled(World::new(
            Tilemap::parse(&["S.......", "########"].join("\n")).unwrap(),
            hero,
        ))
    }

    #[test]
    fn pressing_x_fires_the_heros_ability_once_per_press() {
        for hero in Hero::ALL {
            let mut w = hero_world(hero);
            let ev = w.step(&X);
            assert_eq!(ability_events(&ev), vec![(hero, false)], "{hero:?}");
            // Holding X does not repeat it.
            for _ in 0..200 {
                assert!(ability_events(&w.step(&X)).is_empty(), "held X repeated");
            }
        }
    }

    #[test]
    fn the_cooldown_blocks_presses_for_exactly_its_length() {
        for hero in Hero::ALL {
            let n = crate::cooldown_frames(hero) as usize;
            let mut w = hero_world(hero);
            w.step(&X);
            // Tap again every step until it fires; count the steps in between.
            let mut gap = 0;
            loop {
                w.step(&Input::default()); // release
                gap += 1;
                let ev = w.step(&X); // press
                gap += 1;
                if !ability_events(&ev).is_empty() {
                    break;
                }
                assert!(gap < 4 * n, "never became ready");
            }
            // The successful press happened on step `n` after the first.
            assert!(
                gap >= n && gap <= n + 1,
                "{hero:?}: ready after {gap} steps, cooldown {n}"
            );
        }
    }

    #[test]
    fn a_press_on_the_last_cooling_step_is_ignored_and_the_next_one_fires() {
        let hero = Hero::Spawn;
        let n = crate::cooldown_frames(hero) as usize;
        let mut w = hero_world(hero);
        w.step(&X); // fires; cooldown starts
        for _ in 0..n - 2 {
            w.step(&Input::default());
        }
        assert!(ability_events(&w.step(&X)).is_empty(), "one step early");
        w.step(&Input::default());
        // Ready now: this press fires.
        assert_eq!(ability_events(&w.step(&X)).len(), 1);
    }

    #[test]
    fn powered_is_reported_with_the_event() {
        let mut w = hero_world(Hero::Murpin);
        w.set_player_tier(Tier::Powered);
        let ev = w.step(&X);
        assert_eq!(ability_events(&ev), vec![(Hero::Murpin, true)]);
    }

    #[test]
    fn the_hud_charge_follows_the_cooldown() {
        let mut w = hero_world(Hero::Bear);
        assert!(w.ability().is_ready());
        w.step(&X);
        assert!(!w.ability().is_ready());
        assert!(w.ability().charge(Hero::Bear) < 0.05);
        for _ in 0..30 {
            w.step(&Input::default());
        }
        assert!((w.ability().charge(Hero::Bear) - 0.5).abs() < 0.05);
    }

    #[test]
    fn no_abilities_while_dead_and_a_respawn_starts_ready() {
        let mut w = hero_world(Hero::Bear);
        w.step(&X);
        w.hurt_player(); // Small: dies
        for _ in 0..10 {
            assert!(
                ability_events(&w.step(&X)).is_empty(),
                "dead players cannot use X"
            );
        }
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert!(w.ability().is_ready(), "fresh cooldown after respawning");
    }

    // ---- Murpin's Probe Zap

    /// Floor world: Murpin at col 2, crabs wherever `crab_cols` says.
    fn zap_level(hero: Hero, crab_cols: &[usize]) -> World {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[2] = 'S';
        for &c in crab_cols {
            top[c] = 'C';
        }
        let top: String = top.into_iter().collect();
        let floor = "#".repeat(30);
        settled(World::new(
            Tilemap::parse(&format!("{top}\n{floor}")).unwrap(),
            hero,
        ))
    }

    #[test]
    fn murpins_zap_defeats_the_crab_in_front_of_him_without_touching_him() {
        let mut w = zap_level(Hero::Murpin, &[6]);
        let ev = w.step(&X);
        assert!(ev.contains(&Event::Defeat));
        assert!(!ev.contains(&Event::Hurt) && !ev.contains(&Event::Stomp));
        assert!(w.enemies()[0].is_defeated());
        assert!(w.beam().is_some());
    }

    #[test]
    fn the_beam_is_visible_for_eight_frames() {
        let mut w = zap_level(Hero::Murpin, &[]);
        // Count the frames it is on screen: the firing frame plus those after.
        w.step(&X);
        let mut visible = usize::from(w.beam().is_some());
        for _ in 0..30 {
            w.step(&Input::default());
            visible += usize::from(w.beam().is_some());
        }
        assert_eq!(visible, usize::from(crate::abilities::BEAM_FRAMES));
        assert!(w.beam().is_none());
    }

    #[test]
    fn a_zap_bonks_pedestrians_and_drops_beans_never_defeating_them() {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[2] = 'S';
        top[6] = 'J';
        let top: String = top.into_iter().collect();
        let mut w = settled(World::new(
            Tilemap::parse(&format!("{top}\n{}", "#".repeat(30))).unwrap(),
            Hero::Murpin,
        ));
        w.enemies_mut_for_test()[0].state = crate::EnemyState::Nod(10_000);
        let ev = w.step(&X);
        assert!(ev.contains(&Event::Bonk));
        assert!(!ev.contains(&Event::Defeat));
        assert_eq!(
            w.items()
                .iter()
                .filter(|i| i.kind == ItemKind::Bean)
                .count(),
            crate::enemies::pedestrian::BEANS
        );
    }

    #[test]
    fn unpowered_zaps_one_enemy_and_powered_zaps_the_whole_line() {
        let mut plain = zap_level(Hero::Murpin, &[5, 7, 9]);
        let ev = plain.step(&X);
        assert_eq!(count(&ev, Event::Defeat), 1, "only the nearest");
        assert_eq!(
            plain.enemies().iter().filter(|e| e.is_defeated()).count(),
            1
        );

        // Murpin's front edge is at x = 47; powered reach is 128 px (to col 10).
        let mut strong = zap_level(Hero::Murpin, &[5, 7, 9, 10, 12]);
        strong.set_player_tier(Tier::Powered);
        let ev = strong.step(&X);
        assert_eq!(
            count(&ev, Event::Defeat),
            4,
            "pierces the four within 8 tiles, not the fifth"
        );
        assert!(strong.beam().unwrap().powered);
    }

    #[test]
    fn range_is_five_tiles_unpowered() {
        let mut w = zap_level(Hero::Murpin, &[10]); // 8 tiles away
        let ev = w.step(&X);
        assert!(!ev.contains(&Event::Defeat), "out of reach");
        let mut w = zap_level(Hero::Murpin, &[10]);
        w.set_player_tier(Tier::Powered);
        assert!(
            w.step(&X).contains(&Event::Defeat),
            "powered reaches 8 tiles"
        );
    }

    #[test]
    fn the_zap_goes_the_way_murpin_faces() {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[10] = 'S';
        top[6] = 'C';
        let top: String = top.into_iter().collect();
        let mut w = settled(World::new(
            Tilemap::parse(&format!("{top}\n{}", "#".repeat(30))).unwrap(),
            Hero::Murpin,
        ));
        w.set_player_tier(Tier::Powered); // so a hit doesn't kill us while turning
        let left = Input {
            left: true,
            ..Input::default()
        };
        w.step(&left);
        let ev = w.step(&Input { x: true, ..left });
        assert!(ev.contains(&Event::Defeat) || w.enemies()[0].is_defeated());
    }

    #[test]
    fn other_heroes_do_not_zap() {
        for hero in [Hero::Spawn, Hero::Bear] {
            let mut w = zap_level(hero, &[5]);
            w.step(&X);
            assert!(w.beam().is_none(), "{hero:?}");
            assert!(!w.enemies()[0].is_defeated());
        }
    }

    #[test]
    fn a_cooling_down_zap_does_nothing() {
        let mut w = zap_level(Hero::Murpin, &[5, 7]);
        w.step(&X);
        w.step(&Input::default());
        let ev = w.step(&X);
        assert!(ev.is_empty(), "on cooldown: {ev:?}");
        assert!(!w.enemies()[1].is_defeated());
    }

    // ---- Spawn's Binky Toss

    fn toss_level(cols: &[usize]) -> World {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[2] = 'S';
        for &c in cols {
            top[c] = 'C';
        }
        let top: String = top.into_iter().collect();
        settled(World::new(
            Tilemap::parse(&format!("{top}\n{}", "#".repeat(30))).unwrap(),
            Hero::Spawn,
        ))
    }

    /// Run until an enemy is defeated or `n` steps pass.
    fn run_until_defeat(w: &mut World, n: usize) -> Events {
        let mut all = Events::new();
        for _ in 0..n {
            all.extend(w.step(&Input::default()));
            if all.contains(&Event::Defeat) {
                break;
            }
        }
        all
    }

    #[test]
    fn spawns_toss_flies_out_and_defeats_a_crab_on_the_floor() {
        let mut w = toss_level(&[8]);
        let ev = w.step(&X);
        assert!(matches!(
            ev[..],
            [Event::Ability {
                hero: Hero::Spawn,
                powered: false
            }]
        ));
        assert_eq!(w.shots().len(), 1);
        let all = run_until_defeat(&mut w, 120);
        assert!(all.contains(&Event::Defeat));
        assert!(w.enemies()[0].is_defeated());
        assert!(w.shots().is_empty(), "the binky was used up on the hit");
        assert!(!all.contains(&Event::Hurt));
    }

    #[test]
    fn the_toss_bonks_pedestrians() {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[2] = 'S';
        top[8] = 'J';
        let top: String = top.into_iter().collect();
        let mut w = settled(World::new(
            Tilemap::parse(&format!("{top}\n{}", "#".repeat(30))).unwrap(),
            Hero::Spawn,
        ));
        w.enemies_mut_for_test()[0].state = crate::EnemyState::Nod(10_000);
        w.step(&X);
        let mut bonked = false;
        for _ in 0..120 {
            let ev = w.step(&Input::default());
            assert!(!ev.contains(&Event::Defeat));
            bonked |= ev.contains(&Event::Bonk);
        }
        assert!(bonked);
    }

    #[test]
    fn powered_spawn_throws_a_fan_of_three_that_bounce_along_the_floor() {
        let mut w = toss_level(&[]);
        w.set_player_tier(Tier::Powered);
        w.step(&X);
        assert_eq!(w.shots().len(), 3);
        let mut ever_airborne = false;
        for _ in 0..200 {
            w.step(&Input::default());
            ever_airborne |= !w.shots().is_empty();
        }
        assert!(ever_airborne);
        assert!(w.shots().is_empty(), "every binky eventually expires");
    }

    #[test]
    fn a_thrown_binky_never_hurts_its_thrower() {
        let mut w = toss_level(&[]);
        w.step(&X);
        for _ in 0..150 {
            assert!(!w.step(&Input::default()).contains(&Event::Hurt));
        }
    }

    #[test]
    fn a_respawn_clears_binkies_in_flight() {
        let mut w = toss_level(&[]);
        w.step(&X);
        assert!(!w.shots().is_empty());
        w.hurt_player();
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert!(w.shots().is_empty());
    }

    #[test]
    fn only_spawn_throws_binkies() {
        for hero in [Hero::Murpin, Hero::Bear] {
            let mut w = zap_level(hero, &[]);
            w.step(&X);
            assert!(w.shots().is_empty(), "{hero:?}");
        }
    }

    // ---- Bear's Coffee Dash

    fn dash_level(row: &str) -> World {
        // `row` is the top row (30 wide); Bear starts at the 'S' in it.
        let row = format!("{row:.<30}");
        settled(World::new(
            Tilemap::parse(&format!("{row}\n{}", "#".repeat(30))).unwrap(),
            Hero::Bear,
        ))
    }

    fn advance(w: &mut World, n: usize, input: &Input) -> Events {
        let mut all = Events::new();
        for _ in 0..n {
            all.extend(w.step(input));
        }
        all
    }

    #[test]
    fn a_dash_plows_through_crabs_without_hurting_bear_or_stopping() {
        let mut w = dash_level("..S..CC.....................");
        let mut ev = w.step(&X);
        ev.extend(advance(&mut w, 20, &Input::default()));
        assert_eq!(count(&ev, Event::Defeat), 2, "both crabs");
        assert!(!ev.contains(&Event::Hurt));
        assert!(!w.player().is_dashing());
        let moved = w.player().pos.x - 2.0 * 16.0;
        assert!(moved > 60.0, "covered the full dash ({moved})");
    }

    #[test]
    fn a_dash_bonks_pedestrians_even_sleeping_ones() {
        let mut w = dash_level("..S...J.....................");
        w.enemies_mut_for_test()[0].state = crate::EnemyState::Nod(10_000);
        w.step(&X);
        let ev = advance(&mut w, 20, &Input::default());
        assert!(ev.contains(&Event::Bonk));
        assert!(!ev.contains(&Event::Defeat) && !ev.contains(&Event::Hurt));
    }

    #[test]
    fn a_dash_gives_no_protection_against_the_boss_class() {
        // Class check only: Boss contacts fall through to normal rules.
        let t = crate::rules::Target {
            class: EnemyClass::Boss,
            stance: Stance::Active,
        };
        assert_eq!(
            crate::rules::resolve_attack(Attack::Ability, t),
            TargetEffect::None
        );
    }

    #[test]
    fn the_dash_cooldown_blocks_a_second_dash_for_60_frames() {
        let mut w = dash_level("S...........................");
        w.step(&X);
        assert!(w.player().is_dashing());
        advance(&mut w, 20, &Input::default());
        let ev = w.step(&X);
        assert!(ev.is_empty(), "cooling down: {ev:?}");
        assert!(!w.player().is_dashing());
    }

    #[test]
    fn a_refused_air_dash_does_not_cost_the_cooldown() {
        let sky = ".".repeat(30);
        let map = format!(
            "{sky}\n{sky}\n{sky}\nS{}\n{}",
            ".".repeat(29),
            "#".repeat(30)
        );
        let mut w = settled(World::new(Tilemap::parse(&map).unwrap(), Hero::Bear));
        // Jump, air-dash once, wait out the cooldown, still airborne? Easier:
        // spend the air dash directly, then press X in the air.
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        advance(&mut w, 5, &jump);
        assert!(!w.player().on_ground);
        w.player_mut_for_test().start_dash(1, 64.0, 15);
        advance(&mut w, 15, &jump);
        assert!(!w.player().on_ground);
        let ev = w.step(&X);
        assert!(ev.is_empty(), "air dash already used: {ev:?}");
        assert!(w.ability().is_ready(), "and the cooldown was not spent");
    }

    #[test]
    fn powered_dash_is_twice_as_long() {
        let mut plain = dash_level("S...........................");
        plain.step(&X);
        advance(&mut plain, 20, &Input::default());
        let mut strong = dash_level("S...........................");
        strong.set_player_tier(Tier::Powered);
        strong.step(&X);
        advance(&mut strong, 20, &Input::default());
        let a = plain.player().pos.x - 16.0 * 0.0;
        let b = strong.player().pos.x;
        assert!(b - a > 55.0, "powered went {} farther", b - a);
    }

    #[test]
    fn powered_dash_breaks_fragile_crates_and_plain_dash_does_not() {
        let row = "S....bb.....................";
        let mut plain = dash_level(row);
        plain.step(&X);
        let ev = advance(&mut plain, 20, &Input::default());
        assert!(!ev.contains(&Event::CrateBroken));
        assert_eq!(plain.map().tile_at(5, 0), Tile::Fragile);
        assert!(
            plain.player().aabb().right() <= 5.0 * 16.0 + 0.01,
            "blocked"
        );

        let mut strong = dash_level(row);
        strong.set_player_tier(Tier::Powered);
        strong.step(&X);
        let ev = advance(&mut strong, 20, &Input::default());
        assert_eq!(count(&ev, Event::CrateBroken), 2);
        assert_eq!(strong.map().tile_at(5, 0), Tile::Empty);
        assert_eq!(strong.map().tile_at(6, 0), Tile::Empty);
        assert!(strong.player().pos.x > 7.0 * 16.0, "carried on through");
    }

    #[test]
    fn walking_into_a_fragile_crate_is_blocked_like_a_wall() {
        let mut w = dash_level("S.b.........................");
        let right = Input {
            right: true,
            ..Input::default()
        };
        advance(&mut w, 120, &right);
        assert_eq!(w.map().tile_at(2, 0), Tile::Fragile);
        assert!(w.player().aabb().right() <= 2.0 * 16.0 + 0.01);
    }

    // ---- Ground-pound

    const POUND_IN: Input = Input {
        down: true,
        jump: true,
        left: false,
        right: false,
        x: false,
    };

    /// Pound once the hero has been airborne for a while, then fall until something is hit.
    fn pound_down(w: &mut World) -> Events {
        advance(w, 12, &Input::default());
        let mut all = w.step(&POUND_IN);
        for _ in 0..60 {
            all.extend(w.step(&Input {
                down: true,
                ..Input::default()
            }));
            if all.contains(&Event::Pound) || all.contains(&Event::Stomp) {
                break;
            }
        }
        all
    }

    #[test]
    fn a_pound_smashes_the_fragile_crate_under_the_feet() {
        let mut w = world_from(&[
            "..S.....", "........", "........", "........", "..b.....", "########",
        ]);
        let ev = pound_down(&mut w);
        assert_eq!(count(&ev, Event::Pound), 1);
        assert_eq!(count(&ev, Event::CrateBroken), 1);
        assert_eq!(w.map().tile_at(2, 4), Tile::Empty);
        // Without a pound the crate stays put and the hero just lands on it.
        let mut plain = world_from(&[
            "..S.....", "........", "........", "........", "..b.....", "########",
        ]);
        let ev = advance(&mut plain, 90, &Input::default());
        assert!(!ev.contains(&Event::CrateBroken));
        assert_eq!(plain.map().tile_at(2, 4), Tile::Fragile);
    }

    #[test]
    fn a_pound_onto_a_crab_is_a_stomp_with_a_bounce() {
        let mut w = crab_world(2);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0, c.y - 100.0);
        let ev = pound_down(&mut w);
        assert_eq!(count(&ev, Event::Stomp), 1);
        assert!(w.enemies()[0].is_defeated());
        assert!(!w.player().is_pounding(), "a stomp ends the pound");
        assert!(w.player().vel.y < 0.0, "bounced");
    }

    #[test]
    fn the_shockwave_flattens_a_crab_standing_beside_the_landing_spot() {
        let mut w = crab_world(2);
        let c = w.enemies()[0].center();
        w.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0 - 24.0, c.y - 100.0);
        let ev = pound_down(&mut w);
        assert_eq!(count(&ev, Event::Pound), 1);
        assert_eq!(count(&ev, Event::Stomp), 0, "landed beside it, not on it");
        assert_eq!(count(&ev, Event::Defeat), 1, "the shockwave got it");
        assert!(!ev.contains(&Event::Hurt));
        // Too far away to feel it.
        let mut far = crab_world(2);
        let c = far.enemies()[0].center();
        far.player_mut_for_test().pos = crate::Vec2::new(c.x - 7.0 - 80.0, c.y - 100.0);
        let ev = pound_down(&mut far);
        assert_eq!(count(&ev, Event::Pound), 1);
        assert!(!far.enemies()[0].is_defeated());
    }

    // ---- Secret walls

    #[test]
    fn a_secret_wall_is_solid_to_walk_into_but_any_dash_opens_it() {
        let row = "S...s.g.....................";
        // Walking: blocked like any wall.
        let mut walker = dash_level(row);
        advance(
            &mut walker,
            120,
            &Input {
                right: true,
                ..Input::default()
            },
        );
        assert_eq!(walker.map().tile_at(4, 0), Tile::Secret);
        assert!(walker.player().aabb().right() <= 4.0 * 16.0 + 0.01);
        // A plain (unpowered) dash breaks it, unlike a fragile crate.
        let mut plain = dash_level(row);
        plain.step(&X);
        let ev = advance(&mut plain, 20, &Input::default());
        assert_eq!(count(&ev, Event::CrateBroken), 1);
        assert_eq!(plain.map().tile_at(4, 0), Tile::Empty);
        let mut fragile = dash_level("S...b.g.....................");
        fragile.step(&X);
        let ev = advance(&mut fragile, 20, &Input::default());
        assert!(
            !ev.contains(&Event::CrateBroken),
            "a plain dash leaves a fragile crate"
        );
    }

    #[test]
    fn a_ground_pound_breaks_a_secret_floor_and_drops_in_on_what_is_below() {
        let mut w = world_from(&[
            "..S.....", "........", "........", "........", "..s.....", "........", "........",
            "########",
        ]);
        let ev = pound_down(&mut w);
        assert_eq!(count(&ev, Event::Pound), 1);
        assert_eq!(w.map().tile_at(2, 4), Tile::Empty);
        advance(&mut w, 60, &Input::default());
        assert!(
            w.player().pos.y > 5.0 * 16.0,
            "fell through to the nook below"
        );
    }

    #[test]
    fn a_find_walled_in_by_a_secret_wall_can_be_collected_after_breaking_in() {
        let mut w = dash_level("S...s.g.....................");
        w.step(&X);
        advance(&mut w, 25, &Input::default());
        advance(
            &mut w,
            60,
            &Input {
                right: true,
                ..Input::default()
            },
        );
        assert_eq!(w.finds(), (0b1, 1));
    }

    // ---- Lock gates and tides

    fn lock_world() -> World {
        let rows = [
            "#S.........#",
            "#<%%%%%%%%>#",
            "#%%%%%%%%%%#",
            "#%%%%%%%%%%#",
            "#%%%%%%%%%%#",
            "############",
        ];
        World::new(Tilemap::parse(&rows.join("\n")).unwrap(), Hero::Bear)
    }

    #[test]
    fn a_tide_drains_to_a_dry_floor_and_comes_back() {
        let mut w = lock_world();
        assert!(w.map().is_water(5, 1) && w.map().is_water(5, 4));
        let mut dry = false;
        for _ in 0..crate::lockworks::TIDE_CYCLE {
            w.step(&Input::default());
            dry |= !w.map().is_water(5, 1) && !w.map().is_water(5, 4);
        }
        assert!(dry, "fully drained at some point in the cycle");
        // And it is back to full a whole cycle later, whatever the hero did.
        w.step(&Input::default());
        assert!(w.map().is_water(5, 1) && w.map().is_water(5, 4));
    }

    #[test]
    fn a_gate_is_solid_when_shut_and_passable_when_open_and_never_shuts_on_you() {
        let rows = ["#.........#", "#S..|.....#", "###########"];
        let mut w = World::new(Tilemap::parse(&rows.join("\n")).unwrap(), Hero::Bear);
        // Column 4 is in bank 1 (4 / 3 = 1): shut for the first half of the cycle.
        assert_eq!(w.map().tile_at(4, 1), Tile::Gate);
        assert!(w.map().is_solid(4, 1));
        let right = Input {
            right: true,
            ..Input::default()
        };
        // Walking at it, you stop at the shut gate.
        for _ in 0..120 {
            w.step(&right);
        }
        assert!(w.player().pos.x < 4.0 * 16.0, "held back by the gate");
        // When it opens, you can walk through, and standing in it keeps it from shutting.
        for _ in 0..(crate::lockworks::GATE_CYCLE / 2) {
            w.step(&right);
        }
        assert!(w.player().pos.x > 5.0 * 16.0, "through once it opened");
        // Put the hero inside the gate tile and run past its shutting time: it waits.
        w.player.pos = Vec2::new(4.0 * 16.0 + 2.0, 16.0);
        w.player.vel = Vec2::default();
        for _ in 0..crate::lockworks::GATE_CYCLE {
            w.step(&Input::default());
            let inside = w
                .player()
                .aabb()
                .overlaps(&crate::collide::Aabb::new(64.0, 16.0, 16.0, 16.0));
            if inside {
                assert_ne!(w.map().tile_at(4, 1), Tile::Gate, "never shuts on the hero");
            }
        }
    }

    // ---- Wave finale

    /// A short level: the player, a door, then a plaza with the `H` marker.
    fn plaza() -> World {
        let mut row = String::from("S...G");
        row.push_str(&".".repeat(26));
        row.replace_range(8..9, "H");
        let floor = "#".repeat(row.len());
        World::new(
            Tilemap::parse(&format!("{row}\n{floor}")).unwrap(),
            Hero::Bear,
        )
    }

    /// Walk right until the door has closed behind the player.
    fn enter_plaza(w: &mut World) {
        step_until(w, &RIGHT, Event::DoorClosed, 300);
    }

    fn step_n(w: &mut World, n: usize) -> Events {
        let mut all = Events::new();
        for _ in 0..n {
            all.extend(w.step(&Input::default()));
        }
        all
    }

    fn clear_the_arena(w: &mut World) {
        for e in &mut w.enemies {
            e.state = EnemyState::Shuffle(300);
        }
    }

    #[test]
    fn a_wave_finale_starts_when_the_door_closes_and_spawns_into_the_arena() {
        let mut w = plaza();
        assert_eq!(w.wave(), None, "nothing before the door");
        enter_plaza(&mut w);
        assert_eq!(w.wave(), Some((1, 5)));
        assert!(w.enemies().is_empty(), "the intro is a breather");
        let ev = step_n(&mut w, usize::from(crate::waves::INTRO) + 5);
        assert!(ev.contains(&Event::WaveStart(1)));
        assert!(!w.enemies().is_empty(), "the first Sleepies are in");
        let door_x = 4.0 * 16.0;
        assert!(
            w.enemies().iter().all(|e| e.pos.x > door_x),
            "inside the arena"
        );
        assert!(!w.is_won());
    }

    #[test]
    fn clearing_every_wave_wins_the_level_with_a_refill_on_the_way() {
        let mut w = plaza();
        enter_plaza(&mut w);
        let mut starts = 0;
        let mut clears = 0;
        let mut milk = false;
        for _ in 0..6000 {
            if w.is_won() {
                break;
            }
            clear_the_arena(&mut w);
            for e in w.step(&Input::default()) {
                match e {
                    Event::WaveStart(_) => starts += 1,
                    Event::WaveClear(_) => clears += 1,
                    _ => {}
                }
            }
            milk |= w.items().iter().any(|i| i.kind == ItemKind::Milk);
        }
        assert!(w.is_won(), "the last clear wins");
        assert_eq!((starts, clears), (5, 5));
        assert!(milk, "a Milk Bottle dropped after the third wave");
    }

    #[test]
    fn dying_in_the_plaza_restarts_the_fight_from_wave_one() {
        let mut w = plaza();
        enter_plaza(&mut w);
        step_n(&mut w, usize::from(crate::waves::INTRO) + 10);
        for _ in 0..400 {
            clear_the_arena(&mut w);
            w.step(&Input::default());
        }
        assert!(
            w.wave().is_some_and(|(n, _)| n >= 2),
            "into the second wave"
        );
        w.hurt_player(); // Small: dies
        step_until(&mut w, &Input::default(), Event::Respawn, 300);
        assert_eq!(w.wave(), Some((1, 5)), "back to the first wave");
        assert!(
            w.enemies().is_empty(),
            "the Sleepies are gone until it starts again"
        );
        let ev = step_n(&mut w, usize::from(crate::waves::INTRO) + 5);
        assert!(ev.contains(&Event::WaveStart(1)));
    }

    // ---- Run stats for badges

    #[test]
    fn hits_and_deaths_are_counted_before_the_boss_door_and_inside_the_arena() {
        let mut w = arena();
        start_fight(&mut w); // through the door: inside the arena from here
        let before = w.stats();
        assert_eq!((before.hits_before_boss, before.hits_in_boss), (0, 0));
        let mut level = world_from(&["S.......", "########"]);
        level.set_player_tier(Tier::Big);
        level.hurt_player();
        assert_eq!(
            (level.stats().hits_before_boss, level.stats().hits_in_boss),
            (1, 0),
            "no door crossed yet: before the boss"
        );
        // A hit while invulnerable does not count again.
        level.hurt_player();
        assert_eq!(level.stats().hits_before_boss, 1);
        w.hurt_player();
        w.hurt_player();
        let after = w.stats();
        assert_eq!(after.hits_in_boss, 1, "{after:?}");
        assert_eq!(after.deaths_in_boss, 1, "a Small hero's hit is a death");
        assert_eq!(after.hits_before_boss, 0);
        // Deaths: a pit before the door counts before.
        let mut pit = settled(pit_world());
        step_until(&mut pit, &RIGHT, Event::Died, 200);
        assert_eq!(pit.stats().deaths_before_boss, 1);
        assert_eq!(pit.stats().deaths_in_boss, 0);
    }

    // ---- Golden finds

    #[test]
    fn golden_beans_are_finds_with_a_bit_each_in_map_order_and_pay_beans() {
        // Two finds on the way; the hero walks right through both.
        let mut w = settled(world_from(&["Sg..g...", "########"]));
        assert_eq!(w.finds(), (0, 2));
        let ev = advance(
            &mut w,
            90,
            &Input {
                right: true,
                ..Input::default()
            },
        );
        assert_eq!(count(&ev, Event::Find), 2);
        assert_eq!(w.finds(), (0b11, 2));
        assert_eq!(w.stats().finds, 0b11);
        assert_eq!(w.stats().finds_total, 2);
        assert_eq!(w.beans(), 2 * GOLDEN_BEANS);
        assert!(w.items().is_empty());
        // Picking up only the second sets only the second bit.
        let mut w = settled(world_from(&["S..g....", "########"]));
        advance(
            &mut w,
            90,
            &Input {
                right: true,
                ..Input::default()
            },
        );
        assert_eq!(w.finds(), (0b1, 1));
        let mut w = settled(world_from(&["Sg......", "###~~~##"]));
        w.player_mut_for_test().pos.x = 3.0 * 16.0;
        assert_eq!(w.finds().0, 0, "not collected until touched");
    }

    #[test]
    fn a_find_stays_found_through_a_death() {
        let mut w = settled(world_from(&["Sg.~~...", "###~~###"]));
        advance(
            &mut w,
            30,
            &Input {
                right: true,
                ..Input::default()
            },
        );
        assert_eq!(w.finds().0, 0b1);
        step_until(
            &mut w,
            &Input {
                right: true,
                ..Input::default()
            },
            Event::Died,
            300,
        );
        step_until(&mut w, &Input::default(), Event::Respawn, 300);
        assert_eq!(w.finds().0, 0b1, "dying does not undo a find");
    }

    // ---- Umbrella

    /// Run right and leap from near the first edge over an eight-tile pit, holding Space
    /// throughout. Returns whether the hero died and how far right they got.
    fn leap_the_wide_pit(umbrella: bool) -> (bool, f32) {
        let mut w = world_from(&["S...........", "##~~~~~~~~##", "##~~~~~~~~##"]);
        w = settled(w);
        if umbrella {
            w.player_mut_for_test().give_umbrella();
        }
        let mut died = false;
        for _ in 0..400 {
            let jump = w.player().pos.x >= 24.0;
            let ev = w.step(&Input {
                right: true,
                jump,
                ..Input::default()
            });
            if ev.contains(&Event::Died) {
                died = true;
                break;
            }
            if w.player().pos.x > 11.0 * 16.0 {
                break;
            }
        }
        (died, w.player().pos.x)
    }

    #[test]
    fn a_gap_too_wide_to_jump_can_be_glided_but_only_with_the_umbrella() {
        let (died, x) = leap_the_wide_pit(false);
        assert!(died, "without it the hero drops into the pit at x {x}");
        let (died, x) = leap_the_wide_pit(true);
        assert!(!died, "with it the hero floats across");
        assert!(x > 10.0 * 16.0, "and lands on the far ledge: {x}");
    }

    #[test]
    fn an_umbrella_crate_or_pickup_gives_the_umbrella_and_a_second_is_beans() {
        let mut w = settled(world_from(&["SU.U....", "########"]));
        let ev = advance(
            &mut w,
            60,
            &Input {
                right: true,
                ..Input::default()
            },
        );
        assert!(w.player().has_umbrella());
        assert_eq!(
            count(&ev, Event::PowerUp(ItemKind::Umbrella)),
            2,
            "both were picked up"
        );
        assert_eq!(w.beans(), BONUS_BEANS, "the second was only worth beans");
        // A `u` crate releases one when bumped.
        let w = world_from(&["...", ".u.", "S.."]);
        assert_eq!(w.crates()[0].content, ItemKind::Umbrella);
    }

    // ---- Run stats

    #[test]
    fn stats_count_bonks_deaths_beans_and_stop_the_clock_at_the_win() {
        let mut w = arena();
        assert_eq!(w.stats().deaths, 0);
        assert_eq!(w.stats().bonks, 0);
        start_fight(&mut w);
        let before = w.stats().frames;
        assert!(before > 0 && before == w.tick());
        // A death counts once.
        w.hurt_player();
        w.hurt_player();
        step_until(&mut w, &Input::default(), Event::Respawn, 200);
        assert_eq!(w.stats().deaths, 1);
        // Win it.
        start_fight_again(&mut w);
        for _ in 0..3 {
            w.boss_mut_for_test().state = crate::BossState::Recover(100);
            land_on_boss(&mut w);
        }
        for _ in 0..crate::boss::DEFEAT + 5 {
            w.step(&Input::default());
        }
        assert!(w.is_won());
        let at_win = w.stats().frames;
        for _ in 0..100 {
            w.step(&Input::default());
        }
        assert_eq!(
            w.stats().frames,
            at_win,
            "the clock stopped when it was won"
        );
        assert!(w.stats().frames < w.tick());
    }

    /// After a respawn the door is already shut: just wait out the roar.
    fn start_fight_again(w: &mut World) {
        for _ in 0..crate::boss::INTRO {
            w.step(&Input::default());
        }
    }

    #[test]
    fn bonks_are_counted() {
        let mut top: Vec<char> = ".".repeat(30).chars().collect();
        top[2] = 'S';
        top[6] = 'J';
        let top: String = top.into_iter().collect();
        let mut w = settled(World::new(
            Tilemap::parse(&format!("{top}\n{}", "#".repeat(30))).unwrap(),
            Hero::Murpin,
        ));
        w.enemies_mut_for_test()[0].state = crate::EnemyState::Nod(10_000);
        w.step(&X);
        assert_eq!(w.stats().bonks, 1);
    }

    // ---- The boss

    /// A short arena: Murpin at col 2, the door at col 6, the boss at col 24,
    /// a Durpin drop point at col 14, 30 columns wide.
    fn arena() -> World {
        let top = format!(
            "..S...G{}d{}K{}",
            ".".repeat(7),
            ".".repeat(9),
            ".".repeat(5)
        );
        let rows: Vec<String> = (0..9)
            .map(|_| ".".repeat(30))
            .chain([top, "#".repeat(30), "#".repeat(30)])
            .collect();
        settled(World::new(
            Tilemap::parse(&rows.join("\n")).unwrap(),
            Hero::Murpin,
        ))
    }

    /// Cross the door so the fight begins, then wait out the intro.
    fn start_fight(w: &mut World) {
        *w.player_mut_for_test() = Player::at_tile(8, 9);
        step_until(w, &Input::default(), Event::DoorClosed, 10);
        for _ in 0..crate::boss::INTRO {
            w.step(&Input::default());
        }
    }

    /// Drop the player onto the boss's head from just above, falling.
    fn land_on_boss(w: &mut World) -> Events {
        let head = w.boss().unwrap().aabb();
        let p = w.player_mut_for_test();
        p.pos = Vec2::new(head.x + 16.0, head.y - 14.0);
        p.vel = Vec2::new(0.0, 120.0);
        w.step(&Input::default())
    }

    #[test]
    fn the_boss_sleeps_until_the_door_closes() {
        let mut w = arena();
        assert_eq!(w.boss().unwrap().state, crate::BossState::Dormant);
        for _ in 0..60 {
            w.step(&Input::default());
        }
        assert_eq!(w.boss().unwrap().state, crate::BossState::Dormant);
        *w.player_mut_for_test() = Player::at_tile(8, 9);
        let ev = step_until(&mut w, &Input::default(), Event::DoorClosed, 10);
        let _ = ev;
        assert!(matches!(
            w.boss().unwrap().state,
            crate::BossState::Intro(_)
        ));
    }

    #[test]
    fn a_head_stomp_in_the_slump_hurts_it_and_bounces_you() {
        let mut w = arena();
        start_fight(&mut w);
        w.boss_mut_for_test().state = crate::BossState::Recover(100);
        let ev = land_on_boss(&mut w);
        assert!(ev.contains(&Event::BossHit) && ev.contains(&Event::Stomp));
        assert_eq!(w.boss().unwrap().hits, 1);
        assert!(matches!(w.boss().unwrap().state, crate::BossState::Hurt(_)));
        assert!(w.player().vel.y < 0.0, "bounced upward");
        assert!(!ev.contains(&Event::Hurt));
    }

    #[test]
    fn a_stomp_outside_the_slump_bounces_without_damage() {
        for state in [
            crate::BossState::Idle(30),
            crate::BossState::Windup(30),
            crate::BossState::Hurt(30),
            crate::BossState::Intro(30),
        ] {
            let mut w = arena();
            start_fight(&mut w);
            w.boss_mut_for_test().state = state;
            let ev = land_on_boss(&mut w);
            assert!(!ev.contains(&Event::BossHit), "{state:?}");
            assert!(!ev.contains(&Event::Hurt), "{state:?}");
            assert_eq!(w.boss().unwrap().hits, 0, "{state:?}");
            assert!(w.player().vel.y < 0.0, "bounced off in {state:?}");
        }
    }

    #[test]
    fn touching_it_from_the_side_hurts_you() {
        let mut w = arena();
        start_fight(&mut w);
        w.boss_mut_for_test().state = crate::BossState::Idle(100);
        let edge = w.boss().unwrap().aabb().x;
        *w.player_mut_for_test() = Player::at_tile(((edge - 20.0) / 16.0) as i32, 9);
        let mut hurt = false;
        for _ in 0..60 {
            hurt |= w.step(&RIGHT).contains(&Event::Hurt);
        }
        assert!(hurt || w.is_dead(), "walking into it hurts");
    }

    #[test]
    fn x_and_binkies_never_hurt_the_boss() {
        let mut w = arena();
        start_fight(&mut w);
        w.boss_mut_for_test().state = crate::BossState::Recover(100);
        // A powered zap straight at its slumped head.
        w.set_player_tier(Tier::Powered);
        let edge = w.boss().unwrap().aabb().x;
        *w.player_mut_for_test() = Player::at_tile(((edge - 60.0) / 16.0) as i32, 9);
        w.step(&Input::default());
        w.set_player_tier(Tier::Powered);
        w.step(&X);
        assert_eq!(w.boss().unwrap().hits, 0, "the zap passed over it");
        // Spawn's thrown binky too.
        let mut s = arena();
        s.hero = Hero::Spawn;
        start_fight(&mut s);
        s.boss_mut_for_test().state = crate::BossState::Recover(100);
        let edge = s.boss().unwrap().aabb().x;
        *s.player_mut_for_test() = Player::at_tile(((edge - 60.0) / 16.0) as i32, 9);
        s.step(&X);
        for _ in 0..100 {
            s.step(&Input::default());
        }
        assert_eq!(s.boss().unwrap().hits, 0);
    }

    #[test]
    fn a_starred_player_is_not_hurt_but_does_not_hurt_it_either() {
        let mut w = arena();
        start_fight(&mut w);
        w.boss_mut_for_test().state = crate::BossState::Idle(100);
        w.player_mut_for_test().start_binky(600);
        let edge = w.boss().unwrap().aabb().x;
        *w.player_mut_for_test() = Player::at_tile(((edge - 20.0) / 16.0) as i32, 9);
        w.player_mut_for_test().start_binky(600);
        for _ in 0..60 {
            let ev = w.step(&RIGHT);
            assert!(!ev.contains(&Event::Hurt));
        }
        assert_eq!(w.boss().unwrap().hits, 0);
    }

    #[test]
    fn three_stomps_win_with_a_bean_shower_then_the_win_event() {
        let mut w = arena();
        start_fight(&mut w);
        let before = w
            .items()
            .iter()
            .filter(|i| i.kind == ItemKind::Bean)
            .count();
        for hit in 1..=3 {
            w.boss_mut_for_test().state = crate::BossState::Recover(100);
            let ev = land_on_boss(&mut w);
            assert!(ev.contains(&Event::BossHit), "hit {hit}");
            assert_eq!(ev.contains(&Event::BossDefeated), hit == 3);
            if hit < 3 {
                w.boss_mut_for_test().state = crate::BossState::Idle(30);
            }
        }
        let beans = w
            .items()
            .iter()
            .filter(|i| i.kind == ItemKind::Bean)
            .count();
        assert_eq!(beans - before, 30, "a shower of 30");
        assert!(!w.is_won(), "not yet: it is still floating away");
        let mut won = 0;
        for _ in 0..crate::boss::DEFEAT + 5 {
            won += count(&w.step(&Input::default()), Event::Won);
        }
        assert_eq!(won, 1);
        assert!(w.is_won());
    }

    #[test]
    fn phase_two_drops_a_durpin_at_the_marked_spot() {
        let mut w = arena();
        start_fight(&mut w);
        w.boss_mut_for_test().state = crate::BossState::Recover(100);
        land_on_boss(&mut w);
        let mut phase = None;
        for _ in 0..crate::boss::HURT + 2 {
            for e in w.step(&Input::default()) {
                if let Event::BossPhase(p) = e {
                    phase = Some(p);
                }
            }
        }
        assert_eq!(phase, Some(2));
        let durpin = w
            .items()
            .iter()
            .find(|i| i.kind == ItemKind::Durpin)
            .expect("a Durpin fell");
        assert!(
            (durpin.pos.x - (14.0 * 16.0 + 2.0)).abs() < 8.0,
            "at col 14"
        );
    }

    #[test]
    fn dying_in_the_arena_restarts_the_fight_from_the_door() {
        let mut w = arena();
        start_fight(&mut w);
        w.boss_mut_for_test().state = crate::BossState::Recover(100);
        land_on_boss(&mut w);
        assert_eq!(w.boss().unwrap().hits, 1);
        w.hurt_player();
        w.hurt_player();
        step_until(&mut w, &Input::default(), Event::Respawn, 200);
        let boss = w.boss().unwrap();
        assert_eq!(boss.hits, 0, "full health again");
        assert!(
            matches!(boss.state, crate::BossState::Intro(_)),
            "roaring again"
        );
        assert_eq!(w.checkpoint(), (6, 9), "at the door");
        assert!(w.door().unwrap().crossed);
    }

    #[test]
    fn its_burp_reaches_the_world_as_projectiles_and_an_event() {
        let mut w = arena();
        start_fight(&mut w);
        let mut burped = false;
        for _ in 0..(crate::boss::IDLE + crate::boss::WINDUP + 2) {
            let ev = w.step(&Input::default());
            burped |= ev.iter().any(|e| matches!(e, Event::Burp(_)));
        }
        assert!(burped);
        assert!(
            w.projectiles()
                .iter()
                .filter(|p| p.kind == crate::ProjKind::Ink)
                .count()
                >= 1
        );
    }

    #[test]
    fn debug_warp_moves_the_player_and_keeps_the_tier_and_umbrella() {
        let mut u = world();
        u.debug_give_umbrella();
        u.debug_warp(3, 2);
        assert!(u.player().has_umbrella());
        let mut w = checkpoint_level();
        w.set_player_tier(Tier::Powered);
        w.debug_warp(15, 0);
        for _ in 0..5 {
            w.step(&Input::default());
        }
        assert_eq!((w.player().pos.x / 16.0).floor() as i32, 15);
        assert_eq!(w.player().tier, Tier::Powered);
        assert_eq!(w.checkpoint(), (0, 0), "the respawn point is untouched");
    }

    #[test]
    fn the_camera_locks_to_the_arena_once_the_door_closes() {
        let mut w = checkpoint_level();
        *w.player_mut_for_test() = Player::at_tile(18, 0);
        for _ in 0..200 {
            w.step(&RIGHT);
        }
        assert!(w.door().unwrap().crossed);
        // Walk back as far as the shut door allows: the view stays in the arena.
        for _ in 0..200 {
            w.step(&Input {
                left: true,
                ..Input::default()
            });
        }
        assert!(
            w.camera().x >= 20.0 * 16.0 - 0.01,
            "camera {}",
            w.camera().x
        );
    }

    // ---- Checkpoints

    /// Flags at cols 6 and 12, water at cols 8-9 to die in, boss door at col 20.
    fn checkpoint_level() -> World {
        let top = "S.....F.....F.......G....";
        let floor = format!("{}~~{}", "#".repeat(8), "#".repeat(15));
        settled(World::new(
            Tilemap::parse(&format!("{top}\n{floor}\n{floor}")).unwrap(),
            Hero::Murpin,
        ))
    }

    fn walk_until_checkpoint(w: &mut World) {
        for _ in 0..400 {
            if w.step(&RIGHT).contains(&Event::Checkpoint) {
                return;
            }
        }
        panic!("never reached a flag");
    }

    #[test]
    fn touching_a_flag_stores_the_respawn_point_once() {
        let mut w = checkpoint_level();
        assert_eq!(w.checkpoint(), (0, 0), "starts at the spawn");
        assert!(!w.flags()[0].reached);
        let mut events = 0;
        for _ in 0..80 {
            events += count(&w.step(&RIGHT), Event::Checkpoint);
        }
        assert_eq!(events, 1, "one event for the first flag only");
        assert_eq!(w.checkpoint(), (6, 0));
        assert!(w.flags()[0].reached && !w.flags()[1].reached);
    }

    #[test]
    fn dying_after_a_flag_respawns_there_as_small() {
        let mut w = checkpoint_level();
        walk_until_checkpoint(&mut w);
        w.set_player_tier(Tier::Powered);
        step_until(&mut w, &RIGHT, Event::Died, 200); // into the water at col 8
        step_until(&mut w, &RIGHT, Event::Respawn, 200);
        assert_eq!(w.player().tier, Tier::Small, "always Small");
        let (col, _) = w.checkpoint();
        assert_eq!(col, 6);
        assert!((w.player().pos.x / 16.0).floor() as i32 == 6);
        assert!(w.flags()[0].reached, "the flag stays reached");
    }

    #[test]
    fn the_furthest_checkpoint_wins_and_never_steps_backwards() {
        let mut w = checkpoint_level();
        w.reach_checkpoint(12, 0);
        assert!(
            !w.reach_checkpoint(6, 0),
            "an earlier flag cannot undo a later one"
        );
        assert_eq!(w.checkpoint(), (12, 0));
        assert!(w.reach_checkpoint(20, 0));
        assert_eq!(w.checkpoint(), (20, 0));
        assert!(
            w.reach_checkpoint(20, 0),
            "the same point again is harmless"
        );
    }

    #[test]
    fn a_flag_is_touched_by_overlap_not_by_flying_far_above_it() {
        let mut w = checkpoint_level();
        w.player_mut_for_test().pos = crate::Vec2::new(6.0 * 16.0 + 1.0, -80.0);
        w.player_mut_for_test().vel = crate::Vec2::default();
        let ev = w.step(&Input::default());
        assert!(!ev.contains(&Event::Checkpoint), "way above the pole");
        assert!(!w.flags()[0].reached);
    }

    #[test]
    fn crossing_the_boss_door_sets_the_checkpoint_and_shuts_it_behind_you() {
        let mut w = checkpoint_level();
        // Skip ahead: stand just before the door on solid ground.
        *w.player_mut_for_test() = Player::at_tile(18, 0);
        let mut closed = 0;
        for _ in 0..60 {
            closed += count(&w.step(&RIGHT), Event::DoorClosed);
        }
        assert_eq!(closed, 1, "closes exactly once");
        assert!(w.door().unwrap().crossed);
        assert_eq!(w.checkpoint(), (20, 0));
        assert_eq!(w.map().tile_at(19, 0), Tile::Solid, "wall behind the door");
        // The way back is shut: walking left stops at the wall.
        for _ in 0..120 {
            w.step(&Input {
                left: true,
                ..Input::default()
            });
        }
        assert!(w.player().pos.x >= 20.0 * 16.0 - 1.0, "cannot go back");
    }

    #[test]
    fn dying_in_the_arena_respawns_at_the_door_not_the_level_start() {
        let mut w = checkpoint_level();
        walk_until_checkpoint(&mut w); // flag at col 6
        *w.player_mut_for_test() = Player::at_tile(18, 0);
        for _ in 0..40 {
            w.step(&RIGHT);
        }
        assert!(w.door().unwrap().crossed);
        w.hurt_player();
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert_eq!(w.checkpoint(), (20, 0));
        assert!(
            (w.player().pos.x / 16.0).floor() as i32 == 20,
            "back at the door"
        );
        assert!(w.door().unwrap().crossed, "the door stays shut");
        assert_eq!(w.player().tier, Tier::Small);
    }

    // ---- Respawn resets enemies

    #[test]
    fn dying_brings_back_the_enemies_you_beat() {
        let mut w = zap_level(Hero::Murpin, &[6]);
        w.step(&X);
        assert!(w.enemies()[0].is_defeated());
        w.hurt_player();
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert!(!w.enemies()[0].is_defeated(), "back, fresh");
        assert_eq!(w.enemies().len(), 1);
    }

    // ---- Fish over water

    /// A 7-tile gap of water with a fishmonger just across it; the player
    /// stands at the near edge.
    fn fish_gap() -> World {
        let top = format!("{}{}M{}", "S........", ".......", ".........");
        let floor = format!("{}{}{}", "#".repeat(9), "~".repeat(7), "#".repeat(10));
        settled(World::new(
            Tilemap::parse(&format!("{top}\n{floor}\n{floor}")).unwrap(),
            Hero::Murpin,
        ))
    }

    #[test]
    fn a_fish_over_a_gap_lands_halfway_and_floats_on_the_water() {
        let mut w = fish_gap();
        // Stand at the near edge (col 8) so the monger (col 16) sees us.
        *w.player_mut_for_test() = Player::at_tile(8, 0);
        let mut flop = None;
        for _ in 0..400 {
            w.step(&Input::default());
            flop = w
                .projectiles()
                .iter()
                .find(|p| p.kind == crate::ProjKind::FishFlop)
                .cloned();
            if flop.is_some() {
                break;
            }
        }
        let flop = flop.expect("the fish flopped somewhere");
        let x = flop.aabb().x + flop.aabb().w / 2.0;
        assert!(
            (9.0 * 16.0..16.0 * 16.0).contains(&x),
            "over the water, not on a ledge: x = {x}"
        );
        let top = flop.aabb().y;
        assert!(
            (top - (16.0 - 6.0)).abs() < 0.5,
            "its top is level with the water surface (y 16) minus its thickness; got {top}"
        );
    }

    #[test]
    fn standing_on_a_floating_fish_does_not_drown_you() {
        let mut w = fish_gap();
        *w.player_mut_for_test() = Player::at_tile(8, 0);
        // Wait for a flop, then drop the player onto it.
        for _ in 0..400 {
            w.step(&Input::default());
            if w.projectiles()
                .iter()
                .any(|p| p.kind == crate::ProjKind::FishFlop)
            {
                break;
            }
        }
        let flop = w
            .projectiles()
            .iter()
            .find(|p| p.kind == crate::ProjKind::FishFlop)
            .cloned()
            .unwrap();
        let b = flop.aabb();
        let p = w.player_mut_for_test();
        p.pos = crate::Vec2::new(b.x + 1.0, b.y - 20.0);
        p.vel = crate::Vec2::default();
        for _ in 0..30 {
            w.step(&Input::default());
        }
        assert!(!w.is_dead());
        assert!(w.player().on_ground, "standing on the fish");
    }

    #[test]
    fn a_latte_over_water_just_sinks() {
        let mut p = crate::Projectile::new(
            crate::ProjKind::Latte,
            crate::Vec2::new(8.0, 4.0),
            crate::Vec2::default(),
        );
        let map = Tilemap::parse("S...\n~~~~\n~~~~").unwrap();
        for _ in 0..200 {
            assert!(p.step(&map).is_none(), "no puddle on water");
        }
    }

    // ---- Level reachability

    /// The opening crates of the greybox level (the first 20 columns) are met
    /// from the ground, so a full jump must get onto them: their top (where the
    /// item pops out) has to be less than the jump height above the floor, with
    /// a few pixels to spare. Later crates sit on ledges and are reached by
    /// stepping onto those.
    #[test]
    fn greybox_crates_can_be_climbed_with_a_full_jump() {
        let src = include_str!("../../../assets/levels/greybox.txt");
        let map = Tilemap::parse(src).unwrap();
        let reach = Tuning::default().jump_height;
        let mut checked = 0;
        for s in map.spawns() {
            if !matches!(
                s.kind,
                SpawnKind::CrateDurpin
                    | SpawnKind::CrateMilk
                    | SpawnKind::CrateBinky
                    | SpawnKind::CrateUmbrella
            ) || s.col >= 20
            {
                continue;
            }
            let mut r = s.row + 1;
            while !map.is_solid(s.col, r) {
                r += 1;
            }
            let rise = (r - s.row) as f32 * TILE as f32;
            assert!(
                rise <= reach - 4.0,
                "crate at col {} is {rise} px above the floor; a jump reaches {reach}",
                s.col
            );
            checked += 1;
        }
        assert!(checked >= 3);
    }

    // ---- Placed coffee beans

    fn bean_row(row: &str) -> World {
        let row = format!("{row:.<30}");
        settled(World::new(
            Tilemap::parse(&format!("{row}\n{}", "#".repeat(30))).unwrap(),
            Hero::Murpin,
        ))
    }

    #[test]
    fn beans_in_the_level_legend_become_collectible_items() {
        let w = bean_row("S.***");
        let beans = w
            .items()
            .iter()
            .filter(|i| i.kind == ItemKind::Bean)
            .count();
        assert_eq!(beans, 3);
        assert_eq!(w.beans(), 0);
    }

    #[test]
    fn walking_through_beans_collects_each_once_with_an_event() {
        let mut w = bean_row("S.***");
        let right = Input {
            right: true,
            ..Input::default()
        };
        let mut got = 0;
        for _ in 0..120 {
            got += count(&w.step(&right), Event::Bean);
        }
        assert_eq!(got, 3);
        assert_eq!(w.beans(), 3);
        assert!(w.items().iter().all(|i| i.kind != ItemKind::Bean));
    }

    #[test]
    fn beans_stay_collected_across_a_respawn() {
        let mut w = bean_row("S.*...........");
        let right = Input {
            right: true,
            ..Input::default()
        };
        for _ in 0..40 {
            w.step(&right);
        }
        assert_eq!(w.beans(), 1);
        w.hurt_player();
        step_until(&mut w, &Input::default(), Event::Respawn, 100);
        assert_eq!(w.beans(), 1, "score is kept");
        assert!(w.items().iter().all(|i| i.kind != ItemKind::Bean));
    }

    #[test]
    fn dt_is_one_sixtieth() {
        assert!((crate::DT * 60.0 - 1.0).abs() < 1e-6);
    }

    // ---- moving platforms

    /// A floor, a pit with a barge across it, a floor again.
    fn barge_world() -> World {
        let level = "................\nS...............\n###[.......]####\n................\n~~~~~~~~~~~~~~~~\n";
        World::new(Tilemap::parse(level).unwrap(), Hero::Bear)
    }

    /// Put the player standing on the barge's middle.
    fn on_the_barge(w: &mut World) {
        let b = w.movers()[0].aabb(w.tick());
        w.player.pos = Vec2::new(
            b.x + b.w / 2.0 - w.player.size.x / 2.0,
            b.y - w.player.size.y,
        );
        w.player.on_ground = true;
        w.player.vel = Vec2::new(0.0, 0.0);
    }

    #[test]
    fn a_track_in_the_map_becomes_a_mover() {
        let w = barge_world();
        assert_eq!(w.movers().len(), 1);
        assert_eq!(w.map().tracks(), &[((3, 2), (11, 2))]);
    }

    #[test]
    fn a_barge_carries_the_player_across_the_water() {
        let mut w = barge_world();
        on_the_barge(&mut w);
        let start = w.movers()[0].aabb(w.tick());
        let x0 = w.player.pos.x - start.x;
        let mut travelled: f32 = 0.0;
        for _ in 0..600 {
            let before = w.player.pos.x;
            w.step(&Input::default());
            travelled = travelled.max((w.player.pos.x - before).abs());
            assert!(!w.is_dead(), "fell in at tick {}", w.tick());
            let b = w.movers()[0].aabb(w.tick());
            assert!(w.player.on_ground, "tick {}", w.tick());
            assert!(
                (w.player.pos.x - b.x - x0).abs() < 0.6,
                "slid off at tick {}: {} vs {}",
                w.tick(),
                w.player.pos.x - b.x,
                x0
            );
            assert!((w.player.aabb().bottom() - b.y).abs() < 0.6);
        }
        assert!(travelled > 0.1, "the barge actually moved them");
    }

    #[test]
    fn you_can_jump_from_a_barge_and_land_back_on_it() {
        let mut w = barge_world();
        on_the_barge(&mut w);
        w.step(&Input::default());
        let jump = Input {
            jump: true,
            ..Input::default()
        };
        w.step(&jump);
        assert!(w.player.vel.y < 0.0, "left the deck");
        for _ in 0..90 {
            w.step(&Input::default());
        }
        assert!(!w.is_dead());
        assert!(w.player.on_ground, "came back down onto it");
    }

    #[test]
    fn you_can_jump_up_through_a_barge_from_below() {
        let mut w = barge_world();
        let b = w.movers()[0].aabb(w.tick());
        // Just under the deck, rising.
        w.player.pos = Vec2::new(b.x + b.w / 2.0 - 7.0, b.y + b.h + 2.0 - w.player.size.y);
        w.player.vel = Vec2::new(0.0, -200.0);
        w.player.on_ground = false;
        for _ in 0..6 {
            w.step(&Input::default());
        }
        assert!(
            w.player.pos.y + w.player.size.y < b.y + 2.0,
            "passed up through"
        );
    }

    #[test]
    fn a_wall_stops_a_rider_instead_of_squashing_them() {
        let level = ".........#\nS........#\n.[......]#\n..........\n";
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        on_the_barge(&mut w);
        for _ in 0..400 {
            w.step(&Input::default());
            assert!(
                !crate::collide::overlaps_solid(&w.map, w.player.aabb()),
                "squashed into the wall at tick {}",
                w.tick()
            );
        }
    }

    #[test]
    fn worlds_with_movers_stay_deterministic() {
        let (mut a, mut b) = (barge_world(), barge_world());
        for t in 0..500u32 {
            let i = Input {
                right: t % 70 < 40,
                jump: t % 90 == 0,
                ..Input::default()
            };
            a.step(&i);
            b.step(&i);
        }
        assert_eq!(a, b);
    }

    #[test]
    fn a_seagull_dives_at_a_player_standing_under_it_and_a_small_hero_dies() {
        let level = "...Y....\n........\n........\n.S......\n########\n";
        let mut w = World::new(Tilemap::parse(level).unwrap(), Hero::Bear);
        assert_eq!(w.enemies().len(), 1);
        let idle = Input::default();
        let mut told = false;
        let mut died = false;
        for _ in 0..400 {
            let ev = w.step(&idle);
            told |= ev.contains(&Event::Tell(Source::Enemy(crate::EnemyKind::Seagull)));
            if ev.contains(&Event::Died) {
                died = true;
                break;
            }
        }
        assert!(told, "it screeched first");
        assert!(died, "then it hit the player");
    }
}
