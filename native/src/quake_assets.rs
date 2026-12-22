//! Bounded, read-only access to Quake palettes and WAD2 mip textures.
use crate::archive::{Archive, ArchiveKind};
use std::collections::BTreeMap;

const MAX_TEXTURE_PIXELS: usize = 64 * 1024 * 1024;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuakeAssetError {
    InvalidPalette,
    InvalidWad2(&'static str),
    UnsupportedCompression(u8),
    EntryNotFound(String),
}
impl std::fmt::Display for QuakeAssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for QuakeAssetError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuakePalette {
    pub colors: [[u8; 3]; 256],
}
impl QuakePalette {
    pub fn from_lmp(bytes: &[u8]) -> Result<Self, QuakeAssetError> {
        if bytes.len() != 768 {
            return Err(QuakeAssetError::InvalidPalette);
        }
        let mut colors = [[0; 3]; 256];
        for (i, color) in colors.iter_mut().enumerate() {
            color.copy_from_slice(&bytes[i * 3..i * 3 + 3]);
        }
        Ok(Self { colors })
    }
    pub fn color(&self, index: u8) -> [u8; 3] {
        self.colors[index as usize]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuakeTexture {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
    pub rgba: Vec<u8>,
    pub average: [u8; 3],
}
impl QuakeTexture {
    pub fn decode_lump(bytes: &[u8], palette: &QuakePalette) -> Result<Self, QuakeAssetError> {
        if bytes.len() < 40 {
            return Err(QuakeAssetError::InvalidWad2("truncated miptex header"));
        }
        let name_bytes = &bytes[..16];
        let end = name_bytes.iter().position(|b| *b == 0).unwrap_or(16);
        let name = String::from_utf8_lossy(&name_bytes[..end]).into_owned();
        let width = u32::from_le_bytes(bytes[16..20].try_into().unwrap());
        let height = u32::from_le_bytes(bytes[20..24].try_into().unwrap());
        let offset = u32::from_le_bytes(bytes[24..28].try_into().unwrap()) as usize;
        let pixels_n = (width as usize)
            .checked_mul(height as usize)
            .filter(|n| *n <= MAX_TEXTURE_PIXELS)
            .ok_or(QuakeAssetError::InvalidWad2("invalid texture dimensions"))?;
        if width == 0 || height == 0 || offset < 40 || offset % 4 != 0 {
            return Err(QuakeAssetError::InvalidWad2("invalid mip0 offset"));
        }
        let end = offset
            .checked_add(pixels_n)
            .ok_or(QuakeAssetError::InvalidWad2("mip0 range overflow"))?;
        let indices = bytes
            .get(offset..end)
            .ok_or(QuakeAssetError::InvalidWad2("mip0 outside lump"))?
            .to_vec();
        let mut rgba = Vec::with_capacity(pixels_n * 4);
        let mut sum = [0u64; 3];
        for &index in &indices {
            let rgb = palette.color(index);
            for c in 0..3 {
                rgba.push(rgb[c]);
                sum[c] += rgb[c] as u64;
            }
            rgba.push(255);
        }
        let average =
            std::array::from_fn(|c| ((sum[c] + pixels_n as u64 / 2) / pixels_n as u64) as u8);
        Ok(Self {
            name,
            width,
            height,
            pixels: indices,
            rgba,
            average,
        })
    }
}

#[derive(Clone, Debug)]
pub struct BspTextures {
    pub palette: QuakePalette,
    textures: Vec<QuakeTexture>,
    names: BTreeMap<String, usize>,
}
impl BspTextures {
    pub fn from_archive(palette: QuakePalette, archive: &Archive) -> Result<Self, QuakeAssetError> {
        let mut textures = Vec::new();
        if archive.kind() == ArchiveKind::Wad2 {
            for entry in archive.list() {
                if entry.lump_type == Some(0x44) || entry.lump_type == Some(b'D') {
                    if let Some(comp) = entry.compression.filter(|v| *v != 0) {
                        return Err(QuakeAssetError::UnsupportedCompression(comp));
                    }
                    let bytes = archive
                        .read_bounded(entry.index, 64 * 1024 * 1024)
                        .map_err(|_| QuakeAssetError::InvalidWad2("cannot read texture lump"))?;
                    textures.push(QuakeTexture::decode_lump(bytes, &palette)?);
                }
            }
        }
        let names = textures
            .iter()
            .enumerate()
            .map(|(i, t)| (t.name.to_ascii_lowercase(), i))
            .collect();
        Ok(Self {
            palette,
            textures,
            names,
        })
    }
    /// Parse a raw WAD2 archive from memory, including one nested inside a PAK entry.
    pub fn from_wad2_bytes(palette: QuakePalette, bytes: &[u8]) -> Result<Self, QuakeAssetError> {
        if bytes.len() < 12 || &bytes[..4] != b"WAD2" {
            return Err(QuakeAssetError::InvalidWad2("not a WAD2 archive"));
        }
        let read32 = |p: usize| -> Result<u32, QuakeAssetError> {
            bytes
                .get(p..p + 4)
                .ok_or(QuakeAssetError::InvalidWad2("truncated WAD2 header"))
                .map(|v| u32::from_le_bytes(v.try_into().unwrap()))
        };
        let count = read32(4)? as usize;
        let table = read32(8)? as usize;
        if count > 65_536 {
            return Err(QuakeAssetError::InvalidWad2("too many WAD2 lumps"));
        }
        let table_end = count
            .checked_mul(32)
            .and_then(|n| n.checked_add(table))
            .ok_or(QuakeAssetError::InvalidWad2("WAD2 table overflow"))?;
        if table_end > bytes.len() {
            return Err(QuakeAssetError::InvalidWad2("WAD2 table outside archive"));
        }
        let mut textures = Vec::new();
        for index in 0..count {
            let p = table + index * 32;
            let position = read32(p)? as usize;
            let size = read32(p + 4)? as usize;
            let kind = bytes[p + 12];
            let compression = bytes[p + 13];
            if kind != 0x44 && kind != b'D' {
                continue;
            }
            if compression != 0 {
                return Err(QuakeAssetError::UnsupportedCompression(compression));
            }
            let end = position
                .checked_add(size)
                .ok_or(QuakeAssetError::InvalidWad2("WAD2 lump overflow"))?;
            let raw = bytes
                .get(position..end)
                .ok_or(QuakeAssetError::InvalidWad2("WAD2 lump outside archive"))?;
            textures.push(QuakeTexture::decode_lump(raw, &palette)?);
        }
        let names = textures
            .iter()
            .enumerate()
            .map(|(i, t)| (t.name.to_ascii_lowercase(), i))
            .collect();
        Ok(Self {
            palette,
            textures,
            names,
        })
    }

    /// Read a WAD2 resource file stored as a named entry within a PAK archive.
    pub fn from_pak_entry(
        palette: QuakePalette,
        archive: &Archive,
        path: &str,
    ) -> Result<Self, QuakeAssetError> {
        let entry = archive
            .list()
            .iter()
            .find(|entry| {
                entry
                    .path
                    .as_deref()
                    .is_some_and(|candidate| candidate.eq_ignore_ascii_case(path))
            })
            .ok_or_else(|| QuakeAssetError::EntryNotFound(path.into()))?;
        let bytes = archive
            .read_bounded(entry.index, 64 * 1024 * 1024)
            .map_err(|_| QuakeAssetError::InvalidWad2("cannot read WAD2 from PAK"))?;
        Self::from_wad2_bytes(palette, bytes)
    }
    pub fn list(&self) -> &[QuakeTexture] {
        &self.textures
    }
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.textures.iter().map(|t| t.name.as_str())
    }
    pub fn get(&self, name: &str) -> Option<&QuakeTexture> {
        self.names
            .get(&name.to_ascii_lowercase())
            .and_then(|i| self.textures.get(*i))
    }
    pub fn get_index(&self, index: usize) -> Option<&QuakeTexture> {
        self.textures.get(index)
    }
}
