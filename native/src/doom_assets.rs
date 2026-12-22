//! Bounded read-only decoders for the common indexed Doom art and DMX sounds.
use crate::archive::{Archive, ArchiveKind};

pub const MAX_IMAGE_PIXELS: usize = 16 * 1024 * 1024;
const MAX_PATCHES: usize = 16_384;
const MAX_TEXTURES: usize = 16_384;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetError {
    WrongArchive,
    Missing(&'static str),
    Invalid(&'static str),
    Limit(&'static str),
}
impl std::fmt::Display for AssetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}
impl std::error::Error for AssetError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Image {
    pub width: u16,
    pub height: u16,
    pub pixels: Vec<Option<[u8; 3]>>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sound {
    pub sample_rate: u16,
    pub samples: Vec<u8>,
}
#[derive(Clone, Debug)]
pub struct DoomAssets {
    palettes: Vec<Vec<[u8; 3]>>,
    patches: Vec<String>,
    textures: Vec<(String, Image)>,
    sprites: Vec<(String, Image)>,
    sounds: Vec<(String, Sound)>,
}

fn u16at(b: &[u8], p: usize) -> Result<u16, AssetError> {
    let s = b
        .get(p..p.checked_add(2).ok_or(AssetError::Invalid("offset"))?)
        .ok_or(AssetError::Invalid("truncated u16"))?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}
fn i16at(b: &[u8], p: usize) -> Result<i16, AssetError> {
    Ok(u16at(b, p)? as i16)
}
fn u32at(b: &[u8], p: usize) -> Result<u32, AssetError> {
    let s = b
        .get(p..p.checked_add(4).ok_or(AssetError::Invalid("offset"))?)
        .ok_or(AssetError::Invalid("truncated u32"))?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}
fn name(b: &[u8]) -> String {
    let n = b.iter().position(|x| *x == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..n]).to_ascii_uppercase()
}
fn product(w: u16, h: u16) -> Result<usize, AssetError> {
    let n = (w as usize)
        .checked_mul(h as usize)
        .ok_or(AssetError::Limit("image dimensions"))?;
    if n == 0 || n > MAX_IMAGE_PIXELS {
        return Err(AssetError::Limit("image pixels"));
    }
    Ok(n)
}
fn decode_picture(b: &[u8], pal: &[[u8; 3]]) -> Result<Image, AssetError> {
    let w = u16at(b, 0)?;
    let h = u16at(b, 2)?;
    let n = product(w, h)?;
    let _left = i16at(b, 4)?;
    let _top = i16at(b, 6)?;
    let table = 8usize
        .checked_add(w as usize * 4)
        .ok_or(AssetError::Limit("column table"))?;
    if table > b.len() {
        return Err(AssetError::Invalid("truncated column table"));
    }
    let mut pixels = vec![None; n];
    for x in 0..w as usize {
        let off = u32at(b, 8 + x * 4)? as usize;
        if off >= b.len() {
            return Err(AssetError::Invalid("column offset"));
        }
        let mut p = off;
        let mut posts = 0;
        loop {
            let top = *b.get(p).ok_or(AssetError::Invalid("truncated post"))?;
            p += 1;
            if top == 255 {
                break;
            }
            let len = *b.get(p).ok_or(AssetError::Invalid("truncated post"))? as usize;
            p += 1;
            p = p.checked_add(1).ok_or(AssetError::Invalid("post offset"))?;
            let end = p.checked_add(len).ok_or(AssetError::Limit("post length"))?;
            let data = b
                .get(p..end)
                .ok_or(AssetError::Invalid("truncated post pixels"))?;
            for (i, &c) in data.iter().enumerate() {
                let y = top as usize + i;
                if y < h as usize {
                    pixels[y * w as usize + x] = Some(
                        *pal.get(c as usize)
                            .ok_or(AssetError::Invalid("palette index"))?,
                    );
                }
            }
            p = end
                .checked_add(1)
                .ok_or(AssetError::Invalid("post padding"))?;
            posts += 1;
            if posts > h as usize + 1 {
                return Err(AssetError::Limit("posts per column"));
            }
        }
    }
    Ok(Image {
        width: w,
        height: h,
        pixels,
    })
}
impl DoomAssets {
    pub fn from_archive(a: &Archive) -> Result<Self, AssetError> {
        if a.kind() != ArchiveKind::Wad {
            return Err(AssetError::WrongArchive);
        };
        let read = |n: &str| -> Result<&[u8], AssetError> {
            let e = a
                .list()
                .iter()
                .find(|e| e.name.eq_ignore_ascii_case(n))
                .ok_or(AssetError::Missing(match n {
                    "PLAYPAL" => "PLAYPAL",
                    "PNAMES" => "PNAMES",
                    "_" => "lump",
                    _ => "lump",
                }))?;
            a.read_bounded(e.index, crate::archive::MAX_LUMP_BYTES)
                .map_err(|_| AssetError::Invalid("lump read"))
        };
        let p = read("PLAYPAL")?;
        if p.len() < 14 * 768 {
            return Err(AssetError::Invalid("PLAYPAL length"));
        }
        let palettes = p[..14 * 768]
            .chunks_exact(768)
            .map(|chunk| chunk.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect())
            .collect::<Vec<Vec<[u8; 3]>>>();
        let pn = read("PNAMES")?;
        let count = u32at(pn, 0)? as usize;
        if count > MAX_PATCHES
            || 4usize
                .checked_add(count.checked_mul(8).ok_or(AssetError::Limit("PNAMES"))?)
                .ok_or(AssetError::Limit("PNAMES"))?
                > pn.len()
        {
            return Err(AssetError::Invalid("PNAMES length"));
        }
        let patches = (0..count)
            .map(|i| name(&pn[4 + i * 8..12 + i * 8]))
            .collect::<Vec<_>>();
        let mut textures = Vec::new();
        for tn in ["TEXTURE1", "TEXTURE2"] {
            if let Some(e) = a.list().iter().find(|e| e.name.eq_ignore_ascii_case(tn)) {
                let b = a
                    .read_bounded(e.index, crate::archive::MAX_LUMP_BYTES)
                    .map_err(|_| AssetError::Invalid("texture lump"))?;
                let cnt = u32at(b, 0)? as usize;
                if cnt > MAX_TEXTURES || 4 + cnt * 4 > b.len() {
                    return Err(AssetError::Invalid("texture directory"));
                }
                for i in 0..cnt {
                    let o = u32at(b, 4 + i * 4)? as usize;
                    if o.checked_add(22).filter(|x| *x <= b.len()).is_none() {
                        return Err(AssetError::Invalid("texture header"));
                    }
                    let nm = name(&b[o..o + 8]);
                    // Doom maptexture_t: name8, masked int32, width/height i16,
                    // columndirectory int32, patchcount i16, then 10-byte mappatches.
                    let w = u16at(b, o + 12)?;
                    let h = u16at(b, o + 14)?;
                    let n = product(w, h)?;
                    let pc = u16at(b, o + 20)? as usize;
                    if pc > MAX_PATCHES || o + 22 + pc * 10 > b.len() {
                        return Err(AssetError::Invalid("texture patches"));
                    }
                    let mut img = Image {
                        width: w,
                        height: h,
                        pixels: vec![None; n],
                    };
                    for j in 0..pc {
                        let q = o + 22 + j * 10;
                        let ox = i16at(b, q)? as i32;
                        let oy = i16at(b, q + 2)? as i32;
                        let pi = u16at(b, q + 4)? as usize;
                        let patchname =
                            patches.get(pi).ok_or(AssetError::Invalid("patch index"))?;
                        let Some(pe) = a
                            .list()
                            .iter()
                            .find(|e| e.name.eq_ignore_ascii_case(patchname))
                        else {
                            // Shareware/partial IWADs can list textures whose patches
                            // are not installed; leave those texels transparent.
                            continue;
                        };
                        let patch = decode_picture(
                            a.read_bounded(pe.index, crate::archive::MAX_LUMP_BYTES)
                                .map_err(|_| AssetError::Invalid("patch read"))?,
                            &palettes[0],
                        )?;
                        for y in 0..patch.height as usize {
                            for x in 0..patch.width as usize {
                                let dx = ox + x as i32;
                                let dy = oy + y as i32;
                                if dx >= 0 && dy >= 0 && dx < w as i32 && dy < h as i32 {
                                    let v = patch.pixels[y * patch.width as usize + x];
                                    if v.is_some() {
                                        img.pixels[dy as usize * w as usize + dx as usize] = v;
                                    }
                                }
                            }
                        }
                    }
                    textures.push((nm, img));
                }
            }
        }
        let mut sprites = Vec::new();
        let mut inside = false;
        for e in a.list() {
            if e.name.eq_ignore_ascii_case("S_START") {
                inside = true;
                continue;
            }
            if e.name.eq_ignore_ascii_case("S_END") {
                inside = false;
                continue;
            }
            if inside && !e.name.is_empty() {
                if let Ok(b) = a.read_bounded(e.index, crate::archive::MAX_LUMP_BYTES) {
                    if let Ok(img) = decode_picture(b, &palettes[0]) {
                        sprites.push((e.name.clone(), img));
                    }
                }
            }
        }
        let mut sounds = Vec::new();
        for e in a.list() {
            if e.name.starts_with("DS") {
                let b = a
                    .read_bounded(e.index, crate::archive::MAX_LUMP_BYTES)
                    .map_err(|_| AssetError::Invalid("sound read"))?;
                if b.len() < 8 || u16at(b, 0)? != 3 {
                    return Err(AssetError::Invalid("DMX header"));
                }
                let rate = u16at(b, 2)?;
                let len = u32at(b, 4)? as usize;
                if len > crate::archive::MAX_LUMP_BYTES || 8usize.checked_add(len) != Some(b.len())
                {
                    return Err(AssetError::Invalid("DMX sample length"));
                }
                sounds.push((
                    e.name.clone(),
                    Sound {
                        sample_rate: rate,
                        samples: b[8..].to_vec(),
                    },
                ));
            }
        }
        Ok(Self {
            palettes,
            patches,
            textures,
            sprites,
            sounds,
        })
    }
    pub fn palette(&self, index: usize) -> Option<&[[u8; 3]]> {
        self.palettes.get(index).map(Vec::as_slice)
    }
    pub fn patches(&self) -> &[String] {
        &self.patches
    }
    pub fn texture(&self, name: &str) -> Option<&Image> {
        self.textures
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|x| &x.1)
    }
    pub fn texture_names(&self) -> impl Iterator<Item = &str> {
        self.textures.iter().map(|x| x.0.as_str())
    }
    pub fn sprite(&self, name: &str) -> Option<&Image> {
        self.sprites
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|x| &x.1)
    }
    pub fn sprite_names(&self) -> impl Iterator<Item = &str> {
        self.sprites.iter().map(|x| x.0.as_str())
    }
    pub fn sound(&self, name: &str) -> Option<&Sound> {
        self.sounds
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|x| &x.1)
    }
    pub fn sound_names(&self) -> impl Iterator<Item = &str> {
        self.sounds.iter().map(|x| x.0.as_str())
    }
}
