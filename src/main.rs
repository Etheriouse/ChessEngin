use core::panic;
/**
 *
 * TODO list upgrade
Zobrist Hashing
Transposition Table
Iterative Deepening
Killer Move + History Heuristic
Principal Variation Search
Null Move Pruning
Late Move Reduction
Aspiration Windows

TODO list interface
- timer
- dynamic bar evaluation side

TODO list evaluation
- impl uci protocol
*/
use std::{
    fs, io::Write, println, time::{Duration, Instant},
};

use crate::{
    chess::Pos, config::Config, engin::{Engin, Move}, interface::{RobotSetting, Settings, Window}, robot::Robot,
};

mod benchmark;
mod chess;
mod engin;
mod interface;
mod robot;
mod config;
mod uci;

fn main() {


    let content = fs::read_to_string("config.toml")
        .expect("Impossible de lire la configuration");
    let config: Config = toml::from_str(&content)
        .expect("Configuration invalide");


    if config.engin.uci_protocol {
        return uci::UniversalChessInterface::run(config.clone());
    }

    if config.game.ia_play && config.game.ia_self {
        panic!("In the configuration file config.toml, the parameter for game ia_play and ia_self need to be exclusif");
    }

    let cores = std::thread::available_parallelism().unwrap().get().min(config.engin.threads);
    
    println!("Threads disponibles : {}", cores);
    println!("{}", cores.saturating_sub(1).max(1));

    rayon::ThreadPoolBuilder::new()
        .num_threads(cores.saturating_sub(1).max(1))
        .build_global()
        .unwrap();

    let r_settings = RobotSetting::new(config.engin.depth, config.engin.search);
    let settings = Settings::new(config.game.f3);

    let mut chess = Engin::classic(config.game.played);
    let mut ia = Robot::level(config.game.ia_level, config.engin.max_depth_quies);
    
    let mut window = Window::new(&mut chess, config.window.width, config.window.height, config.game.ia_play, config.game.ia_self, r_settings, settings, config.game.min);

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

pub fn man_vs_ia() {
    let mut engin = Engin::classic(true);
    let mut robot = Robot::level(4, 6);
    let strenght = 4;

    let max_turn = 200;
    let mut who_play = true;
    let mut half_mv = String::new();
    let mut black_time = Duration::new(60 * 20, 0);
    let mut white_time = Duration::new(60 * 20, 0);

    let humain = true;

    let mut mv;
    let mut d;
    for i in 0..(max_turn + 1) {
        println!("{}", engin);
        if !(humain ^ who_play) {
            loop {
                let mut input = String::new();

                print!("Move: ");
                std::io::stdout().flush().unwrap();

                let start = Instant::now();
                std::io::stdin().read_line(&mut input).unwrap();
                d = start.elapsed();

                let input = input.trim();

                if input.len() != 4
                    || !input.as_bytes()[0..4]
                        .chunks_exact(2)
                        .all(|s| (b'a'..=b'h').contains(&s[0]) && (b'1'..=b'8').contains(&s[1]))
                {
                    println!("Invalid move format!");
                    continue;
                }

                let from = Pos::at(&input[0..2]);
                let to = Pos::at(&input[2..4]);

                let tmp = Move {
                    from,
                    to,
                    prom: None,
                };

                if engin.moves(&from, false).contains(&tmp) {
                    mv = Some(tmp);
                    break;
                }

                println!("Illegal move!");
            }
        } else {
            let start = Instant::now();
            mv = robot.minmax(strenght, &mut engin, !humain);
            d = start.elapsed();
        }
        if who_play {
            white_time = white_time.saturating_sub(d);
        } else {
            black_time = black_time.saturating_sub(d);
        }

        match mv {
            Some(mve) => engin.mv(&mve, who_play, true),
            None => {
                println!(
                    "nothing to play for {}",
                    if who_play { "white" } else { "black" }
                );
                break;
            }
        }

        if engin.draw_possible() {
            println!("possible draw, repetition > 3");
        }

        if engin.auto_draw() {
            println!("auto draw, repetition > 5");
            break;
        }

        if engin.fifty_move_rule() {
            println!("auto draw, fifty move rule");
            break;
        }

        if engin.checkmate(!who_play) {
            println!("mate");
            break;
        }

        if engin.stalemate(!who_play) {
            println!("mate");
            break;
        }

        if white_time.is_zero() {
            println!("time white");
            break;
        }

        if black_time.is_zero() {
            println!("time black");
            break;
        }

        match engin.history().last() {
            Some(mv) => half_mv += mv.to_string().as_str(),
            None => (),
        }
        half_mv += " ";

        if !who_play && i > 0 {
            println!("{}: {}", i / 2, half_mv);
            println!(
                "time: w: {}min {}s b: {}min {}s",
                white_time.as_secs() / 60,
                white_time.as_secs() % 60,
                black_time.as_secs() / 60,
                black_time.as_secs() % 60
            );
            half_mv = "".to_string();
        }
        who_play = !who_play;
    }
}

pub fn ia_vs_ia() {
    let mut engin = Engin::classic(true);
    let mut robot = Robot::new();
    let white = true;
    let turn = 300;
    let mut who_play = white;
    let mut half_mv = String::new();
    let mut black_time = Duration::new(60 * 40, 0);
    let mut white_time = Duration::new(60 * 40, 0);

    for i in 0..turn {
        println!("{}", engin);
        let start = Instant::now();
        let mv = robot.minmax(4, &mut engin, who_play);
        let d = start.elapsed();
        println!(
            "{} thinking: {:.3?}",
            if who_play { "white" } else { "black" },
            d
        );
        if who_play {
            white_time = white_time.saturating_sub(d);
        } else {
            black_time = black_time.saturating_sub(d);
        }

        match mv {
            Some(mve) => engin.mv(&mve, who_play, true),
            None => {
                println!(
                    "nothing to play for {}",
                    if who_play { "white" } else { "black" }
                );
                break;
            }
        }

        if engin.draw_possible() {
            println!("possible draw, repetition > 3");
        }

        if engin.auto_draw() {
            println!("auto draw, repetition > 5");
            break;
        }

        if engin.fifty_move_rule() {
            println!("auto draw, fifty move rule");
            break;
        }

        if engin.checkmate(!who_play) {
            println!("mate");
            break;
        }

        if engin.stalemate(!who_play) {
            println!("mate");
            break;
        }

        if white_time.is_zero() {
            println!("time white");
            break;
        }

        if black_time.is_zero() {
            println!("time black");
            break;
        }

        match engin.history().last() {
            Some(mv) => half_mv += mv.to_string().as_str(),
            None => (),
        }
        half_mv += " ";

        if !who_play && i > 0 {
            println!("{}: {}", i / 2, half_mv);
            println!(
                "time: w: {}min {}s b: {}min {}s",
                white_time.as_secs() / 60,
                white_time.as_secs() % 60,
                black_time.as_secs() / 60,
                black_time.as_secs() % 60
            );
            half_mv = "".to_string();
        }
        who_play = !who_play;
    }

    println!("mate white: {}", engin.checkmate(white));
    println!("mate black: {}", engin.checkmate(!white));
    println!("pat white: {}", engin.stalemate(white));
    println!("pat black: {}", engin.stalemate(!white));
    println!("history: {:?}", engin.history());
}
