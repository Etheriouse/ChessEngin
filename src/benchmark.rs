use std::{
    ops::Add,
    println,
    time::{Duration, Instant},
};

use crate::{
    chess::{Piece, Pos, Type},
    engine::Engine,
    robot::Robot,
};

pub fn evalutate(time_loop: u64) {
    let mut chess = Engine::_empty(true);
    let mut ia = Robot::level(4, 6); // level of evaluate function
    kiwipete(&mut chess);
    println!("try: {}", time_loop);
    let (d, _) = mean_time(time_loop, || {
        ia.evaluate_v1(&mut chess, true);
        return 0;
    });
    println!("mean evaluate_v1 {:?}", d);
    let (d, _) = mean_time(time_loop, || {
        ia.evaluate_v2(&mut chess, true);
        return 0;
    });
    println!("mean evaluate_v2 {:?}", d);
    let (d, _) = mean_time(time_loop, || {
        ia.evaluate_v3(&mut chess, true);
        return 0;
    });
    println!("mean evaluate_v3 {:?}", d);
    let (d, _) = mean_time(time_loop, || {
        ia.evaluate_v4(&mut chess, true);
        return 0;
    });
    println!("mean evaluate_v4 {:?}", d);
}

pub fn search(depth: u8, time_loop: u64, not_minmax: bool) {
    let mut chess = Engine::_empty(true);
    let mut ia = Robot::level(4, 6); // level of evaluate function
    kiwipete(&mut chess);

    println!("depth: {}, try: {}", depth, time_loop);

    let (d, nodes) = mean_time(time_loop, || {
        ia.node_visit = 0;
        ia.orderring(depth, &mut chess, true);
        return ia.node_visit;
    });
    println!("mean alpha_beta_order {:?} mean visited nodes {}", d, nodes);

    let (d, nodes) = mean_time(time_loop, || {
        ia.node_visit = 0;
        ia.alpha_beta(depth, &mut chess, true);
        return ia.node_visit;
    });
    println!("mean alpha_beta {:?} mean visited nodes {}", d, nodes);

    if !not_minmax {
        let (d, nodes) = mean_time(time_loop, || {
            ia.node_visit = 0;
            ia.minmax(depth, &mut chess, true);
            return ia.node_visit;
        });
        println!("mean minmax {:?} mean visited nodes {}", d, nodes);
    }
}

pub fn mean_time<F: FnMut() -> u64>(time_loop: u64, mut f: F) -> (Duration, u64) {
    assert!(time_loop > 0);
    let mut nodes = 0;
    let mut res: Duration = Duration::from_nanos(0);
    for _n in 0..time_loop {
        let start = Instant::now();
        nodes += f();
        res = res.add(start.elapsed());
    }
    return ((res).div_f32(time_loop as f32), nodes / time_loop as u64); // la somme de tout les elemen du vector
}

pub fn kiwipete(chess: &mut Engine) {
    // Rangée 8
    chess._set(Piece::new(false, Type::Rook), &Pos::at("a8"));
    chess._set(Piece::new(false, Type::King), &Pos::at("e8"));
    chess._set(Piece::new(false, Type::Rook), &Pos::at("h8"));

    // Rangée 7
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("a7"));
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("c7"));
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("d7"));
    chess._set(Piece::new(false, Type::Queen), &Pos::at("e7"));
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("f7"));
    chess._set(Piece::new(false, Type::Bishop), &Pos::at("g7"));

    // Rangée 6
    chess._set(Piece::new(false, Type::Bishop), &Pos::at("a6"));
    chess._set(Piece::new(false, Type::Knight), &Pos::at("b6"));
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("e6"));
    chess._set(Piece::new(false, Type::Knight), &Pos::at("f6"));
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("g6"));

    // Rangée 5
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("d5"));
    chess._set(Piece::new(true, Type::Knight), &Pos::at("e5"));

    // Rangée 4
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("b4"));
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("e4"));

    // Rangée 3
    chess._set(Piece::new(true, Type::Knight), &Pos::at("c3"));
    chess._set(Piece::new(true, Type::Queen), &Pos::at("f3"));
    chess._set(Piece::new(false, Type::Pawn), &Pos::at("h3"));

    // Rangée 2
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("a2"));
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("b2"));
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("c2"));
    chess._set(Piece::new(true, Type::Bishop), &Pos::at("d2"));
    chess._set(Piece::new(true, Type::Bishop), &Pos::at("e2"));
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("f2"));
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("g2"));
    chess._set(Piece::new(true, Type::Pawn), &Pos::at("h2"));

    // Rangée 1
    chess._set(Piece::new(true, Type::Rook), &Pos::at("a1"));
    chess._set(Piece::new(true, Type::King), &Pos::at("e1"));
    chess._set(Piece::new(true, Type::Rook), &Pos::at("h1"));

    chess.white.king = Pos::at("e1");
    chess.black.king = Pos::at("e8");
    chess.pass = None;
    chess.castle_rule = [true; 4];
}
