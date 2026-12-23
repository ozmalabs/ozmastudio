//! Imported level sessions exposed under one app-facing interface.
use crate::bsp_game::BspGame;
use crate::game::AudioCue;
use crate::sector_game::SectorGame;
use crate::types::{FrameView, Phase, PlayerInput, RuntimeStats};
use crate::{bsp::BspMap, sector::SectorMap};
use std::path::Path;

#[derive(Clone)]
pub enum LevelGame {
    Sector(SectorGame),
    Bsp(BspGame),
}

impl LevelGame {
    /// SHA-256 gameplay fingerprint. The checkpoint binds the profile separately.
    pub fn state_digest(&self) -> String {
        match self {
            Self::Sector(game) => game.state_digest(),
            Self::Bsp(game) => game.state_digest(),
        }
    }

    pub(crate) fn shift(&mut self, index: usize, units: i16) {
        match self {
            Self::Sector(g) => g.shift(index, units),
            Self::Bsp(g) => g.shift(index, units),
        }
    }
    pub fn from_sector_map(map: SectorMap, seed: u64) -> Result<Self, String> {
        Ok(Self::Sector(SectorGame::from_map(map, seed)?))
    }
    pub fn from_bsp_map(map: BspMap, seed: u64) -> Result<Self, String> {
        Ok(Self::Bsp(BspGame::from_map(map, seed)?))
    }
    pub fn bsp(&self) -> Option<&BspMap> {
        if let Self::Bsp(g) = self {
            Some(g.map())
        } else {
            None
        }
    }
    pub fn sector(&self) -> Option<&SectorMap> {
        if let Self::Sector(g) = self {
            Some(g.map())
        } else {
            None
        }
    }
    pub fn triggers(&self) -> Vec<String> {
        match self {
            Self::Sector(g) => g.trigger_labels(),
            Self::Bsp(g) => g.trigger_labels(),
        }
    }
    pub fn toggle(&mut self, index: usize) {
        match self {
            Self::Sector(g) => g.toggle(index),
            Self::Bsp(g) => g.toggle(index),
        }
    }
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
