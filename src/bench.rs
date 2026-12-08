use crate::{config::Config, engine::Engine, robot::Robot};

pub fn run(chess: &mut Engine, robot: &mut Robot, conf: Config) {

    let depth = conf.engine.depth;
    println!("For depth {}, all type search:", depth);
    if depth < 6 {
        let _ = robot.search(depth, chess, true, crate::robot::TypeSearch::Minmax).join();
    }
    if depth < 7 {
        let _ = robot.search(depth, chess, true, crate::robot::TypeSearch::AlphaBeta).join();
    }
    if depth < 8 {
        let _ = robot.search(depth, chess, true, crate::robot::TypeSearch::Orderring).join();
    }
    if depth < 8 {
        let _ = robot.search(depth, chess, true, crate::robot::TypeSearch::Quiesearch).join();
    }
    let _ = robot.search(depth, chess, true, crate::robot::TypeSearch::TranspositionTable).join();

}