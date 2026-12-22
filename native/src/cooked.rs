//! Strict reader and writer for the read-only cooked-view v1 interchange.
use crate::types::{Camera, Triangle};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{fs, io, path::Path};

const SCHEMA: &str = "org.ozma.cooked-view/1";
const CAPABILITIES: [&str; 2] = ["flat-mesh/v1", "perspective/v1"];

#[derive(Clone, Debug)]
pub struct CookedView {
    pub source: String,
    pub camera: Camera,
    pub width: u32,
    pub height: u32,
    pub triangles: Vec<Triangle>,
}

#[derive(Debug)]
pub enum CookedError {
    Io(io::Error),
    Json(serde_json::Error),
    Invalid(&'static str),
}
impl std::fmt::Display for CookedError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for CookedError {}
impl From<io::Error> for CookedError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for CookedError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: String,
    revision: u32,
    required: Vec<String>,
    source: String,
    mesh: Mesh,
    camera: CameraManifest,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Mesh {
    sha256: String,
    triangles: u32,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct CameraManifest {
    // Check bounds before narrowing to the renderer's binary32 format.
    position: [f64; 3],
    yaw: f64,
    pitch: f64,
    fov_y_deg: f64,
    width: u32,
    height: u32,
}

/// Admit metadata before any asset lookup. Return only a validated store key.
pub fn mesh_digest(manifest_json: &[u8], supported: &[&str]) -> Result<String, CookedError> {
    Ok(parse_manifest(manifest_json, supported)?.mesh.sha256)
}

fn parse_manifest(manifest_json: &[u8], supported: &[&str]) -> Result<Manifest, CookedError> {
    if manifest_json.len() > 16384 {
        return Err(CookedError::Invalid("manifest size"));
    }
    let m: Manifest = serde_json::from_slice(manifest_json)?;
    if m.required.len() != 2
        || !CAPABILITIES
            .iter()
            .all(|c| m.required.iter().filter(|r| r.as_str() == *c).count() == 1)
        || m.required.iter().any(|r| !supported.contains(&r.as_str()))
    {
        return Err(CookedError::Invalid("capabilities"));
    }
    if m.schema != SCHEMA || m.revision != 1 {
        return Err(CookedError::Invalid("schema/revision"));
    }
    if !valid_source(&m.source) {
        return Err(CookedError::Invalid("source"));
    }
    if m.mesh.sha256.len() != 64
        || !m
            .mesh
            .sha256
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(CookedError::Invalid("digest"));
    }
    if !(1..=262144).contains(&m.mesh.triangles) {
        return Err(CookedError::Invalid("triangle count"));
    }
    let c = &m.camera;
    if c.position
        .iter()
        .any(|v| !v.is_finite() || v.abs() > 100000.)
        || !c.yaw.is_finite()
        || c.yaw.abs() > 6.284
        || !c.pitch.is_finite()
        || c.pitch.abs() > 1.56
        || !c.fov_y_deg.is_finite()
        || !(12.0..=170.0).contains(&c.fov_y_deg)
        || !(1..=8192).contains(&c.width)
        || !(1..=8192).contains(&c.height)
    {
        return Err(CookedError::Invalid("camera"));
    }
    Ok(m)
}

pub fn load_cooked_view(
    manifest_json: &[u8],
    binary: &[u8],
    supported: &[&str],
) -> Result<CookedView, CookedError> {
    let m = parse_manifest(manifest_json, supported)?;
    let c = &m.camera;
    let expected = m.mesh.triangles as usize * 52;
    if binary.len() != expected || format!("{:x}", Sha256::digest(binary)) != m.mesh.sha256 {
        return Err(CookedError::Invalid("binary size/digest"));
    }
    let mut triangles = Vec::with_capacity(m.mesh.triangles as usize);
    for chunk in binary.chunks_exact(52) {
        let mut v = [0f32; 13];
        for (i, x) in v.iter_mut().enumerate() {
            *x = f32::from_le_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        if v[..9].iter().any(|x| !x.is_finite() || x.abs() > 100000.)
            || v[9..12]
                .iter()
                .any(|x| !x.is_finite() || !(0.0..=1.0).contains(x))
            || !v[12].is_finite()
            || !(0.0..=2.0).contains(&v[12])
        {
            return Err(CookedError::Invalid("triangle values"));
        }
        triangles.push(Triangle {
            points: [[v[0], v[1], v[2]], [v[3], v[4], v[5]], [v[6], v[7], v[8]]],
            color: [v[9], v[10], v[11]],
            emissive: v[12],
        });
    }
    Ok(CookedView {
        source: m.source,
        camera: Camera {
            position: c.position.map(|v| v as f32),
            yaw: c.yaw as f32,
            pitch: c.pitch as f32,
            fov_y_deg: c.fov_y_deg as f32,
        },
        width: c.width,
        height: c.height,
        triangles,
    })
}

fn valid_source(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_lowercase()
        && b.iter()
            .all(|x| x.is_ascii_lowercase() || x.is_ascii_digit() || *x == b'-')
}

/// Write a cooked-view folder containing `scene.json` and `<digest>.bin`.
pub fn export_cooked_view(
    folder: impl AsRef<Path>,
    camera: &Camera,
    triangles: &[Triangle],
    width: u32,
    height: u32,
    source: &str,
) -> Result<(), CookedError> {
    if !valid_source(source)
        || triangles.is_empty()
        || triangles.len() > 262144
        || !(1..=8192).contains(&width)
        || !(1..=8192).contains(&height)
    {
        return Err(CookedError::Invalid("export bounds"));
    }
    let mut binary = Vec::with_capacity(triangles.len() * 52);
    for t in triangles {
        for p in t.points {
            for x in p {
                binary.extend_from_slice(&x.to_le_bytes());
            }
        }
        for x in t.color {
            binary.extend_from_slice(&x.to_le_bytes());
        }
        binary.extend_from_slice(&t.emissive.to_le_bytes());
    }
    let digest = format!("{:x}", Sha256::digest(&binary));
    let manifest = Manifest {
        schema: SCHEMA.into(),
        revision: 1,
        required: CAPABILITIES.iter().map(|s| s.to_string()).collect(),
        source: source.into(),
        mesh: Mesh {
            sha256: digest.clone(),
            triangles: triangles.len() as u32,
        },
        camera: CameraManifest {
            position: camera.position.map(f64::from),
            yaw: camera.yaw.into(),
            pitch: camera.pitch.into(),
            fov_y_deg: camera.fov_y_deg.into(),
            width,
            height,
        },
    };
    let json = serde_json::to_vec_pretty(&manifest)?;
    load_cooked_view(&json, &binary, &CAPABILITIES)?;
    fs::create_dir_all(folder.as_ref())?;
    fs::write(folder.as_ref().join(format!("{digest}.bin")), binary)?;
    fs::write(folder.as_ref().join("scene.json"), json)?;
    Ok(())
}
