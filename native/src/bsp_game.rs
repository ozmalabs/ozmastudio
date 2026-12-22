//! Deterministic gameplay for imported Quake BSP29 maps.
use crate::{
    archive::Archive,
    audio::SoundEvent,
    bsp::{BspMap, Entity},
    game::AudioCue,
    level_geom,
    types::{Camera, CubeInstance, FrameView, Phase, PlayerInput, RuntimeStats, Triangle},
};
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
}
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
fn bounds(e: &Entity) -> Option<([f32; 3], [f32; 3])> {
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
    pub fn from_file(path: impl AsRef<Path>, seed: u64) -> Result<Self, String> {
        let map = BspMap::from_bytes(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        Self::from_map(map, seed)
    }
    pub fn from_pak(path: impl AsRef<Path>, entry: &str, seed: u64) -> Result<Self, String> {
        let a = Archive::open(path).map_err(|e| e.to_string())?;
        let map = BspMap::from_pak(&a, entry).map_err(|e| e.to_string())?;
        Self::from_map(map, seed)
    }
    pub fn from_map(map: BspMap, seed: u64) -> Result<Self, String> {
        let spawn = map.spawn().ok_or("BSP has no info_player_start")?;
        let model = map
            .triangles_for_model(1)
            .unwrap_or(&[])
            .iter()
            .map(|t| {
                let mut t = *t;
                for p in &mut t.points {
                    *p = point(*p)
                }
                t
            })
            .collect();
        let static_tris = map
            .triangles_for_model(0)
            .unwrap_or(&[])
            .iter()
            .map(|t| {
                let mut t = *t;
                for p in &mut t.points {
                    *p = point(*p)
                }
                t
            })
            .collect();
        let mut pickups = Vec::new();
        let mut triggers = Vec::new();
        for e in &map.entities {
            match e.get("classname").unwrap_or("") {
                "item_health" => {
                    if let Some(p) = e.origin() {
                        pickups.push(Pickup {
                            pos: point(p),
                            kind: 0,
                            taken: false,
                        })
                    }
                }
                "item_shells" => {
                    if let Some(p) = e.origin() {
                        pickups.push(Pickup {
                            pos: point(p),
                            kind: 1,
                            taken: false,
                        })
                    }
                }
                "trigger_multiple" | "trigger_hurt" | "trigger_changelevel" => {
                    if let Some((min, max)) = bounds(e) {
                        triggers.push(BoxTrigger {
                            min,
                            max,
                            kind: if e.get("classname") == Some("trigger_hurt") {
                                1
                            } else if e.get("classname") == Some("trigger_changelevel") {
                                2
                            } else {
                                0
                            },
                            cooldown: 0.,
                            touching: false,
                        })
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
            self.offset = (self.offset + 2. * dt).min(4.);
            if self.offset >= 4. {
                self.lift = Lift::Waiting;
                self.wait = 3.
            }
        } else if self.lift == Lift::Waiting {
            self.wait -= dt;
            if self.wait <= 0. {
                self.lift = Lift::Returning
            }
        } else if self.lift == Lift::Returning {
            self.offset = (self.offset - 2. * dt).max(0.);
            if self.offset <= 0. {
                self.lift = Lift::Idle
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
            trigger.cooldown = (trigger.cooldown - dt).max(0.0);
            let inside = self.player[0] >= trigger.min[0]
                && self.player[0] <= trigger.max[0]
                && self.player[2] >= trigger.min[2]
                && self.player[2] <= trigger.max[2]
                && self.player[1] < trigger.max[1]
                && self.player[1] + HEIGHT > trigger.min[1];
            if inside && trigger.kind == 0 && !trigger.touching && self.lift == Lift::Idle {
                self.lift = Lift::Rising;
                self.stats.switches += 1;
                sounds.push((SoundEvent::Lift, self.player));
            }
            if inside && trigger.kind == 1 && trigger.cooldown <= 0.0 {
                self.health -= 5;
                self.stats.damage_taken += 5;
                trigger.cooldown = 1.0;
                self.hurt = 0.3;
                sounds.push((SoundEvent::PlayerHurt, self.player));
            }
            if inside && trigger.kind == 2 && self.player[1] > 5.5 && self.phase == Phase::Playing {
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
