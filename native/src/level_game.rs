//! Imported level sessions exposed under one app-facing interface.
use crate::bsp_game::BspGame;
use crate::game::AudioCue;
use crate::sector_game::SectorGame;
use crate::types::{FrameView, Phase, PlayerInput, RuntimeStats};
use std::path::Path;

pub enum LevelGame {
    Sector(SectorGame),
    Bsp(BspGame),
}

impl LevelGame {
    pub fn from_sector_wad(path: impl AsRef<Path>, map: &str, seed: u64) -> Result<Self, String> {
        Ok(Self::Sector(SectorGame::from_fixture_pwad(
            path, map, seed,
        )?))
    }
    pub fn from_bsp_file(path: impl AsRef<Path>, seed: u64) -> Result<Self, String> {
        Ok(Self::Bsp(BspGame::from_file(path, seed)?))
    }
    pub fn from_bsp_pak(path: impl AsRef<Path>, entry: &str, seed: u64) -> Result<Self, String> {
        Ok(Self::Bsp(BspGame::from_pak(path, entry, seed)?))
    }
    pub fn title(&self) -> String {
        match self {
            Self::Sector(game) => format!("{} · sector import", game.map_name()),
            Self::Bsp(_) => "BSP29 level · Parallax import".into(),
        }
    }
    pub fn phase(&self) -> Phase {
        match self {
            Self::Sector(game) => game.phase(),
            Self::Bsp(game) => game.phase(),
        }
    }
    pub fn stats(&self) -> RuntimeStats {
        match self {
            Self::Sector(game) => game.stats(),
            Self::Bsp(game) => game.stats(),
        }
    }
    pub fn view(&self) -> FrameView {
        match self {
            Self::Sector(game) => game.view(),
            Self::Bsp(game) => game.view(),
        }
    }
    pub fn step(&mut self, input: PlayerInput, dt: f32) {
        match self {
            Self::Sector(game) => game.step(input, dt),
            Self::Bsp(game) => game.step(input, dt),
        }
    }
    pub fn reset(&mut self, seed: u64) {
        match self {
            Self::Sector(game) => game.reset(seed),
            Self::Bsp(game) => game.reset(seed),
        }
    }
    pub fn take_audio(&mut self) -> Vec<AudioCue> {
        match self {
            Self::Sector(game) => game.take_audio(),
            Self::Bsp(game) => game.take_audio(),
        }
    }
}
