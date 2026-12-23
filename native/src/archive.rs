//! Bounded, read-only readers for classic Doom WAD, Quake WAD2, and Quake PAK files.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const MAX_ARCHIVE_BYTES: u64 = 512 * 1024 * 1024;
pub const MAX_LUMPS: u32 = 1_000_000;
pub const MAX_LUMP_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_PAK_ENTRIES: u32 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArchiveKind {
    Wad,
    Wad2,
    Pak,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryInfo {
    pub index: usize,
    pub name: String,
    pub size: u32,
    pub offset: u32,
    pub namespace: Option<String>,
    pub map_group: Option<String>,
    pub lump_type: Option<u8>,
    pub compression: Option<u8>,
    pub width: Option<u16>,
    pub height: Option<u16>,
    pub path: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveSummary {
    pub kind: ArchiveKind,
    pub source: String,
    pub entries: usize,
    pub map_lumps_complete: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ArchiveError {
    Io(String),
    TooLarge(u64),
    Truncated(&'static str),
    InvalidSignature,
    InvalidDirectory(&'static str),
    Limit(&'static str),
    UnsupportedCompression(u8),
    EntryNotFound(String),
    EntryTooLarge(usize),
    MissingBase,
    MultipleBases,
    InvalidWadRole(usize),
}
impl std::fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for ArchiveError {}
#[derive(Clone, Debug)]
pub struct Archive {
    kind: ArchiveKind,
    source: PathBuf,
    bytes: Vec<u8>,
    entries: Vec<EntryInfo>,
    complete_classic_map: bool,
}

/// Report only directory completeness, never gameplay compatibility.
fn has_complete_classic_map(entries: &[EntryInfo]) -> bool {
    const REQUIRED: [&str; 9] = [
        "VERTEXES", "LINEDEFS", "SIDEDEFS", "SECTORS", "SEGS", "SSECTORS", "NODES", "REJECT",
        "BLOCKMAP",
    ];
    entries.iter().any(|marker| {
        marker.map_group.is_some()
            && marker.name == marker.map_group.as_deref().unwrap_or("")
            && REQUIRED.iter().all(|required| {
                entries
                    .iter()
                    .any(|entry| entry.map_group == marker.map_group && entry.name == *required)
            })
    })
}
fn u16at(b: &[u8], p: usize) -> u16 {
    u16::from_le_bytes([b[p], b[p + 1]])
}
fn u32at(b: &[u8], p: usize) -> u32 {
    u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]])
}
fn checked_range(off: u32, len: u32, total: usize) -> Result<(), ArchiveError> {
    let end = (off as u64)
        .checked_add(len as u64)
        .ok_or(ArchiveError::InvalidDirectory("range overflow"))?;
    if end > total as u64 {
        return Err(ArchiveError::InvalidDirectory("entry outside archive"));
    }
    Ok(())
}
impl Archive {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, ArchiveError> {
        Self::open_bounded(path, MAX_ARCHIVE_BYTES)
    }

    /// Same format admission with a caller-supplied byte ceiling for policy tests.
    pub fn open_bounded(
        path: impl AsRef<Path>,
        max_archive_bytes: u64,
    ) -> Result<Self, ArchiveError> {
        let path = path.as_ref();
        let meta = fs::metadata(path).map_err(|e| ArchiveError::Io(e.to_string()))?;
        if meta.len() > max_archive_bytes {
            return Err(ArchiveError::TooLarge(meta.len()));
        }
        let b = fs::read(path).map_err(|e| ArchiveError::Io(e.to_string()))?;
        Self::from_bytes(path, b)
    }

    pub(crate) fn from_bytes(path: &Path, b: Vec<u8>) -> Result<Self, ArchiveError> {
        if b.len() as u64 > MAX_ARCHIVE_BYTES {
            return Err(ArchiveError::TooLarge(b.len() as u64));
        }
        let kind = if b.len() < 4 {
            return Err(ArchiveError::Truncated("signature"));
        } else {
            match &b[..4] {
                b"IWAD" | b"PWAD" => ArchiveKind::Wad,
                b"WAD2" => ArchiveKind::Wad2,
                b"PACK" => ArchiveKind::Pak,
                _ => return Err(ArchiveError::InvalidSignature),
            }
        };
        let entries = match kind {
            ArchiveKind::Wad | ArchiveKind::Wad2 => {
                if b.len() < 12 {
                    return Err(ArchiveError::Truncated("header"));
                }
                let n = u32at(&b, 4);
                let dir = u32at(&b, 8);
                if n > MAX_LUMPS {
                    return Err(ArchiveError::Limit("lump count"));
                }
                let stride = if kind == ArchiveKind::Wad { 16u64 } else { 32 };
                let end = (dir as u64)
                    .checked_add(n as u64 * stride)
                    .ok_or(ArchiveError::InvalidDirectory("directory overflow"))?;
                if dir < 12 || end > b.len() as u64 {
                    return Err(ArchiveError::InvalidDirectory("directory outside archive"));
                }
                let mut v = Vec::with_capacity(n as usize);
                let mut ns = "global".to_string();
                let mut map: Option<String> = None;
                for i in 0..n as usize {
                    let p = dir as usize + i * stride as usize;
                    let (off, size, name, ty, comp, w, h) = if kind == ArchiveKind::Wad {
                        let mut a = [0; 8];
                        a.copy_from_slice(&b[p + 8..p + 16]);
                        (
                            u32at(&b, p),
                            u32at(&b, p + 4),
                            String::from_utf8_lossy(&a)
                                .trim_end_matches('\0')
                                .to_string(),
                            None,
                            None,
                            None,
                            None,
                        )
                    } else {
                        let mut a = [0; 16];
                        a.copy_from_slice(&b[p + 16..p + 32]);
                        (
                            u32at(&b, p),
                            u32at(&b, p + 4),
                            String::from_utf8_lossy(&a)
                                .trim_end_matches('\0')
                                .to_string(),
                            Some(b[p + 12]),
                            Some(b[p + 13]),
                            Some(u16at(&b, p + 8)),
                            Some(u16at(&b, p + 10)),
                        )
                    };
                    checked_range(off, size, b.len())?;
                    if size as usize > MAX_LUMP_BYTES {
                        return Err(ArchiveError::Limit("lump size"));
                    }
                    if kind == ArchiveKind::Wad {
                        match name.as_str() {
                            " S_START" | "S_START" => ns = "sprites".into(),
                            "S_END" => ns = "global".into(),
                            "F_START" => ns = "flats".into(),
                            "F_END" => ns = "global".into(),
                            "P_START" | "PP_START" => ns = "patches".into(),
                            "P_END" | "PP_END" => ns = "global".into(),
                            _ => {}
                        };
                        if name.len() == 4
                            && name.starts_with('E')
                            && name.as_bytes()[1].is_ascii_digit()
                            && name.as_bytes()[2] == b'M'
                        {
                            map = Some(name.clone());
                        } else if name.starts_with("MAP") && name.len() == 5 {
                            map = Some(name.clone());
                        }
                    }
                    v.push(EntryInfo {
                        index: i,
                        name,
                        size,
                        offset: off,
                        namespace: Some(ns.clone()),
                        map_group: map.clone(),
                        lump_type: ty,
                        compression: comp,
                        width: w,
                        height: h,
                        path: None,
                    });
                }
                v
            }
            ArchiveKind::Pak => {
                if b.len() < 12 {
                    return Err(ArchiveError::Truncated("PAK header"));
                }
                let off = u32at(&b, 4);
                let nbytes = u32at(&b, 8);
                if nbytes % 64 != 0 {
                    return Err(ArchiveError::InvalidDirectory(
                        "PAK directory size is not divisible by 64",
                    ));
                }
                let n = nbytes / 64;
                if n > MAX_PAK_ENTRIES {
                    return Err(ArchiveError::Limit("PAK entry count"));
                }
                checked_range(off, nbytes, b.len())?;
                let mut v = Vec::new();
                let mut seen = std::collections::HashSet::new();
                for i in 0..n as usize {
                    let p = off as usize + i * 64;
                    let raw = &b[p..p + 56];
                    let z = raw.iter().position(|x| *x == 0).unwrap_or(56);
                    let path = std::str::from_utf8(&raw[..z])
                        .map_err(|_| ArchiveError::InvalidDirectory("non-UTF8 PAK path"))?
                        .replace('\\', "/");
                    if path.starts_with('/')
                        || path.split('/').any(|x| x == ".." || x == ".")
                        || path.contains(':')
                    {
                        return Err(ArchiveError::InvalidDirectory("unsafe PAK path"));
                    }
                    let key = path.to_ascii_lowercase();
                    if !seen.insert(key) {
                        return Err(ArchiveError::InvalidDirectory(
                            "duplicate PAK path ignoring case",
                        ));
                    }
                    let pos = u32at(&b, p + 56);
                    let size = u32at(&b, p + 60);
                    checked_range(pos, size, b.len())?;
                    v.push(EntryInfo {
                        index: i,
                        name: path.rsplit('/').next().unwrap_or("").into(),
                        size,
                        offset: pos,
                        namespace: None,
                        map_group: None,
                        lump_type: None,
                        compression: None,
                        width: None,
                        height: None,
                        path: Some(path),
                    });
                }
                v.sort_by(|a, b| a.path.cmp(&b.path));
                v
            }
        };
        let complete_classic_map = has_complete_classic_map(&entries);
        Ok(Self {
            kind,
            source: path.to_path_buf(),
            bytes: b,
            entries,
            complete_classic_map,
        })
    }
    pub fn kind(&self) -> ArchiveKind {
        self.kind
    }
    /// Whether this archive declares the DOOM-family base IWAD role.
    pub fn is_base_iwad(&self) -> bool {
        self.kind == ArchiveKind::Wad && self.bytes.starts_with(b"IWAD")
    }
    pub fn summary(&self) -> ArchiveSummary {
        ArchiveSummary {
            kind: self.kind,
            source: self.source.display().to_string(),
            entries: self.entries.len(),
            map_lumps_complete: self.kind == ArchiveKind::Wad && self.complete_classic_map,
        }
    }
    pub fn list(&self) -> &[EntryInfo] {
        &self.entries
    }
    pub fn info(&self, index: usize) -> Option<&EntryInfo> {
        self.entries.iter().find(|e| e.index == index)
    }
    pub fn read_bounded(&self, index: usize, max_bytes: usize) -> Result<&[u8], ArchiveError> {
        let e = self
            .info(index)
            .ok_or_else(|| ArchiveError::EntryNotFound(index.to_string()))?;
        if e.size as usize > max_bytes {
            return Err(ArchiveError::EntryTooLarge(e.size as usize));
        }
        if self.kind == ArchiveKind::Wad2 && e.compression.unwrap_or(0) != 0 {
            return Err(ArchiveError::UnsupportedCompression(e.compression.unwrap()));
        }
        Ok(&self.bytes[e.offset as usize..e.offset as usize + e.size as usize])
    }
}

/// Ordered mounts: later archives are overlays and shadow earlier resources.
/// Duplicate names remain visible and are explained rather than discarded.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MountResolution {
    pub name: String,
    pub winner: usize,
    pub shadowed: Vec<usize>,
    pub precedence: String,
}
pub fn resolve_mounts(archives: &[Archive]) -> Vec<MountResolution> {
    let mut m = std::collections::BTreeMap::<String, Vec<usize>>::new();
    for (ai, a) in archives.iter().enumerate() {
        for e in &a.entries {
            let k = e.path.as_deref().unwrap_or(&e.name).to_ascii_lowercase();
            m.entry(k).or_default().push(ai);
        }
    }
    m.into_iter()
        .map(|(name, ids)| {
            let winner = *ids.last().unwrap_or(&0);
            MountResolution {
                name,
                winner,
                shadowed: ids.iter().copied().filter(|id| *id != winner).collect(),
                precedence: "later mounted archive wins; overlays shadow earlier resources".into(),
            }
        })
        .collect()
}
/// A validated DOOM-family stack: one IWAD base followed by caller-ordered PWAD overlays.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WadStack {
    pub base: usize,
    pub overlays: Vec<usize>,
    pub mounts: Vec<MountResolution>,
}
/// Validate a local ordered resource set without inventing a missing base archive.
pub fn resolve_wad_stack(archives: &[Archive]) -> Result<WadStack, ArchiveError> {
    for (index, archive) in archives.iter().enumerate() {
        if archive.kind != ArchiveKind::Wad {
            return Err(ArchiveError::InvalidWadRole(index));
        }
    }
    let bases: Vec<usize> = archives
        .iter()
        .enumerate()
        .filter_map(|(i, a)| a.is_base_iwad().then_some(i))
        .collect();
    match bases.as_slice() {
        [] => return Err(ArchiveError::MissingBase),
        [base] => {
            let overlays: Vec<usize> = (0..archives.len()).filter(|i| *i != *base).collect();
            let mut caller_indices = Vec::with_capacity(archives.len());
            caller_indices.push(*base);
            caller_indices.extend(overlays.iter().copied());
            let ordered: Vec<Archive> = caller_indices
                .iter()
                .map(|i| archives[*i].clone())
                .collect();
            let mut mounts = resolve_mounts(&ordered);
            for mount in &mut mounts {
                mount.winner = caller_indices[mount.winner];
                for shadowed in &mut mount.shadowed {
                    *shadowed = caller_indices[*shadowed];
                }
            }
            Ok(WadStack {
                base: *base,
                overlays,
                mounts,
            })
        }
        _ => Err(ArchiveError::MultipleBases),
    }
}
