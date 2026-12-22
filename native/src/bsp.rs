//! Bounded, read-only importer for Quake BSP version 29.
use crate::{
    archive::{Archive, ArchiveError},
    types::Triangle,
};
use std::{collections::BTreeMap, path::Path};

const LUMPS: usize = 15;
const HEADER: usize = 4 + LUMPS * 8;
const MAX_BYTES: usize = 512 * 1024 * 1024;
const ENTITIES: usize = 0;
const PLANES: usize = 1;
const TEXTURES: usize = 2;
const VERTICES: usize = 3;
const VISIBILITY: usize = 4;
const NODES: usize = 5;
const TEXINFO: usize = 6;
const FACES: usize = 7;
const LIGHTING: usize = 8;
const CLIPNODES: usize = 9;
const LEAFS: usize = 10;
const MARKSURFACES: usize = 11;
const EDGES: usize = 12;
const SURFEDGES: usize = 13;
const MODELS: usize = 14;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BspError {
    Truncated,
    UnsupportedVersion(i32),
    Invalid(&'static str),
    Archive(ArchiveError),
}
impl std::fmt::Display for BspError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{self:?}")
    }
}
impl std::error::Error for BspError {}
impl From<ArchiveError> for BspError {
    fn from(error: ArchiveError) -> Self {
        Self::Archive(error)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entity {
    pub properties: BTreeMap<String, String>,
}
impl Entity {
    pub fn get(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }
    pub fn origin(&self) -> Option<[f32; 3]> {
        let values: Vec<f32> = self
            .get("origin")?
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<_, _>>()
            .ok()?;
        if values.len() != 3 || values.iter().any(|value| !value.is_finite()) {
            None
        } else {
            Some([values[0], values[1], values[2]])
        }
    }
    pub fn angle(&self) -> Option<f32> {
        self.get("angle")?
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

#[derive(Clone, Copy)]
struct Lump {
    off: usize,
    len: usize,
}

#[derive(Clone)]
struct Face {
    first: i32,
    count: i32,
    texture: usize,
}

#[derive(Clone)]
struct Model {
    first_face: i32,
    face_count: i32,
}

#[derive(Clone, Debug)]
pub struct BspMap {
    pub entities: Vec<Entity>,
    pub vertices: Vec<[f32; 3]>,
    pub bounds: Option<Bounds>,
    pub triangles: Vec<Triangle>,
    pub models: Vec<(i32, i32)>,
    /// Ranges into `triangles`, aligned with `models`.
    pub triangle_ranges: Vec<(usize, usize)>,
}

fn u32_at(bytes: &[u8], position: usize) -> Result<u32, BspError> {
    let end = position.checked_add(4).ok_or(BspError::Truncated)?;
    let raw = bytes.get(position..end).ok_or(BspError::Truncated)?;
    Ok(u32::from_le_bytes(
        raw.try_into().map_err(|_| BspError::Truncated)?,
    ))
}
fn u16_at(bytes: &[u8], position: usize) -> Result<u16, BspError> {
    let end = position.checked_add(2).ok_or(BspError::Truncated)?;
    let raw = bytes.get(position..end).ok_or(BspError::Truncated)?;
    Ok(u16::from_le_bytes(
        raw.try_into().map_err(|_| BspError::Truncated)?,
    ))
}
fn i32_at(bytes: &[u8], position: usize) -> Result<i32, BspError> {
    Ok(u32_at(bytes, position)? as i32)
}
fn f32_at(bytes: &[u8], position: usize) -> Result<f32, BspError> {
    Ok(f32::from_bits(u32_at(bytes, position)?))
}
fn records(lump: Lump, stride: usize, label: &'static str) -> Result<usize, BspError> {
    if lump.len % stride != 0 {
        Err(BspError::Invalid(label))
    } else {
        Ok(lump.len / stride)
    }
}

fn entity_parse(bytes: &[u8]) -> Result<Vec<Entity>, BspError> {
    let source =
        std::str::from_utf8(bytes).map_err(|_| BspError::Invalid("entities are not UTF-8"))?;
    let chars: Vec<char> = source.chars().collect();
    let mut index = 0usize;
    let skip_space = |index: &mut usize, chars: &[char]| {
        while *index < chars.len() && chars[*index].is_whitespace() {
            *index += 1;
        }
    };
    let quote = |index: &mut usize, chars: &[char]| -> Result<String, BspError> {
        skip_space(index, chars);
        if chars.get(*index) != Some(&'"') {
            return Err(BspError::Invalid("entity string expected"));
        }
        *index += 1;
        let mut result = String::new();
        while *index < chars.len() && chars[*index] != '"' {
            if chars[*index] == '\\' {
                *index += 1;
                if *index >= chars.len() {
                    return Err(BspError::Invalid("entity escape"));
                }
            }
            result.push(chars[*index]);
            *index += 1;
        }
        if *index >= chars.len() {
            return Err(BspError::Invalid("unterminated entity string"));
        }
        *index += 1;
        Ok(result)
    };
    let mut result = Vec::new();
    while {
        skip_space(&mut index, &chars);
        index < chars.len()
    } {
        if chars[index] != '{' {
            return Err(BspError::Invalid("entity opening brace"));
        }
        index += 1;
        let mut properties = BTreeMap::new();
        loop {
            skip_space(&mut index, &chars);
            if index >= chars.len() {
                return Err(BspError::Invalid("unterminated entity"));
            }
            if chars[index] == '}' {
                index += 1;
                break;
            }
            let key = quote(&mut index, &chars)?;
            let value = quote(&mut index, &chars)?;
            properties.insert(key, value);
        }
        result.push(Entity { properties });
    }
    Ok(result)
}

fn palette(index: usize) -> [u8; 3] {
    // Imported texture images are not sampled yet. Original fixture materials
    // use the published Rift Station palette; other indices stay inspectable.
    match index % 8 {
        0 => [38, 54, 69],
        1 => [66, 83, 94],
        2 => [14, 21, 32],
        3 => [111, 133, 140],
        4 => [64, 222, 230],
        5 => [255, 181, 66],
        6 => [102, 241, 160],
        _ => [255, 76, 55],
    }
}

impl BspMap {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, BspError> {
        if bytes.len() < HEADER {
            return Err(BspError::Truncated);
        }
        if bytes.len() > MAX_BYTES {
            return Err(BspError::Invalid("BSP too large"));
        }
        let version = i32_at(bytes, 0)?;
        if version != 29 {
            return Err(BspError::UnsupportedVersion(version));
        }
        let mut lumps = Vec::with_capacity(LUMPS);
        for index in 0..LUMPS {
            let position = 4 + index * 8;
            let offset = u32_at(bytes, position)? as usize;
            let length = u32_at(bytes, position + 4)? as usize;
            let end = offset
                .checked_add(length)
                .ok_or(BspError::Invalid("lump overflow"))?;
            if offset < HEADER || end > bytes.len() {
                return Err(BspError::Invalid("lump outside file"));
            }
            lumps.push(Lump {
                off: offset,
                len: length,
            });
        }
        let data = |index: usize| &bytes[lumps[index].off..lumps[index].off + lumps[index].len];
        let entities = entity_parse(data(ENTITIES))?;
        records(lumps[PLANES], 20, "plane record size")?;
        records(lumps[NODES], 28, "node record size")?;
        let _visibility = data(VISIBILITY);
        let texinfo_count = records(lumps[TEXINFO], 40, "texinfo record size")?;
        let face_count = records(lumps[FACES], 28, "face record size")?;
        let _lighting = data(LIGHTING);
        records(lumps[CLIPNODES], 24, "clipnode record size")?;
        records(lumps[LEAFS], 28, "leaf record size")?;
        records(lumps[MARKSURFACES], 2, "marksurface record size")?;
        let edge_count = records(lumps[EDGES], 4, "edge record size")?;
        let surfedge_count = records(lumps[SURFEDGES], 4, "surfedge record size")?;
        let model_count = records(lumps[MODELS], 64, "model record size")?;
        let _texture_lump = data(TEXTURES);

        let vertex_count = records(lumps[VERTICES], 12, "vertex record size")?;
        let mut vertices = Vec::with_capacity(vertex_count);
        for position in (0..lumps[VERTICES].len).step_by(12) {
            let vertex = [
                f32_at(data(VERTICES), position)?,
                f32_at(data(VERTICES), position + 4)?,
                f32_at(data(VERTICES), position + 8)?,
            ];
            if vertex.iter().any(|value| !value.is_finite()) {
                return Err(BspError::Invalid("non-finite vertex"));
            }
            vertices.push(vertex);
        }

        let mut edges = Vec::with_capacity(edge_count);
        for position in (0..lumps[EDGES].len).step_by(4) {
            let a = u16_at(data(EDGES), position)? as usize;
            let b = u16_at(data(EDGES), position + 2)? as usize;
            if a >= vertex_count || b >= vertex_count {
                return Err(BspError::Invalid("edge vertex index"));
            }
            edges.push([a, b]);
        }

        let mut surfedges = Vec::with_capacity(surfedge_count);
        for position in (0..lumps[SURFEDGES].len).step_by(4) {
            surfedges.push(i32_at(data(SURFEDGES), position)?);
        }

        let mut texinfo_miptex = Vec::with_capacity(texinfo_count);
        for position in (0..lumps[TEXINFO].len).step_by(40) {
            texinfo_miptex.push(i32_at(data(TEXINFO), position + 32)?);
        }

        let mut faces = Vec::with_capacity(face_count);
        for position in (0..lumps[FACES].len).step_by(28) {
            let first = i32_at(data(FACES), position + 8)?;
            let count = i32_at(data(FACES), position + 12)?;
            let texinfo = i32_at(data(FACES), position + 16)?;
            if texinfo < 0 || texinfo as usize >= texinfo_count {
                return Err(BspError::Invalid("face texinfo index"));
            }
            if first < 0 || count < 3 || first as usize + count as usize > surfedge_count {
                return Err(BspError::Invalid("face surfedge range"));
            }
            faces.push(Face {
                first,
                count,
                texture: texinfo as usize,
            });
        }

        let mut models = Vec::with_capacity(model_count);
        for position in (0..lumps[MODELS].len).step_by(64) {
            let first = i32_at(data(MODELS), position + 56)?;
            let count = i32_at(data(MODELS), position + 60)?;
            if first < 0 || count < 0 || first as usize + count as usize > face_count {
                return Err(BspError::Invalid("model face range"));
            }
            models.push(Model {
                first_face: first,
                face_count: count,
            });
        }

        let mut triangles = Vec::new();
        let mut triangle_ranges = Vec::with_capacity(models.len());
        for model in &models {
            let start = triangles.len();
            for face in
                &faces[model.first_face as usize..(model.first_face + model.face_count) as usize]
            {
                let mut polygon = Vec::with_capacity(face.count as usize);
                for surfedge in face.first..face.first + face.count {
                    let signed = surfedges[surfedge as usize];
                    let edge_index = signed.unsigned_abs() as usize;
                    if edge_index >= edges.len() {
                        return Err(BspError::Invalid("surfedge index"));
                    }
                    let vertex = if signed < 0 {
                        edges[edge_index][1]
                    } else {
                        edges[edge_index][0]
                    };
                    polygon.push(vertices[vertex]);
                }
                let texture = texinfo_miptex[face.texture];
                let material = texture.unsigned_abs() as usize;
                let color = palette(material);
                let emissive = if material % 8 == 4 || material % 8 >= 5 {
                    0.8
                } else {
                    0.0
                };
                for index in 1..polygon.len() - 1 {
                    triangles.push(Triangle::new(
                        [polygon[0], polygon[index], polygon[index + 1]],
                        color,
                        emissive,
                    ));
                }
            }
            triangle_ranges.push((start, triangles.len()));
        }
        let bounds = if vertices.is_empty() {
            None
        } else {
            let mut low = vertices[0];
            let mut high = low;
            for vertex in &vertices {
                for axis in 0..3 {
                    low[axis] = low[axis].min(vertex[axis]);
                    high[axis] = high[axis].max(vertex[axis]);
                }
            }
            Some(Bounds {
                min: low,
                max: high,
            })
        };
        let model_ranges = models
            .iter()
            .map(|model| (model.first_face, model.face_count))
            .collect();
        Ok(Self {
            entities,
            vertices,
            bounds,
            triangles,
            models: model_ranges,
            triangle_ranges,
        })
    }

    pub fn from_archive(archive: &Archive, index: usize) -> Result<Self, BspError> {
        Ok(Self::from_bytes(archive.read_bounded(index, MAX_BYTES)?)?)
    }
    pub fn from_pak(archive: &Archive, path: &str) -> Result<Self, BspError> {
        let entry = archive
            .list()
            .iter()
            .find(|entry| {
                entry
                    .path
                    .as_deref()
                    .is_some_and(|candidate| candidate.eq_ignore_ascii_case(path))
            })
            .ok_or_else(|| ArchiveError::EntryNotFound(path.into()))?;
        Self::from_archive(archive, entry.index)
    }
    pub fn from_path_in_archive(
        archive: &Archive,
        path: impl AsRef<Path>,
    ) -> Result<Self, BspError> {
        Self::from_pak(archive, &path.as_ref().to_string_lossy())
    }
    pub fn to_triangles(&self) -> &[Triangle] {
        &self.triangles
    }
    pub fn triangles_for_model(&self, index: usize) -> Option<&[Triangle]> {
        let &(start, end) = self.triangle_ranges.get(index)?;
        self.triangles.get(start..end)
    }
    pub fn spawn(&self) -> Option<([f32; 3], f32)> {
        self.entities
            .iter()
            .find(|entity| entity.get("classname") == Some("info_player_start"))
            .and_then(|entity| Some((entity.origin()?, entity.angle().unwrap_or(0.0).to_radians())))
    }
    pub fn find_model(&self, index: usize) -> Option<(i32, i32)> {
        self.models.get(index).copied()
    }
}
