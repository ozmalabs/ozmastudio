//! Bounded importer for classic Doom map geometry. Geometry is emitted for closed,
//! simple sector boundary loops; holes and disconnected contours are not triangulated.
use crate::{
    archive::{Archive, ArchiveError},
    types::Triangle,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vertex {
    pub x: i16,
    pub y: i16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Linedef {
    pub start: usize,
    pub end: usize,
    pub flags: u16,
    pub special: u16,
    pub tag: u16,
    pub right: Option<usize>,
    pub left: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Sidedef {
    pub x_offset: i16,
    pub y_offset: i16,
    pub upper: String,
    pub lower: String,
    pub middle: String,
    pub sector: usize,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Sector {
    pub floor_height: i16,
    pub ceiling_height: i16,
    pub floor_texture: String,
    pub ceiling_texture: String,
    pub light: i16,
    pub special: u16,
    pub tag: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Thing {
    pub x: i16,
    pub y: i16,
    pub angle: u16,
    pub kind: u16,
    pub flags: u16,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SectorMap {
    pub map_name: String,
    pub vertices: Vec<Vertex>,
    pub linedefs: Vec<Linedef>,
    pub sidedefs: Vec<Sidedef>,
    pub sectors: Vec<Sector>,
    pub things: Vec<Thing>,
    pub metadata: Vec<String>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SectorError {
    Archive(ArchiveError),
    MissingMap(String),
    MissingLump(&'static str),
    InvalidLump(&'static str),
    InvalidIndex(&'static str),
    InvalidName(&'static str),
    InvalidGeometry,
}
impl From<ArchiveError> for SectorError {
    fn from(e: ArchiveError) -> Self {
        Self::Archive(e)
    }
}
impl std::fmt::Display for SectorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for SectorError {}
fn u16le(b: &[u8], p: usize) -> u16 {
    u16::from_le_bytes([b[p], b[p + 1]])
}
fn i16le(b: &[u8], p: usize) -> i16 {
    i16::from_le_bytes([b[p], b[p + 1]])
}
fn lump<'a>(a: &'a Archive, entries: &[usize], name: &str) -> Result<&'a [u8], SectorError> {
    let i = entries
        .iter()
        .copied()
        .find(|&i| a.info(i).is_some_and(|e| e.name.eq_ignore_ascii_case(name)))
        .ok_or(SectorError::MissingLump(match name {
            "THINGS" => "THINGS",
            "LINEDEFS" => "LINEDEFS",
            "SIDEDEFS" => "SIDEDEFS",
            "VERTEXES" => "VERTEXES",
            "SECTORS" => "SECTORS",
            _ => "metadata",
        }))?;
    Ok(a.read_bounded(i, 64 * 1024 * 1024)?)
}
fn records(b: &[u8], stride: usize, name: &'static str) -> Result<usize, SectorError> {
    if b.len() % stride != 0 {
        Err(SectorError::InvalidLump(name))
    } else {
        Ok(b.len() / stride)
    }
}
fn tex(b: &[u8]) -> Result<String, SectorError> {
    let end = b.iter().position(|x| *x == 0).unwrap_or(b.len());
    let s = std::str::from_utf8(&b[..end]).map_err(|_| SectorError::InvalidName("texture"))?;
    if s.bytes().any(|c| c < 32 || c == b'/' || c == b'\\') {
        return Err(SectorError::InvalidName("texture"));
    }
    Ok(s.trim().to_owned())
}
impl SectorMap {
    pub fn from_archive(a: &Archive, map_name: &str) -> Result<Self, SectorError> {
        let marker = a
            .list()
            .iter()
            .find(|e| {
                e.name.eq_ignore_ascii_case(map_name)
                    && (e.map_group.is_some()
                        || e.name.starts_with("MAP")
                        || e.name.starts_with('E'))
            })
            .ok_or_else(|| SectorError::MissingMap(map_name.into()))?;
        let group = marker.name.clone();
        let entries: Vec<usize> = a
            .list()
            .iter()
            .filter(|e| {
                e.map_group
                    .as_deref()
                    .is_some_and(|g| g.eq_ignore_ascii_case(&group))
            })
            .map(|e| e.index)
            .collect();
        let vb = lump(a, &entries, "VERTEXES")?;
        let lb = lump(a, &entries, "LINEDEFS")?;
        let sb = lump(a, &entries, "SIDEDEFS")?;
        let cb = lump(a, &entries, "SECTORS")?;
        let tb = lump(a, &entries, "THINGS")?;
        let mut vertices = Vec::new();
        for p in (0..vb.len()).step_by(4) {
            if vb.len() - p < 4 {
                return Err(SectorError::InvalidLump("VERTEXES"));
            }
            vertices.push(Vertex {
                x: i16le(vb, p),
                y: i16le(vb, p + 2),
            });
        }
        let mut sectors = Vec::new();
        for p in (0..cb.len()).step_by(26) {
            if cb.len() - p < 26 {
                return Err(SectorError::InvalidLump("SECTORS"));
            }
            sectors.push(Sector {
                floor_height: i16le(cb, p),
                ceiling_height: i16le(cb, p + 2),
                floor_texture: tex(&cb[p + 4..p + 12])?,
                ceiling_texture: tex(&cb[p + 12..p + 20])?,
                light: i16le(cb, p + 20),
                special: u16le(cb, p + 22),
                tag: u16le(cb, p + 24),
            });
        }
        let mut sidedefs = Vec::new();
        for p in (0..sb.len()).step_by(30) {
            if sb.len() - p < 30 {
                return Err(SectorError::InvalidLump("SIDEDEFS"));
            }
            let sector = u16le(sb, p + 28) as usize;
            if sector >= sectors.len() {
                return Err(SectorError::InvalidIndex("sidedef sector"));
            }
            sidedefs.push(Sidedef {
                x_offset: i16le(sb, p),
                y_offset: i16le(sb, p + 2),
                upper: tex(&sb[p + 4..p + 12])?,
                lower: tex(&sb[p + 12..p + 20])?,
                middle: tex(&sb[p + 20..p + 28])?,
                sector,
            });
        }
        let mut linedefs = Vec::new();
        for p in (0..lb.len()).step_by(14) {
            if lb.len() - p < 14 {
                return Err(SectorError::InvalidLump("LINEDEFS"));
            }
            let start = u16le(lb, p) as usize;
            let end = u16le(lb, p + 2) as usize;
            let r = u16le(lb, p + 10);
            let l = u16le(lb, p + 12);
            if start >= vertices.len() || end >= vertices.len() {
                return Err(SectorError::InvalidIndex("linedef vertex"));
            }
            for x in [r, l] {
                if x != 0xffff && x as usize >= sidedefs.len() {
                    return Err(SectorError::InvalidIndex("linedef sidedef"));
                }
            }
            linedefs.push(Linedef {
                start,
                end,
                flags: u16le(lb, p + 4),
                special: u16le(lb, p + 6),
                tag: u16le(lb, p + 8),
                right: (r != 0xffff).then_some(r as usize),
                left: (l != 0xffff).then_some(l as usize),
            });
        }
        let mut things = Vec::new();
        for p in (0..tb.len()).step_by(10) {
            if tb.len() - p < 10 {
                return Err(SectorError::InvalidLump("THINGS"));
            }
            things.push(Thing {
                x: i16le(tb, p),
                y: i16le(tb, p + 2),
                angle: u16le(tb, p + 4),
                kind: u16le(tb, p + 6),
                flags: u16le(tb, p + 8),
            });
        }
        records(vb, 4, "VERTEXES")?;
        records(lb, 14, "LINEDEFS")?;
        records(sb, 30, "SIDEDEFS")?;
        records(cb, 26, "SECTORS")?;
        records(tb, 10, "THINGS")?;
        let mut metadata = Vec::new();
        for n in ["SEGS", "SSECTORS", "NODES", "REJECT", "BLOCKMAP"] {
            if entries
                .iter()
                .any(|&i| a.info(i).is_some_and(|e| e.name.eq_ignore_ascii_case(n)))
            {
                metadata.push(n.into());
            }
        }
        Ok(Self {
            map_name: group,
            vertices,
            linedefs,
            sidedefs,
            sectors,
            things,
            metadata,
        })
    }
    pub fn update_sector_height(
        &mut self,
        id: usize,
        floor: Option<i16>,
        ceiling: Option<i16>,
    ) -> bool {
        if let Some(s) = self.sectors.get_mut(id) {
            if let Some(v) = floor {
                s.floor_height = v
            }
            if let Some(v) = ceiling {
                s.ceiling_height = v
            }
            true
        } else {
            false
        }
    }
    pub fn spawn(&self) -> Option<[f32; 3]> {
        self.things
            .iter()
            .find(|t| t.kind == 1)
            .map(|t| [t.x as f32, 0.0, t.y as f32])
    }
    pub fn bounds(&self) -> Option<([f32; 3], [f32; 3])> {
        let first = self.vertices.first()?;
        let (mut x0, mut x1, mut z0, mut z1) = (
            first.x as f32,
            first.x as f32,
            first.y as f32,
            first.y as f32,
        );
        for v in &self.vertices {
            x0 = x0.min(v.x as f32);
            x1 = x1.max(v.x as f32);
            z0 = z0.min(v.y as f32);
            z1 = z1.max(v.y as f32)
        }
        let y0 = self
            .sectors
            .iter()
            .map(|s| s.floor_height as f32)
            .fold(0.0, f32::min);
        let y1 = self
            .sectors
            .iter()
            .map(|s| s.ceiling_height as f32)
            .fold(0.0, f32::max);
        Some(([x0, y0, z0], [x1, y1, z1]))
    }
    pub fn point_sector(&self, x: f32, y: f32) -> Option<usize> {
        for index in 0..self.sectors.len() {
            let mut inside = false;
            for line in &self.linedefs {
                for side in [line.right, line.left].into_iter().flatten() {
                    if self.sidedefs[side].sector != index {
                        continue;
                    }
                    let a = self.vertices[line.start];
                    let b = self.vertices[line.end];
                    let (ax, ay, bx, by) = (a.x as f32, a.y as f32, b.x as f32, b.y as f32);
                    if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
                        inside = !inside;
                    }
                    break;
                }
            }
            if inside {
                return Some(index);
            }
        }
        None
    }
    pub fn to_triangles(&self) -> Vec<Triangle> {
        self.emit(|_, _| {})
    }

    /// Parallel to the current geometry, including newly exposed moving spans.
    pub fn material_ids(&self) -> Vec<&str> {
        let mut names = Vec::new();
        self.emit(|name, count| names.extend(std::iter::repeat_n(name, count)));
        names
    }

    fn emit<'a>(&'a self, mut material: impl FnMut(&'a str, usize)) -> Vec<Triangle> {
        fn color(name: &str, light: i16) -> [u8; 3] {
            let base = match name {
                "OZADECK" => [66, 83, 94],
                "OZACEIL" => [14, 21, 32],
                "OZATRIM" => [111, 133, 140],
                "OZAGUIDE" => [64, 222, 230],
                "OZAHULL" => [38, 54, 69],
                _ => [100, 112, 120],
            };
            let scale = (light as f32 / 176.0).clamp(0.35, 1.25);
            [0, 1, 2].map(|i| (base[i] as f32 * scale).min(255.0) as u8)
        }
        fn quad(out: &mut Vec<Triangle>, a: Vertex, b: Vertex, low: f32, high: f32, rgb: [u8; 3]) {
            if high <= low {
                return;
            }
            let p = [
                [a.x as f32, low, a.y as f32],
                [b.x as f32, low, b.y as f32],
                [b.x as f32, high, b.y as f32],
            ];
            out.push(Triangle::new(p, rgb, 0.0));
            out.push(Triangle::new(
                [p[0], p[2], [a.x as f32, high, a.y as f32]],
                rgb,
                0.0,
            ));
        }
        let mut out = Vec::new();
        for (s, sec) in self.sectors.iter().enumerate() {
            let mut edges = Vec::new();
            for l in &self.linedefs {
                for side in [l.right, l.left].into_iter().flatten() {
                    if self.sidedefs[side].sector == s {
                        edges.push((l.start, l.end));
                        break;
                    }
                }
            }
            if edges.is_empty() {
                continue;
            }
            let mut loopv = vec![edges[0].0, edges[0].1];
            edges.remove(0);
            while loopv.len() <= self.linedefs.len() {
                let last = *loopv.last().unwrap();
                if last == loopv[0] {
                    break;
                }
                let Some(i) = edges.iter().position(|e| e.0 == last || e.1 == last) else {
                    break;
                };
                let e = edges.remove(i);
                loopv.push(if e.0 == last { e.1 } else { e.0 });
            }
            if loopv.last() != loopv.first() || loopv.len() < 4 {
                continue;
            }
            loopv.pop();
            let floor_rgb = color(&sec.floor_texture, sec.light);
            let ceil_rgb = color(&sec.ceiling_texture, sec.light);
            for i in 1..loopv.len() - 1 {
                let a = self.vertices[loopv[0]];
                let b = self.vertices[loopv[i]];
                let c = self.vertices[loopv[i + 1]];
                for (h, rgb, name) in [
                    (sec.floor_height, floor_rgb, &sec.floor_texture),
                    (sec.ceiling_height, ceil_rgb, &sec.ceiling_texture),
                ] {
                    material(name, 1);
                    out.push(Triangle::new(
                        [
                            [a.x as f32, h as f32, a.y as f32],
                            [b.x as f32, h as f32, b.y as f32],
                            [c.x as f32, h as f32, c.y as f32],
                        ],
                        rgb,
                        0.0,
                    ));
                }
            }
        }
        for l in &self.linedefs {
            let a = self.vertices[l.start];
            let b = self.vertices[l.end];
            let sides = [l.right, l.left];
            for side in sides.into_iter().flatten() {
                let sd = &self.sidedefs[side];
                let s = &self.sectors[sd.sector];
                let other = sides
                    .into_iter()
                    .flatten()
                    .find(|x| *x != side)
                    .and_then(|x| self.sidedefs.get(x))
                    .and_then(|x| self.sectors.get(x.sector));
                if let Some(o) = other {
                    if o.floor_height > s.floor_height {
                        let high = (o.floor_height as f32).min(s.ceiling_height as f32);
                        if high > s.floor_height as f32 {
                            material(&sd.lower, 2);
                        }
                        quad(
                            &mut out,
                            a,
                            b,
                            s.floor_height as f32,
                            high,
                            color(&sd.lower, s.light),
                        );
                    }
                    if o.ceiling_height < s.ceiling_height {
                        let low = (o.ceiling_height as f32).max(s.floor_height as f32);
                        if low < s.ceiling_height as f32 {
                            material(&sd.upper, 2);
                        }
                        quad(
                            &mut out,
                            a,
                            b,
                            low,
                            s.ceiling_height as f32,
                            color(&sd.upper, s.light),
                        );
                    }
                } else {
                    if s.ceiling_height > s.floor_height {
                        material(&sd.middle, 2);
                    }
                    quad(
                        &mut out,
                        a,
                        b,
                        s.floor_height as f32,
                        s.ceiling_height as f32,
                        color(&sd.middle, s.light),
                    );
                }
            }
        }
        out
    }
}
