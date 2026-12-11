use serde::Deserialize;

use crate::robot::TypeSearch;

#[derive(Deserialize, Debug, Clone)]
pub struct WindowConfig {
    pub width: i32,
    pub height: i32,
    pub fps: u32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct EngineConfig {
    pub depth: u8,
    pub threads: usize,
    pub search: TypeSearch,
    pub max_depth_quies: u64,
    pub iterative_deepening: bool,
    pub duration: u64,
    pub uci_protocol: bool,
    pub bench: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct GameConfig {
    pub played: bool,
    pub f3: bool,
    pub ia_play: bool,
    pub ia_self: bool,
    pub tt_pow: usize,
    pub bucket_size: usize,
    pub ia_level: u8,
    pub min: u64,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub window: WindowConfig,
    pub engine: EngineConfig,
    pub game: GameConfig,
}
