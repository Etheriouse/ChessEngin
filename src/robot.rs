use std::{
    eprintln, println,
    thread::{self, JoinHandle},
};

use rayon::prelude::*;
use serde::Deserialize;

use crate::{
    chess::{Piece, Pos, SIZE, Type},
    engin::*,
};

const MATE_SCORE: f32 = 100_000.0;

#[derive(Clone, Copy, Debug)]
pub struct Robot {
    level: u8,
    pub node_visit: u64,
    pub node_quisearch_visit: u64,
    max_depth_quies: u64,
    hit_depth_quies: u64,
    max_depth_reached_q: u64,
}

#[derive(Clone, Copy, Deserialize, Debug)]
pub enum TypeSearch {
    Minmax,
    AlphaBeta,
    Orderring,
    Quiesearch,
    ZobristHashing,
    TranspositionTable,
}

impl Robot {
    pub fn new() -> Self {
        Self {
            level: 3,
            node_visit: 0,
            node_quisearch_visit: 0,
            hit_depth_quies: 0,
            max_depth_reached_q: 0,
            max_depth_quies: 6,
        }
    }

    pub fn level(l: u8, max_q: u64) -> Self {
        Self {
            level: l,
            node_visit: 0,
            hit_depth_quies: 0,
            max_depth_reached_q: 0,
            node_quisearch_visit: 0,
            max_depth_quies: max_q,
        }
    }

    pub fn search(
        &mut self,
        depth: u8,
        engin: &mut Engin,
        camp: bool,
        which: TypeSearch,
    ) -> JoinHandle<Option<Move>> {
        let mut search = (*self).clone();
        let mut engin = (*engin).clone();

        let handle = thread::spawn(move || {
            let start = std::time::Instant::now();
            let m = match which {
                TypeSearch::Minmax => search.minmax(depth, &mut engin, camp),
                TypeSearch::AlphaBeta => search.alpha_beta(depth, &mut engin, camp),
                TypeSearch::Orderring => search.orderring(depth, &mut engin, camp),
                TypeSearch::Quiesearch => search.quiescence(depth, 0, &mut engin, camp),
                TypeSearch::ZobristHashing => todo!(),
                TypeSearch::TranspositionTable => todo!(),
            };

            let total = search.node_visit + search.node_quisearch_visit;
            println!("time: {:?}", start.elapsed());
            println!("NPS: {:.2}", total as f64 / start.elapsed().as_secs_f64());
            println!("type: {:?}", which);
            println!("node explore: {}", search.node_visit);
            println!("node quiesearch: {}", search.node_quisearch_visit);
            println!("{:?}", search);
            m
        });
        handle
    }

    pub fn search_depth(
        &mut self,
        depth: usize,
        engin: &mut Engin,
        camp: bool,
        which: TypeSearch,
    ) -> Option<Move> {
        let mut best = None;
        for i in 1..(depth + 1) {
            let handler = self.search(i as u8, engin, camp, which);
            match handler.join() {
                Ok(b) => best = b,
                Err(_) => eprintln!("error during search"),
            }
        }
        best
    }

    pub fn search_nodes(&mut self, node: usize) {}

    pub fn search_infinite(&mut self) {}

    pub fn search_movetime(&mut self, time: usize) {}
    pub fn search_wtime(&mut self, wtime: usize, btime: usize) {}

    pub fn minmax(&mut self, depth: u8, engin: &mut Engin, camp: bool) -> Option<Move> {
        let mut best = None;
        let mut reach = -f32::INFINITY;
        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                match engin.get(&from) {
                    Some(piece) => {
                        if !(piece.color ^ camp) {
                            for to_mv in engin.moves(&from, false) {
                                let ctx = engin.do_mv(&to_mv);
                                let tmp = self.minmax_(depth - 1, engin, !camp, camp);
                                if best.is_none() || tmp > reach {
                                    best = Some(to_mv);
                                    reach = reach.max(tmp);
                                }
                                engin.undo_mv(&to_mv, ctx);
                            }
                        }
                    }
                    None => continue,
                }
            }
        }
        return best;
    }

    fn minmax_(&mut self, depth: u8, engin: &mut Engin, cp: bool, camp: bool) -> f32 {
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engin.checkmate(cp) {
            return reach;
        }

        if engin.draw_possible() {
            return -5.0f32;
        }

        if engin.stalemate(cp) {
            return -9.0f32;
        }

        if depth == 0 {
            return self.evaluate(engin, camp);
        }

        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                match engin.get(&from) {
                    Some(piece) => {
                        if !(piece.color ^ cp) {
                            for to_mv in engin.moves(&from, false) {
                                let ctx = engin.do_mv(&to_mv);

                                let value = self.minmax_(depth - 1, engin, !cp, camp);

                                reach = if cp == camp {
                                    reach.max(value)
                                } else {
                                    reach.min(value)
                                };

                                engin.undo_mv(&to_mv, ctx);
                            }
                        }
                    }
                    None => continue,
                }
            }
        }

        return reach;
    }

    pub fn alpha_beta(&mut self, depth: u8, engin: &mut Engin, camp: bool) -> Option<Move> {
        let mut best = None;
        let mut reach = -f32::INFINITY;
        let alpha = -f32::INFINITY;
        let beta = f32::INFINITY;
        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                match engin.get(&from) {
                    Some(piece) => {
                        if !(piece.color ^ camp) {
                            for to_mv in engin.moves(&from, false) {
                                let ctx = engin.do_mv(&to_mv);
                                let tmp =
                                    self.alpha_beta_(depth - 1, engin, !camp, camp, alpha, beta);
                                if best.is_none() || tmp > reach {
                                    best = Some(to_mv);
                                    reach = reach.max(tmp);
                                }
                                engin.undo_mv(&to_mv, ctx);
                            }
                        }
                    }
                    None => continue,
                }
            }
        }
        return best;
    }

    fn alpha_beta_(
        &mut self,
        depth: u8,
        engin: &mut Engin,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engin.checkmate(cp) {
            return reach;
        }
        if engin.draw_possible() {
            return -5.0f32;
        }

        if engin.stalemate(cp) {
            return -9.0f32;
        }

        if depth == 0 {
            return self.evaluate(engin, camp);
        }

        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                match engin.get(&from) {
                    Some(piece) => {
                        if !(piece.color ^ cp) {
                            for to_mv in engin.moves(&from, false) {
                                let ctx = engin.do_mv(&to_mv);

                                let value =
                                    self.alpha_beta_(depth - 1, engin, !cp, camp, alpha, beta);

                                if cp != camp {
                                    // min node
                                    beta = beta.min(value);
                                    if alpha >= beta {
                                        engin.undo_mv(&to_mv, ctx);
                                        return beta;
                                    }
                                } else {
                                    // max node
                                    alpha = alpha.max(value);
                                    if alpha >= beta {
                                        engin.undo_mv(&to_mv, ctx);
                                        return alpha;
                                    }
                                }

                                reach = if cp == camp {
                                    reach.max(value)
                                } else {
                                    reach.min(value)
                                };

                                engin.undo_mv(&to_mv, ctx);
                            }
                        }
                    }
                    None => continue,
                }
            }
        }

        return reach;
    }

    pub fn orderring(&mut self, depth: u8, engin: &mut Engin, camp: bool) -> Option<Move> {
        let alpha = -f32::INFINITY;
        let beta = f32::INFINITY;
        let mut moves = engin.legal_moves(camp, false);

        self.ordering_moves(&mut moves, engin);

        let search = &*self;
        let chess = &*engin;

        let result = moves.into_par_iter().map(|mv| {
            let mut local_engin = (*chess).clone();
            let mut local_search = (*search).clone();

            let ctx = local_engin.do_mv(&mv);

            let value =
                local_search.orderring_(depth - 1, &mut local_engin, !camp, camp, alpha, beta);

            local_engin.undo_mv(&mv, ctx);

            (mv, value)
        });

        let best = result.max_by(|a, b| a.1.total_cmp(&b.1));

        return best.map(|(mv, _)| mv);
    }

    fn orderring_(
        &mut self,
        depth: u8,
        engin: &mut Engin,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engin.checkmate(cp) {
            return reach;
        }
        if engin.draw_possible() {
            return -5.0f32;
        }

        if engin.stalemate(cp) {
            return -9.0f32;
        }

        if depth == 0 {
            return self.evaluate(engin, camp);
        }

        let mut mvs = Vec::new();
        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                if let Some(piece) = engin.get(&from) {
                    if !(piece.color ^ cp) {
                        mvs.extend(engin.moves(&from, false));
                    }
                }
            }
        }

        // sort all the move insted of each vector of piece
        self.ordering_moves(&mut mvs, engin);

        for to_mv in mvs {
            let ctx = engin.do_mv(&to_mv);

            let value = self.orderring_(depth - 1, engin, !cp, camp, alpha, beta);

            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engin.undo_mv(&to_mv, ctx);
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engin.undo_mv(&to_mv, ctx);
                    return alpha;
                }
            }

            reach = if cp == camp {
                reach.max(value)
            } else {
                reach.min(value)
            };

            engin.undo_mv(&to_mv, ctx);
        }
        return reach;
    }

    fn ordering_moves(&self, mvs: &mut Vec<Move>, engin: &Engin) {
        mvs.sort_by(|a, b| {
            self.predict_move(b, engin)
                .total_cmp(&self.predict_move(a, engin))
        });
    }

    fn predict_move(&self, mv: &Move, engin: &Engin) -> f32 {
        let mut value = 0.0f32;
        const FACTOR_EAT: f32 = 10.0f32;
        // capture

        if let Some(moved) = engin.get(&mv.from) {
            if let Some(eat) = engin.get(&mv.to) {
                value += 100.0f32 + (eat.value() * FACTOR_EAT) - moved.value();
            }
        }
        if let Some(t) = mv.prom {
            value += 200.0f32 + t.value();
        }
        value
    }

    pub fn quiescence(
        &mut self,
        depth: u8,
        ply: usize,
        engin: &mut Engin,
        camp: bool,
    ) -> Option<Move> {
        self.node_visit += 1;
        let alpha = -f32::INFINITY;
        let beta = f32::INFINITY;
        let mut moves = engin.legal_moves(camp, false);

        self.ordering_moves(&mut moves, engin);

        let search = &*self;
        let chess = &*engin;

        let result: Vec<_> = moves
            .into_par_iter()
            .map(|mv| {
                let mut local_engin = (*chess).clone();
                let mut local_search = (*search).clone();
                local_search.node_visit = 0;
                local_search.node_quisearch_visit = 0;

                let ctx = local_engin.do_mv(&mv);

                let value = local_search.quiescence_(
                    depth - 1,
                    ply + 1,
                    &mut local_engin,
                    !camp,
                    camp,
                    alpha,
                    beta,
                );

                local_engin.undo_mv(&mv, ctx);

                (
                    mv,
                    value,
                    local_search.node_visit,
                    local_search.node_quisearch_visit,
                    local_search.max_depth_reached_q,
                    local_search.hit_depth_quies,
                )
            })
            .collect();

        self.node_visit = result.iter().map(|r| r.2).sum();
        self.node_quisearch_visit = result.iter().map(|r| r.3).sum();
        self.max_depth_reached_q = result.iter().map(|r| r.4).max().unwrap_or(0);

        self.hit_depth_quies = result.iter().map(|r| r.5).sum();
        let best = result.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));

        best.map(|(mv, _, _, _, _, _)| mv)
    }

    // not finish todo
    fn quiescence_(
        &mut self,
        depth: u8,
        ply: usize,
        engin: &mut Engin,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engin.checkmate(cp) {
            return if cp == camp {
                -MATE_SCORE + ply as f32
            } else {
                MATE_SCORE - ply as f32
            };
        }

        if engin.draw_possible() {
            return 0.0f32;
        }

        if engin.stalemate(cp) {
            return 0.0f32;
        }

        if depth == 0 {
            return self.quiesearch(self.max_depth_quies, ply + 1, engin, cp, camp, alpha, beta);
        }

        let mut mvs = engin.legal_moves(cp, false);

        // sort all the move insted of each vector of piece
        self.ordering_moves(&mut mvs, engin);

        for to_mv in mvs {
            let ctx = engin.do_mv(&to_mv);

            let value = self.quiescence_(depth - 1, ply + 1, engin, !cp, camp, alpha, beta);

            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engin.undo_mv(&to_mv, ctx);
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engin.undo_mv(&to_mv, ctx);
                    return alpha;
                }
            }

            reach = if cp == camp {
                reach.max(value)
            } else {
                reach.min(value)
            };

            engin.undo_mv(&to_mv, ctx);
        }
        return reach;
    }

    fn quiesearch(
        &mut self,
        max_depth: u64,
        ply: usize,
        engin: &mut Engin,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        // calcule depth reached
        self.node_quisearch_visit += 1;
        self.max_depth_reached_q = self
            .max_depth_reached_q
            .max(self.max_depth_quies - max_depth);

        if max_depth == 0 {
            self.hit_depth_quies += 1;
            return self.evaluate(engin, camp);
        }

        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        let check = engin.check(cp);
        let mut mvs = engin.legal_moves(cp, false);

        if engin.draw_possible() {
            return 0.0f32;
        }

        if mvs.is_empty() {
            return if check {
                if cp == camp {
                    -MATE_SCORE + ply as f32
                } else {
                    MATE_SCORE - ply as f32
                }
            } else {
                0.0 // Pat
            };
        }

        self.ordering_moves(&mut mvs, engin);

        if max_depth == 0 {
            return self.evaluate(engin, camp);
        }

        if !check {
            reach = self.evaluate(engin, camp);

            if cp == camp {
                alpha = alpha.max(reach);
            } else {
                beta = beta.min(reach);
            }

            if alpha >= beta {
                return reach;
            }
        }

        if !check {
            mvs.retain(|mv| {
                let en_passant = engin.pass == Some(mv.to)
                    && mv.from.j != mv.to.j
                    && engin.get(&mv.from).is_some_and(|p| p.kind == Type::Pawn);

                engin.get(&mv.to).is_some() || mv.prom.is_some() || en_passant
            });
        }

        self.ordering_moves(&mut mvs, engin);

        for mv in mvs {
            // call quieasch
            let ctx = engin.do_mv(&mv);

            let value = self.quiesearch(max_depth - 1, ply + 1, engin, !cp, camp, alpha, beta);
            //let value = self.alpha_beta_order_(depth - 1, engin, !cp, camp, alpha, beta);
            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engin.undo_mv(&mv, ctx);
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engin.undo_mv(&mv, ctx);
                    return alpha;
                }
            }

            reach = if cp == camp {
                reach.max(value)
            } else {
                reach.min(value)
            };
            engin.undo_mv(&mv, ctx);
        }

        reach
    }

    pub fn evaluate(&self, engin: &Engin, camp: bool) -> f32 {
        return match self.level {
            1 => self.evaluate_v1(engin, camp),
            2 => self.evaluate_v2(engin, camp),
            3 => self.evaluate_v3(engin, camp),
            4 => self.evaluate_v4(engin, camp),
            _ => self.evaluate_v5(engin, camp),
        };
    }

    /**
     * Just material
     */
    pub fn evaluate_v1(&self, engin: &Engin, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                if let Some(p) = engin.get(&Pos::is(i, j)) {
                    sum += if p.color == camp {
                        p.value()
                    } else {
                        -p.value()
                    };
                }
            }
        }
        return sum;
    }

    /**
     * Material and position
     */
    pub fn evaluate_v2(&self, engin: &Engin, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                if let Some(p) = engin.get(&Pos::is(i, j)) {
                    let y = if p.color { i as usize } else { 7 - i as usize };
                    let x = j as usize;
                    let pv = match p.kind {
                        crate::chess::Type::Rook => ROOK_TABLE[y][x],
                        crate::chess::Type::Knight => KNIGHT_TABLE[y][x],
                        crate::chess::Type::Bishop => BISHOP_TABLE[y][x],
                        crate::chess::Type::King => KING_TABLE[y][x],
                        crate::chess::Type::Queen => QUEEN_TABLE[y][x],
                        crate::chess::Type::Pawn => PAWN_TABLE[y][x],
                    };
                    let value = pv + p.value();
                    sum += if p.color == camp { value } else { -value };
                }
            }
        }
        return sum;
    }

    /**
     * Material and position and pawn structure
     */
    pub fn evaluate_v3(&self, engin: &Engin, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                let head = Pos::is(i, j);
                if let Some(p) = engin.get(&head) {
                    let y = if p.color { i as usize } else { 7 - i as usize };
                    let x = j as usize;
                    let pv = match p.kind {
                        crate::chess::Type::Rook => ROOK_TABLE[y][x],
                        crate::chess::Type::Knight => KNIGHT_TABLE[y][x],
                        crate::chess::Type::Bishop => BISHOP_TABLE[y][x],
                        crate::chess::Type::King => KING_TABLE[y][x],
                        crate::chess::Type::Queen => QUEEN_TABLE[y][x],
                        crate::chess::Type::Pawn => {
                            PAWN_TABLE[y][x] + self.pawn_structure(engin, &head, p.color)
                        }
                    };
                    let value = pv + p.value();

                    sum += if p.color == camp { value } else { -value };
                }
            }
        }
        return sum;
    }

    fn pawn_structure(&self, engin: &Engin, head: &Pos, camp: bool) -> f32 {
        const ISOLATE_PAWN: f32 = -0.15f32;
        const DOUBLED_PAWNS: f32 = -0.10f32;
        const PASSED_PAWN_RANGE: [f32; 6] = [0.0f32, 0.05f32, 0.15f32, 0.3f32, 0.6f32, 1.0f32];
        const CONNECTED_PAWNS: [f32; 2] = [0.05f32, 0.025f32]; // 0.5 base but /2, so two pawn aside done 0.5
        let mut score = 0.0f32;

        // isolation
        let mut noleft = true;
        let mut noright = true;
        let mut number_same_col = 0;
        let mut passed = true;
        let look = Pos::is(0, head.j);

        let index_row = if camp { SIZE - head.i - 1 } else { head.i };
        for i in 0..SIZE {
            noleft &= match engin.get(&look.from(i, -1)) {
                Some(Piece { color, kind }) => {
                    if !(color ^ camp) {
                        //ally
                        kind != Type::Pawn // return true if other than pawn
                    } else {
                        noleft
                    }
                }
                None => true,
            };
            noright &= match engin.get(&look.from(i, 1)) {
                Some(Piece { color, kind }) => {
                    if !(color ^ camp) {
                        //ally
                        kind != Type::Pawn
                    } else {
                        noright
                    }
                }
                None => true,
            };
            match engin.get(&look.from(i, 0)) {
                Some(Piece {
                    color: p,
                    kind: Type::Pawn,
                    ..
                }) => {
                    if !(p ^ camp) {
                        number_same_col += 1
                    }
                }
                _ => (),
            }
            let index_i = if camp { SIZE - i - 1 } else { i };
            if i > index_row {
                passed &= match engin.get(&look.from(index_i, -1)) {
                    Some(Piece {
                        color: p,
                        kind: Type::Pawn,
                        ..
                    }) => !(p ^ camp),
                    _ => passed,
                };
                passed &= match engin.get(&look.from(index_i, 0)) {
                    Some(Piece {
                        color: p,
                        kind: Type::Pawn,
                        ..
                    }) => !(p ^ camp),
                    _ => passed,
                };
                passed &= match engin.get(&look.from(index_i, 1)) {
                    Some(Piece {
                        color: p,
                        kind: Type::Pawn,
                        ..
                    }) => !(p ^ camp),
                    _ => passed,
                };
            }
        }
        if noleft && noright {
            score += ISOLATE_PAWN;
        }

        if number_same_col > 1 {
            score += DOUBLED_PAWNS;
        }

        let index_passed = if camp { SIZE - head.i - 2 } else { head.i - 1 } as usize;
        if passed {
            score += PASSED_PAWN_RANGE[index_passed]
        }

        let side = if camp { -1 } else { 1 };

        // is protecting
        if engin
            .get(&head.from(side, 1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }
        if engin
            .get(&head.from(side, -1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }

        // is protected
        if engin
            .get(&head.from(-side, 1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }
        if engin
            .get(&head.from(-side, -1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }

        // aside
        if engin
            .get(&head.from(0, 1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[1];
        }
        if engin
            .get(&head.from(0, -1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[1];
        }

        return score;
    }

    /**
     * Material and position and pawn structure and mobility
     */
    pub fn evaluate_v4(&self, engin: &Engin, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                let head = Pos::is(i, j);
                if let Some(p) = engin.get(&head) {
                    let y = if p.color { i as usize } else { 7 - i as usize };
                    let x = j as usize;
                    let pv = match p.kind {
                        crate::chess::Type::Bishop => {
                            BISHOP_TABLE[y][x] + engin.mobility(&head) as f32 * MOBILITYS_CELL[0]
                        }
                        crate::chess::Type::Knight => {
                            KNIGHT_TABLE[y][x] + engin.mobility(&head) as f32 * MOBILITYS_CELL[1]
                        }
                        crate::chess::Type::Rook => {
                            ROOK_TABLE[y][x] + engin.mobility(&head) as f32 * MOBILITYS_CELL[2]
                        }
                        crate::chess::Type::Queen => {
                            QUEEN_TABLE[y][x] + engin.mobility(&head) as f32 * MOBILITYS_CELL[3]
                        }
                        crate::chess::Type::King => KING_TABLE[y][x],
                        crate::chess::Type::Pawn => {
                            PAWN_TABLE[y][x] + self.pawn_structure(engin, &head, p.color)
                        }
                    };
                    let value = pv + p.value();

                    sum += if p.color == camp { value } else { -value };
                }
            }
        }
        return sum;
    }

    pub fn evaluate_v5(&self, engin: &Engin, camp: bool) -> f32 {
        let mut opening_bonus = 0.0;
        let mut middlegame_bonus = 0.0;
        let mut endgame_bonus = 0.0;
        let mut sum = 0.0;

        let mut knights = 0;
        let mut bishops = 0;
        let mut rooks = 0;
        let mut queens = 0;

        for i in 0..SIZE {
            for j in 0..SIZE {
                let head = Pos::is(i, j);
                if let Some(p) = engin.get(&head) {
                    let y = if p.color { i } else { 7 - i } as usize;
                    let sign = if !(p.color ^ camp) { 1.0 } else { -1.0 };
                    let flt_b: f32 = match p.kind {
                        Type::Bishop => {
                            bishops += 1;
                            opening_bonus += BISHOP_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += BISHOP_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += BISHOP_TABLE_EG[y as usize][j as usize] * sign;

                            engin.mobility(&head) as f32 * MOBILITYS_CELL[0]
                        }
                        Type::Knight => {
                            knights += 1;
                            opening_bonus += KNIGHT_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += KNIGHT_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += KNIGHT_TABLE_EG[y as usize][j as usize] * sign;

                            engin.mobility(&head) as f32 * MOBILITYS_CELL[1]
                        }
                        Type::Rook => {
                            rooks += 1;
                            opening_bonus += ROOK_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += ROOK_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += ROOK_TABLE_EG[y as usize][j as usize] * sign;

                            engin.mobility(&head) as f32 * MOBILITYS_CELL[2]
                        }
                        Type::Queen => {
                            queens += 1;
                            opening_bonus += QUEEN_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += QUEEN_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += QUEEN_TABLE_EG[y as usize][j as usize] * sign;

                            engin.mobility(&head) as f32 * MOBILITYS_CELL[3]
                        }
                        crate::chess::Type::King => {
                            opening_bonus += KING_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += KING_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += KING_TABLE_EG[y as usize][j as usize] * sign;
                            0.0f32
                        }
                        crate::chess::Type::Pawn => {
                            opening_bonus += PAWN_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += PAWN_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += PAWN_TABLE_EG[y as usize][j as usize] * sign;
                            self.pawn_structure(engin, &head, p.color)
                        }
                    };
                    let value = flt_b + p.value();
                    sum += if p.color == camp { value } else { -value };
                }
            }
        }

        let material_phase = Self::material_phase(knights, bishops, rooks, queens);
        let game = GamePhase::new(material_phase, engin.halfmove);

        if engin.check(!camp) {
            sum += 0.2;
        }

        if engin.check(camp) {
            sum -= 0.2;
        }

        sum + (opening_bonus * game.opening
            + middlegame_bonus * game.middlegame
            + endgame_bonus * game.endgame)
    }

    pub fn material_phase(knights: usize, bishops: usize, rooks: usize, queens: usize) -> f32 {
        let phase = knights + bishops + rooks * 2 + queens * 4;

        (phase as f32 / 24.0).clamp(0.0, 1.0)
    }
}

// attribut a weight to each type of table
pub struct GamePhase {
    pub opening: f32,
    pub middlegame: f32,
    pub endgame: f32,
}

impl GamePhase {
    pub fn new(material_phase: f32, half_ply: u16) -> Self {
        let material = material_phase.clamp(0.0, 1.0);

        let opening_factor = (1.0 - half_ply as f32 / 30.0).clamp(0.0, 1.0);

        let opening = material * opening_factor;
        let middlegame = material - opening;
        let endgame = 1.0 - material;

        Self {
            opening,
            middlegame,
            endgame,
        }
    }
}

const MOBILITYS_CELL: [f32; 4] = [0.01f32, 0.01f32, 0.005f32, 0.002f32];

// ==================== ENDGAME ====================

const KNIGHT_TABLE_EG: [[f32; 8]; 8] = [
    [-0.50, -0.35, -0.25, -0.20, -0.20, -0.25, -0.35, -0.50],
    [-0.35, -0.15, -0.05, 0.00, 0.00, -0.05, -0.15, -0.35],
    [-0.25, -0.05, 0.10, 0.20, 0.20, 0.10, -0.05, -0.25],
    [-0.20, 0.00, 0.20, 0.35, 0.35, 0.20, 0.00, -0.20],
    [-0.20, 0.00, 0.20, 0.35, 0.35, 0.20, 0.00, -0.20],
    [-0.25, -0.05, 0.10, 0.20, 0.20, 0.10, -0.05, -0.25],
    [-0.35, -0.15, -0.05, 0.00, 0.00, -0.05, -0.15, -0.35],
    [-0.50, -0.35, -0.25, -0.20, -0.20, -0.25, -0.35, -0.50],
];

const PAWN_TABLE_EG: [[f32; 8]; 8] = [
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
    [0.90, 0.95, 1.00, 1.00, 1.00, 1.00, 0.95, 0.90],
    [0.50, 0.55, 0.60, 0.65, 0.65, 0.60, 0.55, 0.50],
    [0.25, 0.30, 0.35, 0.40, 0.40, 0.35, 0.30, 0.25],
    [0.10, 0.15, 0.20, 0.25, 0.25, 0.20, 0.15, 0.10],
    [0.05, 0.05, 0.10, 0.15, 0.15, 0.10, 0.05, 0.05],
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
];

const BISHOP_TABLE_EG: [[f32; 8]; 8] = [
    [-0.20, -0.10, -0.10, -0.05, -0.05, -0.10, -0.10, -0.20],
    [-0.10, 0.05, 0.00, 0.05, 0.05, 0.00, 0.05, -0.10],
    [-0.10, 0.00, 0.15, 0.15, 0.15, 0.15, 0.00, -0.10],
    [-0.05, 0.05, 0.15, 0.25, 0.25, 0.15, 0.05, -0.05],
    [-0.05, 0.05, 0.15, 0.25, 0.25, 0.15, 0.05, -0.05],
    [-0.10, 0.00, 0.15, 0.15, 0.15, 0.15, 0.00, -0.10],
    [-0.10, 0.05, 0.00, 0.05, 0.05, 0.00, 0.05, -0.10],
    [-0.20, -0.10, -0.10, -0.05, -0.05, -0.10, -0.10, -0.20],
];

const ROOK_TABLE_EG: [[f32; 8]; 8] = [
    [0.10, 0.10, 0.15, 0.15, 0.15, 0.15, 0.10, 0.10],
    [0.20, 0.25, 0.25, 0.30, 0.30, 0.25, 0.25, 0.20],
    [0.10, 0.10, 0.15, 0.20, 0.20, 0.15, 0.10, 0.10],
    [0.05, 0.10, 0.15, 0.20, 0.20, 0.15, 0.10, 0.05],
    [0.05, 0.10, 0.15, 0.20, 0.20, 0.15, 0.10, 0.05],
    [0.05, 0.05, 0.10, 0.15, 0.15, 0.10, 0.05, 0.05],
    [0.00, 0.05, 0.05, 0.10, 0.10, 0.05, 0.05, 0.00],
    [0.00, 0.00, 0.05, 0.05, 0.05, 0.05, 0.00, 0.00],
];

const QUEEN_TABLE_EG: [[f32; 8]; 8] = [
    [-0.20, -0.10, -0.05, 0.00, 0.00, -0.05, -0.10, -0.20],
    [-0.10, 0.00, 0.05, 0.10, 0.10, 0.05, 0.00, -0.10],
    [-0.05, 0.05, 0.15, 0.20, 0.20, 0.15, 0.05, -0.05],
    [0.00, 0.10, 0.20, 0.30, 0.30, 0.20, 0.10, 0.00],
    [0.00, 0.10, 0.20, 0.30, 0.30, 0.20, 0.10, 0.00],
    [-0.05, 0.05, 0.15, 0.20, 0.20, 0.15, 0.05, -0.05],
    [-0.10, 0.00, 0.05, 0.10, 0.10, 0.05, 0.00, -0.10],
    [-0.20, -0.10, -0.05, 0.00, 0.00, -0.05, -0.10, -0.20],
];

const KING_TABLE_EG: [[f32; 8]; 8] = [
    [-0.50, -0.35, -0.25, -0.20, -0.20, -0.25, -0.35, -0.50],
    [-0.35, -0.10, 0.00, 0.10, 0.10, 0.00, -0.10, -0.35],
    [-0.25, 0.00, 0.20, 0.35, 0.35, 0.20, 0.00, -0.25],
    [-0.20, 0.10, 0.35, 0.50, 0.50, 0.35, 0.10, -0.20],
    [-0.20, 0.10, 0.35, 0.50, 0.50, 0.35, 0.10, -0.20],
    [-0.25, 0.00, 0.20, 0.35, 0.35, 0.20, 0.00, -0.25],
    [-0.35, -0.10, 0.00, 0.10, 0.10, 0.00, -0.10, -0.35],
    [-0.50, -0.35, -0.25, -0.20, -0.20, -0.25, -0.35, -0.50],
];

// MID GAME

const KNIGHT_TABLE_MG: [[f32; 8]; 8] = KNIGHT_TABLE;
const PAWN_TABLE_MG: [[f32; 8]; 8] = PAWN_TABLE;
const BISHOP_TABLE_MG: [[f32; 8]; 8] = BISHOP_TABLE;
const ROOK_TABLE_MG: [[f32; 8]; 8] = ROOK_TABLE;
const QUEEN_TABLE_MG: [[f32; 8]; 8] = QUEEN_TABLE;
const KING_TABLE_MG: [[f32; 8]; 8] = KING_TABLE;

const KNIGHT_TABLE: [[f32; 8]; 8] = [
    [-0.50, -0.40, -0.30, -0.30, -0.30, -0.30, -0.40, -0.50],
    [-0.40, -0.20, 0.00, 0.00, 0.00, 0.00, -0.20, -0.40],
    [-0.30, 0.00, 0.10, 0.15, 0.15, 0.10, 0.00, -0.30],
    [-0.30, 0.05, 0.15, 0.20, 0.20, 0.15, 0.05, -0.30],
    [-0.30, 0.00, 0.15, 0.20, 0.20, 0.15, 0.00, -0.30],
    [-0.30, 0.05, 0.10, 0.15, 0.15, 0.10, 0.05, -0.30],
    [-0.40, -0.20, 0.00, 0.05, 0.05, 0.00, -0.20, -0.40],
    [-0.50, -0.40, -0.30, -0.30, -0.30, -0.30, -0.40, -0.50],
];

// PION
const PAWN_TABLE: [[f32; 8]; 8] = [
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
    [0.50, 0.50, 0.50, 0.50, 0.50, 0.50, 0.50, 0.50],
    [0.10, 0.10, 0.20, 0.30, 0.30, 0.20, 0.10, 0.10],
    [0.05, 0.05, 0.10, 0.25, 0.25, 0.10, 0.05, 0.05],
    [0.00, 0.00, 0.00, 0.20, 0.20, 0.00, 0.00, 0.00],
    [0.05, -0.05, -0.10, 0.00, 0.00, -0.10, -0.05, 0.05],
    [0.05, 0.10, 0.10, -0.20, -0.20, 0.10, 0.10, 0.05],
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
];

// FOU
const BISHOP_TABLE: [[f32; 8]; 8] = [
    [-0.20, -0.10, -0.10, -0.10, -0.10, -0.10, -0.10, -0.20],
    [-0.10, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.10],
    [-0.10, 0.00, 0.05, 0.10, 0.10, 0.05, 0.00, -0.10],
    [-0.10, 0.05, 0.05, 0.10, 0.10, 0.05, 0.05, -0.10],
    [-0.10, 0.00, 0.10, 0.10, 0.10, 0.10, 0.00, -0.10],
    [-0.10, 0.10, 0.10, 0.10, 0.10, 0.10, 0.10, -0.10],
    [-0.10, 0.05, 0.00, 0.00, 0.00, 0.00, 0.05, -0.10],
    [-0.20, -0.10, -0.10, -0.10, -0.10, -0.10, -0.10, -0.20],
];

// TOUR
const ROOK_TABLE: [[f32; 8]; 8] = [
    [0.00, 0.00, 0.00, 0.05, 0.05, 0.00, 0.00, 0.00],
    [0.05, 0.10, 0.10, 0.10, 0.10, 0.10, 0.10, 0.05],
    [-0.05, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.05],
    [-0.05, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.05],
    [-0.05, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.05],
    [-0.05, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.05],
    [-0.05, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.05],
    [0.00, 0.00, 0.00, 0.05, 0.05, 0.00, 0.00, 0.00],
];

// DAME
const QUEEN_TABLE: [[f32; 8]; 8] = [
    [-0.20, -0.10, -0.10, -0.05, -0.05, -0.10, -0.10, -0.20],
    [-0.10, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, -0.10],
    [-0.10, 0.00, 0.05, 0.05, 0.05, 0.05, 0.00, -0.10],
    [-0.05, 0.00, 0.05, 0.05, 0.05, 0.05, 0.00, -0.05],
    [0.00, 0.00, 0.05, 0.05, 0.05, 0.05, 0.00, -0.05],
    [-0.10, 0.05, 0.05, 0.05, 0.05, 0.05, 0.00, -0.10],
    [-0.10, 0.00, 0.05, 0.00, 0.00, 0.00, 0.00, -0.10],
    [-0.20, -0.10, -0.10, -0.05, -0.05, -0.10, -0.10, -0.20],
];

// ROI - MILIEU DE PARTIE
const KING_TABLE: [[f32; 8]; 8] = [
    [-0.30, -0.40, -0.40, -0.50, -0.50, -0.40, -0.40, -0.30],
    [-0.30, -0.40, -0.40, -0.50, -0.50, -0.40, -0.40, -0.30],
    [-0.30, -0.40, -0.40, -0.50, -0.50, -0.40, -0.40, -0.30],
    [-0.30, -0.40, -0.40, -0.50, -0.50, -0.40, -0.40, -0.30],
    [-0.20, -0.30, -0.30, -0.40, -0.40, -0.30, -0.30, -0.20],
    [-0.10, -0.20, -0.20, -0.20, -0.20, -0.20, -0.20, -0.10],
    [0.20, 0.20, 0.00, 0.00, 0.00, 0.00, 0.20, 0.20],
    [0.20, 0.30, 0.10, 0.00, 0.00, 0.10, 0.30, 0.20],
];

// ==================== OPENING ====================

const KNIGHT_TABLE_OP: [[f32; 8]; 8] = [
    [-0.50, -0.40, -0.30, -0.30, -0.30, -0.30, -0.40, -0.50],
    [-0.40, -0.20, 0.00, 0.00, 0.00, 0.00, -0.20, -0.40],
    [-0.30, 0.00, 0.10, 0.15, 0.15, 0.10, 0.00, -0.30],
    [-0.30, 0.05, 0.15, 0.25, 0.25, 0.15, 0.05, -0.30],
    [-0.30, 0.05, 0.15, 0.25, 0.25, 0.15, 0.05, -0.30],
    [-0.25, 0.05, 0.30, 0.15, 0.15, 0.30, 0.05, -0.25],
    [-0.35, -0.10, 0.05, 0.10, 0.10, 0.05, -0.10, -0.35],
    [-0.50, -0.35, -0.25, -0.25, -0.25, -0.25, -0.35, -0.50],
];

const PAWN_TABLE_OP: [[f32; 8]; 8] = [
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
    [0.50, 0.50, 0.50, 0.50, 0.50, 0.50, 0.50, 0.50],
    [0.10, 0.10, 0.15, 0.20, 0.20, 0.15, 0.10, 0.10],
    [0.00, 0.00, 0.10, 0.25, 0.25, 0.10, 0.00, 0.00],
    [0.00, 0.00, 0.15, 0.35, 0.35, 0.10, 0.00, 0.00],
    [0.00, 0.05, 0.10, 0.20, 0.20, -0.05, 0.05, 0.00],
    [0.05, 0.10, 0.00, -0.25, -0.25, 0.10, 0.15, 0.05],
    [0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00, 0.00],
];

const BISHOP_TABLE_OP: [[f32; 8]; 8] = [
    [-0.20, -0.10, -0.10, -0.10, -0.10, -0.10, -0.10, -0.20],
    [-0.10, 0.05, 0.00, 0.00, 0.00, 0.00, 0.05, -0.10],
    [-0.10, 0.00, 0.10, 0.15, 0.15, 0.10, 0.00, -0.10],
    [-0.10, 0.10, 0.15, 0.20, 0.20, 0.15, 0.10, -0.10],
    [-0.05, 0.20, 0.25, 0.20, 0.20, 0.25, 0.20, -0.05],
    [-0.05, 0.10, 0.15, 0.20, 0.20, 0.15, 0.10, -0.05],
    [-0.10, 0.20, 0.10, 0.15, 0.15, 0.10, 0.20, -0.10],
    [-0.20, -0.10, -0.25, -0.10, -0.10, -0.25, -0.10, -0.20],
];

const ROOK_TABLE_OP: [[f32; 8]; 8] = [
    [0.00, 0.00, 0.00, 0.05, 0.05, 0.00, 0.00, 0.00],
    [0.05, 0.10, 0.10, 0.10, 0.10, 0.10, 0.10, 0.05],
    [-0.10, -0.05, -0.05, 0.00, 0.00, -0.05, -0.05, -0.10],
    [-0.10, -0.05, -0.05, 0.00, 0.00, -0.05, -0.05, -0.10],
    [-0.10, -0.05, -0.05, 0.00, 0.00, -0.05, -0.05, -0.10],
    [-0.10, -0.05, -0.05, 0.00, 0.00, -0.05, -0.05, -0.10],
    [-0.05, 0.00, 0.00, 0.05, 0.05, 0.00, 0.00, -0.05],
    [0.00, 0.05, 0.10, 0.15, 0.15, 0.10, 0.05, 0.00],
];

const QUEEN_TABLE_OP: [[f32; 8]; 8] = [
    [-0.30, -0.25, -0.20, -0.20, -0.20, -0.20, -0.25, -0.30],
    [-0.25, -0.20, -0.15, -0.15, -0.15, -0.15, -0.20, -0.25],
    [-0.20, -0.15, -0.10, -0.10, -0.10, -0.10, -0.15, -0.20],
    [-0.15, -0.10, -0.10, -0.05, -0.05, -0.10, -0.10, -0.15],
    [-0.15, -0.10, -0.05, 0.00, 0.00, -0.05, -0.10, -0.15],
    [-0.10, -0.05, 0.00, 0.00, 0.00, 0.00, -0.05, -0.10],
    [-0.10, 0.00, 0.05, 0.05, 0.05, 0.05, 0.00, -0.10],
    [-0.10, -0.05, 0.05, 0.15, 0.05, 0.00, -0.05, -0.10],
];

const KING_TABLE_OP: [[f32; 8]; 8] = [
    [-0.50, -0.60, -0.60, -0.70, -0.70, -0.60, -0.60, -0.50],
    [-0.50, -0.60, -0.60, -0.70, -0.70, -0.60, -0.60, -0.50],
    [-0.40, -0.50, -0.50, -0.60, -0.60, -0.50, -0.50, -0.40],
    [-0.40, -0.50, -0.50, -0.60, -0.60, -0.50, -0.50, -0.40],
    [-0.30, -0.40, -0.40, -0.50, -0.50, -0.40, -0.40, -0.30],
    [-0.20, -0.30, -0.30, -0.40, -0.40, -0.30, -0.30, -0.20],
    [-0.10, 0.00, -0.10, -0.20, -0.20, -0.10, 0.00, -0.10],
    [0.10, 0.20, 0.35, -0.10, 0.00, -0.10, 0.40, 0.15],
];
