use std::time::Duration;

use crate::{config::Config, engine::Engine, robot::Robot};

pub fn run(chess: &mut Engine, robot: &mut Robot, conf: Config) {
    let depth = conf.engine.depth;
    let iterative = conf.engine.iterative_deepening;
    let dur = Duration::from_millis(conf.engine.duration);
    println!("For depth {}, all type search:", depth);
    if depth < 6 {
        let _ = robot
            .search(
                depth,
                dur,
                chess,
                true,
                crate::robot::TypeSearch::Minmax,
                iterative,
            )
            .join();
    }
    if depth < 7 {
        let _ = robot
            .search(
                depth,
                dur,
                chess,
                true,
                crate::robot::TypeSearch::AlphaBeta,
                iterative,
            )
            .join();
    }
    if depth < 8 {
        let _ = robot
            .search(
                depth,
                dur,
                chess,
                true,
                crate::robot::TypeSearch::Orderring,
                iterative,
            )
            .join();
    }
    if depth < 8 {
        let _ = robot
            .search(
                depth,
                dur,
                chess,
                true,
                crate::robot::TypeSearch::Quiesearch,
                iterative,
            )
            .join();
    }
    let _ = robot
        .search(
            depth,
            dur,
            chess,
            true,
            crate::robot::TypeSearch::TranspositionTable,
            iterative,
        )
        .join();
}
