//! Per-entry evidence. Never infer completion from an importer or a player start.
use crate::{
    archive::{Archive, ArchiveKind, MAX_ARCHIVE_BYTES},
    bsp::BspMap,
    render::Renderer,
    sector::SectorMap,
    types::{Camera, Triangle},
};
use sha2::{Digest, Sha256};
use std::{io::Read, path::Path};

#[derive(Default, serde::Serialize)]
pub struct Row {
    pub index: Option<usize>,
    pub runtime: String,
    pub resources: String,
    pub sha256: String,
    pub entry: String,
    pub status: String,
    pub reason: String,
    pub triangles: usize,
    pub unsupported: Vec<String>,
    pub missing: Vec<String>,
    pub materials: Vec<String>,
    pub trace: Option<String>,
}

// The test suite independently replays every listed entry through app::Player.
// Neither file names alone nor an identical BSP in a different archive qualify.
pub(crate) fn route(digest: &str, entry: &str) -> Option<&'static str> {
    let name = include_str!("../fixtures/LEVEL_SHA256SUMS")
        .lines()
        .find_map(|line| {
            let (hash, name) = line.split_once("  ")?;
            (hash == digest).then_some(name)
        })?;
    match (name, entry) {
        ("relay_lock.pwad", "MAP01") => Some("relay_lock_route.trace"),
        ("parallax.bsp", "") | ("parallax.pak", "maps/parallax.bsp") => {
            Some("parallax_route.trace")
        }
        _ => None,
    }
}

impl Row {
    fn new(hash: &str, entry: &str) -> Self {
        Self {
            sha256: hash.into(),
            entry: entry.into(),
            status: "catalogued".into(),
            runtime: "not tested".into(),
            resources: "not tested".into(),
            reason: "resource only; no map".into(),
            ..Self::default()
        }
    }
    fn sector(&mut self, a: &Archive) -> Result<Vec<Triangle>, String> {
        for name in ["PNAMES", "PLAYPAL", "TEXTURE1"] {
            if !a.list().iter().any(|l| l.name == name) {
                self.missing.push(name.into());
            }
        }
        let map = SectorMap::from_archive(a, &self.entry).map_err(|e| e.to_string())?;
        for l in &map.linedefs {
            if !matches!(l.special, 0 | 11 | 32 | 88) {
                self.unsupported.push(format!("line {}", l.special));
            }
        }
        for s in &map.sectors {
            if s.special != 0 {
                self.unsupported.push(format!("sector {}", s.special));
            }
        }
        if map.spawn().is_none() {
            self.missing.push("player start".into());
        }
        for (special, kind) in [(11, "exit"), (32, "door"), (88, "lift")] {
            if !map.linedefs.iter().any(|l| l.special == special) {
                self.missing.push(format!("{kind} {special}"));
            }
        }
        if map.linedefs.len().saturating_mul(map.sectors.len()) > 25_000_000 {
            return Err("sector preview budget exceeded".into());
        }
        self.materials = map.material_ids().into_iter().map(str::to_string).collect();
        let tris = map.to_triangles();
        self.runtime = crate::sector_game::SectorGame::from_map(map, 19)
            .map(|_| "initialized".to_string())
            .unwrap_or_else(|e| e);
        Ok(tris)
    }
    fn bsp(
        &mut self,
        result: Result<BspMap, crate::bsp::BspError>,
    ) -> Result<Vec<Triangle>, String> {
        let map = result.map_err(|e| e.to_string())?;
        if map.spawn().is_none() {
            self.missing.push("info_player_start".into());
        }
        let mut exit = false;
        let mut doors = 0;
        for e in &map.entities {
            let class = e.get("classname").unwrap_or("");
            if class == "func_door" {
                doors += 1;
            }
            if class.starts_with("trigger_") {
                if !matches!(
                    class,
                    "trigger_changelevel" | "trigger_multiple" | "trigger_hurt"
                ) {
                    self.unsupported.push(class.into());
                } else if crate::bsp_game::bounds(e).is_none() {
                    self.unsupported
                        .push(format!("{class} without explicit bounds"));
                } else if class == "trigger_changelevel" {
                    exit = true;
                }
            } else if class.starts_with("func_") && class != "func_door" {
                self.unsupported.push(class.into());
            }
        }
        if doors > 1 {
            self.unsupported.push("multiple func_door".into());
        }
        if !exit {
            self.missing.push("bounded exit".into());
        }
        self.materials = map
            .triangle_materials
            .iter()
            .map(|i| format!("#{i}"))
            .collect();
        let mut tris = map.triangles.clone();
        self.runtime = crate::bsp_game::BspGame::from_map(map, 19)
            .map(|_| "initialized".to_string())
            .unwrap_or_else(|e| e);
        for t in &mut tris {
            for p in &mut t.points {
                p.swap(1, 2);
            }
        }
        Ok(tris)
    }
    fn measure(
        &mut self,
        mesh: Result<Vec<Triangle>, String>,
        renderer: &mut Option<Renderer>,
    ) -> Result<(), String> {
        for list in [
            &mut self.materials,
            &mut self.unsupported,
            &mut self.missing,
        ] {
            list.sort();
            list.dedup();
        }
        let mut tris = match mesh {
            Ok(t) => t,
            Err(e) => {
                self.reason = e;
                return Ok(());
            }
        };
        self.triangles = tris.len();
        if tris.is_empty() {
            self.reason = "no geometry".into();
            return Ok(());
        }
        // Fit an outside inspection camera to normalized geometry. Compare the
        // same HUD and camera without geometry, not a screenshot or spawn count.
        let mut lo = [f32::INFINITY; 3];
        let mut hi = [f32::NEG_INFINITY; 3];
        for p in tris.iter().flat_map(|t| &t.points) {
            for i in 0..3 {
                if !p[i].is_finite() {
                    self.reason = "nonfinite geometry".into();
                    return Ok(());
                }
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        let span = (0..3).map(|i| hi[i] - lo[i]).fold(0., f32::max);
        if !span.is_finite() || span <= 0. {
            self.reason = "invalid extent".into();
            return Ok(());
        }
        for p in tris.iter_mut().flat_map(|t| &mut t.points) {
            for i in 0..3 {
                p[i] = ((p[i] - lo[i]) / span - (hi[i] - lo[i]) / span * 0.5) * 10.;
            }
        }
        if renderer.is_none() {
            let mut r = Renderer::new_headless()?;
            r.resize(320, 180);
            *renderer = Some(r);
        }
        let r = renderer.as_mut().unwrap();
        let mut view = crate::game::Game::new(0).view();
        view.cubes.clear();
        view.triangles.clear();
        view.objective.clear();
        view.message.clear();
        view.camera = Camera {
            position: [0., 10., -10.],
            yaw: 0.,
            pitch: -std::f32::consts::FRAC_PI_4,
            fov_y_deg: 65.,
        };
        let blank = r.render_offscreen(&view)?;
        view.triangles = tris;
        if r.render_offscreen(&view)? == blank {
            self.reason = "no visible mesh pixels".into();
            return Ok(());
        }
        if self.runtime == "initialized" && self.unsupported.is_empty() {
            self.trace = route(&self.sha256, &self.entry).map(str::to_string);
        }
        if self.trace.is_some() {
            self.status = "playable".into();
            self.reason = "Studio rules only".into();
        } else {
            self.status = "viewable".into();
            self.reason = "no verified completion".into();
        }
        Ok(())
    }
}

pub fn inspect(path: &Path) -> Result<Vec<Row>, String> {
    let mut bytes = Vec::new();
    std::fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_ARCHIVE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
        return Err("source exceeds limit".into());
    }
    let hash = format!("{:x}", Sha256::digest(&bytes));
    let mut renderer = None;
    if path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("bsp"))
    {
        let mut row = Row::new(&hash, "");
        row.resources = "flat colors only".into();
        row.missing.push("external palette".into());
        let mesh = row.bsp(BspMap::from_bytes(&bytes));
        row.measure(mesh, &mut renderer)?;
        return Ok(vec![row]);
    }
    let a = Archive::from_bytes(path, bytes).map_err(|e| e.to_string())?;
    let mut rows = vec![];
    let resources = match a.kind() {
        ArchiveKind::Wad => crate::doom_assets::DoomAssets::from_archive(&a)
            .map(|_| "WAD decoded".to_string())
            .unwrap_or_else(|e| e.to_string()),
        ArchiveKind::Pak => pak_resources(&a),
        ArchiveKind::Wad2 => "texture library; supply a palette and map".into(),
    };
    let mut markers = std::collections::HashSet::new();
    let mut duplicates = std::collections::HashSet::new();
    for e in a
        .list()
        .iter()
        .filter(|e| e.map_group.as_ref() == Some(&e.name))
    {
        if !markers.insert(&e.name) {
            duplicates.insert(&e.name);
        }
    }
    for e in a.list() {
        let name = e.path.as_deref().unwrap_or(&e.name);
        if !(a.kind() == ArchiveKind::Wad && e.map_group.as_deref() == Some(name)
            || a.kind() == ArchiveKind::Pak && name.to_ascii_lowercase().ends_with(".bsp"))
        {
            continue;
        }
        let mut row = Row::new(&hash, name);
        row.index = Some(e.index);
        row.resources = resources.clone();
        let mesh = match a.kind() {
            ArchiveKind::Wad if duplicates.contains(&e.name) => {
                Err("ambiguous duplicate marker".into())
            }
            ArchiveKind::Wad => row.sector(&a),
            ArchiveKind::Pak => {
                if resources == "palette absent" {
                    row.missing.push("gfx/palette.lmp".into());
                }
                row.bsp(BspMap::from_archive(&a, e.index))
            }
            _ => continue,
        };
        row.measure(mesh, &mut renderer)?;
        rows.push(row);
    }
    if rows.is_empty() {
        let mut row = Row::new(&hash, "");
        row.resources = resources;
        rows.push(row);
    }
    Ok(rows)
}

fn pak_resources(a: &Archive) -> String {
    use crate::quake_assets::{BspTextures, QuakePalette};
    let Some(e) = a.list().iter().find(|e| {
        e.path
            .as_deref()
            .is_some_and(|n| n.eq_ignore_ascii_case("gfx/palette.lmp"))
    }) else {
        return "palette absent".into();
    };
    let Some(p) = a
        .read_bounded(e.index, 768)
        .ok()
        .and_then(|bytes| QuakePalette::from_lmp(bytes).ok())
    else {
        return "invalid palette".into();
    };
    let Some(name) = a
        .list()
        .iter()
        .filter_map(|e| e.path.as_deref())
        .find(|p| p.to_ascii_lowercase().ends_with(".wad2"))
    else {
        return "palette decoded".into();
    };
    BspTextures::from_pak_entry(p, a, name)
        .map(|_| "palette + WAD2 decoded".to_string())
        .unwrap_or_else(|e| e.to_string())
}
