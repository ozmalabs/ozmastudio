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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub normal: [f32; 3],
    pub dist: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexInfo {
    pub s: [f32; 4],
    pub t: [f32; 4],
    pub miptex: i32,
    pub flags: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Node {
    pub plane: i32,
    pub children: [i16; 2],
    pub first_face: u16,
    pub face_count: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub contents: i32,
    pub vis_offset: i32,
    pub first_mark_surface: u16,
    pub mark_surfaces: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClipNode {
    pub plane: i32,
    pub children: [i16; 2],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FaceLightmap {
    pub width: usize,
    pub height: usize,
    pub samples: Vec<[u8; 3]>,
}
impl FaceLightmap {
    pub fn average(&self) -> [u8; 3] {
        if self.samples.is_empty() {
            return [0, 0, 0];
        }
        let mut sums = [0usize; 3];
        for sample in &self.samples {
            for channel in 0..3 {
                sums[channel] += sample[channel] as usize;
            }
        }
        let count = self.samples.len();
        [
            (sums[0] / count) as u8,
            (sums[1] / count) as u8,
            (sums[2] / count) as u8,
        ]
    }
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
    light_offset: i32,
}

#[derive(Clone)]
struct Model {
    head_nodes: [i32; 4],
    vis_leafs: i32,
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
    pub planes: Vec<Plane>,
    pub texinfos: Vec<TexInfo>,
    pub nodes: Vec<Node>,
    pub leaves: Vec<Leaf>,
    pub clipnodes: Vec<ClipNode>,
    pub visibility: Vec<u8>,
    pub face_lightmaps: Vec<Option<FaceLightmap>>,
    /// BSP headnode per model: [root, hull1, hull2, hull3].
    pub model_heads: Vec<[i32; 4]>,
    pub model_visleafs: Vec<i32>,
    /// Face polygons triangulated individually, indexed by BSP face.
    pub face_triangles: Vec<Vec<Triangle>>,
    /// Leaf-to-face references from the marksurfaces lump.
    pub marksurfaces: Vec<usize>,
    /// Texture miptex index parallel to every entry in `triangles`.
    pub triangle_materials: Vec<i32>,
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
fn i16_at(bytes: &[u8], position: usize) -> Result<i16, BspError> {
    Ok(u16_at(bytes, position)? as i16)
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
    // BSP29 stores the terminating C string NUL inside the entity lump.
    let bytes = bytes.strip_suffix(&[0]).unwrap_or(bytes);
    if bytes.contains(&0) {
        return Err(BspError::Invalid("embedded entity NUL"));
    }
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
        let plane_count = records(lumps[PLANES], 20, "plane record size")?;
        let node_count = records(lumps[NODES], 24, "node record size")?;
        let visibility = data(VISIBILITY).to_vec();
        let texinfo_count = records(lumps[TEXINFO], 40, "texinfo record size")?;
        let face_count = records(lumps[FACES], 20, "face record size")?;
        let lighting = data(LIGHTING);
        let clipnode_count = records(lumps[CLIPNODES], 8, "clipnode record size")?;
        let leaf_count = records(lumps[LEAFS], 28, "leaf record size")?;
        let marksurface_count = records(lumps[MARKSURFACES], 2, "marksurface record size")?;
        let edge_count = records(lumps[EDGES], 4, "edge record size")?;
        let surfedge_count = records(lumps[SURFEDGES], 4, "surfedge record size")?;
        let model_count = records(lumps[MODELS], 64, "model record size")?;
        let _texture_lump = data(TEXTURES);

        let mut planes = Vec::with_capacity(plane_count);
        for position in (0..lumps[PLANES].len).step_by(20) {
            let normal = [
                f32_at(data(PLANES), position)?,
                f32_at(data(PLANES), position + 4)?,
                f32_at(data(PLANES), position + 8)?,
            ];
            let dist = f32_at(data(PLANES), position + 12)?;
            if normal
                .iter()
                .chain([&dist].into_iter())
                .any(|value| !value.is_finite())
            {
                return Err(BspError::Invalid("non-finite plane"));
            }
            planes.push(Plane { normal, dist });
        }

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

        let mut texinfos = Vec::with_capacity(texinfo_count);
        for position in (0..lumps[TEXINFO].len).step_by(40) {
            let read4 = |offset: usize| -> Result<[f32; 4], BspError> {
                Ok([
                    f32_at(data(TEXINFO), position + offset)?,
                    f32_at(data(TEXINFO), position + offset + 4)?,
                    f32_at(data(TEXINFO), position + offset + 8)?,
                    f32_at(data(TEXINFO), position + offset + 12)?,
                ])
            };
            let s = read4(0)?;
            let t = read4(16)?;
            if s.iter().chain(t.iter()).any(|value| !value.is_finite()) {
                return Err(BspError::Invalid("non-finite texture axes"));
            }
            texinfos.push(TexInfo {
                s,
                t,
                miptex: i32_at(data(TEXINFO), position + 32)?,
                flags: i32_at(data(TEXINFO), position + 36)?,
            });
        }

        let mut faces = Vec::with_capacity(face_count);
        // BSP29 dface_t (20 bytes): planenum i16, side i16, firstedge i32,
        // numedges i16, texinfo i16, styles[4], lightofs i32.
        for position in (0..lumps[FACES].len).step_by(20) {
            let plane = i16_at(data(FACES), position)?;
            let first = i32_at(data(FACES), position + 4)?;
            let count = i16_at(data(FACES), position + 8)? as i32;
            let texinfo = i16_at(data(FACES), position + 10)? as i32;
            let light_offset = i32_at(data(FACES), position + 16)?;
            if plane < 0 || plane as usize >= plane_count {
                return Err(BspError::Invalid("face plane index"));
            }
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
                light_offset,
            });
        }

        let mut marksurfaces = Vec::with_capacity(marksurface_count);
        for position in (0..lumps[MARKSURFACES].len).step_by(2) {
            let surface = u16_at(data(MARKSURFACES), position)? as usize;
            if surface >= face_count {
                return Err(BspError::Invalid("marksurface face index"));
            }
            marksurfaces.push(surface);
        }

        let mut leaves = Vec::with_capacity(leaf_count);
        for position in (0..lumps[LEAFS].len).step_by(28) {
            let contents = i32_at(data(LEAFS), position)?;
            let vis_offset = i32_at(data(LEAFS), position + 4)?;
            let first_mark = u16_at(data(LEAFS), position + 20)?;
            let mark_count = u16_at(data(LEAFS), position + 22)?;
            if first_mark as usize + mark_count as usize > marksurface_count {
                return Err(BspError::Invalid("leaf marksurface range"));
            }
            if vis_offset >= 0 && vis_offset as usize >= visibility.len() {
                return Err(BspError::Invalid("leaf visibility offset"));
            }
            leaves.push(Leaf {
                contents,
                vis_offset,
                first_mark_surface: first_mark,
                mark_surfaces: mark_count,
            });
        }

        let mut nodes = Vec::with_capacity(node_count);
        // BSP29 dnode_t (24 bytes): planenum i32, children[2] i16,
        // mins[3] i16, maxs[3] i16, firstface u16, numfaces u16.
        for position in (0..lumps[NODES].len).step_by(24) {
            let plane = i32_at(data(NODES), position)?;
            let front = i16_at(data(NODES), position + 4)?;
            let back = i16_at(data(NODES), position + 6)?;
            let first_face = u16_at(data(NODES), position + 20)?;
            let num_faces = u16_at(data(NODES), position + 22)?;
            if plane < 0 || plane as usize >= plane_count {
                return Err(BspError::Invalid("node plane index"));
            }
            for child in [front, back] {
                let child = child as i32;
                if child >= 0 {
                    if child as usize >= node_count {
                        return Err(BspError::Invalid("node child index"));
                    }
                } else if (-child - 1) as usize >= leaf_count {
                    return Err(BspError::Invalid("node leaf index"));
                }
            }
            if first_face as usize + num_faces as usize > face_count {
                return Err(BspError::Invalid("node face range"));
            }
            nodes.push(Node {
                plane,
                children: [front, back],
                first_face,
                face_count: num_faces,
            });
        }

        let mut clipnodes = Vec::with_capacity(clipnode_count);
        // BSP29 dclipnode_t (8 bytes): planenum i32, children[2] i16;
        // negative children are contents values rather than indexes.
        for position in (0..lumps[CLIPNODES].len).step_by(8) {
            let plane = i32_at(data(CLIPNODES), position)?;
            let front = i16_at(data(CLIPNODES), position + 4)?;
            let back = i16_at(data(CLIPNODES), position + 6)?;
            if plane < 0 || plane as usize >= plane_count {
                return Err(BspError::Invalid("clipnode plane index"));
            }
            for child in [front, back] {
                if child >= 0 && child as usize >= clipnode_count {
                    return Err(BspError::Invalid("clipnode child index"));
                }
            }
            clipnodes.push(ClipNode {
                plane,
                children: [front, back],
            });
        }

        let mut models = Vec::with_capacity(model_count);
        for position in (0..lumps[MODELS].len).step_by(64) {
            let first = i32_at(data(MODELS), position + 56)?;
            let count = i32_at(data(MODELS), position + 60)?;
            if first < 0 || count < 0 || first as usize + count as usize > face_count {
                return Err(BspError::Invalid("model face range"));
            }
            let head_nodes = [
                i32_at(data(MODELS), position + 36)?,
                i32_at(data(MODELS), position + 40)?,
                i32_at(data(MODELS), position + 44)?,
                i32_at(data(MODELS), position + 48)?,
            ];
            // Inline brush submodels may carry -1 headnodes; validate any non-negative root.
            if !nodes.is_empty() && head_nodes[0] >= 0 && head_nodes[0] as usize >= nodes.len() {
                return Err(BspError::Invalid("model root node"));
            }
            if !clipnodes.is_empty() {
                for root in &head_nodes[1..] {
                    if *root >= 0 && *root as usize >= clipnodes.len() {
                        return Err(BspError::Invalid("model hull root"));
                    }
                }
            }
            models.push(Model {
                head_nodes,
                vis_leafs: i32_at(data(MODELS), position + 52)?,
                first_face: first,
                face_count: count,
            });
        }

        let mut polygons = Vec::with_capacity(face_count);
        for face in &faces {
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
            polygons.push(polygon);
        }

        let mut face_lightmaps = Vec::with_capacity(face_count);
        for (index, face) in faces.iter().enumerate() {
            if face.light_offset < 0 {
                face_lightmaps.push(None);
                continue;
            }
            let info = texinfos[face.texture];
            let mut min_s = f32::INFINITY;
            let mut max_s = f32::NEG_INFINITY;
            let mut min_t = f32::INFINITY;
            let mut max_t = f32::NEG_INFINITY;
            for vertex in &polygons[index] {
                let s = vertex[0] * info.s[0]
                    + vertex[1] * info.s[1]
                    + vertex[2] * info.s[2]
                    + info.s[3];
                let t = vertex[0] * info.t[0]
                    + vertex[1] * info.t[1]
                    + vertex[2] * info.t[2]
                    + info.t[3];
                min_s = min_s.min(s);
                max_s = max_s.max(s);
                min_t = min_t.min(t);
                max_t = max_t.max(t);
            }
            if !min_s.is_finite() || !max_s.is_finite() || !min_t.is_finite() || !max_t.is_finite()
            {
                return Err(BspError::Invalid("face lightmap extents"));
            }
            let bmin_s = (min_s / 16.0).floor() as i32;
            let bmax_s = (max_s / 16.0).ceil() as i32;
            let bmin_t = (min_t / 16.0).floor() as i32;
            let bmax_t = (max_t / 16.0).ceil() as i32;
            let width = (i64::from(bmax_s) - i64::from(bmin_s) + 1).max(1) as usize;
            let height = (i64::from(bmax_t) - i64::from(bmin_t) + 1).max(1) as usize;
            // BSP29 uses one intensity byte per luxel, not RGB triples.
            let count = width
                .checked_mul(height)
                .ok_or(BspError::Invalid("lightmap size"))?;
            let offset = face.light_offset as usize;
            let end = offset
                .checked_add(count)
                .ok_or(BspError::Invalid("lightmap overflow"))?;
            let raw = lighting
                .get(offset..end)
                .ok_or(BspError::Invalid("face lightmap range"))?;
            let samples = raw.iter().map(|&l| [l; 3]).collect();
            face_lightmaps.push(Some(FaceLightmap {
                width,
                height,
                samples,
            }));
        }

        let mut face_triangles = Vec::with_capacity(faces.len());
        for (face_index, face) in faces.iter().enumerate() {
            let polygon = &polygons[face_index];
            let material = texinfos[face.texture].miptex.unsigned_abs() as usize;
            let color = palette(material);
            let emissive = if material % 8 == 4 || material % 8 >= 5 {
                0.8
            } else {
                0.0
            };
            let mut face_out = Vec::new();
            for index in 1..polygon.len() - 1 {
                face_out.push(Triangle::new(
                    [polygon[0], polygon[index], polygon[index + 1]],
                    color,
                    emissive,
                ));
            }
            face_triangles.push(face_out);
        }
        let mut triangles = Vec::new();
        let mut triangle_materials = Vec::new();
        let mut triangle_ranges = Vec::with_capacity(models.len());
        for model in &models {
            let start = triangles.len();
            for face_index in
                model.first_face as usize..(model.first_face + model.face_count) as usize
            {
                triangles.extend_from_slice(&face_triangles[face_index]);
                triangle_materials.extend(
                    std::iter::repeat(texinfos[faces[face_index].texture].miptex)
                        .take(face_triangles[face_index].len()),
                );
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
        let model_heads = models.iter().map(|model| model.head_nodes).collect();
        let model_visleafs = models.iter().map(|model| model.vis_leafs).collect();
        Ok(Self {
            entities,
            vertices,
            bounds,
            triangles,
            models: model_ranges,
            triangle_ranges,
            planes,
            texinfos,
            nodes,
            leaves,
            clipnodes,
            visibility,
            face_lightmaps,
            model_heads,
            model_visleafs,
            face_triangles,
            marksurfaces,
            triangle_materials,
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

    /// Decompress the potentially-visible leaf set (PVS RLE) for a leaf.
    pub fn visible_leaves(&self, leaf: usize) -> Result<Vec<usize>, BspError> {
        let current = self
            .leaves
            .get(leaf)
            .ok_or(BspError::Invalid("leaf index"))?;
        if current.vis_offset < 0 {
            // With no row available, do not hide any potentially visible geometry.
            return Ok((1..self.leaves.len()).collect());
        }
        let mut position = current.vis_offset as usize;
        // BSP leaf zero is the solid leaf and has no PVS bit. Bit zero
        // therefore describes leaf one, as specified by Quake BSP29.
        let mut index = 1usize;
        let mut visible = Vec::new();
        while index < self.leaves.len() {
            let byte = *self
                .visibility
                .get(position)
                .ok_or(BspError::Invalid("PVS truncated"))?;
            position += 1;
            if byte != 0 {
                for bit in 0..8 {
                    if index >= self.leaves.len() {
                        break;
                    }
                    if byte & (1 << bit) != 0 {
                        visible.push(index);
                    }
                    index += 1;
                }
            } else {
                let run = *self
                    .visibility
                    .get(position)
                    .ok_or(BspError::Invalid("PVS zero run truncated"))?;
                position += 1;
                if run == 0 {
                    return Err(BspError::Invalid("empty PVS run"));
                }
                index = index
                    .checked_add(run as usize * 8)
                    .ok_or(BspError::Invalid("PVS overflow"))?;
            }
        }
        Ok(visible)
    }

    /// Point-content query through the selected clip hull using decoded planes.
    pub fn hull_contents(
        &self,
        model: usize,
        hull: usize,
        point: [f32; 3],
    ) -> Result<i32, BspError> {
        if hull > 3 {
            return Err(BspError::Invalid("hull index"));
        }
        let root = *self
            .model_heads
            .get(model)
            .and_then(|heads| heads.get(hull))
            .ok_or(BspError::Invalid("model hull root"))?;
        if hull == 0 {
            // Hull 0 references BSP nodes and leaves rather than clipnodes.
            let mut next = root;
            let mut steps = 0usize;
            while next >= 0 {
                if steps > self.nodes.len() {
                    return Err(BspError::Invalid("node cycle"));
                }
                steps += 1;
                let node = self
                    .nodes
                    .get(next as usize)
                    .ok_or(BspError::Invalid("node index"))?;
                let plane = self
                    .planes
                    .get(node.plane as usize)
                    .ok_or(BspError::Invalid("node plane"))?;
                let side = plane.normal[0] * point[0]
                    + plane.normal[1] * point[1]
                    + plane.normal[2] * point[2]
                    - plane.dist;
                next = node.children[if side >= 0.0 { 0 } else { 1 }] as i32;
            }
            let leaf_index = (!next) as usize;
            return self
                .leaves
                .get(leaf_index)
                .map(|leaf| leaf.contents)
                .ok_or(BspError::Invalid("node leaf index"));
        }
        let mut next = root;
        let mut steps = 0usize;
        while next >= 0 {
            if steps > self.clipnodes.len() {
                return Err(BspError::Invalid("clipnode cycle"));
            }
            steps += 1;
            let node = self
                .clipnodes
                .get(next as usize)
                .ok_or(BspError::Invalid("clipnode index"))?;
            let plane = self
                .planes
                .get(node.plane as usize)
                .ok_or(BspError::Invalid("clipnode plane"))?;
            let side = plane.normal[0] * point[0]
                + plane.normal[1] * point[1]
                + plane.normal[2] * point[2]
                - plane.dist;
            next = node.children[if side >= 0.0 { 0 } else { 1 }] as i32;
        }
        Ok(next)
    }
}
