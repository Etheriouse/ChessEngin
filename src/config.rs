use serde::Deserialize;

use crate::robot::TypeSearch;

#[derive(Deserialize, Debug)]
pub struct WindowConfig {
    pub width: i32,
    pub height: i32,
    pub fps: u32,
}

#[derive(Deserialize, Debug)]
pub struct EngineConfig {
    pub depth: u8,
    pub threads: usize,
    pub search: TypeSearch,
}

#[derive(Deserialize, Debug)]
pub struct GameConfig {
    pub played: bool,
    pub f3: bool,
    pub ia_play: bool,
    pub ia_self: bool,
    pub ia_level: u8,
    pub min: u64,
}

#[derive(Deserialize, Debug)]
pub struct Config {
    pub window: WindowConfig,
    pub engin: EngineConfig,
    pub game: GameConfig,
}
