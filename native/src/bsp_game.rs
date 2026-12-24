//! Deterministic gameplay for imported Quake BSP29 maps.
use crate::{
    archive::Archive,
    audio::SoundEvent,
    bsp::{BspMap, Entity},
    game::AudioCue,
    level_geom,
    quake_assets::{BspTextures, QuakePalette},
    types::{Camera, CubeInstance, FrameView, Phase, PlayerInput, RuntimeStats, Triangle},
};
use sha2::{Digest as ShaDigestTrait, Sha256 as StateSha256};
use std::{f32::consts::PI, path::Path};

const TICK: f32 = 1.0 / 60.0;
const SCALE: f32 = 1.0 / 32.0;
const RADIUS: f32 = 0.5;
const HEIGHT: f32 = 1.75;
const EYE: f32 = 1.5;
#[derive(Clone)]
struct Pickup {
    pos: [f32; 3],
    kind: u8,
    taken: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Lift {
    Idle,
    Rising,
    Waiting,
    Returning,
}
#[derive(Clone)]
struct BoxTrigger {
    min: [f32; 3],
    max: [f32; 3],
    kind: u8,
    cooldown: f32,
    touching: bool,
    target: Option<String>,
    value: f32,
    enabled: bool,
    shift: i16,
    label: String,
}
#[derive(Clone)]
pub struct BspGame {
    seed: u64,
    map: BspMap,
    static_tris: Vec<Triangle>,
    model: Vec<Triangle>,
    player: [f32; 3],
    vy: f32,
    yaw: f32,
    pitch: f32,
    phase: Phase,
    health: i32,
    ammo: u32,
    pickups: Vec<Pickup>,
    lift: Lift,
    offset: f32,
    wait: f32,
    travel: f32,
    speed: f32,
    wait_duration: f32,
    door_target: String,
    model_index: Option<usize>,
    triggers: Vec<BoxTrigger>,
    stats: RuntimeStats,
    acc: f32,
    hurt: f32,
    message: String,
    audio: Vec<AudioCue>,
}
fn point(p: [f32; 3]) -> [f32; 3] {
    [p[0] * SCALE, p[2] * SCALE, p[1] * SCALE]
}
fn prop(entity: &Entity, key: &str, default: f32) -> f32 {
    entity
        .get(key)
        .and_then(|raw| raw.parse::<f32>().ok())
        .filter(|value| value.is_finite())
        .unwrap_or(default)
}
pub(crate) fn bounds(e: &Entity) -> Option<([f32; 3], [f32; 3])> {
    // Original fixture trigger volumes use explicit bounds keys; older brush
    // entities may supply both spellings in their source mapping.
    let first = e.get("min").or_else(|| e.get("mins"))?;
    let second = e.get("max").or_else(|| e.get("maxs"))?;
    let parse = |raw: &str| -> Option<[f32; 3]> {
        let values: Vec<f32> = raw
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        if values.len() != 3 || values.iter().any(|value| !value.is_finite()) {
            return None;
        }
        Some(point([values[0], values[1], values[2]]))
    };
    let low = parse(first)?;
    let high = parse(second)?;
    Some((
        [
            low[0].min(high[0]),
            low[1].min(high[1]),
            low[2].min(high[2]),
        ],
        [
            low[0].max(high[0]),
            low[1].max(high[1]),
            low[2].max(high[2]),
        ],
    ))
}
impl BspGame {
    /// SHA-256 fingerprint of dynamic gameplay state; map geometry/assets and audio are excluded.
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
        for v in self.player {
            f!(v);
        }
        for v in [
            self.vy,
            self.yaw,
            self.pitch,
            self.offset,
            self.wait,
            self.travel,
            self.speed,
            self.wait_duration,
            self.acc,
            self.hurt,
        ] {
            f!(v);
        }
        u!(self.health);
        u!(self.ammo);
        u!(self.lift as u64);
        self.stats.hash_into(&mut d);
        d.update((self.message.len() as u64).to_le_bytes());
        d.update(self.message.as_bytes());
        d.update((self.door_target.len() as u64).to_le_bytes());
        d.update(self.door_target.as_bytes());
        u!(self.pickups.len() as u64);
        for p in &self.pickups {
            for v in p.pos {
                f!(v);
            }
            u!(p.kind);
            u!(p.taken);
        }
        u!(self.triggers.len() as u64);
        for t in &self.triggers {
            for v in t.min.into_iter().chain(t.max) {
                f!(v);
            }
            u!(t.kind);
            f!(t.cooldown);
            u!(t.touching);
            u!(t.enabled);
            u!(t.shift);
            f!(t.value);
            match &t.target {
                Some(s) => {
                    u!(1);
                    d.update((s.len() as u64).to_le_bytes());
                    d.update(s.as_bytes());
                }
                None => u!(0),
            }
        }
        format!("{:x}", d.finalize())
    }
    pub fn from_file(path: impl AsRef<Path>, seed: u64) -> Result<Self, String> {
        let map = BspMap::from_bytes(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        Self::from_map(map, seed)
    }
    pub fn from_pak(path: impl AsRef<Path>, entry: &str, seed: u64) -> Result<Self, String> {
        let a = Archive::open(path).map_err(|e| e.to_string())?;
        Self::from_archive(a, entry, seed)
    }
    pub(crate) fn from_archive(a: Archive, entry: &str, seed: u64) -> Result<Self, String> {
        let map = BspMap::from_pak(&a, entry).map_err(|e| e.to_string())?;
        // Resolve optional palette + nested WAD2 resource bundles when packaged.
        if let Some(palette_entry) = a.list().iter().find(|item| {
            item.path
                .as_deref()
                .is_some_and(|path| path.eq_ignore_ascii_case("gfx/palette.lmp"))
        }) {
            let palette_bytes = a
                .read_bounded(palette_entry.index, 768)
                .map_err(|e| e.to_string())?;
            let palette = QuakePalette::from_lmp(palette_bytes).map_err(|e| e.to_string())?;
            if let Some(texture_entry) = a.list().iter().find(|item| {
                item.path
                    .as_deref()
                    .is_some_and(|path| path.to_ascii_lowercase().ends_with(".wad2"))
            }) {
                let name = texture_entry
                    .path
                    .as_deref()
                    .unwrap_or_default()
                    .to_string();
                BspTextures::from_pak_entry(palette, &a, &name).map_err(|e| e.to_string())?;
            }
        }
        Self::from_map(map, seed)
    }
    pub fn from_map(map: BspMap, seed: u64) -> Result<Self, String> {
        let spawn = map.spawn().ok_or("BSP has no info_player_start")?;
        // Resolve the moving brush model and its motion parameters from func_door.
        let mut model_index = None;
        let mut lip = 0.0f32;
        let mut speed = 1.0f32;
        let mut wait_duration = 0.0f32;
        let mut door_target = String::new();
        for entity in &map.entities {
            if entity.get("classname") == Some("func_door") {
                model_index = entity
                    .get("model")
                    .and_then(|value| value.strip_prefix('*'))
                    .and_then(|value| value.parse::<usize>().ok());
                lip = prop(entity, "lip", lip);
                speed = prop(entity, "speed", speed).abs().max(1.0);
                wait_duration = prop(entity, "wait", wait_duration).max(0.0);
                door_target = entity.get("targetname").unwrap_or("").to_string();
                break;
            }
        }
        let model_triangles = model_index
            .and_then(|index| map.triangles_for_model(index))
            .unwrap_or(&[]);
        let raw_model = model_triangles;
        let model_height = raw_model
            .iter()
            .flat_map(|triangle| triangle.points.iter().map(|point| point[2]))
            .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), value| {
                (low.min(value), high.max(value))
            });
        let model_height_units = if model_height.0.is_finite() {
            (model_height.1 - model_height.0).max(0.0)
        } else {
            16.0
        };
        let travel = if lip < 0.0 {
            (model_height_units - lip) * SCALE
        } else {
            (model_height_units - lip).max(0.0) * SCALE
        };
        let model = raw_model
            .iter()
            .map(|triangle| {
                let mut triangle = *triangle;
                for vertex in &mut triangle.points {
                    *vertex = point(*vertex);
                }
                triangle
            })
            .collect();
        let static_tris = map
            .triangles_for_model(0)
            .unwrap_or(&[])
            .iter()
            .map(|triangle| {
                let mut triangle = *triangle;
                for vertex in &mut triangle.points {
                    *vertex = point(*vertex);
                }
                triangle
            })
            .collect();
        let mut pickups = Vec::new();
        let mut triggers = Vec::new();
        for (id, entity) in map.entities.iter().enumerate() {
            match entity.get("classname").unwrap_or("") {
                "item_health" => {
                    if let Some(position) = entity.origin() {
                        pickups.push(Pickup {
                            pos: point(position),
                            kind: 0,
                            taken: false,
                        });
                    }
                }
                "item_shells" => {
                    if let Some(position) = entity.origin() {
                        pickups.push(Pickup {
                            pos: point(position),
                            kind: 1,
                            taken: false,
                        });
                    }
                }
                "trigger_multiple" | "trigger_hurt" | "trigger_changelevel" => {
                    if let Some((min, max)) = bounds(entity) {
                        let kind = match entity.get("classname") {
                            Some("trigger_hurt") => 1,
                            Some("trigger_changelevel") => 2,
                            _ => 0,
                        };
                        triggers.push(BoxTrigger {
                            min,
                            max,
                            kind,
                            cooldown: 0.0,
                            touching: false,
                            target: entity.get("target").map(str::to_string),
                            value: prop(entity, "dmg", 0.0),
                            enabled: true,
                            shift: 0,
                            label: format!(
                                "{id}: {}{}",
                                entity.get("classname").unwrap_or("trigger"),
                                entity
                                    .get("target")
                                    .map(|s| format!(" ({s})"))
                                    .unwrap_or_default()
                            ),
                        });
                    }
                }
                _ => {}
            }
        }
        let mut g = Self {
            seed,
            map,
            static_tris,
            model,
            player: point(spawn.0),
            vy: 0.,
            yaw: (PI / 2. - spawn.1),
            pitch: 0.,
            phase: Phase::Playing,
            health: 100,
            ammo: 12,
            pickups,
            lift: Lift::Idle,
            offset: 0.,
            wait: 0.,
            travel,
            speed: speed * SCALE,
            wait_duration,
            door_target,
            model_index,
            triggers,
            stats: RuntimeStats::default(),
            acc: 0.,
            hurt: 0.,
            message: String::new(),
            audio: vec![],
        };
        g.player[1] -= 24. * SCALE;
        g.stats.checkpoint_hash = g.hash();
        Ok(g)
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn map(&self) -> &BspMap {
        &self.map
    }
    pub fn material_ids(&self) -> Vec<i32> {
        std::iter::once(0)
            .chain(self.model_index)
            .filter_map(|index| self.map.triangle_ranges.get(index))
            .flat_map(|&(start, end)| self.map.triangle_materials[start..end].iter().copied())
            .collect()
    }
    pub fn trigger_labels(&self) -> Vec<String> {
        self.triggers
            .iter()
            .map(|t| {
                format!(
                    "{} [{}] X {:+}",
                    t.label,
                    if t.enabled { "enabled" } else { "disabled" },
                    t.shift
                )
            })
            .collect()
    }
    pub fn toggle(&mut self, index: usize) {
        if let Some(t) = self.triggers.get_mut(index) {
            t.enabled = !t.enabled;
            t.touching = false;
        }
    }
    pub(crate) fn shift(&mut self, index: usize, units: i16) {
        if let Some(t) = self.triggers.get_mut(index) {
            t.shift = units;
        }
    }
    pub fn stats(&self) -> RuntimeStats {
        let mut s = self.stats;
        s.checkpoint_hash = self.hash();
        s
    }
    pub fn take_audio(&mut self) -> Vec<AudioCue> {
        std::mem::take(&mut self.audio)
    }
    pub fn reset(&mut self, seed: u64) {
        if let Ok(mut n) = Self::from_map(self.map.clone(), seed) {
            for (new, old) in n.triggers.iter_mut().zip(&self.triggers) {
                new.enabled = old.enabled;
                new.shift = old.shift;
            }
            std::mem::swap(self, &mut n)
        }
    }
    fn cue(&mut self, event: SoundEvent, p: [f32; 3]) {
        self.audio.push(AudioCue { event, position: p })
    }
    pub fn step(&mut self, input: PlayerInput, dt: f32) {
        if !dt.is_finite() || dt <= 0. {
            return;
        }
        self.acc = (self.acc + dt.min(0.25)).min(0.5);
        while self.acc + 1e-6 >= TICK {
            self.tick(input.sanitized());
            self.acc -= TICK
        }
    }
    fn world(&self) -> Vec<Triangle> {
        let mut v = self.static_tris.clone();
        for t in &self.model {
            let mut t = *t;
            for p in &mut t.points {
                // `offset` is stored in renderer metres: 128 source units = 4 m.
                p[1] += self.offset;
            }
            v.push(t)
        }
        v
    }
    fn tick(&mut self, i: PlayerInput) {
        self.stats.sim_ticks += 1;
        let dt = TICK;
        self.yaw = (self.yaw + i.turn * dt + i.look_dx * 0.003 + PI).rem_euclid(2. * PI) - PI;
        self.pitch = (self.pitch - i.look_dy * 0.003).clamp(-1.35, 1.35);
        self.hurt = (self.hurt - dt).max(0.);
        let (s, c) = self.yaw.sin_cos();
        let speed = 4.;
        let dx = (i.move_x * c + i.move_z * s) * speed * dt;
        let dz = (i.move_z * c - i.move_x * s) * speed * dt;
        self.player[0] += dx;
        self.player[2] += dz;
        let tris = self.world();
        let floor = level_geom::support_height(
            &tris,
            self.player[0],
            self.player[2],
            self.player[1] + 0.34,
            0.34,
        );
        self.vy -= 18. * dt;
        self.player[1] += self.vy * dt;
        if self.player[1] <= floor {
            self.player[1] = floor;
            self.vy = 0.
        }
        if level_geom::blocked_by_triangles(
            &tris,
            self.player[0],
            self.player[2],
            self.player[1],
            RADIUS,
            HEIGHT,
        ) {
            self.player[0] -= dx;
            self.player[2] -= dz;
        }
        if self.player.iter().any(|v| !v.is_finite() || v.abs() > 100.) {
            self.player = [3., 0., 1.5];
            self.vy = 0.
        }
        if self.lift == Lift::Rising {
            self.offset = (self.offset + self.speed * dt).min(self.travel);
            if self.offset >= self.travel - 1e-5 {
                self.lift = Lift::Waiting;
                self.wait = self.wait_duration;
            }
        } else if self.lift == Lift::Waiting {
            self.wait -= dt;
            if self.wait <= 0.0 {
                self.lift = Lift::Returning;
            }
        } else if self.lift == Lift::Returning {
            self.offset = (self.offset - self.speed * dt).max(0.0);
            if self.offset <= 1e-5 {
                self.lift = Lift::Idle;
            }
        }
        for index in 0..self.pickups.len() {
            let pickup = self.pickups[index].clone();
            if !pickup.taken
                && (self.player[0] - pickup.pos[0]).hypot(self.player[2] - pickup.pos[2]) < 0.65
                && (self.player[1] - pickup.pos[1]).abs() < 0.8
            {
                self.pickups[index].taken = true;
                self.stats.pickups += 1;
                if pickup.kind == 0 {
                    self.health = (self.health + 10).min(100);
                    self.message = "Mint kit: +10 health".into();
                } else {
                    self.ammo = (self.ammo + 10).min(60);
                    self.message = "Amber pack: +10 energy cells".into();
                }
                self.cue(SoundEvent::Pickup, pickup.pos);
            }
        }
        let mut sounds: Vec<(SoundEvent, [f32; 3])> = Vec::new();
        for index in 0..self.triggers.len() {
            let trigger = &mut self.triggers[index];
            if !trigger.enabled {
                trigger.touching = false;
                continue;
            }
            trigger.cooldown = (trigger.cooldown - dt).max(0.0);
            let x = self.player[0] - trigger.shift as f32 * SCALE;
            let inside = x >= trigger.min[0]
                && x <= trigger.max[0]
                && self.player[2] >= trigger.min[2]
                && self.player[2] <= trigger.max[2]
                && self.player[1] < trigger.max[1]
                && self.player[1] + HEIGHT > trigger.min[1];
            let matches_target = trigger
                .target
                .as_deref()
                .map_or(self.door_target.is_empty(), |target| {
                    target == self.door_target
                });
            if inside
                && trigger.kind == 0
                && !trigger.touching
                && self.lift == Lift::Idle
                && matches_target
            {
                self.lift = Lift::Rising;
                self.stats.switches += 1;
                sounds.push((SoundEvent::Lift, self.player));
            }
            if inside && trigger.kind == 1 && trigger.cooldown <= 0.0 {
                let damage = trigger.value.round().max(0.0) as i32;
                self.health -= damage;
                self.stats.damage_taken += damage;
                trigger.cooldown = 1.0;
                self.hurt = 0.3;
                sounds.push((SoundEvent::PlayerHurt, self.player));
            }
            if inside && trigger.kind == 2 && self.phase == Phase::Playing {
                self.phase = Phase::Won;
                self.stats.level_completions += 1;
                sounds.push((SoundEvent::Exit, self.player));
            }
            trigger.touching = inside;
        }
        if self.health <= 0 && self.phase == Phase::Playing {
            self.health = 0;
            self.phase = Phase::Dead;
            self.stats.deaths += 1;
        }
        for (event, position) in sounds {
            self.cue(event, position);
        }
    }
    pub fn view(&self) -> FrameView {
        FrameView {
            camera: Camera {
                position: [self.player[0], self.player[1] + EYE, self.player[2]],
                yaw: self.yaw,
                pitch: self.pitch,
                fov_y_deg: 76.,
            },
            cubes: self
                .pickups
                .iter()
                .filter(|p| !p.taken)
                .map(|p| {
                    CubeInstance::new(
                        p.pos,
                        [0.2, 0.2, 0.2],
                        if p.kind == 0 {
                            [102, 241, 160]
                        } else {
                            [255, 181, 66]
                        },
                        0.6,
                    )
                })
                .collect(),
            triangles: self.world(),
            health: self.health,
            ammo: self.ammo,
            cells: 0,
            phase: self.phase,
            objective: "Ride the shuttle to the upper return deck and reach the exit.".into(),
            message: self.message.clone(),
            player_hurt: self.hurt,
            hit_marker: 0.,
            lift_active: self.lift != Lift::Idle,
            enemies_remaining: 0,
        }
    }
    fn hash(&self) -> u64 {
        let mut h = 0xcbf29ce484222325u64;
        for v in [
            self.seed,
            self.stats.sim_ticks,
            self.health as u64,
            self.ammo as u64,
            self.phase as u64,
            self.lift as u64,
        ] {
            h = (h ^ v).wrapping_mul(0x100000001b3)
        }
        for v in [
            self.player[0],
            self.player[1],
            self.player[2],
            self.vy,
            self.yaw,
            self.pitch,
            self.offset,
        ] {
            h = (h ^ v.to_bits() as u64).wrapping_mul(0x100000001b3)
        }
        for p in &self.pickups {
            h = (h ^ p.taken as u64).wrapping_mul(0x100000001b3)
        }
        h
    }
}

#[cfg(test)]
mod digest_tests {
    use super::*;
    #[test]
    fn fingerprint_covers_trigger_cooldown_and_touching_but_not_audio() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/parallax.bsp");
        let Ok(mut game) = BspGame::from_file(path, 7) else {
            return;
        };
        let base = game.state_digest();
        if !game.triggers.is_empty() {
            game.triggers[0].cooldown = 0.25;
            assert_ne!(base, game.state_digest());
            game.triggers[0].cooldown = 0.0;
            game.triggers[0].touching = true;
            assert_ne!(base, game.state_digest());
            game.triggers[0].touching = false;
        }
        game.audio.push(AudioCue {
            event: SoundEvent::Shot,
            position: [0.0; 3],
        });
        assert_eq!(base, game.state_digest());
    }
}
