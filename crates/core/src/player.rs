//! Player movement: the "modern-tight Mario" feel from the GDD (section 4).
//!
//! All numbers live in [`Tuning`] so playtests change one struct. Frame-based
//! timers count *frames since* an event, so "6 frames" has one exact meaning:
//! the action works while the counter is `<= 6` and fails at 7.

use crate::{
    collide::{move_and_collide, overlaps_solid, Aabb},
    input::Input,
    level::Tilemap,
    math::Vec2,
    DT, TILE,
};

/// Counter sentinel meaning "long ago / never".
const NEVER: u8 = u8::MAX;

/// Hitbox height while ducking (px): under a one-tile (16 px) gap for every tier.
pub const DUCK_HEIGHT: f32 = 12.0;

/// On ice, acceleration is this fraction of normal (slow to get going)...
pub const ICE_ACCEL: f32 = 0.35;
/// ...and friction this fraction (a long slide to a stop).
pub const ICE_FRICTION: f32 = 0.12;

/// Every movement constant, in pixels and seconds. Starting values from the GDD.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tuning {
    /// Top horizontal speed (px/s).
    pub walk_speed: f32,
    /// Speed gained per second while a direction is held (px/s^2).
    pub accel: f32,
    /// Speed lost per second with no direction held (px/s^2).
    pub friction: f32,
    /// Multiplier on accel and friction while airborne.
    pub air_control: f32,
    /// Downward acceleration (px/s^2).
    pub gravity: f32,
    /// Terminal fall speed (px/s).
    pub max_fall: f32,
    /// Peak height of a full-hold jump (px).
    pub jump_height: f32,
    /// Upward-velocity multiplier when Space is released mid-rise.
    pub jump_cut: f32,
    /// A ground jump still works this many frames after leaving a ledge.
    pub coyote_frames: u8,
    /// A jump pressed this many frames before landing still fires.
    pub jump_buffer_frames: u8,
    /// Upward speed from stomping an enemy (px/s).
    pub stomp_bounce: f32,
    /// Upward speed from a stomp while Space is held (px/s).
    pub stomp_bounce_held: f32,
    /// Frames of invulnerability after taking a hit and surviving.
    pub hurt_invuln_frames: u16,
    /// Frames between dying and respawning.
    pub death_frames: u16,
    /// Frames between falling in the water (or off the level) and respawning:
    /// a quick splash, much shorter than dying to a hit.
    pub pit_respawn_frames: u16,
    /// Length of Baby Binky invincibility, frames (~10 s).
    pub binky_frames: u16,
    /// How long a web slows the player, frames (2 s).
    pub slow_frames: u16,
    /// Walking speed multiplier while slowed.
    pub slow_factor: f32,
    /// Walking speed multiplier while ducking.
    pub duck_speed_factor: f32,
    /// Fall speed of a ground-pound (px/s), faster than ordinary terminal speed.
    pub pound_speed: f32,
    /// Fall speed while gliding with an Umbrella (px/s).
    pub glide_fall: f32,
    /// How fast a glide slows a faster fall (px/s^2).
    pub glide_brake: f32,
    /// Gravity in water (px/s^2): a gentle sink.
    pub swim_gravity: f32,
    /// Sinking speed limit in water (px/s).
    pub swim_max_fall: f32,
    /// Upward speed of one stroke (jump pressed in water, px/s).
    pub swim_stroke: f32,
    /// Frames between strokes while jump is held down in water.
    pub swim_repeat: u16,
    /// Walking speed multiplier in water.
    pub swim_speed_factor: f32,
}

impl Default for Tuning {
    fn default() -> Self {
        Self {
            walk_speed: 100.0,
            accel: 600.0,
            friction: 500.0,
            air_control: 0.7,
            gravity: 900.0,
            max_fall: 300.0,
            jump_height: 3.5 * TILE as f32,
            jump_cut: 0.5,
            coyote_frames: 6,
            jump_buffer_frames: 6,
            stomp_bounce: 220.0,
            stomp_bounce_held: 330.0,
            hurt_invuln_frames: 90,
            death_frames: 45,
            pit_respawn_frames: 15,
            binky_frames: 600,
            slow_frames: 120,
            slow_factor: 0.5,
            duck_speed_factor: 0.5,
            pound_speed: 420.0,
            glide_fall: 40.0,
            glide_brake: 1600.0,
            swim_gravity: 300.0,
            swim_max_fall: 70.0,
            swim_stroke: 170.0,
            swim_repeat: 14,
            swim_speed_factor: 0.75,
        }
    }
}

impl Tuning {
    /// Launch speed that peaks exactly at `jump_height` under `gravity`.
    pub fn jump_velocity(&self) -> f32 {
        (2.0 * self.gravity * self.jump_height).sqrt()
    }
}

/// Health tier (GDD section 6): Durpin grows, Milk powers up, hits step it down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Small,
    Big,
    Powered,
}

impl Tier {
    /// Hitbox size for this tier, pixels.
    pub fn size(self) -> Vec2 {
        match self {
            Tier::Small => Vec2::new(14.0, 16.0),
            Tier::Big | Tier::Powered => Vec2::new(14.0, 24.0),
        }
    }

    /// One tier up (a Powered player stays Powered).
    pub fn up(self) -> Tier {
        match self {
            Tier::Small => Tier::Big,
            Tier::Big | Tier::Powered => Tier::Powered,
        }
    }

    /// One tier down (a Small player stays Small).
    pub fn down(self) -> Tier {
        match self {
            Tier::Small | Tier::Big => Tier::Small,
            Tier::Powered => Tier::Big,
        }
    }

    /// Small -> Big -> Powered -> Small (debug cycling).
    pub fn cycle(self) -> Tier {
        match self {
            Tier::Small => Tier::Big,
            Tier::Big => Tier::Powered,
            Tier::Powered => Tier::Small,
        }
    }
}

/// Result of [`Player::hurt`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hurt {
    /// Still invulnerable from an earlier hit; nothing happened.
    Ignored,
    /// Lost a tier and survived.
    Shrunk,
    /// Hit while Small: the caller must kill the player.
    Died,
}

/// What happened to the player during a step (the world turns these into [`crate::Event`]s).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlayerEvents {
    pub jumped: bool,
    /// Head hit a solid tile this step (crates open on this).
    pub bumped_head: bool,
    /// Baby Binky invincibility ran out this step.
    pub binky_ended: bool,
    /// A ground-pound began this step.
    pub pound_started: bool,
    /// A ground-pound hit the floor this step (the shockwave is the world's to deal with).
    pub pound_landed: bool,
    /// The umbrella opened this step.
    pub glide_started: bool,
    /// Went into or came out of the water this step.
    pub splashed: bool,
    /// A swimming stroke this step.
    pub stroked: bool,
}

/// An in-progress Coffee Dash.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Dash {
    frames_left: u8,
    dir: i8,
    /// Pixels covered each step.
    step_px: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    /// Top-left of the hitbox, pixels.
    pub pos: Vec2,
    /// Current hitbox size, pixels. Follows `tier`, except that growing waits
    /// until there is headroom (see [`Player::set_tier`]).
    pub size: Vec2,
    /// Health tier.
    pub tier: Tier,
    /// Frames of post-hit invulnerability left.
    invuln: u16,
    /// Frames of Baby Binky invincibility left.
    binky: u16,
    /// Frames of web slowdown left.
    slow: u16,
    /// Is the floor underfoot ice? Set by the world each step.
    on_ice: bool,
    /// The dash in progress, if any.
    dash: Option<Dash>,
    /// Crouching: a lower hitbox that fits under one-tile gaps. Stays on while there is no
    /// headroom to stand, so the player can never be pushed into a ceiling.
    ducking: bool,
    /// Carrying an Umbrella (lost on the next hit or on dying).
    umbrella: bool,
    /// Floating down on it this step.
    gliding: bool,
    /// In swimmable water: the body's centre is in a water tile.
    swimming: bool,
    /// Frames since the last stroke.
    since_stroke: u16,
    /// Dropping fast with S + Space in the air: no steering until something is hit.
    pounding: bool,
    /// The one air-dash allowed per landing has been spent.
    air_dash_used: bool,
    /// Velocity, px/s (y grows downward).
    pub vel: Vec2,
    /// Standing on solid ground or a one-way platform (as of the last step).
    pub on_ground: bool,
    /// -1 facing left, 1 facing right.
    pub facing: i8,
    /// Frames since the player was last grounded (0 = grounded last step).
    since_grounded: u8,
    /// Frames since Space was last pressed (0 = pressed this step).
    since_press: u8,
    /// Still rising from a jump (or held-stomp bounce), so releasing Space cuts it.
    rising: bool,
}

fn approach(v: f32, target: f32, delta: f32) -> f32 {
    if v < target {
        (v + delta).min(target)
    } else {
        (v - delta).max(target)
    }
}

impl Player {
    /// Small-size player standing on the bottom of tile (`col`, `row`), centered in it.
    pub fn at_tile(col: i32, row: i32) -> Self {
        let size = Vec2::new(14.0, 16.0);
        let t = TILE as f32;
        Self {
            pos: Vec2::new(
                col as f32 * t + (t - size.x) / 2.0,
                (row + 1) as f32 * t - size.y,
            ),
            size,
            tier: Tier::Small,
            invuln: 0,
            binky: 0,
            slow: 0,
            on_ice: false,
            dash: None,
            air_dash_used: false,
            ducking: false,
            pounding: false,
            umbrella: false,
            gliding: false,
            swimming: false,
            since_stroke: u16::MAX,
            vel: Vec2::default(),
            on_ground: false,
            facing: 1,
            since_grounded: NEVER,
            since_press: NEVER,
            rising: false,
        }
    }

    /// Mid-dash: moving flat out, gravity suspended, damaging whatever it touches.
    pub fn is_dashing(&self) -> bool {
        self.dash.is_some()
    }

    /// Is a dash allowed now? On the ground always; in the air only once per landing.
    pub fn can_dash(&self) -> bool {
        self.dash.is_none() && (self.on_ground || !self.air_dash_used)
    }

    /// Begin a dash of `distance` pixels over `frames` steps in direction `dir`.
    /// An air dash spends the one allowed until the next landing.
    pub fn start_dash(&mut self, dir: i8, distance: f32, frames: u8) {
        if !self.on_ground {
            self.air_dash_used = true;
        }
        self.dash = Some(Dash {
            frames_left: frames,
            dir: if dir < 0 { -1 } else { 1 },
            step_px: distance / f32::from(frames),
        });
        self.facing = if dir < 0 { -1 } else { 1 };
        self.rising = false;
    }

    /// The ground the next dash step will sweep over (to break crates in it).
    pub fn dash_sweep(&self) -> Option<Aabb> {
        let d = self.dash?;
        let b = self.aabb();
        let reach = d.step_px;
        Some(if d.dir > 0 {
            Aabb::new(b.x, b.y, b.w + reach, b.h)
        } else {
            Aabb::new(b.x - reach, b.y, b.w + reach, b.h)
        })
    }

    /// Frames of web slowdown remaining.
    pub fn slow_frames(&self) -> u16 {
        self.slow
    }

    /// Tell the player whether the floor under them is ice (grip is poor while it is).
    pub fn set_on_ice(&mut self, ice: bool) {
        self.on_ice = ice;
    }

    pub fn is_on_ice(&self) -> bool {
        self.on_ice
    }

    /// Slow the player for `frames`. A second web refreshes the timer; it never stacks.
    pub fn slow_for(&mut self, frames: u16) {
        self.slow = frames;
    }

    /// Frames of Baby Binky invincibility remaining.
    pub fn binky_frames(&self) -> u16 {
        self.binky
    }

    /// Invincible from a Baby Binky (touching enemies hurts *them*).
    pub fn is_starred(&self) -> bool {
        self.binky > 0
    }

    /// Start (or refresh) Binky invincibility. It never stacks past `frames`.
    pub fn start_binky(&mut self, frames: u16) {
        self.binky = frames;
    }

    /// Milk-powered (ability upgrades apply).
    pub fn is_powered(&self) -> bool {
        self.tier == Tier::Powered
    }

    /// Frames of post-hit invulnerability remaining.
    pub fn invuln_frames(&self) -> u16 {
        self.invuln
    }

    /// Carrying an Umbrella?
    /// In swimmable water right now.
    pub fn is_swimming(&self) -> bool {
        self.swimming
    }

    pub fn has_umbrella(&self) -> bool {
        self.umbrella
    }

    /// Pick up an Umbrella.
    pub fn give_umbrella(&mut self) {
        self.umbrella = true;
    }

    /// Floating down on the Umbrella (as of the last step)?
    pub fn is_gliding(&self) -> bool {
        self.gliding
    }

    /// Mid ground-pound?
    pub fn is_pounding(&self) -> bool {
        self.pounding
    }

    /// Is the player crouching?
    pub fn is_ducking(&self) -> bool {
        self.ducking
    }

    /// The hitbox the tier and the crouch ask for.
    fn wanted_size(&self) -> Vec2 {
        let full = self.tier.size();
        if self.ducking {
            Vec2::new(full.x, DUCK_HEIGHT.min(full.y))
        } else {
            full
        }
    }

    /// Crouch while S is held on the ground; stand when it is released or Space is pressed,
    /// as soon as the standing hitbox fits (so a tunnel keeps you low).
    fn update_duck(&mut self, map: &Tilemap, input: &Input) {
        if input.down && !input.jump && self.on_ground && !self.ducking && self.dash.is_none() {
            self.ducking = true;
            let want = self.wanted_size();
            if want.y < self.size.y {
                self.pos.y += self.size.y - want.y;
                self.size = want;
            }
        } else if self.ducking && (!input.down || input.jump || self.dash.is_some()) {
            let stand = self.tier.size();
            let grown = Aabb::new(
                self.pos.x,
                self.pos.y + self.size.y - stand.y,
                stand.x,
                stand.y,
            );
            if !overlaps_solid(map, grown) {
                self.ducking = false;
            }
        }
    }

    /// Change tier. Shrinking is immediate (feet stay put); growing happens as
    /// soon as the taller hitbox fits, so a Durpin under a low ceiling never
    /// pushes the player into it.
    pub fn set_tier(&mut self, tier: Tier) {
        self.tier = tier;
        let want = self.wanted_size();
        if want.y < self.size.y {
            self.pos.y += self.size.y - want.y;
            self.size = want;
        }
    }

    fn grow_if_room(&mut self, map: &Tilemap) {
        let want = self.wanted_size();
        if want.y > self.size.y {
            let grown = Aabb::new(
                self.pos.x,
                self.pos.y - (want.y - self.size.y),
                want.x,
                want.y,
            );
            if !overlaps_solid(map, grown) {
                self.pos.y = grown.y;
                self.size = want;
            }
        }
    }

    /// Take a hit: lose a tier and gain invulnerability, or die if Small.
    pub fn hurt(&mut self, t: &Tuning) -> Hurt {
        if self.invuln > 0 || self.binky > 0 {
            return Hurt::Ignored;
        }
        // An umbrella takes the hit first; the tier is kept.
        if self.umbrella {
            self.umbrella = false;
            self.gliding = false;
            self.invuln = t.hurt_invuln_frames;
            return Hurt::Shrunk;
        }
        match self.tier {
            Tier::Small => Hurt::Died,
            Tier::Big | Tier::Powered => {
                self.set_tier(self.tier.down());
                self.invuln = t.hurt_invuln_frames;
                Hurt::Shrunk
            }
        }
    }

    /// Frames since the player was last grounded (0 = grounded last step, 255 = long ago).
    pub fn since_grounded(&self) -> u8 {
        self.since_grounded
    }

    /// Frames since Space was last pressed (255 = long ago or consumed).
    pub fn since_press(&self) -> u8 {
        self.since_press
    }

    /// Still rising from a jump, so releasing Space would cut it.
    pub fn is_rising(&self) -> bool {
        self.rising
    }

    /// Center of the hitbox (what the camera follows).
    pub fn center(&self) -> Vec2 {
        Vec2::new(
            self.pos.x + self.size.x / 2.0,
            self.pos.y + self.size.y / 2.0,
        )
    }

    pub fn aabb(&self) -> Aabb {
        Aabb::new(self.pos.x, self.pos.y, self.size.x, self.size.y)
    }

    /// Come to rest standing on a platform whose top is at `top` (a sleeping
    /// pedestrian, a flopping fish). Jumping works as from any ground.
    pub fn land_on(&mut self, top: f32) {
        self.pos.y = top - self.size.y;
        self.vel.y = 0.0;
        self.on_ground = true;
        self.since_grounded = 0;
        self.rising = false;
    }

    /// Bounce off a stomped enemy; higher if Space is held.
    pub fn stomp_bounce(&mut self, jump_held: bool, t: &Tuning) {
        self.vel.y = -if jump_held {
            t.stomp_bounce_held
        } else {
            t.stomp_bounce
        };
        // Only a held bounce is cuttable; a plain bounce must not be halved next step.
        self.pounding = false;
        self.rising = jump_held;
        self.on_ground = false;
        self.since_grounded = NEVER;
    }

    fn step_dash(&mut self, map: &Tilemap, dash: Dash, t: &Tuning) -> PlayerEvents {
        let moved = move_and_collide(
            map,
            self.aabb(),
            Vec2::new(f32::from(dash.dir) * dash.step_px, 0.0),
        );
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        let blocked = moved.hits.left || moved.hits.right;
        self.vel.y = 0.0;
        // Is there still ground underfoot? Probe one pixel down (handles one-ways).
        self.on_ground = move_and_collide(map, self.aabb(), Vec2::new(0.0, 1.0))
            .hits
            .down;
        if self.on_ground {
            self.air_dash_used = false;
        }
        self.since_grounded = if self.on_ground {
            0
        } else {
            self.since_grounded.saturating_add(1)
        };
        // Timers keep running while dashing.
        self.since_press = self.since_press.saturating_add(1);
        self.invuln = self.invuln.saturating_sub(1);
        self.slow = self.slow.saturating_sub(1);
        let mut events = PlayerEvents::default();
        if self.binky > 0 {
            self.binky -= 1;
            events.binky_ended = self.binky == 0;
        }
        if blocked || dash.frames_left <= 1 {
            // Out of dash (or ran into a wall): carry a walking-speed run on.
            self.dash = None;
            self.vel.x = if blocked {
                0.0
            } else {
                f32::from(dash.dir) * t.walk_speed
            };
        } else {
            self.dash = Some(Dash {
                frames_left: dash.frames_left - 1,
                ..dash
            });
            self.vel.x = f32::from(dash.dir) * dash.step_px / DT;
        }
        events
    }

    /// Advance one fixed step. `prev` is last step's input (for press edges).
    pub fn step(&mut self, map: &Tilemap, input: &Input, prev: &Input, t: &Tuning) -> PlayerEvents {
        let mut events = PlayerEvents::default();

        // 0. Crouch or stand, then grow into the taller hitbox once there is room.
        self.update_duck(map, input);
        self.grow_if_room(map);

        // A dash overrides everything: straight and flat, no gravity, no steering.
        if let Some(dash) = self.dash {
            return self.step_dash(map, dash, t);
        }

        // Water: the body's centre in a water tile means swimming.
        let c = self.center();
        let in_water = map.is_water(
            (c.x / TILE as f32).floor() as i32,
            (c.y / TILE as f32).floor() as i32,
        );
        if in_water != self.swimming {
            events.splashed = true;
            self.swimming = in_water;
            self.pounding = false;
        }
        self.since_stroke = self.since_stroke.saturating_add(1);

        // Ground-pound: S plus a fresh Space press in the air (not within coyote time, where
        // Space is an ordinary jump).
        if !self.on_ground
            && !self.swimming
            && !self.pounding
            && self.since_grounded > t.coyote_frames
            && input.down
            && input.jump
            && !prev.jump
        {
            self.pounding = true;
            self.rising = false;
            // The press is spent here, so it cannot buffer a jump for the landing.
            self.since_press = NEVER;
            events.pound_started = true;
        }

        // 1. Horizontal: accelerate toward the held direction, else friction to a stop.
        let dir = f32::from(i8::from(input.right) - i8::from(input.left));
        if dir != 0.0 {
            self.facing = dir as i8;
        }
        let control = if self.on_ground || self.swimming {
            1.0
        } else {
            t.air_control
        };
        let grip = if self.on_ground && self.on_ice {
            if dir != 0.0 {
                ICE_ACCEL
            } else {
                ICE_FRICTION
            }
        } else {
            1.0
        };
        let rate = if dir != 0.0 { t.accel } else { t.friction } * control * grip;
        let mut top_speed = if self.slow > 0 {
            t.walk_speed * t.slow_factor
        } else {
            t.walk_speed
        };
        if self.ducking {
            top_speed *= t.duck_speed_factor;
        }
        if self.swimming {
            top_speed *= t.swim_speed_factor;
        }
        self.vel.x = approach(self.vel.x, dir * top_speed, rate * DT);
        if self.pounding {
            self.vel.x = 0.0;
        }

        // 2. Jump: buffered press + (grounded or within coyote time).
        if input.jump && !prev.jump {
            self.since_press = 0;
        }
        // In water the press is a stroke, and holding it keeps stroking.
        if self.swimming {
            let fresh = input.jump && !prev.jump;
            if (fresh || (input.jump && self.since_stroke >= t.swim_repeat)) && !self.ducking {
                self.vel.y = self.vel.y.min(-t.swim_stroke);
                self.since_stroke = 0;
                self.since_press = NEVER;
                self.rising = false;
                events.stroked = true;
            }
        } else if self.since_press <= t.jump_buffer_frames
            && self.since_grounded <= t.coyote_frames
            && !self.ducking
        {
            self.vel.y = -t.jump_velocity();
            self.rising = true;
            // Consume both so one press can't jump twice and coyote can't re-fire.
            self.since_press = NEVER;
            self.since_grounded = NEVER;
            events.jumped = true;
        }

        // 3. Variable height: releasing Space while rising cuts the ascent.
        if self.rising {
            if self.vel.y >= 0.0 {
                self.rising = false;
            } else if !input.jump {
                self.vel.y *= t.jump_cut;
                self.rising = false;
            }
        }

        // 4. Gravity, velocity-Verlet (exact for constant g), capped at terminal speed.
        // An open umbrella: Space held while falling slows the drop to a float.
        let glide = self.umbrella
            && !self.swimming
            && input.jump
            && !self.on_ground
            && !self.pounding
            && !self.rising
            && self.vel.y > 0.0;
        if glide && !self.gliding {
            events.glide_started = true;
        }
        self.gliding = glide;
        let (dy, vy) = if self.swimming {
            let vy = (self.vel.y + t.swim_gravity * DT).clamp(-t.swim_stroke, t.swim_max_fall);
            (vy * DT, vy)
        } else if self.pounding {
            (t.pound_speed * DT, t.pound_speed)
        } else if glide {
            let vy = approach(self.vel.y, t.glide_fall, t.glide_brake * DT);
            (vy * DT, vy)
        } else {
            (
                ((self.vel.y + 0.5 * t.gravity * DT) * DT).min(t.max_fall * DT),
                (self.vel.y + t.gravity * DT).min(t.max_fall),
            )
        };
        self.vel.y = vy;

        // 5. Move and collide, then react to what we hit.
        let moved = move_and_collide(map, self.aabb(), Vec2::new(self.vel.x * DT, dy));
        self.pos = Vec2::new(moved.aabb.x, moved.aabb.y);
        if moved.hits.left || moved.hits.right {
            self.vel.x = 0.0;
        }
        if moved.hits.up {
            self.vel.y = 0.0;
            self.rising = false;
            events.bumped_head = true;
        }
        if moved.hits.down {
            self.vel.y = 0.0;
        }
        self.on_ground = moved.hits.down;
        if self.on_ground {
            self.air_dash_used = false;
            if self.pounding {
                self.pounding = false;
                events.pound_landed = true;
            }
        }

        // 6. Timers.
        self.since_grounded = if self.on_ground {
            0
        } else {
            self.since_grounded.saturating_add(1)
        };
        self.since_press = self.since_press.saturating_add(1);
        self.invuln = self.invuln.saturating_sub(1);
        self.slow = self.slow.saturating_sub(1);
        if self.binky > 0 {
            self.binky -= 1;
            events.binky_ended = self.binky == 0;
        }

        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The GDD's feel numbers (§4) and TUNING.md must agree with the code: change
    /// them in all three places or this fails.
    #[test]
    fn tuning_defaults_match_the_gdd_and_tuning_md() {
        let t = Tuning::default();
        assert_eq!(t.walk_speed, 100.0);
        assert_eq!(t.accel, 600.0);
        assert_eq!(t.friction, 500.0);
        assert_eq!(t.air_control, 0.7);
        assert_eq!(t.gravity, 900.0);
        assert_eq!(t.max_fall, 300.0);
        assert_eq!(t.jump_height, 56.0, "3.5 tiles");
        assert_eq!(t.jump_cut, 0.5);
        assert_eq!((t.coyote_frames, t.jump_buffer_frames), (6, 6));
        assert_eq!((t.stomp_bounce, t.stomp_bounce_held), (220.0, 330.0));
        assert_eq!(t.binky_frames, 600, "10 s");
        assert_eq!((t.slow_frames, t.slow_factor), (120, 0.5));
        assert_eq!((DUCK_HEIGHT, t.duck_speed_factor), (12.0, 0.5));
        assert_eq!(t.pound_speed, 420.0);
        assert_eq!((t.glide_fall, t.glide_brake), (40.0, 1600.0));
        assert_eq!((t.death_frames, t.pit_respawn_frames), (45, 15));
        assert_eq!(
            (t.swim_gravity, t.swim_max_fall, t.swim_stroke),
            (300.0, 70.0, 170.0)
        );
        assert_eq!((t.swim_repeat, t.swim_speed_factor), (14, 0.75));
        assert_eq!(t.hurt_invuln_frames, 90);
    }

    const NONE: Input = Input {
        left: false,
        right: false,
        jump: false,
        x: false,
        down: false,
    };
    const DOWN: Input = Input { down: true, ..NONE };
    const RIGHT: Input = Input {
        right: true,
        ..NONE
    };
    const LEFT: Input = Input { left: true, ..NONE };
    const JUMP: Input = Input { jump: true, ..NONE };

    /// A test harness: owns the map, player, tuning and previous input.
    struct Sim {
        map: Tilemap,
        p: Player,
        prev: Input,
        t: Tuning,
    }

    impl Sim {
        fn new(rows: &[&str]) -> Self {
            let map = Tilemap::parse(&rows.join("\n")).expect("test map");
            let (c, r) = map.player_spawn();
            Self {
                map,
                p: Player::at_tile(c, r),
                prev: NONE,
                t: Tuning::default(),
            }
        }

        /// Flat floor at the bottom of a map `rows` tall and 40 wide; spawn mid-map just above it.
        fn flat(rows: usize) -> Self {
            let mut v: Vec<String> = (0..rows - 2).map(|_| ".".repeat(40)).collect();
            v.push(format!("{}S{}", ".".repeat(20), ".".repeat(19)));
            v.push("#".repeat(40));
            let refs: Vec<&str> = v.iter().map(String::as_str).collect();
            Self::new(&refs)
        }

        fn step(&mut self, input: Input) -> PlayerEvents {
            let ev = self.p.step(&self.map, &input, &self.prev, &self.t);
            self.prev = input;
            ev
        }

        fn run(&mut self, n: usize, input: Input) {
            for _ in 0..n {
                self.step(input);
            }
        }

        /// Settle onto the ground.
        fn settle(&mut self) {
            self.run(5, NONE);
            assert!(self.p.on_ground, "player should be grounded after settling");
        }
    }

    fn near(a: f32, b: f32, tol: f32) {
        assert!((a - b).abs() <= tol, "{a} != {b} (+-{tol})");
    }

    // ---- walking

    // ---- Coffee Dash

    #[test]
    fn a_ground_dash_covers_its_distance_in_fifteen_steps_then_runs_on() {
        let mut s = Sim::flat(6);
        s.settle();
        let x0 = s.p.pos.x;
        s.p.start_dash(1, 64.0, 15);
        assert!(s.p.is_dashing());
        for i in 0..15 {
            assert!(s.p.is_dashing(), "still dashing at step {i}");
            s.step(NONE);
        }
        assert!(!s.p.is_dashing(), "exactly 15 steps");
        assert!(
            (s.p.pos.x - x0 - 64.0).abs() < 0.01,
            "moved {}",
            s.p.pos.x - x0
        );
        assert!(s.p.on_ground);
        assert!(
            (s.p.vel.x - s.t.walk_speed).abs() < 0.01,
            "carries a run on"
        );
    }

    #[test]
    fn a_dash_ignores_gravity_and_steering() {
        let mut s = Sim::flat(10);
        s.settle();
        s.run(4, JUMP);
        let y = s.p.pos.y;
        assert!(!s.p.on_ground);
        s.p.start_dash(1, 64.0, 15);
        for _ in 0..14 {
            s.step(LEFT);
            assert_eq!(s.p.pos.y, y, "flat, no gravity");
        }
        assert!(s.p.pos.x > 20.0 * 16.0, "went right despite pressing left");
        s.run(10, NONE);
        assert!(s.p.pos.y > y, "gravity returns afterwards");
    }

    #[test]
    fn a_dash_going_left_mirrors() {
        let mut s = Sim::flat(6);
        s.settle();
        let x0 = s.p.pos.x;
        s.p.start_dash(-1, 64.0, 15);
        s.run(15, NONE);
        assert!((x0 - s.p.pos.x - 64.0).abs() < 0.01);
        assert_eq!(s.p.facing, -1);
    }

    #[test]
    fn a_dash_stops_at_a_wall() {
        let mut s = Sim::new(&["..........", "..........", "..S...#...", "##########"]);
        s.settle();
        s.p.start_dash(1, 64.0, 15);
        s.run(15, NONE);
        assert!(!s.p.is_dashing());
        assert!(
            (s.p.aabb().right() - 6.0 * 16.0).abs() < 0.01,
            "flush against the wall"
        );
        assert_eq!(s.p.vel.x, 0.0);
    }

    #[test]
    fn only_one_air_dash_per_landing() {
        let mut s = Sim::flat(10);
        s.settle();
        assert!(s.p.can_dash(), "ground dash always allowed");
        s.p.start_dash(1, 64.0, 15);
        s.run(15, NONE);
        assert!(s.p.can_dash(), "a ground dash does not use the air dash");
        s.run(4, JUMP);
        assert!(!s.p.on_ground);
        assert!(s.p.can_dash(), "first air dash is available");
        s.p.start_dash(1, 64.0, 15);
        assert!(!s.p.can_dash(), "cannot dash mid-dash");
        s.run(15, NONE);
        assert!(!s.p.on_ground && !s.p.can_dash(), "spent until landing");
        s.run(120, NONE);
        assert!(s.p.on_ground);
        assert!(s.p.can_dash(), "landing refreshes it");
    }

    #[test]
    fn dash_sweep_covers_the_next_step_in_the_direction_of_travel() {
        let mut s = Sim::flat(6);
        s.settle();
        s.p.start_dash(1, 150.0, 15); // 10 px a step
        let b = s.p.aabb();
        let sweep = s.p.dash_sweep().unwrap();
        assert_eq!((sweep.x, sweep.right()), (b.x, b.right() + 10.0));
        s.p.start_dash(-1, 150.0, 15);
        let sweep = s.p.dash_sweep().unwrap();
        assert_eq!((sweep.x, sweep.right()), (b.x - 10.0, b.right()));
    }

    #[test]
    fn accelerates_to_walk_speed_and_stops_there() {
        let mut s = Sim::flat(10);
        s.settle();
        s.run(5, RIGHT);
        near(s.p.vel.x, 50.0, 0.01); // 600 px/s^2 * 5/60 s
        s.run(20, RIGHT);
        assert_eq!(s.p.vel.x, 100.0);
        assert_eq!(s.p.facing, 1);
    }

    #[test]
    fn friction_stops_you_and_facing_is_kept() {
        let mut s = Sim::flat(10);
        s.settle();
        s.run(20, LEFT);
        assert_eq!(s.p.vel.x, -100.0);
        s.run(6, NONE);
        near(s.p.vel.x, -50.0, 0.01); // 500 px/s^2 * 6/60 s
        s.run(10, NONE);
        assert_eq!(s.p.vel.x, 0.0);
        assert_eq!(s.p.facing, -1);
    }

    #[test]
    fn air_control_is_seventy_percent_of_ground() {
        let mut s = Sim::flat(30);
        s.p.pos.y = 0.0; // high in the air
        s.step(RIGHT);
        near(s.p.vel.x, 600.0 * 0.7 / 60.0, 1e-3);
        let mut g = Sim::flat(10);
        g.settle();
        g.step(RIGHT);
        near(g.p.vel.x, 600.0 / 60.0, 1e-3);
    }

    #[test]
    fn walking_into_a_wall_zeroes_horizontal_speed() {
        let mut s = Sim::new(&["S..#....", "########"]);
        s.settle();
        s.run(60, RIGHT);
        assert_eq!(s.p.vel.x, 0.0);
        near(s.p.pos.x + s.p.size.x, 48.0, 1e-3); // flush against the wall at x = 48
    }

    #[test]
    fn timer_getters_reflect_state() {
        let mut s = Sim::flat(14);
        assert_eq!(s.p.since_grounded(), NEVER);
        s.settle();
        assert_eq!(s.p.since_grounded(), 0);
        s.step(JUMP);
        assert!(s.p.is_rising());
        assert_eq!(s.p.since_press(), NEVER, "consumed by the jump");
        assert!(s.p.since_grounded() >= 1 && s.p.since_grounded() != 0);
    }

    // ---- gravity

    #[test]
    fn falling_speed_is_capped_at_terminal_velocity() {
        let mut s = Sim::flat(60);
        s.p.pos.y = 0.0;
        s.run(60, NONE);
        assert_eq!(s.p.vel.y, 300.0);
        let y = s.p.pos.y;
        s.step(NONE);
        near(s.p.pos.y - y, 300.0 / 60.0, 1e-3);
    }

    #[test]
    fn standing_still_is_stable_for_a_long_time() {
        let mut s = Sim::flat(10);
        s.settle();
        let y = s.p.pos.y;
        s.run(600, NONE);
        assert_eq!(s.p.pos.y, y);
        assert!(s.p.on_ground);
    }

    // ---- jumping

    /// Peak height (px above the standing position) for a jump held `hold` frames.
    fn peak(hold: usize) -> f32 {
        let mut s = Sim::flat(14);
        s.settle();
        let y0 = s.p.pos.y;
        let mut min_y = y0;
        for i in 0..90 {
            s.step(if i < hold { JUMP } else { NONE });
            min_y = min_y.min(s.p.pos.y);
        }
        y0 - min_y
    }

    #[test]
    fn full_hold_jump_reaches_three_and_a_half_tiles() {
        near(peak(90), 56.0, 0.5);
    }

    #[test]
    fn releasing_space_early_makes_a_shorter_jump() {
        let tap = peak(1);
        let medium = peak(8);
        let full = peak(90);
        assert!(tap > 8.0 && tap < 0.4 * full, "tap {tap}");
        assert!(medium > tap && medium < full, "medium {medium}");
    }

    #[test]
    fn jump_emits_one_event_and_launches_upward() {
        let mut s = Sim::flat(14);
        s.settle();
        assert!(s.step(JUMP).jumped);
        assert!(s.p.vel.y < -300.0);
        assert!(!s.step(JUMP).jumped, "holding must not re-trigger");
    }

    #[test]
    fn no_double_jump() {
        let mut s = Sim::flat(14);
        s.settle();
        s.step(JUMP);
        s.run(5, NONE);
        let vy = s.p.vel.y;
        assert!(!s.step(JUMP).jumped);
        assert!(s.p.vel.y > vy, "gravity continues; no second launch");
    }

    #[test]
    fn holding_jump_does_not_bunny_hop() {
        let mut s = Sim::flat(14);
        s.settle();
        let mut jumps = 0;
        for _ in 0..300 {
            jumps += usize::from(s.step(JUMP).jumped);
        }
        assert_eq!(jumps, 1);
    }

    #[test]
    fn jump_needs_the_ground() {
        let mut s = Sim::flat(30);
        s.p.pos.y = 0.0;
        assert!(!s.step(JUMP).jumped);
    }

    // ---- coyote time

    /// Walk off a ledge, then press jump `n` frames after the first airborne step.
    fn coyote_jump(n: usize) -> bool {
        let mut s = Sim::new(&[
            "..........",
            "..........",
            "..........",
            "..........",
            "..........",
            "..........",
            "S.........",
            "#####.....",
        ]);
        s.settle();
        // Walk right until we leave the floor (floor ends at x = 80).
        for _ in 0..200 {
            s.step(RIGHT);
            if !s.p.on_ground {
                break;
            }
        }
        assert!(!s.p.on_ground, "should have walked off the ledge");
        // n-1 idle frames, then a press on frame n.
        s.run(n - 1, RIGHT);
        s.step(Input {
            jump: true,
            ..RIGHT
        })
        .jumped
    }

    #[test]
    fn coyote_time_allows_a_jump_up_to_six_frames_after_the_ledge() {
        for n in 1..=6 {
            assert!(
                coyote_jump(n),
                "frame {n} after the ledge should still jump"
            );
        }
    }

    #[test]
    fn coyote_time_expires_on_frame_seven() {
        assert!(!coyote_jump(7));
        assert!(!coyote_jump(20));
    }

    #[test]
    fn a_jump_uses_up_coyote_time() {
        let mut s = Sim::flat(14);
        s.settle();
        assert!(s.step(JUMP).jumped);
        s.step(NONE);
        s.step(NONE);
        assert!(!s.step(JUMP).jumped);
    }

    // ---- jump buffer

    /// Drop from a fixed height; press jump so that the first grounded step is
    /// `before` frames after the press (`None` = never press). Returns whether we jumped.
    fn buffered_jump(before: Option<usize>) -> bool {
        // Find the landing step with a dry run.
        let mut dry = Sim::flat(12);
        dry.p.pos.y -= 20.0;
        let mut landed = None;
        for i in 0..120 {
            dry.step(NONE);
            if dry.p.on_ground {
                landed = Some(i); // index of the step that completes the landing
                break;
            }
        }
        let l = landed.expect("must land");

        let mut s = Sim::flat(12);
        s.p.pos.y -= 20.0;
        let mut jumped = false;
        for i in 0..l + 10 {
            let first_grounded = l + 1;
            let press = before.map(|b| first_grounded - b);
            let input = match press {
                Some(p) if i == p => JUMP,
                _ => NONE,
            };
            jumped |= s.step(input).jumped;
        }
        jumped
    }

    #[test]
    fn jump_buffer_fires_when_pressed_up_to_six_frames_before_landing() {
        for before in 1..=6 {
            assert!(
                buffered_jump(Some(before)),
                "{before} frames early should buffer"
            );
        }
    }

    #[test]
    fn jump_buffer_expires_at_seven_frames_early() {
        assert!(!buffered_jump(Some(7)));
        assert!(!buffered_jump(Some(12)));
        assert!(!buffered_jump(None));
    }

    // ---- stomp bounce

    #[test]
    fn stomp_bounce_speeds_and_cut_rules() {
        let mut s = Sim::flat(14);
        s.settle();
        s.p.stomp_bounce(false, &s.t.clone());
        assert_eq!(s.p.vel.y, -220.0);
        // A plain bounce is not halved by "Space not held".
        s.step(NONE);
        assert!(s.p.vel.y < -200.0);

        let mut h = Sim::flat(14);
        h.settle();
        h.p.stomp_bounce(true, &h.t.clone());
        assert_eq!(h.p.vel.y, -330.0);
        // A held bounce is variable: letting go cuts it.
        h.step(NONE);
        assert!(
            h.p.vel.y > -330.0 * 0.5 + 1.0 && h.p.vel.y < -100.0,
            "{}",
            h.p.vel.y
        );
    }

    // ---- ceilings

    #[test]
    fn bumping_a_ceiling_ends_the_rise() {
        let mut s = Sim::new(&[
            "..........",
            "..........",
            "..........",
            "..........",
            "##########",
            "..........",
            "S.........",
            "##########",
        ]);
        s.settle();
        let mut bumped = false;
        for _ in 0..40 {
            s.step(JUMP);
            if s.p.vel.y == 0.0 && !s.p.on_ground {
                bumped = true;
                break;
            }
        }
        assert!(bumped, "should stop rising at the ceiling");
        near(s.p.pos.y, 80.0, 1e-3); // flush under the ceiling row (bottom at y = 80)
        s.step(JUMP);
        assert!(s.p.vel.y > 0.0, "starts falling right away");
    }

    // ---- tiers, damage, growth

    #[test]
    fn hurt_steps_down_one_tier_at_a_time_and_small_dies() {
        let mut s = Sim::flat(10);
        s.settle();
        let t = s.t;
        s.p.set_tier(Tier::Powered);
        assert_eq!(s.p.hurt(&t), Hurt::Shrunk);
        assert_eq!(s.p.tier, Tier::Big);
        s.run(t.hurt_invuln_frames as usize, NONE);
        assert_eq!(s.p.hurt(&t), Hurt::Shrunk);
        assert_eq!(s.p.tier, Tier::Small);
        s.run(t.hurt_invuln_frames as usize, NONE);
        assert_eq!(s.p.hurt(&t), Hurt::Died);
    }

    #[test]
    fn invulnerability_blocks_hits_for_exactly_the_window() {
        let mut s = Sim::flat(10);
        s.settle();
        let t = s.t;
        s.p.set_tier(Tier::Powered);
        assert_eq!(s.p.hurt(&t), Hurt::Shrunk);
        s.run(t.hurt_invuln_frames as usize - 1, NONE);
        assert_eq!(s.p.hurt(&t), Hurt::Ignored, "last invulnerable frame");
        assert!(s.p.invuln_frames() > 0);
        s.step(NONE);
        assert_eq!(s.p.invuln_frames(), 0);
        assert_eq!(s.p.hurt(&t), Hurt::Shrunk, "window over");
    }

    #[test]
    fn a_small_player_has_no_invulnerability_to_lose() {
        let mut s = Sim::flat(10);
        s.settle();
        let t = s.t;
        assert_eq!(s.p.hurt(&t), Hurt::Died);
        assert_eq!(s.p.hurt(&t), Hurt::Died);
    }

    #[test]
    fn hitbox_sizes_follow_tier_and_feet_stay_put() {
        let mut s = Sim::flat(10);
        s.settle();
        let feet = s.p.pos.y + s.p.size.y;
        assert_eq!(s.p.size, Vec2::new(14.0, 16.0));
        s.p.set_tier(Tier::Big);
        s.step(NONE);
        assert_eq!(s.p.size, Vec2::new(14.0, 24.0));
        assert_eq!(s.p.pos.y + s.p.size.y, feet);
        s.p.set_tier(Tier::Powered);
        s.step(NONE);
        assert_eq!(s.p.size, Vec2::new(14.0, 24.0), "Powered is as tall as Big");
        s.p.set_tier(Tier::Big);
        assert_eq!(s.p.size.y, 24.0);
        s.p.set_tier(Tier::Small);
        assert_eq!(s.p.size, Vec2::new(14.0, 16.0), "shrinking is immediate");
        assert_eq!(s.p.pos.y + s.p.size.y, feet);
        s.step(NONE);
        assert!(s.p.on_ground);
    }

    #[test]
    fn ducking_lowers_the_hitbox_keeps_the_feet_and_slows_walking() {
        for tier in [Tier::Small, Tier::Big, Tier::Powered] {
            let mut s = Sim::flat(10);
            s.p.set_tier(tier);
            s.settle();
            let feet = s.p.pos.y + s.p.size.y;
            s.step(DOWN);
            assert!(s.p.is_ducking());
            assert_eq!(s.p.size, Vec2::new(14.0, DUCK_HEIGHT), "{tier:?}");
            assert_eq!(s.p.pos.y + s.p.size.y, feet, "feet stay put");
            // Walking while ducking is slower.
            s.run(
                60,
                Input {
                    right: true,
                    down: true,
                    ..NONE
                },
            );
            near(s.p.vel.x, s.t.walk_speed * s.t.duck_speed_factor, 0.01);
            // Releasing stands back up to the full hitbox.
            s.step(NONE);
            assert!(!s.p.is_ducking());
            assert_eq!(s.p.size, tier.size());
            assert_eq!(s.p.pos.y + s.p.size.y, feet);
        }
    }

    #[test]
    fn a_big_hero_fits_a_one_tile_tunnel_only_when_ducking() {
        // A one-tile tunnel under cols 4-9; the hero starts to its left, Big.
        let rows = ["....######....", "S.............", "##############"];
        let mut s = Sim::new(&rows);
        s.p.set_tier(Tier::Big);
        s.settle();
        // Standing and walking right: stopped by the tunnel mouth.
        s.run(120, RIGHT);
        assert!(s.p.pos.x < 5.0 * 16.0, "blocked at {}", s.p.pos.x);
        // Ducking and walking right: through to the far side.
        let mut s = Sim::new(&rows);
        s.p.set_tier(Tier::Big);
        s.settle();
        s.run(10, DOWN);
        s.run(
            400,
            Input {
                right: true,
                down: true,
                ..NONE
            },
        );
        assert!(s.p.pos.x > 10.0 * 16.0, "got through to {}", s.p.pos.x);
        assert!(!overlaps_solid(&s.map, s.p.aabb()));
    }

    #[test]
    fn the_hero_stays_low_under_a_ceiling_and_cannot_jump_there() {
        let mut s = Sim::new(&["..######..", "S.........", "##########"]);
        s.p.set_tier(Tier::Big);
        s.settle();
        s.run(10, DOWN);
        s.run(
            60,
            Input {
                right: true,
                down: true,
                ..NONE
            },
        );
        assert!(s.p.pos.x > 2.0 * 16.0, "under the ceiling");
        // Letting go of S in the tunnel keeps the crouch (no room), and Space does nothing.
        s.step(NONE);
        assert!(s.p.is_ducking(), "no headroom to stand");
        s.step(JUMP);
        s.step(JUMP);
        assert!(s.p.on_ground && s.p.vel.y >= 0.0, "no jump inside a tunnel");
        assert!(!overlaps_solid(&s.map, s.p.aabb()));
        // Out in the open it stands, and Space then jumps.
        s.run(200, RIGHT);
        assert!(!s.p.is_ducking(), "stood up in the open");
        s.run(30, NONE);
        s.step(JUMP);
        assert!(s.p.vel.y < 0.0);
    }

    const POUND: Input = Input {
        down: true,
        jump: true,
        ..NONE
    };

    /// A hero high above the floor, falling (coyote time long gone).
    fn falling() -> Sim {
        let mut s = Sim::flat(14);
        s.p.pos.y -= 70.0;
        s.run(12, NONE);
        assert!(!s.p.on_ground);
        s
    }

    #[test]
    fn s_plus_a_fresh_space_press_in_the_air_starts_a_fast_drop_with_no_steering() {
        let mut s = falling();
        let ev = s.step(POUND);
        assert!(ev.pound_started && s.p.is_pounding());
        assert!(
            s.p.vel.y >= s.t.pound_speed - 0.01,
            "dropping at {}",
            s.p.vel.y
        );
        assert!(
            s.p.vel.y > s.t.max_fall,
            "faster than ordinary terminal speed"
        );
        let x = s.p.pos.x;
        s.run(
            3,
            Input {
                right: true,
                ..POUND
            },
        );
        assert_eq!(s.p.pos.x, x, "no steering while pounding");
        let mut landed = false;
        for _ in 0..40 {
            landed |= s.step(DOWN).pound_landed;
            if landed {
                break;
            }
        }
        assert!(landed && !s.p.is_pounding() && s.p.on_ground);
    }

    #[test]
    fn a_pound_needs_s_a_new_press_and_the_air() {
        // Space held from before: not a new press.
        let mut s = falling();
        s.step(Input { jump: true, ..NONE });
        let ev = s.step(POUND);
        assert!(!ev.pound_started, "Space was already down");
        // S not held: nothing.
        let mut s = falling();
        assert!(!s.step(JUMP).pound_started);
        // On the ground: an ordinary jump, not a pound.
        let mut s = Sim::flat(10);
        s.settle();
        let ev = s.step(POUND);
        assert!(!ev.pound_started && ev.jumped);
        // Within coyote time after a ledge: still an ordinary jump.
        let mut s = Sim::new(&["S.......", "####....", "........", "........", "########"]);
        s.settle();
        for _ in 0..200 {
            s.step(RIGHT);
            if !s.p.on_ground {
                break;
            }
        }
        assert!(!s.p.on_ground, "walked off the ledge");
        let ev = s.step(POUND);
        assert!(!ev.pound_started && ev.jumped, "coyote jump wins");
    }

    #[test]
    fn a_pound_does_not_buffer_a_jump_for_the_landing() {
        let mut s = Sim::flat(8);
        s.p.pos.y -= 20.0;
        s.run(12, NONE);
        let ev = s.step(POUND);
        assert!(ev.pound_started);
        for _ in 0..30 {
            s.step(DOWN);
            if s.p.on_ground {
                break;
            }
        }
        assert!(s.p.on_ground);
        s.step(DOWN);
        assert!(s.p.on_ground, "landing did not trigger a jump");
    }

    // ---- Swimming

    /// A pool eight tiles deep with a ledge flush with its surface on the right; the hero
    /// starts at the surface, a little left of the middle.
    fn pool() -> Sim {
        Sim::new(&[
            "..............",
            "..............",
            "......S.......",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "%%%%%%%%%%%%##",
            "##############",
        ])
    }

    #[test]
    fn water_buoys_you_up_slows_the_sink_and_hurts_nobody() {
        let mut s = pool();
        let mut splashes = 0;
        let mut max_vy = 0.0f32;
        for _ in 0..200 {
            let ev = s.step(NONE);
            splashes += u32::from(ev.splashed);
            if s.p.is_swimming() {
                max_vy = max_vy.max(s.p.vel.y);
            }
        }
        assert_eq!(splashes, 1, "one splash going in");
        assert!(s.p.is_swimming());
        assert!(max_vy <= s.t.swim_max_fall + 0.01, "sinks gently: {max_vy}");
        assert!(s.p.on_ground, "ends up resting on the bed");
    }

    #[test]
    fn jump_is_a_stroke_and_holding_it_keeps_stroking() {
        let mut s = pool();
        s.run(120, NONE);
        let y0 = s.p.pos.y;
        let ev = s.step(JUMP);
        assert!(ev.stroked && !ev.jumped);
        near(s.p.vel.y, -s.t.swim_stroke + s.t.swim_gravity / 60.0, 1.0);
        // Held, it strokes again every swim_repeat frames and keeps climbing.
        let mut strokes = 1;
        for _ in 0..40 {
            strokes += u32::from(s.step(JUMP).stroked);
        }
        assert!(strokes >= 3, "{strokes} strokes in 41 frames");
        assert!(s.p.pos.y < y0 - 24.0, "swam up {}", y0 - s.p.pos.y);
    }

    #[test]
    fn swimming_is_slower_than_walking() {
        let mut s = pool();
        s.run(120, NONE);
        s.run(30, RIGHT);
        near(s.p.vel.x, s.t.walk_speed * s.t.swim_speed_factor, 0.5);
    }

    #[test]
    fn every_size_of_hero_can_stroke_out_onto_a_ledge_level_with_the_surface() {
        for tier in [Tier::Small, Tier::Big, Tier::Powered] {
            let mut s = pool();
            s.p.set_tier(tier);
            s.run(150, NONE);
            // Swim to the right wall and stroke up while pushing against it.
            let mut out = false;
            for _ in 0..400 {
                s.step(Input {
                    right: true,
                    jump: true,
                    ..NONE
                });
                if s.p.pos.x > 12.0 * 16.0 && s.p.on_ground && !s.p.is_swimming() {
                    out = true;
                    break;
                }
            }
            assert!(out, "{tier:?} could not climb out");
        }
    }

    #[test]
    fn there_is_no_ground_pound_or_glide_in_water() {
        let mut s = pool();
        s.p.give_umbrella();
        s.run(30, NONE);
        assert!(!s.p.is_gliding());
        let ev = s.step(Input {
            down: true,
            jump: true,
            ..NONE
        });
        assert!(!ev.pound_started);
    }

    /// A hero with an umbrella high above the floor, already falling.
    fn gliding_hero() -> Sim {
        let mut s = falling();
        s.p.give_umbrella();
        s
    }

    #[test]
    fn holding_space_with_an_umbrella_floats_down_slowly() {
        let mut s = gliding_hero();
        let ev = s.step(Input { jump: true, ..NONE });
        assert!(ev.glide_started && s.p.is_gliding());
        s.run(10, Input { jump: true, ..NONE });
        near(s.p.vel.y, s.t.glide_fall, 0.01);
        // Without holding Space it just falls.
        let mut s = gliding_hero();
        s.run(10, NONE);
        assert!(!s.p.is_gliding() && s.p.vel.y > s.t.glide_fall * 2.0);
        // Without the umbrella holding Space does nothing special.
        let mut s = falling();
        s.run(10, Input { jump: true, ..NONE });
        assert!(!s.p.is_gliding() && s.p.vel.y > s.t.glide_fall * 2.0);
    }

    #[test]
    fn a_glide_is_only_for_falling_not_for_the_jump_up_or_the_ground() {
        let mut s = Sim::flat(10);
        s.p.give_umbrella();
        s.settle();
        let ev = s.step(JUMP);
        assert!(
            ev.jumped && !s.p.is_gliding(),
            "the leap itself is a normal jump"
        );
        s.run(3, JUMP);
        assert!(s.p.vel.y < 0.0 && !s.p.is_gliding(), "still rising");
        // Letting go and landing ends it; the pound beats the glide.
        let mut s = gliding_hero();
        s.step(Input { jump: true, ..NONE });
        let ev = s.step(Input {
            jump: true,
            down: true,
            ..NONE
        });
        assert!(!ev.pound_started, "Space was already held");
        let mut s = gliding_hero();
        let ev = s.step(POUND);
        assert!(ev.pound_started && !s.p.is_gliding());
    }

    #[test]
    fn a_hit_costs_the_umbrella_first_and_keeps_the_tier() {
        let mut s = Sim::flat(10);
        s.p.set_tier(Tier::Big);
        s.p.give_umbrella();
        s.settle();
        assert_eq!(s.p.hurt(&s.t), Hurt::Shrunk);
        assert!(!s.p.has_umbrella());
        assert_eq!(s.p.tier, Tier::Big, "the tier survived");
        assert!(s.p.invuln_frames() > 0);
        // Out of invulnerability, the next hit takes the tier as usual.
        s.run(100, NONE);
        assert_eq!(s.p.hurt(&s.t), Hurt::Shrunk);
        assert_eq!(s.p.tier, Tier::Small);
        // A Small hero with an umbrella survives one hit, and not two.
        let mut s = Sim::flat(10);
        s.p.give_umbrella();
        s.settle();
        assert_eq!(s.p.hurt(&s.t), Hurt::Shrunk);
        s.run(100, NONE);
        assert_eq!(s.p.hurt(&s.t), Hurt::Died);
    }

    #[test]
    fn jumping_from_a_crouch_stands_up_and_leaps() {
        let mut s = Sim::flat(10);
        s.settle();
        s.step(DOWN);
        assert!(s.p.is_ducking());
        s.step(Input {
            jump: true,
            down: true,
            ..NONE
        });
        assert!(!s.p.is_ducking());
        assert!(s.p.vel.y < 0.0, "left the ground");
    }

    #[test]
    fn growing_waits_for_headroom_instead_of_clipping_the_ceiling() {
        // A 1-tile-high corridor under cols 0-3 (x 0..64), open sky beyond.
        let mut s = Sim::new(&["####....", "S.......", "########"]);
        s.settle();
        s.p.set_tier(Tier::Big);
        s.run(5, NONE);
        assert_eq!(s.p.size.y, 16.0, "no room yet");
        assert!(!overlaps_solid(&s.map, s.p.aabb()));
        s.run(80, RIGHT); // walk out from under the ceiling
        assert_eq!(s.p.size.y, 24.0, "grew as soon as there was room");
        assert!(!overlaps_solid(&s.map, s.p.aabb()));
        assert!(s.p.on_ground);
    }

    #[test]
    fn tier_helpers() {
        assert_eq!(Tier::Small.up(), Tier::Big);
        assert_eq!(Tier::Powered.up(), Tier::Powered);
        assert_eq!(Tier::Small.down(), Tier::Small);
        assert_eq!(Tier::Powered.down(), Tier::Big);
        assert_eq!(Tier::Powered.cycle().cycle(), Tier::Big);
        assert!(Tier::Small < Tier::Big && Tier::Big < Tier::Powered);
    }

    // ---- web slow

    fn top_speed_after(s: &mut Sim, frames: usize) -> f32 {
        s.run(frames, RIGHT);
        s.p.vel.x
    }

    #[test]
    fn a_web_halves_walking_speed_and_expires_exactly_on_time() {
        let mut s = Sim::flat(60);
        s.settle();
        let t = s.t;
        s.p.slow_for(t.slow_frames);
        let slowed = top_speed_after(&mut s, 30);
        assert!(
            (slowed - t.walk_speed * 0.5).abs() < 0.01,
            "slowed to {slowed}"
        );
        // Hold right until the web wears off (30 frames already spent).
        s.run(t.slow_frames as usize - 30 - 1, RIGHT);
        assert!(s.p.slow_frames() > 0, "still webbed on the last frame");
        s.step(RIGHT);
        assert_eq!(s.p.slow_frames(), 0);
        s.run(30, RIGHT);
        assert!(
            (s.p.vel.x - t.walk_speed).abs() < 0.01,
            "full speed again: {}",
            s.p.vel.x
        );
    }

    #[test]
    fn a_second_web_refreshes_instead_of_stacking() {
        let mut s = Sim::flat(10);
        s.settle();
        let t = s.t;
        s.p.slow_for(t.slow_frames);
        s.run(100, NONE);
        s.p.slow_for(t.slow_frames);
        assert_eq!(
            s.p.slow_frames(),
            t.slow_frames,
            "back to full, not 120 + 20"
        );
        s.run(t.slow_frames as usize, NONE);
        assert_eq!(s.p.slow_frames(), 0);
    }

    #[test]
    fn a_web_does_not_change_jump_height() {
        let apex = |slowed: bool| {
            let mut s = Sim::flat(10);
            s.settle();
            if slowed {
                s.p.slow_for(120);
            }
            let ground = s.p.pos.y;
            let mut top = ground;
            s.step(JUMP);
            for _ in 0..80 {
                s.step(JUMP);
                top = top.min(s.p.pos.y);
            }
            ground - top
        };
        assert_eq!(apex(true), apex(false));
    }

    // ---- one-way platforms

    #[test]
    fn can_jump_up_through_an_awning_and_land_on_it() {
        let mut s = Sim::new(&[
            "..........",
            "..........",
            "..........",
            "..........",
            "..====....",
            "..........",
            "..........",
            "S.........",
            "##########",
        ]);
        s.settle();
        s.run(3, RIGHT); // move under the awning (cols 2-5 = x 32..96)
        for _ in 0..45 {
            s.step(Input {
                jump: true,
                ..RIGHT
            });
        }
        // After rising through it and falling back, we should be standing on it (top y = 64).
        s.run(120, RIGHT);
        assert!(s.p.on_ground);
        let standing = s.p.pos.y + s.p.size.y;
        assert!(
            standing == 64.0 || standing == 128.0,
            "standing at {standing}"
        );
    }
}
