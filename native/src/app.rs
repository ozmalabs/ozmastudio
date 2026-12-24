//! Native window, fixed-step input loop and presentation lifecycle.
use crate::save::{Checkpoint, MAX_TICKS};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, DeviceId, ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::audio::AudioEngine;
use crate::editor::Editor;
use crate::game::{AudioCue, Game};
use crate::level_game::LevelGame;
use crate::render::Renderer;
use crate::types::{FrameView, Phase, PlayerInput, RuntimeStats};

pub const TICK: f32 = 1.0 / 60.0;

#[derive(Clone, Debug)]
pub enum LevelRequest {
    SectorWad { path: String, map: String },
    BspFile { path: String },
    BspPak { path: String, entry: String },
}

pub struct Options {
    pub save: Option<PathBuf>,
    pub resume: Option<PathBuf>,
    pub editor: bool,
    pub overlay: Option<std::path::PathBuf>,
    pub capture: Option<String>,
    pub smoke: Option<u32>,
    pub benchmark_frames: Option<u32>,
    pub mute: bool,
    pub seed: u64,
    pub level: Option<LevelRequest>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            save: None,
            resume: None,
            editor: false,
            overlay: None,
            capture: None,
            smoke: None,
            benchmark_frames: None,
            mute: false,
            seed: 0x5253_5441_5449_4f4e,
            level: None,
        }
    }
}

/// Either the original Rift Station encounter or an imported level session.
enum Session {
    Studio(Box<Editor>),
    Rift(Game),
    Level(LevelGame),
}

impl Session {
    fn open(options: &Options) -> Result<(Self, String), String> {
        if options.editor {
            let (path, entry) = match options
                .level
                .as_ref()
                .ok_or("--editor requires --sector-wad, --bsp or --bsp-pak")?
            {
                LevelRequest::SectorWad { path, map } => (path, Some(map.as_str())),
                LevelRequest::BspPak { path, entry } => (path, Some(entry.as_str())),
                LevelRequest::BspFile { path } => (path, None),
            };
            let editor = Editor::open(path.as_ref(), entry, options.seed, options.overlay.clone())?;
            let content = format!("{:x}", Sha256::digest(editor.content()));
            return Ok((Self::Studio(Box::new(editor)), content));
        }
        let Some(request) = &options.level else {
            return Ok((
                Self::Rift(Game::new(options.seed)),
                format!("{:x}", Sha256::digest(include_bytes!("game.rs"))),
            ));
        };
        use crate::archive::{Archive, MAX_ARCHIVE_BYTES};
        let (path, kind, name) = match request {
            LevelRequest::SectorWad { path, map } => (path, "wad", map.as_str()),
            LevelRequest::BspPak { path, entry } => (path, "pak", entry.as_str()),
            LevelRequest::BspFile { path } => (path, "bsp", ""),
        };
        // Digest and import the same bytes. Replacing a file after open cannot
        // silently relabel a checkpoint or change the current session.
        let mut bytes = Vec::new();
        std::fs::File::open(path)
            .map_err(|e| e.to_string())?
            .take(MAX_ARCHIVE_BYTES + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        if bytes.len() as u64 > MAX_ARCHIVE_BYTES {
            return Err("level exceeds size limit".into());
        }
        if crate::compat::route(&format!("{:x}", Sha256::digest(&bytes)), name).is_none() {
            eprintln!("Unsupported for verified play: no tested completion for this source/entry. Experimental Studio rules only; run `ozma-native inspect FILE` for diagnostics.");
        }
        let content = format!(
            "{:x}",
            Sha256::new()
                .chain_update(kind)
                .chain_update(Sha256::digest(&bytes))
                .chain_update(name)
                .finalize()
        );
        let game = match request {
            LevelRequest::SectorWad { .. } => {
                LevelGame::Sector(crate::sector_game::SectorGame::from_archive(
                    Archive::from_bytes(Path::new(path), bytes).map_err(|e| e.to_string())?,
                    name,
                    options.seed,
                )?)
            }
            LevelRequest::BspFile { .. } => LevelGame::from_bsp_map(
                crate::bsp::BspMap::from_bytes(&bytes).map_err(|e| e.to_string())?,
                options.seed,
            )?,
            LevelRequest::BspPak { .. } => LevelGame::Bsp(crate::bsp_game::BspGame::from_archive(
                Archive::from_bytes(Path::new(path), bytes).map_err(|e| e.to_string())?,
                name,
                options.seed,
            )?),
        };
        Ok((Self::Level(game), content))
    }
    fn title(&self) -> String {
        match self {
            Self::Studio(e) => format!("Studio / {} / F5 Play or Stop", e.game().title()),
            Self::Rift(_) => "Rift Station".into(),
            Self::Level(game) => game.title(),
        }
    }
    fn phase(&self) -> Phase {
        match self {
            Self::Studio(e) => e.game().phase(),
            Self::Rift(game) => game.phase(),
            Self::Level(game) => game.phase(),
        }
    }
    fn stats(&self) -> RuntimeStats {
        match self {
            Self::Studio(e) => e.game().stats(),
            Self::Rift(game) => game.stats(),
            Self::Level(game) => game.stats(),
        }
    }
    fn view(&self) -> FrameView {
        match self {
            Self::Studio(e) => e.frame().0,
            Self::Rift(game) => game.view(),
            Self::Level(game) => game.view(),
        }
    }
    fn step(&mut self, input: PlayerInput, dt: f32) {
        match self {
            Self::Studio(e) => e.step(input, dt),
            Self::Rift(game) => game.step(input, dt),
            Self::Level(game) => game.step(input, dt),
        }
    }
    fn reset(&mut self, seed: u64) {
        match self {
            Self::Studio(e) => e.reset_seed(seed),
            Self::Rift(game) => game.reset(seed),
            Self::Level(game) => game.reset(seed),
        }
    }
    fn take_audio(&mut self) -> Vec<AudioCue> {
        match self {
            Self::Studio(e) => e.runtime().take_audio(),
            Self::Rift(game) => game.take_audio(),
            Self::Level(game) => game.take_audio(),
        }
    }
    fn inspecting(&self) -> bool {
        matches!(self,Self::Studio(e) if !e.playing())
    }
    fn present(&self, renderer: &mut Renderer) -> FrameView {
        if let Self::Studio(e) = self {
            let (frame, lines) = e.frame();
            renderer.set_inspector(lines);
            frame
        } else {
            self.view()
        }
    }
}

/// A checkpoint is a bounded event log, not a dump of renderer or OS objects.
/// Replay into a detached simulation so even a late divergence cannot mutate play.
pub struct Player {
    session: Session,
    content: String,
    rules: String,
    seed: u64,
    inputs: Vec<PlayerInput>,
    overflow: bool,
}

impl Player {
    pub fn new(options: &Options) -> Result<Self, String> {
        let (mut session, content) = Session::open(options)?;
        let profile = match &session {
            Session::Rift(_) => "rift",
            Session::Studio(e) => {
                if e.game().sector().is_some() {
                    "studio-sector"
                } else {
                    "studio-bsp"
                }
            }
            Session::Level(LevelGame::Sector(_)) => "sector",
            Session::Level(LevelGame::Bsp(_)) => "bsp",
        };
        // Conservative pin: include implementation, input convention and importer,
        // not just the package version (which spans multiple development builds).
        let mut hash = Sha256::new()
            .chain_update(b"ozma-native:rules:1:60hz:")
            .chain_update(profile);
        for source in [
            include_str!("archive.rs"),
            include_str!("app.rs"),
            include_str!("author.rs"),
            include_str!("types.rs"),
            include_str!("game.rs"),
            include_str!("level_geom.rs"),
            include_str!("sector.rs"),
            include_str!("sector_game.rs"),
            include_str!("bsp.rs"),
            include_str!("bsp_game.rs"),
            include_str!("level_game.rs"),
            include_str!("editor.rs"),
        ] {
            hash.update(Sha256::digest(source));
        }
        if options.resume.is_some() {
            if let Session::Studio(e) = &mut session {
                e.toggle_play();
            }
        }
        let mut player = Self {
            session,
            content,
            rules: format!("{:x}", hash.finalize()),
            seed: options.seed,
            inputs: Vec::new(),
            overflow: false,
        };
        if let Some(path) = &options.resume {
            player.load(path)?;
        }
        Ok(player)
    }
    pub fn stats(&self) -> RuntimeStats {
        self.session.stats()
    }
    pub fn phase(&self) -> Phase {
        self.session.phase()
    }
    pub fn view(&self) -> FrameView {
        self.session.view()
    }
    pub fn state_digest(&self) -> String {
        match &self.session {
            Session::Studio(e) => e.game().state_digest(),
            Session::Level(g) => g.state_digest(),
            Session::Rift(g) => g.state_digest(),
        }
    }
    fn binding(&self) -> Result<String, String> {
        match &self.session {
            Session::Studio(e) if !e.playing() => {
                Err("Enter Play before using gameplay saves".into())
            }
            Session::Studio(e) => Ok(format!("{:x}", Sha256::digest(e.content()))),
            _ => Ok(self.content.clone()),
        }
    }
    fn clear_recording(&mut self) {
        self.inputs.clear();
        self.overflow = false;
    }
    fn restart(&mut self) {
        self.session.reset(self.seed);
        self.clear_recording();
    }
    fn advance(&mut self, input: PlayerInput) {
        if self.session.inspecting() {
            self.session.step(input, TICK);
            return;
        }
        if self.phase() != Phase::Playing {
            return;
        }
        let input = input.sanitized();
        if self.inputs.len() < MAX_TICKS {
            self.inputs.push(input);
        } else {
            self.overflow = true;
        }
        self.session.step(input, TICK);
    }
    pub fn tick(&mut self, input: PlayerInput) {
        self.advance(input);
        self.session.take_audio();
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if self.overflow {
            return Err("checkpoint exceeds one hour of recorded input".into());
        }
        Checkpoint {
            content: self.binding()?,
            rules: self.rules.clone(),
            seed: self.seed,
            inputs: self.inputs.clone(),
            state: self.state_digest(),
        }
        .write(path)
    }
    pub fn load(&mut self, path: &Path) -> Result<(), String> {
        let checkpoint = Checkpoint::read(path, &self.binding()?, &self.rules)?;
        let session = match &self.session {
            Session::Studio(e) => Session::Studio(e.clone()),
            Session::Level(g) => Session::Level(g.clone()),
            Session::Rift(_) => Session::Rift(Game::new(checkpoint.seed)),
        };
        let mut candidate = Self {
            session,
            content: self.content.clone(),
            rules: self.rules.clone(),
            seed: checkpoint.seed,
            inputs: Vec::with_capacity(checkpoint.inputs.len()),
            overflow: false,
        };
        candidate.restart();
        for input in checkpoint.inputs {
            if candidate.phase() != Phase::Playing {
                return Err("checkpoint extends beyond terminal tick".into());
            }
            candidate.tick(input);
        }
        if candidate.state_digest() != checkpoint.state {
            return Err("checkpoint gameplay state mismatch".into());
        }
        *self = candidate;
        Ok(())
    }
}

#[cfg(test)]
mod checkpoint_tests {
    use super::*;
    use winit::keyboard::KeyCode::*;

    #[test]
    fn studio_checkpoint_requires_matching_edits_and_play_mode() {
        let dir = std::env::temp_dir().join(format!("studio-checkpoint-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("slot");
        let overlay = dir.join("edits");
        let options = Options {
            editor: true,
            overlay: Some(overlay.clone()),
            level: Some(LevelRequest::BspFile {
                path: concat!(env!("CARGO_MANIFEST_DIR"), "/fixtures/parallax.bsp").into(),
            }),
            ..Options::default()
        };
        let mut player = Player::new(&options).unwrap();
        assert!(player.save(&path).is_err());
        let Session::Studio(e) = &mut player.session else {
            unreachable!()
        };
        for key in [Digit3, Enter, Digit4, BracketRight] {
            e.command(key);
        }
        e.save().unwrap();
        e.toggle_play();
        player.tick(PlayerInput {
            move_z: 1.,
            ..Default::default()
        });
        player.save(&path).unwrap();
        let resumed = Options {
            resume: Some(path),
            ..options
        };
        assert_eq!(
            Player::new(&resumed).unwrap().state_digest(),
            player.state_digest()
        );
        std::fs::remove_file(overlay).unwrap();
        assert!(matches!(Player::new(&resumed),Err(e) if e.contains("content mismatch")));
        std::fs::remove_dir_all(dir).unwrap();
    }
}

struct App {
    renderer: Option<Renderer>,
    window: Option<Arc<Window>>,
    game: Player,
    slot: Option<PathBuf>,
    notice: Option<(Instant, String)>,
    audio: AudioEngine,
    held: HashSet<KeyCode>,
    fire_button: bool,
    turn_axis: f32,
    mouse_yaw: f32,
    mouse_pitch: f32,
    accumulator: f32,
    last_frame: Instant,
    paused: bool,
    muted: bool,
    smoke: Option<u32>,
    frames: u32,
    scripted_ticks: u64,
    restart_frame: Option<u32>,
    previous: RuntimeStats,
    failure: Option<String>,
    audio_name: Option<String>,
}

impl App {
    fn new(options: &Options) -> Result<Self, String> {
        let game = Player::new(options)?;
        let previous = game.stats();
        let mut audio = AudioEngine::new();
        audio.set_muted(options.mute);
        let audio_name = audio.device_name();
        Ok(Self {
            renderer: None,
            window: None,
            game,
            slot: options.save.clone().or_else(|| options.resume.clone()),
            notice: None,
            audio,
            held: HashSet::new(),
            fire_button: false,
            turn_axis: 0.0,
            mouse_yaw: 0.0,
            mouse_pitch: 0.0,
            accumulator: 0.0,
            last_frame: Instant::now(),
            paused: false,
            muted: options.mute,
            smoke: options.smoke,
            frames: 0,
            // A resumed window continues the same smoke input sequence.
            scripted_ticks: previous.sim_ticks,
            restart_frame: options
                .smoke
                .filter(|&n| n > 1 && options.resume.is_some())
                .map(|n| n / 2),
            previous,
            failure: None,
            audio_name,
        })
    }

    fn clear_controls(&mut self) {
        self.held.clear();
        self.fire_button = false;
        self.mouse_yaw = 0.;
        self.mouse_pitch = 0.;
        self.turn_axis = 0.;
        self.accumulator = 0.;
        self.last_frame = Instant::now();
        self.previous = self.game.stats();
        self.notice = None;
    }

    fn capture_cursor(&self) {
        let Some(window) = &self.window else { return };
        let _ = window
            .set_cursor_grab(CursorGrabMode::Locked)
            .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined));
        window.set_cursor_visible(false);
    }

    fn release_cursor(&self) {
        if let Some(window) = &self.window {
            let _ = window.set_cursor_grab(CursorGrabMode::None);
            window.set_cursor_visible(true);
        }
    }

    fn input_for_tick(&mut self) -> PlayerInput {
        if self.smoke.is_some() {
            let t = self.scripted_ticks;
            self.scripted_ticks += 1;
            return PlayerInput {
                move_z: if t % 240 < 180 { 1.0 } else { 0.0 },
                look_dx: if t % 90 < 45 { 2.5 } else { -1.0 },
                turn: if t % 300 < 45 { 0.3 } else { 0.0 },
                fire: t % 45 == 0,
                ..PlayerInput::default()
            };
        }
        let key = |k| self.held.contains(&k);
        let forward = i8::from(key(KeyCode::KeyW)) - i8::from(key(KeyCode::KeyS));
        let strafe = i8::from(key(KeyCode::KeyD)) - i8::from(key(KeyCode::KeyA));
        let turn = i8::from(key(KeyCode::ArrowRight)) - i8::from(key(KeyCode::ArrowLeft));
        let input = PlayerInput {
            move_x: strafe as f32,
            move_z: forward as f32,
            turn: turn as f32 + self.turn_axis,
            look_dx: self.mouse_yaw,
            look_dy: self.mouse_pitch,
            fire: self.fire_button,
            jump: key(KeyCode::Space) || (!self.game.session.inspecting() && key(KeyCode::ArrowUp)),
            interact: key(KeyCode::KeyE),
            sprint: key(KeyCode::ShiftLeft) || key(KeyCode::ShiftRight),
        };
        self.mouse_yaw = 0.0;
        self.mouse_pitch = 0.0;
        input
    }

    fn flush_audio(&mut self) {
        if self.game.session.inspecting() {
            return;
        }
        // Compute listener-relative pan and distance attenuation from world-space cues.
        let camera = self.game.view().camera;
        let (sy, cy) = camera.yaw.sin_cos();
        for cue in self.game.session.take_audio() {
            let dx = cue.position[0] - camera.position[0];
            let dz = cue.position[2] - camera.position[2];
            let horizontal = (dx * dx + dz * dz).sqrt();
            // Listener right axis is [cos(yaw), 0, -sin(yaw)] for forward [+sin, 0, +cos].
            let right = dx * cy - dz * sy;
            let pan = if horizontal > 0.05 {
                (right / horizontal).clamp(-1.0, 1.0)
            } else {
                0.0
            };
            let gain = 1.0 / (1.0 + horizontal * 0.16);
            self.audio.play_at(cue.event, pan, gain);
        }
    }

    fn tick(&mut self) {
        let input = self.input_for_tick();
        self.game.advance(input);
        self.flush_audio();
        self.previous = self.game.stats();
    }

    fn advance(&mut self, elapsed: Duration) {
        if self.smoke.is_some() {
            if let Session::Studio(editor) = &mut self.game.session {
                use KeyCode::*;
                // Exercise the same inspector commands as the keyboard, without saving.
                let script = [
                    Digit2,
                    Digit3,
                    Enter,
                    Digit4,
                    BracketRight,
                    Enter,
                    KeyC,
                    KeyV,
                    F5,
                ];
                if let Some(&key) = script.get(self.scripted_ticks as usize) {
                    editor.command(key);
                }
                if self.scripted_ticks == 20 {
                    editor.command(F5);
                }
                if matches!(self.scripted_ticks, 8 | 20) {
                    self.game.clear_recording();
                }
            }
        }
        if self.paused || self.game.phase() != Phase::Playing {
            self.mouse_yaw = 0.0;
            self.mouse_pitch = 0.0;
            return;
        }
        if self.smoke.is_some() {
            self.tick();
            return;
        }
        self.accumulator += elapsed.as_secs_f32().min(0.1);
        let mut ticks = 0;
        while self.accumulator >= TICK && ticks < 6 {
            self.tick();
            self.accumulator -= TICK;
            ticks += 1;
        }
        if ticks == 6 {
            self.accumulator = 0.0;
        }
    }

    fn render(&mut self, event_loop: &ActiveEventLoop) {
        if self.smoke.is_some() && self.renderer.is_some() {
            // Count scripted ticks per presented frame, not OS event dispatch.
            self.advance(Duration::ZERO);
        }
        let Some(renderer) = self.renderer.as_mut() else {
            return;
        };
        let mut view = self.game.session.present(renderer);
        if self.paused {
            view.message = "PAUSED  -  P OR CLICK TO RESUME".into();
        }
        if let Some((when, message)) = &self.notice {
            if when.elapsed() < Duration::from_secs(3) {
                view.message = message.clone();
            }
        }
        if let Err(error) = renderer.render(&view) {
            // A minimized or zero-sized window is not a rendering failure.
            if let Some(window) = &self.window {
                let size = window.inner_size();
                if size.width == 0 || size.height == 0 {
                    return;
                }
            }
            self.failure = Some(error);
            event_loop.exit();
            return;
        }
        self.frames += 1;
        if self.restart_frame == Some(self.frames) {
            let before = self.game.state_digest();
            self.suspended(event_loop);
            self.resumed(event_loop);
            if before != self.game.state_digest() {
                self.failure = Some("renderer restart altered gameplay".into());
                event_loop.exit();
            }
        }
        if let Some(limit) = self.smoke {
            if self.frames >= limit {
                event_loop.exit();
            }
        }
    }
}

impl ApplicationHandler for App {
    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.release_cursor();
        self.renderer = None;
        self.clear_controls();
    }

    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.renderer.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title(format!("Ozma Native  /  {}", self.game.session.title()))
            .with_inner_size(LogicalSize::new(1100.0, 720.0))
            .with_min_inner_size(LogicalSize::new(640.0, 400.0));
        let window = match &self.window {
            Some(window) => Ok(window.clone()),
            None => event_loop.create_window(attributes).map(Arc::new),
        };
        match window {
            Ok(window) => match Renderer::new(window.clone()) {
                Ok(renderer) => {
                    self.window = Some(window.clone());
                    self.renderer = Some(renderer);
                    self.last_frame = Instant::now();
                    if self.smoke.is_none() && !self.paused && !self.game.session.inspecting() {
                        self.capture_cursor();
                    }
                    window.request_redraw();
                }
                Err(error) => {
                    self.failure = Some(error);
                    event_loop.exit();
                }
            },
            Err(error) => {
                self.failure = Some(format!("native window unavailable: {error}"));
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(renderer) = self.renderer.as_mut() {
                    renderer.resize(size.width, size.height);
                }
            }
            WindowEvent::Focused(focused) if !focused && self.smoke.is_none() => {
                self.held.clear();
                self.fire_button = false;
                self.mouse_yaw = 0.0;
                self.mouse_pitch = 0.0;
                if self.game.phase() == Phase::Playing && !self.game.session.inspecting() {
                    self.paused = true;
                }
                self.release_cursor();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let PhysicalKey::Code(code) = event.physical_key else {
                    return;
                };
                if event.state == ElementState::Pressed {
                    if code == KeyCode::KeyQ
                        && (self.held.contains(&KeyCode::ControlLeft)
                            || self.held.contains(&KeyCode::ControlRight))
                    {
                        event_loop.exit();
                        return;
                    }
                    if event.repeat {
                        return;
                    }
                    self.held.insert(code);
                    if let Session::Studio(editor) = &mut self.game.session {
                        if code == KeyCode::F5 || (editor.playing() && code == KeyCode::Escape) {
                            editor.toggle_play();
                            let playing = editor.playing();
                            self.game.clear_recording();
                            self.clear_controls();
                            self.paused = false;
                            if playing {
                                self.capture_cursor()
                            } else {
                                self.release_cursor()
                            }
                            return;
                        }
                        if !editor.playing() {
                            editor.command(code);
                            return;
                        }
                    }
                    match code {
                        KeyCode::F8 if self.smoke.is_none() => {
                            self.suspended(event_loop);
                            self.resumed(event_loop);
                        }
                        KeyCode::F7 | KeyCode::F9 if self.smoke.is_none() => {
                            let saving = code == KeyCode::F7;
                            let result = match &self.slot {
                                Some(path) if saving => self.game.save(path),
                                Some(path) => self.game.load(path),
                                None => Err("choose --save or --resume path at launch".into()),
                            };
                            let message = match result {
                                Ok(()) if saving => "Checkpoint saved".to_string(),
                                Ok(()) => {
                                    self.clear_controls();
                                    "Checkpoint restored".to_string()
                                }
                                Err(error) => {
                                    eprintln!("checkpoint: {error}");
                                    format!("Checkpoint: {error}")
                                }
                            };
                            self.last_frame = Instant::now();
                            self.notice = Some((self.last_frame, message));
                        }
                        KeyCode::Escape
                            if self.smoke.is_none() && self.game.phase() == Phase::Playing =>
                        {
                            self.paused = true;
                            self.release_cursor();
                        }
                        KeyCode::KeyP
                            if self.smoke.is_none() && self.game.phase() == Phase::Playing =>
                        {
                            self.paused = !self.paused;
                            if self.paused {
                                self.release_cursor();
                            } else {
                                self.capture_cursor();
                            }
                        }
                        KeyCode::KeyR if self.smoke.is_none() => {
                            self.game.restart();
                            self.clear_controls();
                            self.paused = false;
                            self.capture_cursor();
                        }
                        KeyCode::KeyM if self.smoke.is_none() => {
                            self.muted = !self.muted;
                            self.audio.set_muted(self.muted);
                        }
                        _ => {}
                    }
                } else {
                    self.held.remove(&code);
                }
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                if self.game.session.inspecting() {
                    self.fire_button = state == ElementState::Pressed;
                    if self.fire_button {
                        self.capture_cursor()
                    } else {
                        self.release_cursor()
                    }
                    return;
                }
                if state == ElementState::Pressed && self.paused {
                    self.paused = false;
                    self.capture_cursor();
                }
                self.fire_button = state == ElementState::Pressed && !self.paused;
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Right,
                ..
            } => {
                // Right click mirrors jump for trackpads and two-button mice.
                if state == ElementState::Pressed {
                    self.held.insert(KeyCode::Space);
                } else {
                    self.held.remove(&KeyCode::Space);
                }
            }
            WindowEvent::RedrawRequested => self.render(event_loop),
            _ => {}
        }
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        if let DeviceEvent::MouseMotion { delta } = event {
            if self.game.session.inspecting() && !self.fire_button {
                return;
            }
            if self.paused || self.smoke.is_some() || self.game.phase() != Phase::Playing {
                return;
            }
            // Simulation converts look_dx/dy to radians at 0.003 per unit;
            // 0.75 units per mouse count gives about 0.00225 radians/pixel.
            let sensitivity = 0.75;
            self.mouse_yaw += (delta.0 as f32 * sensitivity).clamp(-40.0, 40.0);
            self.mouse_pitch += (delta.1 as f32 * sensitivity).clamp(-40.0, 40.0);
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if self.renderer.is_none() {
            return;
        }
        let now = Instant::now();
        let elapsed = now.saturating_duration_since(self.last_frame);
        self.last_frame = now;
        if self.smoke.is_none() {
            self.advance(elapsed);
        }
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.release_cursor();
    }
}

pub fn run(options: Options) -> Result<(), String> {
    if options.editor
        && options.smoke.is_some()
        && (options.save.is_some() || options.resume.is_some())
    {
        return Err(
            "the scripted editor smoke edits the scene and cannot use gameplay checkpoints".into(),
        );
    }
    if options.benchmark_frames.is_some() && (options.save.is_some() || options.resume.is_some()) {
        return Err("checkpoints unavailable in benchmarks".into());
    }
    if options.capture.is_some() && options.save.is_some() {
        return Err("--capture cannot write a checkpoint; use --resume to inspect one".into());
    }
    if options.overlay.is_some() && !options.editor {
        return Err("--overlay requires --editor".into());
    }
    if options.editor && options.benchmark_frames.is_some() {
        return Err("benchmark is for play mode only".into());
    }
    if let Some(limit) = options.smoke {
        if limit == 0 || limit > 10_000 {
            return Err("--smoke frames must be 1..10000".into());
        }
    }
    if let Some(frames) = options.benchmark_frames {
        return benchmark(&options, frames);
    }
    if let Some(path) = options.capture.as_deref() {
        return capture(&options, path);
    }
    let event_loop = EventLoop::new().map_err(|e| format!("event loop: {e}"))?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App::new(&options)?;
    event_loop
        .run_app(&mut app)
        .map_err(|e| format!("native loop: {e}"))?;
    if let Some(error) = app.failure {
        return Err(error);
    }
    // Never overwrite an interactive manual checkpoint just because play ended.
    if let (Some(path), Some(limit)) = (&options.save, options.smoke) {
        if app.frames != limit {
            return Err("smoke ended before checkpoint".into());
        }
        app.game.save(path)?;
    }
    if let Some(window) = &app.window {
        let window = window.clone();
        let _ = window.set_cursor_visible(true);
    }
    println!(
        "{}",
        serde_json::json!({
            "renderer": app.renderer.as_ref().map(Renderer::adapter_name),
            "audio": app.audio_name,
            "title": app.game.session.title(),
            "frames": app.frames,
            "stats": app.previous,
            "state_digest":app.game.state_digest(),
            "phase": format!("{:?}", app.game.phase()),
            "smoke": options.smoke.is_some(),
            "inspecting": app.game.session.inspecting(),
        })
    );
    Ok(())
}

fn capture(options: &Options, path: &str) -> Result<(), String> {
    let game = Player::new(options)?.session;
    let mut renderer = Renderer::new_headless()?;
    let (w, h) = (1280, 720);
    renderer.resize(w, h);
    let frame = game.present(&mut renderer);
    let pixels = renderer.render_offscreen(&frame)?;
    let expected = w as usize * h as usize * 4;
    if pixels.len() != expected {
        return Err(format!(
            "offscreen frame has {} bytes, expected {expected}",
            pixels.len()
        ));
    }
    let mut ppm = format!("P6\n{w} {h}\n255\n").into_bytes();
    ppm.reserve(w as usize * h as usize * 3);
    for rgb in pixels.chunks_exact(4) {
        ppm.extend_from_slice(&rgb[..3]);
    }
    if options.editor || options.resume.is_some() {
        use std::io::Write;
        std::fs::File::create_new(path)
            .and_then(|mut f| f.write_all(&ppm))
            .map_err(|e| format!("write capture: {e}"))?;
    } else {
        std::fs::write(path, ppm).map_err(|e| format!("write capture: {e}"))?;
    }
    println!(
        "{}",
        serde_json::json!({"capture": path, "width": w, "height": h, "renderer": renderer.adapter_name(), "title": game.title()})
    );
    Ok(())
}

fn benchmark(options: &Options, frames: u32) -> Result<(), String> {
    if frames == 0 || frames > 10_000 {
        return Err("--benchmark-frames must be 1..10000".into());
    }
    let mut game = Player::new(options)?.session;
    let mut renderer = Renderer::new_headless()?;
    renderer.resize(1920, 1080);
    let mut samples = Vec::with_capacity(frames as usize);
    for i in 0..frames {
        if i % 4 == 0 {
            game.step(
                PlayerInput {
                    look_dx: 0.015,
                    move_z: 1.0,
                    ..PlayerInput::default()
                },
                TICK,
            );
        }
        let view = game.view();
        let started = Instant::now();
        let pixels = renderer.render_offscreen(&view)?;
        if pixels.len() != 1920 * 1080 * 4 {
            return Err("invalid benchmark frame".into());
        }
        samples.push(started.elapsed().as_secs_f64() * 1000.0);
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let percentile = |p: f32| {
        samples[((samples.len() as f32 * p).ceil() as usize)
            .saturating_sub(1)
            .min(samples.len() - 1)]
    };
    println!(
        "{}",
        serde_json::json!({
            "renderer": renderer.adapter_name(), "width": 1920, "height": 1080, "frames": frames,
            "median_ms": percentile(0.5), "p95_ms": percentile(0.95), "max_ms": samples[samples.len() - 1],
            "note": "offscreen GPU render + readback only; excludes window presentation and input"
        })
    );
    Ok(())
}
