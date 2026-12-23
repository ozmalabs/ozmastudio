//! Deterministic Relay Lock sector-map gameplay.
use crate::{
    archive::Archive,
    audio::SoundEvent,
    doom_assets::DoomAssets,
    game::AudioCue,
    sector::SectorMap,
    types::{Camera, CubeInstance, FrameView, Phase, PlayerInput, RuntimeStats},
};
use sha2::{Digest as ShaDigestTrait, Sha256 as StateSha256};
use std::{f32::consts::PI, path::Path};

const SCALE: f32 = 1.0 / 32.0;
const RADIUS: f32 = 16.0;
const HEIGHT: f32 = 56.0;
const STEP: f32 = 18.0;
const EYE: f32 = 46.0;
const DT: f32 = 1.0 / 60.0;
// Simplified original rules (map units and seconds); moving sectors, trigger
// geometry, tags and heights are resolved from the imported map instead.
const DOOR_SPEED: f32 = 70.0;
const DOOR_CLEARANCE: f32 = 4.0;
const LIFT_SPEED: f32 = 140.0;
const LIFT_WAIT: f32 = 3.0;

#[derive(Clone)]
struct Actor {
    x: f32,
    y: f32,
    z: f32,
    hp: i32,
    attack: f32,
}
#[derive(Clone)]
struct Item {
    x: f32,
    z: f32,
    kind: u16,
    taken: bool,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lift {
    Idle,
    Lowering,
    Waiting,
    Raising,
}

#[derive(Clone)]
pub struct SectorGame {
    map: SectorMap,
    seed: u64,
    phase: Phase,
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
    pitch: f32,
    hp: i32,
    ammo: u32,
    key: bool,
    items: Vec<Item>,
    actors: Vec<Actor>,
    lift: Lift,
    lift_wait: f32,
    ceiling: f32,
    door_opening: bool,
    stats: RuntimeStats,
    cooldown: f32,
    accumulator: f32,
    hurt: f32,
    marker: f32,
    message: String,
    message_time: f32,
    audio: Vec<AudioCue>,
    prev_x: f32,
    prev_z: f32,
    door_sector: usize,
    door_floor: f32,
    door_high: f32,
    door_position: [f32; 3],
    lift_sector: usize,
    lift_low: f32,
    lift_high: f32,
    lift_trigger_position: [f32; 3],
    exit_position: [f32; 3],
    _assets: Option<DoomAssets>,
    enabled: Vec<bool>,
    trigger_shift: Vec<i16>,
}

fn special_line_position(map: &SectorMap, special: u16) -> Option<[f32; 3]> {
    let line = map.linedefs.iter().find(|line| line.special == special)?;
    let a = map.vertices[line.start];
    let b = map.vertices[line.end];
    let x = (a.x as f32 + b.x as f32) * 0.5;
    let z = (a.y as f32 + b.y as f32) * 0.5;
    let y = map
        .point_sector(x, z)
        .and_then(|sector| map.sectors.get(sector))
        .map_or(0.0, |sector| sector.floor_height as f32);
    Some([x * SCALE, y * SCALE, z * SCALE])
}

impl SectorGame {
    /// SHA-256 fingerprint of dynamic gameplay state; immutable map data and audio are excluded.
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
            self.yaw,
            self.pitch,
            self.lift_wait,
            self.ceiling,
            self.cooldown,
            self.accumulator,
            self.hurt,
            self.marker,
            self.message_time,
            self.prev_x,
            self.prev_z,
        ] {
            f!(v);
        }
        u!(self.hp);
        u!(self.ammo);
        u!(self.key);
        u!(self.lift as u64);
        u!(self.door_opening);
        d.update((self.message.len() as u64).to_le_bytes());
        d.update(self.message.as_bytes());
        self.stats.hash_into(&mut d);
        for sector in &self.map.sectors {
            u!(sector.floor_height);
            u!(sector.ceiling_height);
        }
        for (i, enabled) in self.enabled.iter().enumerate() {
            u!(*enabled);
            u!(self.trigger_shift[i]);
        }
        for item in &self.items {
            f!(item.x);
            f!(item.z);
            u!(item.kind);
            u!(item.taken);
        }
        for actor in &self.actors {
            f!(actor.x);
            f!(actor.y);
            f!(actor.z);
            u!(actor.hp);
            f!(actor.attack);
        }
        format!("{:x}", d.finalize())
    }
    pub fn from_map(map: SectorMap, seed: u64) -> Result<Self, String> {
        Self::build(map, None, seed)
    }
    pub fn from_fixture_pwad(path: impl AsRef<Path>, map: &str, seed: u64) -> Result<Self, String> {
        let archive = Archive::open(path).map_err(|error| error.to_string())?;
        Self::from_archive(archive, map, seed)
    }
    pub(crate) fn from_archive(archive: Archive, map: &str, seed: u64) -> Result<Self, String> {
        let map = SectorMap::from_archive(&archive, map).map_err(|error| error.to_string())?;
        // Optional art/sound bundle load; maps without a full palette still play.
        let assets = DoomAssets::from_archive(&archive).ok();
        Self::build(map, assets, seed)
    }
    fn build(map: SectorMap, assets: Option<DoomAssets>, seed: u64) -> Result<Self, String> {
        // Resolve moving sectors and thresholds from imported line specials/tags and neighbourhood.
        let neighbors = |sector: usize| -> Vec<usize> {
            let mut result = Vec::new();
            for line in &map.linedefs {
                let a = line.right.map(|side| map.sidedefs[side].sector);
                let b = line.left.map(|side| map.sidedefs[side].sector);
                if a == Some(sector) || b == Some(sector) {
                    let other = if a == Some(sector) { b } else { a };
                    if let Some(other) = other.filter(|other| *other != sector) {
                        if !result.contains(&other) {
                            result.push(other);
                        }
                    }
                }
            }
            result
        };
        let door_line = map
            .linedefs
            .iter()
            .find(|line| line.special == 32)
            .ok_or("sector map has no door special 32")?;
        let door_sides: Vec<usize> = [door_line.right, door_line.left]
            .into_iter()
            .flatten()
            .filter_map(|side| map.sidedefs.get(side).map(|sidedef| sidedef.sector))
            .collect();
        // The moving shutter sector is the side whose ceiling is closed relative
        // to the adjacent spaces, independent of linedef winding.
        let door_sector = door_sides
            .iter()
            .copied()
            .min_by_key(|sector| {
                map.sectors
                    .get(*sector)
                    .map_or(i16::MAX, |value| value.ceiling_height)
            })
            .ok_or("door line has no sector")?;
        let door_floor = map
            .sectors
            .get(door_sector)
            .ok_or("door sector index")?
            .floor_height as f32;
        let lowest_neighbour_ceiling = neighbors(door_sector)
            .into_iter()
            .filter_map(|index| map.sectors.get(index))
            .map(|sector| sector.ceiling_height as f32)
            .fold(f32::INFINITY, f32::min);
        let door_high = if lowest_neighbour_ceiling.is_finite() {
            (lowest_neighbour_ceiling - DOOR_CLEARANCE).max(door_floor)
        } else {
            door_floor
        };
        let door_position = special_line_position(&map, 32).ok_or("door line has no geometry")?;
        let exit_position =
            special_line_position(&map, 11).ok_or("sector map has no exit special 11")?;
        let lift_line = map
            .linedefs
            .iter()
            .find(|line| line.special == 88)
            .ok_or("sector map has no lift trigger special 88")?;
        let lift_tag = lift_line.tag;
        if lift_tag == 0 {
            return Err("lift trigger special 88 has no tag".into());
        }
        let lift_sector = map
            .sectors
            .iter()
            .enumerate()
            .find(|(_, sector)| sector.tag == lift_tag)
            .map(|(index, _)| index)
            .ok_or("no sector matches lift trigger tag")?;
        let lift_high = map
            .sectors
            .get(lift_sector)
            .ok_or("lift sector index")?
            .floor_height as f32;
        let lowest_neighbour_floor = neighbors(lift_sector)
            .into_iter()
            .filter_map(|index| map.sectors.get(index))
            .map(|sector| sector.floor_height as f32)
            .fold(f32::INFINITY, f32::min);
        let lift_low = if lowest_neighbour_floor.is_finite() {
            lowest_neighbour_floor.min(lift_high)
        } else {
            lift_high
        };
        let lift_trigger_position =
            special_line_position(&map, 88).ok_or("lift line has no geometry")?;
        let enabled = map.linedefs.iter().map(|line| line.special != 0).collect();
        let mut game = Self {
            trigger_shift: vec![0; map.linedefs.len()],
            map,
            seed,
            phase: Phase::Playing,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            hp: 75,
            ammo: 12,
            key: false,
            items: Vec::new(),
            actors: Vec::new(),
            lift: Lift::Idle,
            lift_wait: 0.0,
            ceiling: door_floor,
            door_opening: false,
            door_sector,
            door_floor,
            door_high,
            door_position,
            lift_sector,
            lift_low,
            lift_high,
            lift_trigger_position,
            exit_position,
            _assets: assets,
            stats: RuntimeStats::default(),
            cooldown: 0.0,
            accumulator: 0.0,
            hurt: 0.0,
            marker: 0.0,
            message: String::new(),
            message_time: 0.0,
            audio: Vec::new(),
            prev_x: 0.0,
            prev_z: 0.0,
            enabled,
        };
        game.reset(seed);
        Ok(game)
    }

    pub fn reset(&mut self, seed: u64) {
        self.seed = seed;
        self.phase = Phase::Playing;
        // Spawn height must not depend on a previous run's lift position.
        self.map
            .update_sector_height(self.door_sector, None, Some(self.door_floor as i16));
        self.map
            .update_sector_height(self.lift_sector, Some(self.lift_high as i16), None);
        if let Some(thing) = self
            .map
            .things
            .iter()
            .find(|thing| thing.kind == 1)
            .cloned()
        {
            self.x = thing.x as f32;
            self.z = thing.y as f32;
            self.y = self
                .sector(self.x, self.z)
                .map_or(0.0, |sector| self.map.sectors[sector].floor_height as f32);
            self.yaw = (90.0 - thing.angle as f32) * PI / 180.0;
        }
        self.prev_x = self.x;
        self.prev_z = self.z;
        self.pitch = 0.0;
        self.hp = 75;
        self.ammo = 12;
        self.key = false;
        self.lift = Lift::Idle;
        self.lift_wait = 0.0;
        self.ceiling = self.door_floor;
        self.door_opening = false;
        self.items.clear();
        self.actors.clear();
        for thing in &self.map.things {
            match thing.kind {
                2011 | 2007 | 5 => self.items.push(Item {
                    x: thing.x as f32,
                    z: thing.y as f32,
                    kind: thing.kind,
                    taken: false,
                }),
                3004 | 9 => {
                    let x = thing.x as f32;
                    let z = thing.y as f32;
                    let y = self
                        .sector(x, z)
                        .map_or(0.0, |sector| self.map.sectors[sector].floor_height as f32);
                    self.actors.push(Actor {
                        x,
                        y,
                        z,
                        hp: if thing.kind == 3004 { 30 } else { 40 },
                        attack: 1.0,
                    });
                }
                _ => {}
            }
        }
        self.stats = RuntimeStats::default();
        self.accumulator = 0.0;
        self.cooldown = 0.0;
        self.hurt = 0.0;
        self.marker = 0.0;
        self.message = "Find the relay credential, open the shutter and reach Dispatch.".into();
        self.message_time = 3.0;
        self.audio.clear();
    }

    pub fn map_name(&self) -> &str {
        &self.map.map_name
    }
    pub fn map(&self) -> &SectorMap {
        &self.map
    }
    pub fn trigger_labels(&self) -> Vec<String> {
        self.map
            .linedefs
            .iter()
            .enumerate()
            .filter(|(_, l)| matches!(l.special, 11 | 32 | 88))
            .map(|(i, l)| {
                format!(
                    "Line {i}: special {} [{}] X {:+}",
                    l.special,
                    if self.enabled[i] {
                        "enabled"
                    } else {
                        "disabled"
                    },
                    self.trigger_shift[i]
                )
            })
            .collect()
    }
    fn trigger_id(&self, index: usize) -> Option<usize> {
        self.map
            .linedefs
            .iter()
            .enumerate()
            .filter(|(_, l)| matches!(l.special, 11 | 32 | 88))
            .nth(index)
            .map(|(i, _)| i)
    }
    pub(crate) fn shift(&mut self, index: usize, units: i16) {
        if let Some(id) = self.trigger_id(index) {
            self.trigger_shift[id] = units;
        }
    }
    pub fn toggle(&mut self, index: usize) {
        if let Some(id) = self.trigger_id(index) {
            self.enabled[id] = !self.enabled[id];
        }
    }
    pub fn phase(&self) -> Phase {
        self.phase
    }
    pub fn stats(&self) -> RuntimeStats {
        let mut stats = self.stats;
        stats.checkpoint_hash = self.hash();
        stats
    }
    pub fn take_audio(&mut self) -> Vec<AudioCue> {
        std::mem::take(&mut self.audio)
    }

    fn sector(&self, x: f32, z: f32) -> Option<usize> {
        self.map.point_sector(x, z)
    }
    fn cue(&mut self, event: SoundEvent, position: [f32; 3]) {
        if self.audio.len() < 32 {
            self.audio.push(AudioCue { event, position });
        }
    }
    fn say(&mut self, message: &str) {
        self.message = message.into();
        self.message_time = 2.0;
    }

    fn move_to(&mut self, nx: f32, nz: f32) {
        let Some(new_sector) = self.sector(nx, nz) else {
            return;
        };
        let sector = &self.map.sectors[new_sector];
        let floor = sector.floor_height as f32;
        if floor > self.y + STEP || (sector.ceiling_height as f32) < floor + HEIGHT {
            return;
        }
        // One-sided walls are solid boundaries. Two-sided transitions are
        // admitted by the destination sector's floor/ceiling checks above.
        for line in &self.map.linedefs {
            if line.left.is_some() {
                continue;
            }
            let a = self.map.vertices[line.start];
            let b = self.map.vertices[line.end];
            let (ax, az, bx, bz) = (a.x as f32, a.y as f32, b.x as f32, b.y as f32);
            let dx = bx - ax;
            let dz = bz - az;
            let length2 = dx * dx + dz * dz;
            if length2 < 0.01 {
                continue;
            }
            let t = (((nx - ax) * dx + (nz - az) * dz) / length2).clamp(0.0, 1.0);
            let distance = ((nx - (ax + t * dx)).powi(2) + (nz - (az + t * dz)).powi(2)).sqrt();
            if distance < RADIUS {
                return;
            }
        }
        self.x = nx;
        self.z = nz;
        self.y = floor;
    }

    fn near_special_line(&self, special: u16, distance: f32) -> bool {
        self.map
            .linedefs
            .iter()
            .enumerate()
            .filter(|(i, line)| line.special == special && self.enabled[*i])
            .any(|(i, line)| {
                let a = self.map.vertices[line.start];
                let b = self.map.vertices[line.end];
                let shift = self.trigger_shift[i] as f32;
                let (ax, az, bx, bz) = (
                    a.x as f32 + shift,
                    a.y as f32,
                    b.x as f32 + shift,
                    b.y as f32,
                );
                let dx = bx - ax;
                let dz = bz - az;
                let length2 = dx * dx + dz * dz;
                if length2 < 0.01 {
                    return false;
                }
                let t = (((self.x - ax) * dx + (self.z - az) * dz) / length2).clamp(0.0, 1.0);
                ((self.x - (ax + t * dx)).powi(2) + (self.z - (az + t * dz)).powi(2)).sqrt()
                    <= distance
            })
    }

    pub fn step(&mut self, input: PlayerInput, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let input = input.sanitized();
        if self.phase != Phase::Playing {
            if input.interact {
                self.reset(self.seed);
            }
            return;
        }
        self.accumulator = (self.accumulator + dt.min(0.25)).min(0.5);
        while self.accumulator + 1e-6 >= DT {
            self.tick(input);
            self.accumulator -= DT;
        }
    }

    fn tick(&mut self, input: PlayerInput) {
        self.stats.sim_ticks += 1;
        let dt = DT;
        self.yaw =
            (self.yaw + input.turn * dt + input.look_dx * 0.003 + PI).rem_euclid(2.0 * PI) - PI;
        self.pitch = (self.pitch - input.look_dy * 0.003).clamp(-1.35, 1.35);
        self.cooldown = (self.cooldown - dt).max(0.0);
        self.hurt = (self.hurt - dt).max(0.0);
        self.marker = (self.marker - dt).max(0.0);
        self.message_time = (self.message_time - dt).max(0.0);

        let (sin, cos) = self.yaw.sin_cos();
        let speed = if input.sprint { 180.0 } else { 128.0 };
        let dx = (input.move_x * cos + input.move_z * sin) * speed * dt;
        let dz = (input.move_z * cos - input.move_x * sin) * speed * dt;
        self.prev_x = self.x;
        self.prev_z = self.z;
        self.move_to(self.x + dx, self.z);
        self.move_to(self.x, self.z + dz);

        // Lift sequence: lower to neighbour floor, hold 3 seconds, raise carrying rider.
        if self.lift != Lift::Idle {
            let previous = self
                .map
                .sectors
                .get(self.lift_sector)
                .map_or(self.lift_low, |sector| sector.floor_height as f32);
            let (next, done) = match self.lift {
                Lift::Lowering => {
                    let next = (previous - LIFT_SPEED * dt).max(self.lift_low);
                    (next, next <= self.lift_low)
                }
                Lift::Waiting => (previous, self.lift_wait <= dt),
                Lift::Raising => {
                    let next = (previous + LIFT_SPEED * dt).min(self.lift_high);
                    (next, next >= self.lift_high)
                }
                Lift::Idle => (previous, false),
            };
            match self.lift {
                Lift::Waiting => {
                    self.lift_wait -= dt;
                    if done {
                        self.lift = Lift::Raising;
                    }
                }
                _ => {
                    self.map
                        .update_sector_height(self.lift_sector, Some(next as i16), None);
                    if self.sector(self.x, self.z) == Some(self.lift_sector) {
                        self.y = next;
                    }
                    if done {
                        if self.lift == Lift::Lowering {
                            self.lift = Lift::Waiting;
                            self.lift_wait = LIFT_WAIT;
                        } else {
                            self.lift = Lift::Idle;
                        }
                    }
                }
            }
        }

        if input.interact {
            if self.near_special_line(32, 64.0)
                && !self.door_opening
                && self.ceiling < self.door_high - 0.5
            {
                if self.key {
                    self.door_opening = true;
                    self.stats.switches += 1;
                    let position = self.door_position;
                    self.cue(SoundEvent::Switch, position);
                    self.say("Shutter opening.");
                } else {
                    self.say("Shutter requires relay credential.");
                }
            }
            if self.near_special_line(11, 64.0) {
                if self.key {
                    self.phase = Phase::Won;
                    self.stats.level_completions += 1;
                    let position = self.exit_position;
                    self.cue(SoundEvent::Exit, position);
                } else {
                    self.say("Dispatch sealed: relay credential required.");
                }
            }
        }
        if self.door_opening {
            self.ceiling = (self.ceiling + DOOR_SPEED * dt).min(self.door_high);
            self.map
                .update_sector_height(self.door_sector, None, Some(self.ceiling as i16));
            if self.ceiling >= self.door_high - 0.01 {
                self.door_opening = false;
            }
        }

        for index in 0..self.items.len() {
            let item = self.items[index].clone();
            let item_floor = self
                .sector(item.x, item.z)
                .map_or(0.0, |sector| self.map.sectors[sector].floor_height as f32);
            if !item.taken
                && (self.x - item.x).powi(2) + (self.z - item.z).powi(2) < 24.0 * 24.0
                && (self.y - item_floor).abs() < 24.0
            {
                self.items[index].taken = true;
                self.stats.pickups += 1;
                match item.kind {
                    2011 => {
                        self.hp = (self.hp + 10).min(100);
                        self.say("Mint kit: +10 health.");
                    }
                    2007 => {
                        self.ammo = (self.ammo + 10).min(60);
                        self.say("Amber pack: +10 energy cells.");
                    }
                    5 => {
                        self.key = true;
                        self.say("Relay credential acquired.");
                    }
                    _ => {}
                }
                self.cue(SoundEvent::Pickup, [item.x * SCALE, 0.6, item.z * SCALE]);
            }
        }

        if input.fire && self.cooldown <= 0.0 && self.ammo > 0 {
            self.ammo -= 1;
            self.stats.shots += 1;
            self.cooldown = 0.18;
            self.cue(
                SoundEvent::Shot,
                [self.x * SCALE, (self.y + EYE) * SCALE, self.z * SCALE],
            );
            let mut best = 240.0f32;
            let mut hit = None;
            for (index, actor) in self.actors.iter().enumerate() {
                if actor.hp <= 0 {
                    continue;
                }
                let dx = actor.x - self.x;
                let dz = actor.z - self.z;
                let forward = dx * sin + dz * cos;
                let lateral = (dx * cos - dz * sin).abs();
                if forward > 0.0 && forward < best && lateral < 18.0 {
                    best = forward;
                    hit = Some(index);
                }
            }
            if let Some(index) = hit {
                self.actors[index].hp -= 15;
                self.stats.hits += 1;
                self.marker = 0.15;
                let position = [
                    self.actors[index].x * SCALE,
                    1.0,
                    self.actors[index].z * SCALE,
                ];
                self.cue(SoundEvent::EnemyHit, position);
                if self.actors[index].hp <= 0 {
                    self.stats.kills += 1;
                    self.cue(SoundEvent::Hit, position);
                }
            }
        }

        let mut damaged = false;
        for actor in &mut self.actors {
            if actor.hp <= 0 {
                continue;
            }
            let distance = (actor.x - self.x).hypot(actor.z - self.z);
            if distance < 220.0 && (actor.y - self.y).abs() < 24.0 {
                actor.attack -= dt;
                if actor.attack <= 0.0 {
                    actor.attack = 1.0;
                    self.hp -= 5;
                    self.stats.damage_taken += 5;
                    self.hurt = 0.2;
                    damaged = true;
                    if self.hp <= 0 {
                        self.hp = 0;
                        self.phase = Phase::Dead;
                        self.stats.deaths += 1;
                    }
                }
            }
        }
        if damaged {
            self.cue(
                SoundEvent::PlayerHurt,
                [self.x * SCALE, (self.y + EYE) * SCALE, self.z * SCALE],
            );
        }

        // Crossing any imported special-88 trigger segment recalls the lift when idle.
        let crossed = self.map.linedefs.iter().enumerate().any(|(index, line)| {
            if line.special != 88 || !self.enabled[index] {
                return false;
            }
            let a = self.map.vertices[line.start];
            let b = self.map.vertices[line.end];
            let shift = self.trigger_shift[index] as f32;
            segments_intersect(
                (self.prev_x, self.prev_z),
                (self.x, self.z),
                (a.x as f32 + shift, a.y as f32),
                (b.x as f32 + shift, b.y as f32),
            )
        });
        if crossed && self.lift == Lift::Idle {
            self.lift = Lift::Lowering;
            self.stats.switches += 1;
            let position = self.lift_trigger_position;
            self.cue(SoundEvent::Lift, position);
        }
    }

    pub fn view(&self) -> FrameView {
        let mut triangles = self.map.to_triangles();
        for triangle in &mut triangles {
            for point in &mut triangle.points {
                for coordinate in point {
                    *coordinate *= SCALE;
                }
            }
        }
        let mut cubes = Vec::new();
        for item in &self.items {
            if !item.taken {
                let color = match item.kind {
                    2011 => [102, 241, 160],
                    2007 => [255, 181, 66],
                    _ => [64, 222, 230],
                };
                cubes.push(CubeInstance::new(
                    [item.x * SCALE, 0.35, item.z * SCALE],
                    [0.16, 0.2, 0.16],
                    color,
                    0.8,
                ));
            }
        }
        for actor in &self.actors {
            if actor.hp > 0 {
                cubes.push(CubeInstance::new(
                    [actor.x * SCALE, (actor.y + 24.0) * SCALE, actor.z * SCALE],
                    [0.25, 0.38, 0.25],
                    [230, 80, 65],
                    0.1,
                ));
            }
        }
        FrameView {
            camera: Camera {
                position: [self.x * SCALE, (self.y + EYE) * SCALE, self.z * SCALE],
                yaw: self.yaw,
                pitch: self.pitch,
                fov_y_deg: 76.0,
            },
            cubes,
            triangles,
            health: self.hp,
            ammo: self.ammo,
            cells: self.key as u8,
            phase: self.phase,
            objective: if self.key {
                "Open the shutter, ride the lift and use the Dispatch exit.".into()
            } else {
                "Find the relay credential; open the shutter and reach Dispatch.".into()
            },
            message: if self.message_time > 0.0 {
                self.message.clone()
            } else {
                String::new()
            },
            player_hurt: self.hurt,
            hit_marker: self.marker,
            lift_active: self.lift != Lift::Idle,
            enemies_remaining: self.actors.iter().filter(|actor| actor.hp > 0).count() as u32,
        }
    }

    fn hash(&self) -> u64 {
        let mut hash = 0xcbf29ce484222325u64;
        let mut put = |value: u64| {
            hash = (hash ^ value).wrapping_mul(0x100000001b3);
        };
        for value in [
            self.x,
            self.y,
            self.z,
            self.yaw,
            self.ceiling,
            self.lift_wait,
        ] {
            put(value.to_bits() as u64);
        }
        put(self.seed);
        put(self.hp as u64);
        put(self.ammo as u64);
        put(self.key as u64);
        put(self.phase as u64);
        put(self.lift as u64);
        put(self.door_opening as u64);
        for sector in &self.map.sectors {
            put(sector.floor_height as u64);
            put(sector.ceiling_height as u64);
        }
        for item in &self.items {
            put(item.taken as u64);
        }
        for actor in &self.actors {
            put(actor.hp as u64);
            put(actor.x.to_bits() as u64);
            put(actor.z.to_bits() as u64);
        }
        hash
    }
}

fn segments_intersect(a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> bool {
    let orient = |p: (f32, f32), q: (f32, f32), r: (f32, f32)| {
        (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0)
    };
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    (o1 > 0.0) != (o2 > 0.0) && (o3 > 0.0) != (o4 > 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_covers_trigger_shift_actor_attack_and_accumulator() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/relay_lock.pwad");
        let mut game = SectorGame::from_fixture_pwad(path, "MAP01", 3).unwrap();
        let base = game.state_digest();
        game.shift(0, 2);
        assert_ne!(base, game.state_digest());
        let mut game = SectorGame::from_fixture_pwad(path, "MAP01", 3).unwrap();
        game.accumulator += 0.001;
        assert_ne!(base, game.state_digest());
        game.audio.push(AudioCue {
            event: SoundEvent::Shot,
            position: [0.0; 3],
        });
        assert_ne!(base, game.state_digest()); // accumulator remains represented
        game.take_audio();
        assert_ne!(base, game.state_digest());
    }

    #[test]
    fn moving_sector_setup_tracks_imported_tags_specials_and_geometry() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/relay_lock.pwad");
        let archive = Archive::open(path).unwrap();
        let map = SectorMap::from_archive(&archive, "MAP01").unwrap();
        let game = SectorGame::from_fixture_pwad(path, "MAP01", 1).unwrap();
        let lift_line = map.linedefs.iter().find(|line| line.special == 88).unwrap();
        assert_eq!(map.sectors[game.lift_sector].tag, lift_line.tag);
        assert_eq!(
            game.lift_high,
            map.sectors[game.lift_sector].floor_height as f32
        );
        assert_eq!(game.lift_low, 48.0);
        assert!(game.lift_low < game.lift_high);
        let door_line = map.linedefs.iter().find(|line| line.special == 32).unwrap();
        let door_sectors: Vec<usize> = [door_line.right, door_line.left]
            .into_iter()
            .flatten()
            .map(|side| map.sidedefs[side].sector)
            .collect();
        assert!(door_sectors.contains(&game.door_sector));
        assert!(game.door_floor < game.door_high);
        assert_eq!(game.door_position, special_line_position(&map, 32).unwrap());
        assert_eq!(game.exit_position, special_line_position(&map, 11).unwrap());
        assert_eq!(
            game.lift_trigger_position,
            special_line_position(&map, 88).unwrap()
        );
    }
}
