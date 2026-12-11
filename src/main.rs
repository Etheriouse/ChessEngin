/**
 *
 * TODO list upgrade
 Principal Variation Search
 Null Move Pruning
 Late Move Reduction
 Aspiration Windows
 
todo
 Iterative Deepening
share alpha on root
Killer Move + History Heuristic
// todo
if restart game call clear on tt on robot

*/
use std::{fs, println, time::{Duration, Instant}};

use crate::{
    config::Config,
    engine::Engine,
    interface::{RobotSetting, Settings, Window},
    robot::Robot,
};

mod chess;
mod config;
mod engine;
mod interface;
mod robot;
mod table;
mod uci;
mod bench;
mod api;

fn main() {
    let content = fs::read_to_string("config.toml").expect("Impossible de lire la configuration");
    let config: Config = toml::from_str(&content).expect("Configuration invalide");

    if config.engine.uci_protocol {
        return uci::UniversalChessInterface::run(config.clone());
    }

    assert!(!(config.game.ia_play && config.game.ia_self), "In the configuration file config.toml, the parameter for game ia_play and ia_self need to be exclusif");
    // assert!(config.game.tt_pow < 0, "In the configuration file config.toml, the parameter tt_pow need to be a non positive and non null");

    let cores = std::thread::available_parallelism()
        .unwrap()
        .get()
        .min(config.engine.threads);

    println!("Threads disponibles : {}", cores);
    println!("{}", cores.saturating_sub(1).max(1));

    rayon::ThreadPoolBuilder::new()
        .num_threads(cores.saturating_sub(1).max(1))
        .build_global()
        .unwrap();

    let r_settings = RobotSetting::new(config.engine.depth, config.engine.search, config.engine.iterative_deepening, Duration::from_millis(config.engine.duration));
    let settings = Settings::new(config.game.f3);

    let mut chess = Engine::classic(config.game.played);
    let mut ia = Robot::level(
        config.game.ia_level,
        config.engine.max_depth_quies,
        config.game.tt_pow,
        config.game.bucket_size
    );

    if config.engine.bench {
        return bench::run(&mut chess, &mut ia, config);
    }

    let mut window = Window::new(
        &mut chess,
        config.window.width,
        config.window.height,
        config.game.ia_play,
        config.game.ia_self,
        r_settings,
        settings,
        config.game.min,
    );

    window.set_fps(config.window.fps);
    window.load_textures();

    let mut delta: f32;
    let mut last = Instant::now();

    loop {
        delta = (last.elapsed().as_micros() as f64 / (1_000_000 as f64)) as f32;
        last = Instant::now();

        if window.should_close() {
            break;
        }

        window.handler(&mut ia, delta);
        window.render(delta);
    }
}
