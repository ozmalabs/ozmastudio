//! Non-destructive Studio session. Simulation never runs in inspection mode.
use crate::{
    author::Document,
    level_game::LevelGame,
    overlays,
    types::{Camera, FrameView, PlayerInput, Triangle},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use winit::keyboard::KeyCode;

const FINISHES: [(&str, [u8; 3], f32); 4] = [
    ("Copper", [211, 108, 49], 0.05),
    ("Glacier", [88, 182, 208], 0.12),
    ("Signal", [158, 242, 134], 0.75),
    ("Slate", [58, 66, 100], 0.0),
];
const SECTIONS: [&str; 4] = ["Mounts", "Entities", "Materials", "Triggers"];

#[derive(Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Changes {
    version: u32,
    source: String,
    finishes: BTreeMap<String, usize>,
    disabled: BTreeSet<usize>,
    offsets: BTreeMap<usize, i16>,
}

#[derive(Clone)]
pub struct Editor {
    doc: Document,
    game: LevelGame,
    seed: u64,
    playing: bool,
    camera: Camera,
    collision: bool,
    visibility: bool,
    tab: usize,
    selected: [usize; 4],
    materials: Vec<String>,
    edits: Changes,
    saved: Changes,
    file: Option<PathBuf>,
    base: Option<Vec<u8>>,
    notice: String,
}

fn materials(game: &LevelGame) -> Vec<String> {
    match game {
        LevelGame::Sector(g) => g
            .map()
            .material_ids()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        LevelGame::Bsp(g) => g
            .material_ids()
            .into_iter()
            .map(|id| format!("Miptex {id}"))
            .collect(),
    }
}

fn read_overlay(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Ok(m) if m.is_file() && m.len() <= 1_048_576 => {
            fs::read(path).map(Some).map_err(|e| e.to_string())
        }
        _ => Err("Expected regular overlay up to 1 MiB".into()),
    }
}

impl Editor {
    pub fn open(
        path: &Path,
        entry: Option<&str>,
        seed: u64,
        file: Option<PathBuf>,
    ) -> Result<Self, String> {
        let mut doc = Document::open(path, entry)?;
        let mut materials = materials(&doc.play());
        materials.sort();
        materials.dedup();
        let base = file.as_deref().map(read_overlay).transpose()?.flatten();
        let edits: Changes = if let Some(raw) = &base {
            serde_json::from_slice(raw).map_err(|e| format!("Invalid overlay: {e}"))?
        } else {
            Changes {
                version: 1,
                source: doc.identity.clone(),
                finishes: BTreeMap::new(),
                disabled: BTreeSet::new(),
                offsets: BTreeMap::new(),
            }
        };
        if edits.version != 1
            || edits.source != doc.identity
            || edits.disabled.iter().any(|&i| i >= doc.triggers().len())
            || edits.offsets.iter().any(|(&i, &x)| {
                i >= doc.triggers().len() || !(-512..=512).contains(&x) || x % 16 != 0
            })
            || edits
                .finishes
                .iter()
                .any(|(name, &i)| !materials.contains(name) || i >= FINISHES.len())
        {
            return Err("Overlay revision, map or edit target mismatch".into());
        }
        for &i in &edits.disabled {
            doc.toggle(i);
        }
        for (&i, &x) in &edits.offsets {
            doc.shift(i, x);
        }
        let mut game = doc.play();
        game.reset(seed);
        let camera = game.view().camera;
        Ok(Self {
            doc,
            game,
            seed,
            camera,
            playing: false,
            collision: false,
            visibility: false,
            selected: [0; 4],
            tab: 0,
            materials,
            saved: edits.clone(),
            edits,
            file,
            base,
            notice: String::new(),
        })
    }
    pub fn playing(&self) -> bool {
        self.playing
    }
    pub(crate) fn content(&self) -> Vec<u8> {
        serde_json::to_vec(&self.edits).expect("ordered overlay fields are serializable")
    }
    pub(crate) fn reset_seed(&mut self, seed: u64) {
        self.seed = seed;
        self.game = self.doc.play();
        self.restart();
    }
    pub fn game(&self) -> &LevelGame {
        &self.game
    }
    pub(crate) fn runtime(&mut self) -> &mut LevelGame {
        &mut self.game
    }
    pub(crate) fn restart(&mut self) {
        self.game.reset(self.seed);
    }
    pub fn toggle_play(&mut self) {
        self.game = self.doc.play();
        self.game.reset(self.seed);
        self.playing = !self.playing;
        self.notice.clear();
    }
    pub fn save(&mut self) -> Result<(), String> {
        if self.playing {
            return Err("Stop before saving".into());
        }
        let path = self
            .file
            .as_ref()
            .ok_or("No --overlay path. Edits are in memory")?;
        let raw = serde_json::to_vec_pretty(&self.edits).map_err(|e| e.to_string())?;
        if raw.len() > 1_048_576 {
            return Err("Overlay too large".into());
        }
        let temp = path.with_file_name(format!(".ozma-{}.tmp", std::process::id()));
        let mut f = fs::File::create_new(&temp).map_err(|e| e.to_string())?;
        let result = (|| -> Result<(), String> {
            f.write_all(&raw)
                .and_then(|_| f.sync_all())
                .map_err(|e| e.to_string())?;
            if read_overlay(path)? != self.base {
                return Err("Overlay changed on disk - reopen".into());
            }
            fs::rename(&temp, path).map_err(|e| e.to_string())
        })();
        if result.is_err() {
            let _ = fs::remove_file(temp);
        }
        result?;
        self.saved = self.edits.clone();
        self.base = Some(raw);
        Ok(())
    }
    fn rows(&self) -> &[String] {
        match self.tab {
            0 => self.doc.mounts(),
            1 => self.doc.entities(),
            2 => &self.materials,
            _ => self.doc.triggers(),
        }
    }
    pub fn command(&mut self, key: KeyCode) {
        use KeyCode::*;
        if key == F5 {
            self.toggle_play();
            return;
        }
        if self.playing {
            return;
        }
        self.notice.clear();
        let i = self.selected[self.tab];
        let n = self.rows().len();
        match key {
            Tab => self.tab = (self.tab + 1) % 4,
            Digit1 => self.tab = 0,
            Digit2 => self.tab = 1,
            Digit3 => self.tab = 2,
            Digit4 => self.tab = 3,
            ArrowDown if n > 0 => self.selected[self.tab] = (i + 1) % n,
            ArrowUp if n > 0 => self.selected[self.tab] = (i + n - 1) % n,
            PageDown => self.selected[self.tab] = (i + 10).min(n.saturating_sub(1)),
            PageUp => self.selected[self.tab] = i.saturating_sub(10),
            KeyC => self.collision = !self.collision,
            KeyV => self.visibility = !self.visibility,
            Home => self.camera = self.game.view().camera,
            BracketLeft | BracketRight if n > 0 && self.tab == 3 => {
                let delta = if key == BracketRight { 16 } else { -16 };
                let x = (self.edits.offsets.get(&i).copied().unwrap_or(0) + delta).clamp(-512, 512);
                if x == 0 {
                    self.edits.offsets.remove(&i);
                } else {
                    self.edits.offsets.insert(i, x);
                }
                self.doc.shift(i, x);
                self.game.shift(i, x);
            }
            Enter if n > 0 && self.tab == 2 => {
                let name = &self.materials[i];
                let next = self.edits.finishes.get(name).map_or(0, |v| v + 1);
                if next == FINISHES.len() {
                    self.edits.finishes.remove(name);
                } else {
                    self.edits.finishes.insert(name.clone(), next);
                }
            }
            Enter if n > 0 && self.tab == 3 => {
                self.game.toggle(i);
                if !self.edits.disabled.insert(i) {
                    self.edits.disabled.remove(&i);
                }
                self.doc.toggle(i);
            }
            F6 => self.notice = self.save().err().unwrap_or_else(|| "Saved overlay".into()),
            _ => {}
        }
    }
    pub fn step(&mut self, input: PlayerInput, dt: f32) {
        if self.playing {
            self.game.step(input, dt);
            return;
        }
        let cam = &mut self.camera;
        cam.yaw += input.turn * dt * 1.8 + input.look_dx * 0.003;
        cam.pitch = (cam.pitch - input.look_dy * 0.003).clamp(-1.54, 1.54);
        let (s, c) = cam.yaw.sin_cos();
        let speed = dt * if input.sprint { 12.0 } else { 4.0 };
        cam.position[0] += speed * (input.move_x * c + input.move_z * s);
        cam.position[2] += speed * (input.move_z * c - input.move_x * s);
        cam.position[1] += speed * (i32::from(input.jump) - i32::from(input.interact)) as f32;
    }
    pub fn frame(&self) -> (FrameView, Option<Vec<String>>) {
        let mut frame = self.game.view();
        if !self.edits.finishes.is_empty() {
            for (t, id) in frame.triangles.iter_mut().zip(materials(&self.game)) {
                if let Some(&index) = self.edits.finishes.get(&id) {
                    let (_, rgb, glow) = FINISHES[index];
                    *t = Triangle::new(t.points, rgb, glow);
                }
            }
        }
        if self.playing {
            return (frame, None);
        }
        frame.camera = self.camera.clone();
        let diag = overlays::draw(
            &mut frame,
            self.doc.sector(),
            self.doc.bsp(),
            self.collision,
            self.visibility,
        );
        let rows = self.rows();
        let i = self.selected[self.tab];
        let status = if self.edits != self.saved {
            "UNSAVED"
        } else if self.base.is_some() {
            "SAVED"
        } else {
            "ORIGINAL"
        };
        let mut lines = vec![
            format!(
                "OZMA STUDIO / {} / {status}",
                if self.doc.sector().is_some() {
                    "WAD"
                } else {
                    "BSP"
                }
            ),
            format!(
                "0{}  {}   {} / {}",
                self.tab + 1,
                SECTIONS[self.tab],
                (i + 1).min(rows.len()),
                rows.len()
            ),
        ];
        for row in i / 10 * 10..i / 10 * 10 + 10 {
            let mut text = String::new();
            if let Some(label) = rows.get(row) {
                text = format!("{} {}", if row == i { '>' } else { ' ' }, label);
                if self.tab == 2 {
                    text.push_str(&format!(
                        " : {}",
                        self.edits
                            .finishes
                            .get(label)
                            .map_or("Source", |&v| FINISHES[v].0)
                    ));
                }
            }
            lines.push(text.chars().take(53).collect());
        }
        lines.push(if !self.notice.is_empty() {
            self.notice.clone()
        } else if !diag.is_empty() {
            diag
        } else if self.tab == 3 {
            "ENTER TOGGLE   [ ] MOVE TRIGGER X BY 16 UNITS".into()
        } else if self.tab == 2 {
            "ENTER CYCLE FINISH / SOURCE RESTORES ORIGINAL".into()
        } else {
            "C COLLISION   V VISIBILITY   HOME RESET CAMERA".into()
        });
        lines.push("1 MOUNTS  2 ENTITIES  3 MATERIALS  4 TRIGGERS  UP/DOWN SELECT".into());
        lines.push("ENTER EDIT   F5 PLAY/STOP   F6 SAVE   WASD FLY   SPACE/E UP/DOWN".into());
        let [x, y, z] = frame.camera.position;
        lines.push(format!("VIEW   X {x:.2}   Y {y:.2}   Z {z:.2} M"));
        lines.push(format!(
            "{} TRIANGLES   {} OBJECTS",
            frame.triangles.len(),
            frame.cubes.len()
        ));
        lines.push(format!(
            "C COLLISION {}    V VISIBILITY {}",
            if self.collision { "ON" } else { "OFF" },
            if self.visibility { "ON" } else { "OFF" }
        ));
        lines.push("DRAG LOOK   SHIFT FAST   HOME REFRAME".into());
        lines.push(String::new());
        lines.push(format!(
            "{} FINISHES  {} DISABLED  {} MOVED",
            self.edits.finishes.len(),
            self.edits.disabled.len(),
            self.edits.offsets.len()
        ));
        lines.push(
            if self.file.is_some() {
                "F6 WRITE OVERLAY / SOURCE READ ONLY"
            } else {
                "MEMORY ONLY / OPEN WITH --OVERLAY TO SAVE"
            }
            .into(),
        );
        (frame, Some(lines))
    }
}
