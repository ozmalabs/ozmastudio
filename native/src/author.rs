//! One immutable input read. Editor and runtime both derive from this snapshot.
use crate::{
    archive::{Archive, ArchiveKind, MAX_ARCHIVE_BYTES},
    bsp::BspMap,
    level_game::LevelGame,
    sector::SectorMap,
};
use sha2::{Digest, Sha256};
use std::{fs::File, io::Read, path::Path};

#[derive(Clone)]
pub struct Document {
    game: LevelGame,
    pub(crate) identity: String,
    mounts: Vec<String>,
    entities: Vec<String>,
    triggers: Vec<String>,
}

impl Document {
    pub fn open(path: &Path, entry: Option<&str>) -> Result<Self, String> {
        let mut bytes = Vec::new();
        File::open(path)
            .map_err(|e| e.to_string())?
            .take(MAX_ARCHIVE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
            return Err("editor source too large".into());
        }
        let identity = format!("{:x}:{}", Sha256::digest(&bytes), entry.unwrap_or_default());
        let (game, mut mounts) = if let Some(name) = entry {
            let archive = Archive::from_bytes(path, bytes).map_err(|e| e.to_string())?;
            let game = match archive.kind() {
                ArchiveKind::Pak => LevelGame::from_bsp_map(
                    BspMap::from_pak(&archive, name).map_err(|e| e.to_string())?,
                    1,
                )?,
                ArchiveKind::Wad => LevelGame::from_sector_map(
                    SectorMap::from_archive(&archive, name).map_err(|e| e.to_string())?,
                    1,
                )?,
                _ => return Err("select a WAD map or PAK BSP".into()),
            };
            let mut rows = vec![format!("{:?} / {} / READ ONLY", archive.kind(), name)];
            rows.extend(archive.list().iter().map(|e| {
                format!(
                    "{}  {} B  {}",
                    e.index,
                    e.size,
                    e.path.as_deref().unwrap_or(&e.name)
                )
            }));
            (game, rows)
        } else {
            let map = BspMap::from_bytes(&bytes).map_err(|e| e.to_string())?;
            let mut rows = vec![format!("BSP29 / {} B / READ ONLY", bytes.len())];
            for (i, label) in [
                "Entities",
                "Planes",
                "Textures",
                "Vertices",
                "Visibility",
                "Nodes",
                "Texinfo",
                "Faces",
                "Lighting",
                "Clipnodes",
                "Leaves",
                "Marksurfaces",
                "Edges",
                "Surfedges",
                "Models",
            ]
            .iter()
            .enumerate()
            {
                let p = 8 + 8 * i;
                rows.push(format!(
                    "{i}  {label}  {} B",
                    u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap())
                ));
            }
            (LevelGame::from_bsp_map(map, 1)?, rows)
        };
        mounts.insert(
            1,
            if crate::compat::route(&identity[..64], entry.unwrap_or_default()).is_some() {
                "BASE PLAYABLE / STUDIO RULES / EDITS UNTESTED"
            } else {
                "UNSUPPORTED / NO COMPLETION PROOF / TEST ONLY"
            }
            .into(),
        );
        let mut entities = vec![game.title()];
        match &game {
            LevelGame::Sector(g) => {
                let map = g.map();
                let mut groups = vec![vec![]; map.sectors.len() + 1];
                for (id, t) in map.things.iter().enumerate() {
                    let parent = map
                        .point_sector(t.x as f32, t.y as f32)
                        .unwrap_or(map.sectors.len());
                    groups[parent]
                        .push(format!("    Thing {id}  type {}  {},{}", t.kind, t.x, t.y));
                }
                for (i, children) in groups.into_iter().enumerate() {
                    if let Some(s) = map.sectors.get(i) {
                        entities.push(format!(
                            "  Sector {i}  tag {}  Z {}..{}",
                            s.tag, s.floor_height, s.ceiling_height
                        ))
                    } else if !children.is_empty() {
                        entities.push("  Unassigned".into())
                    }
                    entities.extend(children);
                }
            }
            LevelGame::Bsp(g) => {
                for (id, e) in g.map().entities.iter().enumerate() {
                    entities.push(format!(
                        "  Entity {id}  {}",
                        e.get("classname").unwrap_or("unknown")
                    ));
                    for (key, value) in &e.properties {
                        if key != "classname" {
                            entities.push(format!("    {key}: {value}"));
                        }
                    }
                }
            }
        }
        let triggers = game.triggers();
        Ok(Self {
            game,
            mounts,
            entities,
            triggers,
            identity,
        })
    }
    pub fn play(&self) -> LevelGame {
        self.game.clone()
    }
    pub fn mounts(&self) -> &[String] {
        &self.mounts
    }
    pub fn entities(&self) -> &[String] {
        &self.entities
    }
    pub fn triggers(&self) -> &[String] {
        &self.triggers
    }
    pub fn toggle(&mut self, index: usize) {
        self.game.toggle(index);
        self.triggers = self.game.triggers();
    }
    pub(crate) fn shift(&mut self, index: usize, units: i16) {
        self.game.shift(index, units);
        self.triggers = self.game.triggers();
    }
    pub fn sector(&self) -> Option<&SectorMap> {
        self.game.sector()
    }
    pub fn bsp(&self) -> Option<&BspMap> {
        self.game.bsp()
    }
}
