//! Shared data at the native simulation / renderer boundary.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerInput {
    /// Strafe and forward axes, each in -1..=1. Positive forward moves along view yaw.
    pub move_x: f32,
    pub move_z: f32,
    /// Keyboard turn in radians per second. Mouse look is already accumulated in look_dx/dy.
    pub turn: f32,
    pub look_dx: f32,
    pub look_dy: f32,
    pub fire: bool,
    pub jump: bool,
    pub interact: bool,
    pub sprint: bool,
}

impl PlayerInput {
    /// Validate before feeding a replay or network trace to the simulation.
    pub fn sanitized(self) -> Self {
        let unit = |v: f32| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        let angle = |v: f32| {
            if v.is_finite() {
                v.clamp(-1.0, 1.0)
            } else {
                0.0
            }
        };
        Self {
            move_x: unit(self.move_x),
            move_z: unit(self.move_z),
            turn: angle(self.turn),
            look_dx: angle(self.look_dx),
            look_dy: angle(self.look_dy),
            ..self
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Playing,
    Won,
    Dead,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Camera {
    /// Eye position in metres, Y up.
    pub position: [f32; 3],
    /// Zero looks toward +Z. Positive yaw turns right (toward +X in a right-handed world with Y up).
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y_deg: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CubeInstance {
    pub center: [f32; 3],
    pub half: [f32; 3],
    /// Linear RGB tint.
    pub color: [f32; 3],
    /// 0..=2; emissive surfaces remain legible without lights.
    pub emissive: f32,
}

impl CubeInstance {
    pub fn new(center: [f32; 3], half: [f32; 3], color: [u8; 3], emissive: f32) -> Self {
        let channel = |v: u8| (v as f32 / 255.0).powf(2.2);
        Self {
            center,
            half,
            color: [channel(color[0]), channel(color[1]), channel(color[2])],
            emissive,
        }
    }
}

/// A flat-lit world triangle produced by a level importer.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Triangle {
    pub points: [[f32; 3]; 3],
    pub color: [f32; 3],
    pub emissive: f32,
}

impl Triangle {
    pub fn new(points: [[f32; 3]; 3], color: [u8; 3], emissive: f32) -> Self {
        let channel = |v: u8| (v as f32 / 255.0).powf(2.2);
        Self {
            points,
            color: [channel(color[0]), channel(color[1]), channel(color[2])],
            emissive,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FrameView {
    pub camera: Camera,
    pub cubes: Vec<CubeInstance>,
    pub triangles: Vec<Triangle>,
    pub health: i32,
    pub ammo: u32,
    pub cells: u8,
    pub phase: Phase,
    /// Short objective shown at the top of the HUD.
    pub objective: String,
    /// Temporary pickup or status text.
    pub message: String,
    pub player_hurt: f32,
    pub hit_marker: f32,
    pub lift_active: bool,
    pub enemies_remaining: u32,
}

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct RuntimeStats {
    pub sim_ticks: u64,
    pub shots: u32,
    pub hits: u32,
    pub kills: u32,
    pub damage_taken: i32,
    pub pickups: u32,
    pub switches: u32,
    pub deaths: u32,
    pub level_completions: u32,
    pub checkpoint_hash: u64,
}

impl RuntimeStats {
    // checkpoint_hash is derived from the game, not an independent counter.
    pub(crate) fn hash_into(&self, digest: &mut sha2::Sha256) {
        use sha2::Digest;
        digest.update(self.sim_ticks.to_le_bytes());
        for count in [
            self.shots,
            self.hits,
            self.kills,
            self.pickups,
            self.switches,
            self.deaths,
            self.level_completions,
        ] {
            digest.update(count.to_le_bytes());
        }
        digest.update(self.damage_taken.to_le_bytes());
    }
}
