//! Deterministic original Rift Station simulation: vertical geometry, lift,
//! hitscan combat, pickups and deterministic input replay.
use crate::audio::SoundEvent;
use crate::types::{Camera, CubeInstance, FrameView, Phase, PlayerInput, RuntimeStats};
use sha2::{Digest as ShaDigestTrait, Sha256 as StateSha256};
use std::f32::consts::PI;

/// A transient gameplay sound with world-space origin for listener-relative mixing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioCue {
    pub event: SoundEvent,
    pub position: [f32; 3],
}

const TICK: f32 = 1.0 / 60.0;
const PLAYER_RADIUS: f32 = 0.28;
const PLAYER_HEIGHT: f32 = 1.72;
const EYE: f32 = 1.55;
const STEP: f32 = 0.34;
const LIFT_TOP: f32 = 3.0;

#[derive(Clone, Copy)]
struct Enemy {
    x: f32,
    y: f32,
    z: f32,
    hp: i32,
    attack: f32,
}
#[derive(Clone, Copy)]
struct Pickup {
    x: f32,
    y: f32,
    z: f32,
    kind: u8,
    taken: bool,
}
#[derive(Clone, Copy)]
struct Solid {
    min: [f32; 3],
    max: [f32; 3],
}

impl Solid {
    fn new(min: [f32; 3], max: [f32; 3]) -> Self {
        Self { min, max }
    }
}

/// In-process deterministic gameplay state. Calls to `step` accumulate into 60 Hz ticks.
pub struct Game {
    seed: u64,
    phase: Phase,
    x: f32,
    y: f32,
    z: f32,
    vy: f32,
    yaw: f32,
    pitch: f32,
    on_ground: bool,
    health: i32,
    ammo: u32,
    cells: u8,
    lift: bool,
    lift_y: f32,
    enemies: Vec<Enemy>,
    pickups: Vec<Pickup>,
    stats: RuntimeStats,
    accumulator: f32,
    hurt: f32,
    marker: f32,
    message: String,
    message_time: f32,
    cooldown: f32,
    pending_audio: Vec<AudioCue>,
}

impl Game {
    /// SHA-256 fingerprint of the complete deterministic gameplay state.
    pub fn state_digest(&self) -> String {
        let mut d = StateSha256::new();
        macro_rules! u {
            ($v:expr) => {
                d.update(($v as u64).to_le_bytes())
            };
        }
        macro_rules! f {
            ($v:expr) => {
                d.update(($v).to_bits().to_le_bytes())
            };
        }
        u!(self.seed);
        u!(self.phase as u64);
        for v in [
            self.x,
            self.y,
            self.z,
            self.vy,
            self.yaw,
            self.pitch,
            self.lift_y,
            self.accumulator,
            self.hurt,
            self.marker,
            self.message_time,
            self.cooldown,
        ] {
            f!(v);
        }
        u!(self.on_ground);
        u!(self.health);
        u!(self.ammo);
        u!(self.cells);
        u!(self.lift as u64);
        d.update((self.message.len() as u64).to_le_bytes());
        d.update(self.message.as_bytes());
        self.stats.hash_into(&mut d);
        u!(self.enemies.len() as u64);
        for e in &self.enemies {
            f!(e.x);
            f!(e.y);
            f!(e.z);
            u!(e.hp);
            f!(e.attack);
        }
        u!(self.pickups.len() as u64);
        for p in &self.pickups {
            f!(p.x);
            f!(p.y);
            f!(p.z);
            u!(p.kind);
            u!(p.taken);
        }
        format!("{:x}", d.finalize())
    }
    pub fn new(seed: u64) -> Self {
        let mut g = Self {
            seed,
            phase: Phase::Playing,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vy: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            on_ground: true,
            health: 100,
            ammo: 24,
            cells: 0,
            lift: false,
            lift_y: 0.0,
            enemies: vec![],
            pickups: vec![],
            stats: RuntimeStats::default(),
            accumulator: 0.0,
            hurt: 0.0,
            marker: 0.0,
            message: String::new(),
            message_time: 0.0,
            cooldown: 0.0,
            pending_audio: Vec::new(),
        };
        g.reset(seed);
        g
    }

    pub fn reset(&mut self, seed: u64) {
        self.seed = seed;
        self.phase = Phase::Playing;
        self.x = 0.0;
        self.y = 0.0;
        self.z = 0.0;
        self.vy = 0.0;
        self.yaw = 0.0;
        self.pitch = 0.0;
        self.on_ground = true;
        self.health = 100;
        self.ammo = 24;
        self.cells = 0;
        self.lift = false;
        self.lift_y = 0.0;
        self.accumulator = 0.0;
        self.hurt = 0.0;
        self.marker = 0.0;
        self.message = "Collect two cells, power the lift, reach the upper extraction.".into();
        self.message_time = 5.0;
        self.cooldown = 0.0;
        self.pending_audio.clear();
        self.enemies = vec![
            Enemy {
                x: 1.8,
                y: 0.0,
                z: 5.0,
                hp: 40,
                attack: 0.7,
            },
            Enemy {
                x: -3.0,
                y: 3.0,
                z: 13.8,
                hp: 40,
                attack: 0.5,
            },
        ];
        self.pickups = vec![
            Pickup {
                x: -3.0,
                y: 0.0,
                z: 4.0,
                kind: 0,
                taken: false,
            },
            Pickup {
                x: 3.0,
                y: 3.0,
                z: 14.2,
                kind: 0,
                taken: false,
            },
            Pickup {
                x: 0.0,
                y: 0.0,
                z: 2.0,
                kind: 1,
                taken: false,
            },
            Pickup {
                x: 4.2,
                y: 0.0,
                z: 2.2,
                kind: 2,
                taken: false,
            },
        ];
        self.stats = RuntimeStats::default();
        self.stats.checkpoint_hash = self.hash();
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn stats(&self) -> RuntimeStats {
        let mut result = self.stats;
        result.checkpoint_hash = self.hash();
        result
    }

    /// Drain gameplay-generated sound events since the previous simulation step.
    pub fn take_audio(&mut self) -> Vec<AudioCue> {
        std::mem::take(&mut self.pending_audio)
    }

    fn cue(&mut self, event: SoundEvent, position: [f32; 3]) {
        if self.pending_audio.len() < 32 {
            self.pending_audio.push(AudioCue { event, position });
        }
    }

    pub fn step(&mut self, input: PlayerInput, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let input = input.sanitized();
        if self.phase != Phase::Playing {
            if input.interact {
                let seed = self.seed;
                self.reset(seed);
            }
            return;
        }
        self.accumulator = (self.accumulator + dt.min(0.25)).min(0.5);
        while self.accumulator + 1e-6 >= TICK {
            self.tick(input);
            self.accumulator -= TICK;
        }
    }

    fn solids(&self) -> [Solid; 9] {
        [
            // Walkable bridge over the ground atrium and two side decks around the lift opening.
            Solid::new([-4.8, 2.80, 6.0], [4.8, 3.05, 10.5]),
            Solid::new([-5.5, 2.80, 10.5], [-1.08, 3.05, 16.5]),
            Solid::new([1.08, 2.80, 10.5], [6.72, 3.05, 16.5]),
            Solid::new([-1.08, 2.80, 13.0], [1.08, 3.05, 16.5]),
            Solid::new([-1.8, 2.80, 16.5], [1.8, 3.05, 19.0]),
            // Lift platform (solid sides when raised; its top is supporting terrain).
            Solid::new(
                [-1.0, self.lift_y - 0.16, 10.9],
                [1.0, self.lift_y.max(0.02), 13.0],
            ),
            // Lift console and two structural pillars.
            Solid::new([1.65, 0.0, 11.45], [2.05, 1.05, 11.85]),
            Solid::new([-6.0, 0.0, 10.5], [-5.6, 2.8, 10.9]),
            Solid::new([5.6, 0.0, 10.5], [6.0, 2.8, 10.9]),
        ]
    }

    fn ramp_height(x: f32, z: f32) -> Option<f32> {
        if (5.5..=6.72).contains(&x) && (6.0..=10.5).contains(&z) {
            Some(((z - 6.0) / 4.5 * 3.0).clamp(0.0, 3.0))
        } else {
            None
        }
    }

    fn blocked(&self, x: f32, z: f32, feet: f32) -> bool {
        if x.abs() > 6.72 - PLAYER_RADIUS || z < -3.7 + PLAYER_RADIUS || z > 19.0 - PLAYER_RADIUS {
            return true;
        }
        let head = feet + PLAYER_HEIGHT;
        self.solids().iter().any(|s| {
            x + PLAYER_RADIUS > s.min[0]
                && x - PLAYER_RADIUS < s.max[0]
                && z + PLAYER_RADIUS > s.min[2]
                && z - PLAYER_RADIUS < s.max[2]
                && head > s.min[1] + 0.03
                && feet + STEP < s.max[1]
        })
    }

    /// Highest walkable surface at x,z not more than `max_height` above the feet.
    fn support(&self, x: f32, z: f32, max_height: f32) -> f32 {
        let mut floor = 0.0f32;
        if let Some(ramp) = Self::ramp_height(x, z) {
            if ramp <= max_height {
                floor = floor.max(ramp);
            }
        }
        for s in self.solids() {
            if x > s.min[0] - 0.06
                && x < s.max[0] + 0.06
                && z > s.min[2] - 0.06
                && z < s.max[2] + 0.06
                && s.max[1] <= max_height
            {
                floor = floor.max(s.max[1]);
            }
        }
        floor
    }

    fn ceiling(&self, x: f32, z: f32, feet: f32) -> Option<f32> {
        self.solids()
            .iter()
            .filter(|s| {
                x + PLAYER_RADIUS > s.min[0]
                    && x - PLAYER_RADIUS < s.max[0]
                    && z + PLAYER_RADIUS > s.min[2]
                    && z - PLAYER_RADIUS < s.max[2]
                    && s.min[1] >= feet + 0.08
            })
            .map(|s| s.min[1])
            .fold(None, |a: Option<f32>, b| Some(a.map_or(b, |v| v.min(b))))
    }

    fn tick(&mut self, i: PlayerInput) {
        self.stats.sim_ticks += 1;
        let dt = TICK;
        self.yaw = wrap(self.yaw + i.turn * dt + i.look_dx * 0.003);
        self.pitch = (self.pitch - i.look_dy * 0.003).clamp(-1.35, 1.35);
        self.hurt = (self.hurt - dt).max(0.0);
        self.marker = (self.marker - dt).max(0.0);
        self.message_time = (self.message_time - dt).max(0.0);
        self.cooldown = (self.cooldown - dt).max(0.0);

        let (sy, cy) = self.yaw.sin_cos();
        let speed = if i.sprint { 5.6 } else { 4.0 };
        let dx = (i.move_x * cy + i.move_z * sy) * speed * dt;
        let dz = (i.move_z * cy - i.move_x * sy) * speed * dt;
        self.move_player(dx, dz);

        // Ramp climbing and vertical support: stand on decks/lift, slide down when leaving.
        let support = self.support(self.x, self.z, self.y + STEP);
        if self.on_ground {
            if support >= self.y - 0.10 {
                self.y = support;
                self.vy = 0.0;
            } else {
                self.on_ground = false;
            }
        }
        if i.jump && self.on_ground {
            self.vy = 6.0;
            self.on_ground = false;
        }
        if !self.on_ground {
            let old_head = self.y + PLAYER_HEIGHT;
            self.vy -= 18.0 * dt;
            let next = self.y + self.vy * dt;
            let landing = self.support(self.x, self.z, self.y + 0.06);
            if self.vy <= 0.0 && next <= landing {
                self.y = landing;
                self.vy = 0.0;
                self.on_ground = true;
            } else {
                if self.vy > 0.0 {
                    if let Some(ceiling) = self.ceiling(self.x, self.z, self.y) {
                        if next + PLAYER_HEIGHT > ceiling && old_head <= ceiling + 0.01 {
                            self.y = ceiling - PLAYER_HEIGHT;
                            self.vy = 0.0;
                        } else {
                            self.y = next;
                        }
                    } else {
                        self.y = next;
                    }
                } else {
                    self.y = next;
                }
            }
        }

        if i.interact {
            // Console is beside the lift; a rider can reach it from the platform as well.
            if !self.lift
                && self.y < 0.8
                && (self.x - 1.85).powi(2) + (self.z - 11.65).powi(2) < 2.5f32.powi(2)
            {
                self.lift = true;
                self.stats.switches += 1;
                self.cue(SoundEvent::Switch, [1.85, 1.08, 11.65]);
                self.cue(SoundEvent::Lift, [0.0, 0.4, 11.95]);
                self.say("Lift powered. Ride it to the upper deck.", 3.0);
            }
            if (self.x.abs() < 1.7) && (16.5..19.0).contains(&self.z) && self.y > 2.8 {
                if self.cells >= 2 && self.lift {
                    self.phase = Phase::Won;
                    self.stats.level_completions += 1;
                    self.cue(SoundEvent::Exit, [0.0, 3.6, 18.8]);
                } else {
                    self.say("Exit sealed: collect two cells and activate the lift.", 2.2);
                }
            }
        }
        if self.lift {
            self.lift_y = (self.lift_y + dt * 2.0).min(LIFT_TOP);
        }

        for n in 0..self.pickups.len() {
            let p = self.pickups[n];
            if !p.taken
                && (self.x - p.x).powi(2) + (self.z - p.z).powi(2) < 0.9
                && (self.y - p.y).abs() < 1.0
            {
                self.pickups[n].taken = true;
                self.stats.pickups += 1;
                match p.kind {
                    0 => {
                        self.cells = self.cells.saturating_add(1);
                        self.message = "Energy cell secured.".into();
                    }
                    1 => {
                        self.ammo = self.ammo.saturating_add(12);
                        self.message = "Ammunition cache: +12 rounds.".into();
                    }
                    _ => {
                        self.health = (self.health + 35).min(100);
                        self.message = "Repair gel restored suit integrity.".into();
                    }
                }
                self.message_time = 1.8;
                self.cue(SoundEvent::Pickup, [p.x, p.y + 0.4, p.z]);
            }
        }

        if i.fire && self.cooldown <= 0.0 && self.ammo > 0 {
            self.ammo -= 1;
            self.stats.shots += 1;
            self.cooldown = 0.18;
            let dir = [
                sy * self.pitch.cos(),
                self.pitch.sin(),
                cy * self.pitch.cos(),
            ];
            let eye = [self.x, self.y + EYE, self.z];
            self.cue(SoundEvent::Shot, eye);
            let mut best = 32.0;
            let mut hit = None;
            for (n, e) in self.enemies.iter().enumerate() {
                if e.hp <= 0 {
                    continue;
                }
                let v = [e.x - eye[0], e.y + 0.72 - eye[1], e.z - eye[2]];
                let t = v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2];
                let d2 = v.iter().map(|a| a * a).sum::<f32>() - t * t;
                if t > 0.0 && t < best && d2 < 0.72 {
                    best = t;
                    hit = Some(n);
                }
            }
            if let Some(n) = hit {
                self.stats.hits += 1;
                self.marker = 0.13;
                self.enemies[n].hp -= 20;
                let hit_position = [
                    self.enemies[n].x,
                    self.enemies[n].y + 0.72,
                    self.enemies[n].z,
                ];
                self.cue(SoundEvent::EnemyHit, hit_position);
                if self.enemies[n].hp <= 0 {
                    self.stats.kills += 1;
                    self.cue(SoundEvent::Hit, hit_position);
                }
            }
        }

        let mut damaged_player = false;
        for e in &mut self.enemies {
            if e.hp <= 0 || (self.y - e.y).abs() > 1.3 {
                continue;
            }
            let ex = self.x - e.x;
            let ez = self.z - e.z;
            let d = (ex * ex + ez * ez).sqrt();
            if d > 1.25 && d < 30.0 {
                let next_x = e.x + ex / d * dt * 1.05;
                let next_z = e.z + ez / d * dt * 1.05;
                if !blocked_for_enemy(next_x, next_z, e.y) {
                    e.x = next_x;
                    e.z = next_z;
                }
            } else if d <= 1.25 {
                e.attack -= dt;
                if e.attack <= 0.0 {
                    e.attack = 0.85;
                    self.health -= 8;
                    self.stats.damage_taken += 8;
                    self.hurt = 0.2;
                    damaged_player = true;
                    if self.health <= 0 {
                        self.health = 0;
                        self.phase = Phase::Dead;
                        self.stats.deaths += 1;
                    }
                }
            }
        }
        if damaged_player {
            let position = [self.x, self.y + 1.2, self.z];
            self.cue(SoundEvent::PlayerHurt, position);
        }
    }

    fn move_player(&mut self, dx: f32, dz: f32) {
        // Axis separation lets the player slide along walls and platforms.
        let nx = self.x + dx;
        if !self.blocked(nx, self.z, self.y) {
            self.x = nx;
        }
        let nz = self.z + dz;
        if !self.blocked(self.x, nz, self.y) {
            self.z = nz;
        }
    }

    fn say(&mut self, text: &str, time: f32) {
        self.message = text.into();
        self.message_time = time;
    }

    pub fn view(&self) -> FrameView {
        let mut cubes = Vec::new();
        let mut add = |center: [f32; 3], half: [f32; 3], color: [u8; 3], emissive: f32| {
            cubes.push(CubeInstance::new(center, half, color, emissive));
        };
        // Floor and perimeter shell.
        add([0.0, -0.25, 7.5], [7.0, 0.25, 11.5], [38, 55, 69], 0.0);
        add([-7.2, 2.1, 7.5], [0.2, 2.4, 11.7], [32, 45, 59], 0.0);
        add([7.2, 2.1, 7.5], [0.2, 2.4, 11.7], [32, 45, 59], 0.0);
        add([0.0, 2.1, -4.2], [7.2, 2.4, 0.2], [32, 45, 59], 0.0);
        add([0.0, 2.1, 19.2], [7.2, 2.4, 0.2], [32, 45, 59], 0.0);
        // Ribbed ceiling beams and cold strip lights.
        for z in [-1.0, 3.0, 7.0, 11.0, 15.0] {
            add([0.0, 4.8, z], [7.0, 0.16, 0.14], [46, 63, 77], 0.0);
            add([0.0, 4.55, z], [2.6, 0.07, 0.12], [130, 220, 235], 1.1);
        }
        // Multi-storey walkable geometry: bridge, deck wings, north bridge and extraction.
        add([0.0, 2.925, 8.25], [4.8, 0.125, 2.25], [71, 102, 121], 0.0);
        add([0.0, 2.78, 8.25], [4.65, 0.025, 2.1], [47, 77, 96], 0.08);
        add([-3.29, 2.925, 13.5], [2.21, 0.125, 3.0], [64, 91, 112], 0.0);
        add([3.9, 2.925, 13.5], [2.82, 0.125, 3.0], [64, 91, 112], 0.0);
        add([0.0, 2.925, 14.75], [1.08, 0.125, 1.75], [67, 95, 116], 0.0);
        add([0.0, 2.925, 17.75], [1.8, 0.125, 1.25], [67, 105, 108], 0.1);
        // Handrails on deck edges, distinct cyan markers for navigation.
        for x in [-4.8, -1.08, 1.08, 4.8] {
            add([x, 3.55, 15.2], [0.045, 0.50, 1.3], [76, 113, 132], 0.18);
        }
        add([0.0, 4.05, 18.6], [1.25, 0.08, 0.12], [68, 245, 160], 1.25);
        add([0.0, 1.05, 18.95], [1.2, 0.90, 0.05], [45, 203, 135], 0.75);
        // East service ramp, authored as a walkable slope and drawn as steps.
        for n in 0..10 {
            let t = (n as f32 + 0.5) / 10.0;
            let top = t * 3.0;
            add(
                [6.1, top * 0.5, 6.225 + n as f32 * 0.45],
                [0.61, top * 0.5, 0.225],
                [59, 85, 105],
                0.0,
            );
            add(
                [6.71, top * 0.5 + 0.08, 6.225 + n as f32 * 0.45],
                [0.035, 0.16, 0.225],
                [111, 166, 183],
                0.12,
            );
        }
        // Lift and its console.
        add(
            [0.0, self.lift_y - 0.16, 11.95],
            [1.0, 0.16, 1.05],
            [65, 162, 184],
            if self.lift { 0.65 } else { 0.28 },
        );
        add(
            [0.0, self.lift_y + 0.055, 11.95],
            [0.78, 0.015, 0.82],
            [110, 225, 235],
            0.6,
        );
        add(
            [1.85, 0.53, 11.65],
            [0.20, 0.53, 0.20],
            [112, 136, 151],
            0.0,
        );
        add(
            [1.85, 1.08, 11.65],
            [0.17, 0.035, 0.13],
            if self.lift {
                [95, 255, 170]
            } else {
                [255, 182, 72]
            },
            1.1,
        );
        add(
            [1.85, 0.85, 11.42],
            [0.10, 0.08, 0.015],
            [255, 105, 76],
            0.9,
        );
        // Pickups: cyan cell, amber ammunition, pale repair gel.
        for p in &self.pickups {
            if p.taken {
                continue;
            }
            match p.kind {
                0 => {
                    add(
                        [p.x, p.y + 0.40, p.z],
                        [0.26, 0.28, 0.26],
                        [50, 226, 225],
                        1.0,
                    );
                    add(
                        [p.x, p.y + 0.72, p.z],
                        [0.08, 0.08, 0.08],
                        [190, 255, 250],
                        1.3,
                    );
                }
                1 => {
                    add(
                        [p.x, p.y + 0.24, p.z],
                        [0.31, 0.20, 0.23],
                        [245, 185, 55],
                        0.72,
                    );
                    add(
                        [p.x, p.y + 0.47, p.z],
                        [0.20, 0.055, 0.17],
                        [255, 232, 150],
                        0.9,
                    );
                }
                _ => {
                    add(
                        [p.x, p.y + 0.28, p.z],
                        [0.24, 0.24, 0.20],
                        [220, 236, 226],
                        0.65,
                    );
                    add(
                        [p.x, p.y + 0.31, p.z],
                        [0.19, 0.07, 0.22],
                        [215, 61, 76],
                        0.72,
                    );
                }
            }
        }
        // Hostile units use a tall red silhouette with a bright sensor band.
        for e in &self.enemies {
            if e.hp > 0 {
                add(
                    [e.x, e.y + 0.72, e.z],
                    [0.34, 0.72, 0.34],
                    [184, 57, 65],
                    0.10,
                );
                add(
                    [e.x, e.y + 1.03, e.z],
                    [0.24, 0.09, 0.35],
                    [255, 134, 73],
                    0.8,
                );
                add(
                    [e.x - 0.22, e.y + 0.12, e.z],
                    [0.11, 0.12, 0.30],
                    [93, 48, 76],
                    0.0,
                );
                add(
                    [e.x + 0.22, e.y + 0.12, e.z],
                    [0.11, 0.12, 0.30],
                    [93, 48, 76],
                    0.0,
                );
            }
        }
        // First-person weapon silhouette is attached to the camera; renderer stays game-agnostic.
        let (sy, cy) = self.yaw.sin_cos();
        let right = [cy, 0.0, -sy];
        let pos = [self.x, self.y + EYE, self.z];
        let weapon_x = pos[0] + right[0] * 0.34 + sy * 0.48;
        let weapon_z = pos[2] + right[2] * 0.34 + cy * 0.48;
        add(
            [weapon_x, pos[1] - 0.27, weapon_z],
            [0.13, 0.18, 0.18],
            [63, 82, 104],
            0.0,
        );
        add(
            [weapon_x + sy * 0.26, pos[1] - 0.19, weapon_z + cy * 0.26],
            [0.055, 0.06, 0.27],
            [105, 223, 230],
            0.35,
        );

        FrameView {
            camera: Camera {
                position: pos,
                yaw: self.yaw,
                pitch: self.pitch,
                fov_y_deg: 76.0,
            },
            cubes,
            triangles: Vec::new(),
            health: self.health,
            ammo: self.ammo,
            cells: self.cells,
            phase: self.phase,
            objective: if self.cells < 2 {
                "Collect two energy cells. One is on the upper deck.".into()
            } else if !self.lift {
                "Power the lift console beside the glowing platform.".into()
            } else {
                "Ride the lift and reach Extraction on the upper deck.".into()
            },
            message: if self.message_time > 0.0 {
                self.message.clone()
            } else {
                String::new()
            },
            player_hurt: self.hurt,
            hit_marker: self.marker,
            lift_active: self.lift,
            enemies_remaining: self.enemies.iter().filter(|e| e.hp > 0).count() as u32,
        }
    }

    fn hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        let mut put = |v: u64| {
            h ^= v;
            h = h.wrapping_mul(0x100000001b3);
        };
        for v in [
            self.seed,
            self.stats.sim_ticks,
            self.stats.shots as u64,
            self.stats.hits as u64,
            self.stats.kills as u64,
            self.stats.damage_taken as u64,
            self.stats.pickups as u64,
            self.stats.switches as u64,
            self.stats.deaths as u64,
            self.stats.level_completions as u64,
            self.health as u64,
            self.ammo as u64,
            self.cells as u64,
            self.phase as u64,
            self.lift as u64,
            self.on_ground as u64,
        ] {
            put(v);
        }
        for f in [
            self.x,
            self.y,
            self.z,
            self.vy,
            self.yaw,
            self.pitch,
            self.lift_y,
        ] {
            put(f.to_bits() as u64);
        }
        for e in &self.enemies {
            put(e.hp as u64);
            put(e.x.to_bits() as u64);
            put(e.z.to_bits() as u64);
        }
        for p in &self.pickups {
            put(p.taken as u64);
        }
        h
    }
}

#[cfg(test)]
mod digest_tests {
    use super::*;
    #[test]
    fn fingerprint_covers_hidden_timers_and_enemy_attack_state_but_not_audio() {
        let game = Game::new(7);
        let digest = game.state_digest();
        let mut changed = Game::new(7);
        changed.cooldown += 0.01;
        assert_ne!(digest, changed.state_digest());
        changed = Game::new(7);
        changed.enemies[0].attack += 0.01;
        assert_ne!(digest, changed.state_digest());
        changed = Game::new(7);
        changed.pending_audio.push(AudioCue {
            event: SoundEvent::Shot,
            position: [0.0; 3],
        });
        assert_eq!(digest, changed.state_digest());
    }
}

fn wrap(angle: f32) -> f32 {
    (angle + PI).rem_euclid(2.0 * PI) - PI
}

fn blocked_for_enemy(x: f32, z: f32, y: f32) -> bool {
    if x.abs() > 6.4 || z < -3.4 || z > 18.4 {
        return true;
    }
    // Ground units stay in central atrium; deck units stay on the north slab.
    if y < 1.0 {
        !(z < 6.0 || z > 11.2 || x.abs() > 2.4)
    } else {
        !(z > 13.3 && z < 16.1 && x.abs() < 4.6)
    }
}
