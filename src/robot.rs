use std::{
    println,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use rayon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    chess::{Piece, Pos, SIZE, Type},
    engine::*,
    table::{
        Entry,
        Flag::{self, Lower, Upper},
        TranspositionTable,
    },
};

const MATE_SCORE: f32 = 100_000.0;
const MATE_THRESHOLD: f32 = MATE_SCORE - 50_000.0;

#[derive(Clone, Debug)]
pub struct Robot {
    level: u8,
    pub node_visit: u64,
    pub node_quisearch_visit: u64,
    max_depth_quies: u64,
    hit_depth_quies: u64,
    max_depth_reached_q: u64,
    beta_cut: u64,
    alpha_cut: u64,
    tt_read: u64,    // num of consult of tt
    tt_hits: u64,    // num of hash found
    tt_cutoffs: u64, // num of cut with tt
    tt_stores: u64,  // num of store
    pub tt: Arc<TranspositionTable>,
    pub stop: Arc<AtomicBool>,
}

#[derive(Clone, Copy, Deserialize, Serialize, Debug, uniffi::Enum)]
pub enum TypeSearch {
    Minmax,
    AlphaBeta,
    Orderring,
    Quiesearch,
    TranspositionTable,
}

impl Robot {
    pub fn new(evaluation_level: u64, depth_quiesearch: u64, tt_size_pow_2: u64, bucket_size: u64) -> Self {
        Self {
            level: evaluation_level as u8,
            node_visit: 0,
            hit_depth_quies: 0,
            max_depth_reached_q: 0,
            node_quisearch_visit: 0,
            max_depth_quies: depth_quiesearch,
            beta_cut: 0,
            alpha_cut: 0,
            tt_cutoffs: 0,
            tt_hits: 0,
            tt_read: 0,
            tt_stores: 0,
            tt: Arc::new(TranspositionTable::new(tt_size_pow_2 as usize, bucket_size as usize)),
            stop: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn search(
        &mut self,
        depth: u8,
        duration: Duration,
        engine: &mut Engine,
        camp: bool,
        which: TypeSearch,
        iterative: bool,
    ) -> JoinHandle<Option<Move>> {
        if iterative {
            self.iterative_deepening(duration, engine, camp, which)
        } else {
            self.search_(depth, engine, camp, which)
        }
    }

    pub fn search_(
        &mut self,
        depth: u8,
        engine: &mut Engine,
        camp: bool,
        which: TypeSearch,
    ) -> JoinHandle<Option<Move>> {
        self.tt.next_generation();

        let mut search = (*self).clone();
        let mut engine = (*engine).clone();

        // let piece_count = engine.board.iter().filter(|p| p.is_some()).count() as u32;

        // let adapt_depth = self.adaptive_depth(depth.into(), piece_count) as u8;
        // let adapt_quies_depth =
        //     self.adaptive_quies_depth(search.max_depth_quies as u32, piece_count);
        // search.max_depth_quies = adapt_quies_depth as u64;
        let adapt_depth = depth;

        let handle = thread::spawn(move || {
            let start = std::time::Instant::now();
            let m = match which {
                TypeSearch::Minmax => search.minmax(adapt_depth, &mut engine, camp),
                TypeSearch::AlphaBeta => search.alpha_beta(adapt_depth, &mut engine, camp),
                TypeSearch::Orderring => search.orderring(adapt_depth, &mut engine, camp),
                TypeSearch::Quiesearch => search.quiescence(adapt_depth, 0, &mut engine, camp),
                TypeSearch::TranspositionTable => {
                    search.tt_quiescence(adapt_depth, 0, &mut engine, camp)
                }
            };

            search.print_search_stats(adapt_depth, start.elapsed(), which, &m);
            m
        });
        handle
    }

    pub fn iterative_deepening(
        &mut self,
        duration: Duration,
        engine: &mut Engine,
        camp: bool,
        which: TypeSearch,
    ) -> JoinHandle<Option<Move>> {
        self.tt.next_generation();

        let mut search = (*self).clone();
        let mut engine = (*engine).clone();

        search.reset_stats();
        search.stop.store(false, Ordering::SeqCst);
        let stop = Arc::clone(&search.stop);

        let handle = thread::spawn(move || {
            let handle_search = thread::spawn(move || {
                let mut bestmove = None;
                let mut depth = 1;
                let mut start;
                loop {
                    start = std::time::Instant::now();
                    let bm = match which {
                        TypeSearch::Minmax => search.minmax(depth, &mut engine, camp),
                        TypeSearch::AlphaBeta => search.alpha_beta(depth, &mut engine, camp),
                        TypeSearch::Orderring => search.orderring(depth, &mut engine, camp),
                        TypeSearch::Quiesearch => search.quiescence(depth, 0, &mut engine, camp),
                        TypeSearch::TranspositionTable => {
                            search.tt_quiescence(depth, 0, &mut engine, camp)
                        }
                    };
                    if search.stop.load(Ordering::SeqCst) {
                        break;
                    }
                    bestmove = bm;
                    depth += 1;
                }

                println!("Depth reached: {}", depth);
                println!("Depth completed: {}", depth - 1);
                search.print_search_stats(depth - 1, start.elapsed(), which, &bestmove);

                bestmove
            });

            thread::sleep(duration);
            stop.store(true, Ordering::SeqCst);

            match handle_search.join() {
                Ok(bestmove) => bestmove,
                Err(err) => {
                    eprintln!("{:?}", err);
                    None
                }
            }
        });

        handle
    }

    pub fn reset_stats(&mut self) {
        self.node_visit = 0;
        self.node_quisearch_visit = 0;

        self.max_depth_reached_q = 0;
        self.hit_depth_quies = 0;

        self.beta_cut = 0;
        self.alpha_cut = 0;

        self.tt_read = 0;
        self.tt_hits = 0;
        self.tt_cutoffs = 0;
        self.tt_stores = 0;
    }

    pub fn format_compact<T: ToString>(value: T) -> String {
        let raw = value.to_string();

        let Ok(n) = raw.parse::<f64>() else {
            return raw;
        };

        let (divisor, suffix) = match n.abs() {
            x if x >= 1e12 => (1e12, " Bn"),
            x if x >= 1e9 => (1e9, " Md"),
            x if x >= 1e6 => (1e6, " M"),
            _ => return Self::format_number(value),
        };

        let formatted = format!("{:.2}", n / divisor);

        format!(
            "{}{}",
            formatted.trim_end_matches('0').trim_end_matches('.'),
            suffix
        )
    }

    fn format_number<T: ToString>(value: T) -> String {
        let s = value.to_string();
        let (integer, decimal) = s.split_once('.').unwrap_or((&s, ""));

        let mut result = String::new();

        for (i, c) in integer.chars().rev().enumerate() {
            if i > 0 && i % 3 == 0 && c != '-' {
                result.push(' ');
            }

            result.push(c);
        }

        let mut result: String = result.chars().rev().collect();

        if !decimal.is_empty() {
            result.push('.');
            result.push_str(decimal);
        }

        result
    }

    fn print_search_stats(
        &self,
        depth: u8,
        elapsed: std::time::Duration,
        which: TypeSearch,
        bestmove: &Option<Move>,
    ) {
        let total = self.node_visit + self.node_quisearch_visit;
        let seconds = elapsed.as_secs_f64();
        let nps = total as f64 / seconds.max(f64::EPSILON);

        let percent = |a: u64, b: u64| -> f64 { a as f64 / b.max(1) as f64 * 100.0 };

        let fmt = Self::format_compact::<u64>;
        let cut_total = self.alpha_cut + self.beta_cut;

        println!("\n========== SEARCH STATS ==========");
        println!("Algorithm          : {:?}", which);
        println!("Evaluation level   : {}", self.level);
        println!("Best move          : {:?}", bestmove);
        println!("Search time        : {:.3}s", seconds);

        println!("\n--------------- DEPTH ------------");
        println!("Search depth       : {}", depth);
        println!("Quiescence limit   : {}", self.max_depth_quies);
        println!("Quiescence reached : {}", self.max_depth_reached_q);
        println!("Quiescence max hit : {}", fmt(self.hit_depth_quies));

        println!("\n--------------- NODES ------------");
        println!("Total nodes        : {}", fmt(total));
        println!("Search nodes       : {}", fmt(self.node_visit));
        println!("Quiescence nodes   : {}", fmt(self.node_quisearch_visit));
        println!(
            "Quiescence ratio   : {:.2}%",
            percent(self.node_quisearch_visit, total)
        );
        println!("Nodes per second   : {}", fmt(nps as u64));
        println!(
            "Time per node      : {:.3} us",
            seconds * 1_000_000.0 / total.max(1) as f64
        );

        println!("\n------------- ALPHA BETA ---------");
        println!("Alpha cutoffs      : {}", fmt(self.alpha_cut));
        println!("Beta cutoffs       : {}", fmt(self.beta_cut));
        println!("Total cutoffs      : {}", fmt(cut_total));
        println!("Cutoffs / nodes    : {:.2}%", percent(cut_total, total));

        if matches!(which, TypeSearch::TranspositionTable) {
            println!("\n--------- TRANSPOSITION TABLE ----");
            println!("TT pow             : 2^{}", self.tt.tt_pow);
            println!(
                "TT sizes           : {}",
                fmt((2 as u64).pow(self.tt.tt_pow as u32))
            );
            println!(
                "TT entries         : {}",
                Self::format_compact(self.tt.len())
            );

            println!(
                "TT entry size      : {} bytes",
                std::mem::size_of::<Entry>()
            );

            println!(
                "TT memory          : {:.2} MiB",
                self.tt.memory_usage() as f64 / 1048576.0
            );
            println!("TT probes          : {}", fmt(self.tt_read));
            println!("TT hits            : {}", fmt(self.tt_hits));
            println!(
                "TT misses          : {}",
                fmt(self.tt_read.saturating_sub(self.tt_hits))
            );
            println!("TT cutoffs         : {}", fmt(self.tt_cutoffs));
            println!("TT stores attempts : {}", fmt(self.tt_stores));

            println!(
                "TT hit rate        : {:.2}%",
                percent(self.tt_hits, self.tt_read)
            );
            println!(
                "TT cutoff / hits   : {:.2}%",
                percent(self.tt_cutoffs, self.tt_hits)
            );
            println!(
                "TT cutoff / probes : {:.2}%",
                percent(self.tt_cutoffs, self.tt_read)
            );
            println!("TT generation      : {}", self.tt.generation());
        }

        println!("==================================\n");
    }

    pub fn minmax(&mut self, depth: u8, engine: &mut Engine, camp: bool) -> Option<Move> {
        // let mut best = None;
        // let mut reach = -f32::INFINITY;
        // for i in 0..SIZE {
        //     for j in 0..SIZE {
        //         let from = Pos::is(i, j);
        //         match engine.get(&from) {
        //             Some(piece) => {
        //                 if !(piece.color ^ camp) {
        //                     for to_mv in engine.moves(&from, false) {
        //                         let ctx = engine.do_mv(&to_mv);
        //                         let tmp = self.minmax_(depth - 1, engine, !camp, camp);
        //                         if best.is_none() || tmp > reach {
        //                             best = Some(to_mv);
        //                             reach = reach.max(tmp);
        //                         }
        //                         engine.undo_mv(&to_mv, ctx);
        //                     }
        //                 }
        //             }
        //             None => continue,
        //         }
        //     }
        // }
        // return best;

        let moves = engine.legal_moves(camp, false);

        let search = &*self;
        let chess = &*engine;

        let result: Vec<_> = moves
            .into_par_iter()
            .map(|mv| {
                let mut local_engin = (*chess).clone();
                let mut local_search = (*search).clone();
                local_search.reset_stats();
                let ctx = local_engin.do_mv(&mv);

                let value = local_search.minmax_(depth - 1, &mut local_engin, !camp, camp);

                local_engin.undo_mv(&mv, ctx);

                (mv, value, local_search.node_visit)
            })
            .collect();
        if !self.stop.load(Ordering::SeqCst) {
            self.node_visit = result.iter().map(|r| r.2).sum();
        }
        let best = result.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));

        return best.map(|(mv, _, _)| mv);
    }

    fn minmax_(&mut self, depth: u8, engine: &mut Engine, cp: bool, camp: bool) -> f32 {
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engine.checkmate(cp) {
            return reach;
        }

        if engine.draw_possible() {
            return -5.0f32;
        }

        if engine.stalemate(cp) {
            return -9.0f32;
        }

        if depth == 0 {
            return self.evaluate(engine, camp);
        }

        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                match engine.get(&from) {
                    Some(piece) => {
                        if !(piece.color ^ cp) {
                            for to_mv in engine.moves(&from, false) {
                                let ctx = engine.do_mv(&to_mv);

                                let value = self.minmax_(depth - 1, engine, !cp, camp);

                                reach = if cp == camp {
                                    reach.max(value)
                                } else {
                                    reach.min(value)
                                };

                                engine.undo_mv(&to_mv, ctx);
                            }
                        }
                    }
                    None => continue,
                }
            }
        }

        return reach;
    }

    pub fn alpha_beta(&mut self, depth: u8, engine: &mut Engine, camp: bool) -> Option<Move> {
        // let mut best = None;
        // let mut reach = -f32::INFINITY;
        // let alpha = -f32::INFINITY;
        // let beta = f32::INFINITY;
        // for i in 0..SIZE {
        //     for j in 0..SIZE {
        //         let from = Pos::is(i, j);
        //         match engine.get(&from) {
        //             Some(piece) => {
        //                 if !(piece.color ^ camp) {
        //                     for to_mv in engine.moves(&from, false) {
        //                         let ctx = engine.do_mv(&to_mv);
        //                         let tmp =
        //                             self.alpha_beta_(depth - 1, engine, !camp, camp, alpha, beta);
        //                         if best.is_none() || tmp > reach {
        //                             best = Some(to_mv);
        //                             reach = reach.max(tmp);
        //                         }
        //                         engine.undo_mv(&to_mv, ctx);
        //                     }
        //                 }
        //             }
        //             None => continue,
        //         }
        //     }
        // }
        // return best;

        let alpha = -f32::INFINITY;
        let beta = f32::INFINITY;
        let moves = engine.legal_moves(camp, false);

        let search = &*self;
        let chess = &*engine;

        let result: Vec<_> = moves
            .into_par_iter()
            .map(|mv| {
                let mut local_engin = (*chess).clone();
                let mut local_search = (*search).clone();
                local_search.reset_stats();
                let ctx = local_engin.do_mv(&mv);

                let value =
                    local_search.alpha_beta_(depth - 1, &mut local_engin, !camp, camp, alpha, beta);

                local_engin.undo_mv(&mv, ctx);

                (
                    mv,
                    value,
                    local_search.node_visit,
                    local_search.beta_cut,
                    local_search.alpha_cut,
                )
            })
            .collect();

        if !self.stop.load(Ordering::SeqCst) {
            self.node_visit = result.iter().map(|r| r.2).sum();
            self.beta_cut = result.iter().map(|r| r.3).sum();
            self.alpha_cut = result.iter().map(|r| r.4).sum();
        }
        let best = result.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));

        return best.map(|(mv, _, _, _, _)| mv);
    }

    fn alpha_beta_(
        &mut self,
        depth: u8,
        engine: &mut Engine,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engine.checkmate(cp) {
            return reach;
        }
        if engine.draw_possible() {
            return -5.0f32;
        }

        if engine.stalemate(cp) {
            return -9.0f32;
        }

        if depth == 0 {
            return self.evaluate(engine, camp);
        }

        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                match engine.get(&from) {
                    Some(piece) => {
                        if !(piece.color ^ cp) {
                            for to_mv in engine.moves(&from, false) {
                                let ctx = engine.do_mv(&to_mv);

                                let value =
                                    self.alpha_beta_(depth - 1, engine, !cp, camp, alpha, beta);

                                if cp != camp {
                                    // min node
                                    beta = beta.min(value);
                                    if alpha >= beta {
                                        engine.undo_mv(&to_mv, ctx);
                                        self.alpha_cut += 1;
                                        return beta;
                                    }
                                } else {
                                    // max node
                                    alpha = alpha.max(value);
                                    if alpha >= beta {
                                        engine.undo_mv(&to_mv, ctx);
                                        self.beta_cut += 1;
                                        return alpha;
                                    }
                                }

                                reach = if cp == camp {
                                    reach.max(value)
                                } else {
                                    reach.min(value)
                                };

                                engine.undo_mv(&to_mv, ctx);
                            }
                        }
                    }
                    None => continue,
                }
            }
        }

        return reach;
    }

    pub fn orderring(&mut self, depth: u8, engine: &mut Engine, camp: bool) -> Option<Move> {
        let alpha = -f32::INFINITY;
        let beta = f32::INFINITY;
        let mut moves = engine.legal_moves(camp, false);

        self.ordering_moves(&mut moves, engine);

        let search = &*self;
        let chess = &*engine;

        let result: Vec<_> = moves
            .into_par_iter()
            .map(|mv| {
                let mut local_engin = (*chess).clone();
                let mut local_search = (*search).clone();
                local_search.reset_stats();

                let ctx = local_engin.do_mv(&mv);

                let value =
                    local_search.orderring_(depth - 1, &mut local_engin, !camp, camp, alpha, beta);

                local_engin.undo_mv(&mv, ctx);

                (
                    mv,
                    value,
                    local_search.node_visit,
                    local_search.beta_cut,
                    local_search.alpha_cut,
                )
            })
            .collect();

        if !self.stop.load(Ordering::SeqCst) {
            self.node_visit = result.iter().map(|r| r.2).sum();
            self.beta_cut = result.iter().map(|r| r.3).sum();
            self.alpha_cut = result.iter().map(|r| r.4).sum();
        }
        let best = result.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));

        return best.map(|(mv, _, _, _, _)| mv);
    }

    fn orderring_(
        &mut self,
        depth: u8,
        engine: &mut Engine,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engine.checkmate(cp) {
            return reach;
        }
        if engine.draw_possible() {
            return -5.0f32;
        }

        if engine.stalemate(cp) {
            return -9.0f32;
        }

        if depth == 0 {
            return self.evaluate(engine, camp);
        }

        let mut mvs = Vec::new();
        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);
                if let Some(piece) = engine.get(&from) {
                    if !(piece.color ^ cp) {
                        mvs.extend(engine.moves(&from, false));
                    }
                }
            }
        }

        // sort all the move insted of each vector of piece
        self.ordering_moves(&mut mvs, engine);

        for to_mv in mvs {
            let ctx = engine.do_mv(&to_mv);

            let value = self.orderring_(depth - 1, engine, !cp, camp, alpha, beta);

            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engine.undo_mv(&to_mv, ctx);
                    self.alpha_cut += 1;
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engine.undo_mv(&to_mv, ctx);
                    self.beta_cut += 1;
                    return alpha;
                }
            }

            reach = if cp == camp {
                reach.max(value)
            } else {
                reach.min(value)
            };

            engine.undo_mv(&to_mv, ctx);
        }
        return reach;
    }

    fn ordering_moves(&self, mvs: &mut Vec<Move>, engine: &Engine) {
        mvs.sort_by(|a, b| {
            self.predict_move(b, engine)
                .total_cmp(&self.predict_move(a, engine))
        });
    }

    fn predict_move(&self, mv: &Move, engine: &Engine) -> f32 {
        let mut value = 0.0f32;
        const FACTOR_EAT: f32 = 10.0f32;
        // capture

        if let Some(moved) = engine.get(&mv.from) {
            if let Some(eat) = engine.get(&mv.to) {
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
        engine: &mut Engine,
        camp: bool,
    ) -> Option<Move> {
        self.node_visit += 1;
        let alpha = -f32::INFINITY;
        let beta = f32::INFINITY;
        let mut moves = engine.legal_moves(camp, false);

        self.ordering_moves(&mut moves, engine);

        let search = &*self;
        let chess = &*engine;

        let result: Vec<_> = moves
            .into_par_iter()
            .map(|mv| {
                let mut local_engin = (*chess).clone();
                let mut local_search = (*search).clone();
                local_search.reset_stats();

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
                    local_search.beta_cut,
                    local_search.alpha_cut,
                )
            })
            .collect();

        if !self.stop.load(Ordering::SeqCst) {
            self.node_visit = result.iter().map(|r| r.2).sum();
            self.node_quisearch_visit = result.iter().map(|r| r.3).sum();
            self.max_depth_reached_q = result.iter().map(|r| r.4).max().unwrap_or(0);
            self.hit_depth_quies = result.iter().map(|r| r.5).sum();
            self.beta_cut = result.iter().map(|r| r.6).sum();
            self.alpha_cut = result.iter().map(|r| r.7).sum();
        }

        let best = result.into_iter().max_by(|a, b| a.1.total_cmp(&b.1));

        best.map(|(mv, _, _, _, _, _, _, _)| mv)
    }

    fn quiescence_(
        &mut self,
        depth: u8,
        ply: usize,
        engine: &mut Engine,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        self.node_visit += 1;
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engine.checkmate(cp) {
            return if cp == camp {
                -MATE_SCORE + ply as f32
            } else {
                MATE_SCORE - ply as f32
            };
        }

        if engine.draw_possible() {
            return 0.0f32;
        }

        if engine.stalemate(cp) {
            return 0.0f32;
        }

        if depth == 0 {
            return self.quiesearch(self.max_depth_quies, ply, engine, cp, camp, alpha, beta);
        }

        let mut mvs = engine.legal_moves(cp, false);

        // sort all the move insted of each vector of piece
        self.ordering_moves(&mut mvs, engine);

        for to_mv in mvs {
            let ctx = engine.do_mv(&to_mv);

            let value = self.quiescence_(depth - 1, ply + 1, engine, !cp, camp, alpha, beta);

            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engine.undo_mv(&to_mv, ctx);
                    self.alpha_cut += 1;
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engine.undo_mv(&to_mv, ctx);
                    self.beta_cut += 1;
                    return alpha;
                }
            }

            reach = if cp == camp {
                reach.max(value)
            } else {
                reach.min(value)
            };

            engine.undo_mv(&to_mv, ctx);
        }
        return reach;
    }

    fn quiesearch(
        &mut self,
        max_depth: u64,
        ply: usize,
        engine: &mut Engine,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        // calcule depth reached
        self.node_quisearch_visit += 1;
        self.max_depth_reached_q = self
            .max_depth_reached_q
            .max(self.max_depth_quies - max_depth);

        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        let check = engine.check(cp);
        let mut mvs = engine.legal_moves(cp, false);

        if engine.draw_possible() {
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

        self.ordering_moves(&mut mvs, engine);

        if max_depth == 0 {
            self.hit_depth_quies += 1;
            return self.evaluate(engine, camp);
        }

        if !check {
            reach = self.evaluate(engine, camp);

            if cp == camp {
                alpha = alpha.max(reach);
            } else {
                beta = beta.min(reach);
            }

            if alpha >= beta {
                if cp == camp {
                    self.beta_cut += 1;
                } else {
                    self.alpha_cut += 1;
                }
                return reach;
            }
        }

        if !check {
            mvs.retain(|mv| {
                let en_passant = engine.pass == Some(mv.to)
                    && mv.from.j != mv.to.j
                    && engine.get(&mv.from).is_some_and(|p| p.kind == Type::Pawn);

                engine.get(&mv.to).is_some() || mv.prom.is_some() || en_passant
            });
        }

        self.ordering_moves(&mut mvs, engine);

        for mv in mvs {
            // call quieasch
            let ctx = engine.do_mv(&mv);

            let value = self.quiesearch(max_depth - 1, ply + 1, engine, !cp, camp, alpha, beta);
            //let value = self.alpha_beta_order_(depth - 1, engine, !cp, camp, alpha, beta);
            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engine.undo_mv(&mv, ctx);
                    self.alpha_cut += 1;
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engine.undo_mv(&mv, ctx);
                    self.beta_cut += 1;
                    return alpha;
                }
            }

            reach = if cp == camp {
                reach.max(value)
            } else {
                reach.min(value)
            };
            engine.undo_mv(&mv, ctx);
        }

        reach
    }

    pub fn tt_quiescence(
        &mut self,
        depth: u8,
        ply: usize,
        engine: &mut Engine,
        camp: bool,
    ) -> Option<Move> {
        self.node_visit += 1;
        let alpha_ = -f32::INFINITY;
        let beta = f32::INFINITY;

        let mut moves = engine.legal_moves(camp, false);

        self.ordering_moves(&mut moves, engine);

        let search = &*self;
        let chess = &*engine;

        let shared_alpha = AtomicU32::new(alpha_.to_bits());

        let result: Vec<_> = moves
            .into_par_iter()
            .map(|mv| {
                let mut local_engin = (*chess).clone();
                let mut local_search = (*search).clone();
                local_search.reset_stats();

                let alpha = f32::from_bits(shared_alpha.load(Ordering::Relaxed));

                let ctx = local_engin.do_mv(&mv);

                let value = local_search.tt_quiescence_(
                    depth - 1,
                    ply + 1,
                    &mut local_engin,
                    !camp,
                    camp,
                    alpha,
                    beta,
                    Some(&shared_alpha),
                );

                local_engin.undo_mv(&mv, ctx);

                // #[cfg(target_os = "windows")]
                let improved_alpha = if !local_search.stop.load(Ordering::SeqCst) {
                    shared_alpha
                        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |bits| {
                            let current = f32::from_bits(bits);

                            if value > current {
                                Some(value.to_bits())
                            } else {
                                None
                            }
                        })
                        .is_ok()
                } else {
                    false
                };

                // #[cfg(not(target_os = "windows"))]
                // improved_alpha = if !local_search.stop.load(Ordering::SeqCst) {
                //     shared_alpha
                //         .try_update(Ordering::Relaxed, Ordering::Relaxed, |bits| {
                //             let current = f32::from_bits(bits);

                //             if value > current {
                //                 Some(value.to_bits())
                //             } else {
                //                 None
                //             }
                //         })
                //         .is_ok();
                // } else {
                //     false
                // };

                (
                    mv,
                    value,
                    local_search.node_visit,
                    local_search.node_quisearch_visit,
                    local_search.max_depth_reached_q,
                    local_search.hit_depth_quies,
                    local_search.beta_cut,
                    local_search.alpha_cut,
                    local_search.tt_read,
                    local_search.tt_hits,
                    local_search.tt_cutoffs,
                    local_search.tt_stores,
                    improved_alpha,
                )
            })
            .collect();

        if self.stop.load(Ordering::SeqCst) {
            return None;
        }

        self.node_visit = result.iter().map(|r| r.2).sum::<u64>();
        self.node_quisearch_visit = result.iter().map(|r| r.3).sum();
        self.max_depth_reached_q = result.iter().map(|r| r.4).max().unwrap_or(0);
        self.hit_depth_quies = result.iter().map(|r| r.5).sum();
        self.beta_cut = result.iter().map(|r| r.6).sum();
        self.alpha_cut = result.iter().map(|r| r.7).sum();
        self.tt_read = result.iter().map(|r| r.8).sum();
        self.tt_hits = result.iter().map(|r| r.9).sum();
        self.tt_cutoffs = result.iter().map(|r| r.10).sum();
        self.tt_stores = result.iter().map(|r| r.11).sum();

        let fallback = result.first().map(|r| r.0.clone());

        result
            .into_iter()
            .filter(|r| r.12)
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|r| r.0)
            .or(fallback)
    }

    fn tt_quiescence_(
        &mut self,
        depth: u8,
        ply: usize,
        engine: &mut Engine,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
        shared_alpha: Option<&AtomicU32>,
    ) -> f32 {
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        self.node_visit += 1;
        if cp != camp {
            if let Some(shared) = shared_alpha {
                alpha = alpha.max(f32::from_bits(shared.load(Ordering::Relaxed)));
            }
        }
        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        if engine.checkmate(cp) {
            return if cp == camp {
                -MATE_SCORE + ply as f32
            } else {
                MATE_SCORE - ply as f32
            };
        }

        if engine.draw_possible() {
            return 0.0f32;
        }

        if engine.stalemate(cp) {
            return 0.0f32;
        }

        self.tt_read += 1;
        let entry_ = self.tt.get(engine.tt_hash(), false);

        if let Some(entry) = entry_ {
            self.tt_hits += 1;

            if entry.depth >= depth {
                let score = Self::score_from_tt(entry.score, ply);

                match entry.flag {
                    Flag::Exact => {
                        self.tt_cutoffs += 1;
                        return score;
                    }
                    Flag::Lower if score >= beta => {
                        self.tt_cutoffs += 1;
                        return score;
                    }
                    Flag::Upper if score <= alpha => {
                        self.tt_cutoffs += 1;
                        return score;
                    }
                    _ => {}
                }
            }
        }

        if depth == 0 {
            return self.tt_quiesearch(self.max_depth_quies, ply, engine, cp, camp, alpha, beta);
        }

        let mut mvs = engine.legal_moves(cp, false);

        // sort all the move insted of each vector of piece
        self.ordering_moves_tt(&mut mvs, engine, entry_.and_then(|e| e.bestmove));

        let mut bestmove = None;
        let alpha_orig = alpha;
        let beta_orig = beta;
        for to_mv in mvs {
            let ctx = engine.do_mv(&to_mv);

            let value =
                self.tt_quiescence_(depth - 1, ply + 1, engine, !cp, camp, alpha, beta, None);
            if self.stop.load(Ordering::SeqCst) {
                engine.undo_mv(&to_mv, ctx);
                return -1.0;
            }

            if cp != camp {
                // min node
                beta = beta.min(value);

                if let Some(shared) = shared_alpha {
                    alpha = alpha.max(f32::from_bits(shared.load(Ordering::Relaxed)));
                }

                if alpha >= beta {
                    engine.undo_mv(&to_mv, ctx);
                    self.tt_stores += 1;
                    self.alpha_cut += 1;
                    self.tt.put(Entry::new(
                        engine.tt_hash(),
                        depth,
                        Self::score_to_tt(beta, ply),
                        Some(to_mv),
                        false,
                        Upper,
                    ));
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engine.undo_mv(&to_mv, ctx);
                    self.tt_stores += 1;
                    self.beta_cut += 1;
                    self.tt.put(Entry::new(
                        engine.tt_hash(),
                        depth,
                        Self::score_to_tt(alpha, ply),
                        Some(to_mv),
                        false,
                        Lower,
                    ));
                    return alpha;
                }
            }

            if (cp == camp && value > reach) || (cp != camp && value < reach) {
                reach = value;
                bestmove = Some(to_mv);
            }

            engine.undo_mv(&to_mv, ctx);
        }

        let flag = if reach <= alpha_orig {
            Flag::Upper
        } else if reach >= beta_orig {
            Flag::Lower
        } else {
            Flag::Exact
        };

        self.tt_stores += 1;
        self.tt.put(Entry::new(
            engine.tt_hash(),
            depth,
            Self::score_to_tt(reach, ply),
            bestmove,
            false,
            flag,
        ));

        return reach;
    }

    fn tt_quiesearch(
        &mut self,
        depth: u64,
        ply: usize,
        engine: &mut Engine,
        cp: bool,
        camp: bool,
        mut alpha: f32,
        mut beta: f32,
    ) -> f32 {
        // calcule depth reached
        if self.stop.load(Ordering::SeqCst) {
            return -1.0;
        }
        self.node_quisearch_visit += 1;
        self.max_depth_reached_q = self.max_depth_reached_q.max(self.max_depth_quies - depth);

        let mut reach = if cp == camp {
            -f32::INFINITY
        } else {
            f32::INFINITY
        };

        let check = engine.check(cp);
        let mut mvs = engine.legal_moves(cp, false);

        if engine.draw_possible() {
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

        if depth == 0 {
            self.hit_depth_quies += 1;
            return self.evaluate(engine, camp);
        }

        let alpha_orig = alpha;
        let beta_orig = beta;

        if !check {
            reach = self.evaluate(engine, camp);

            if cp == camp {
                alpha = alpha.max(reach);
            } else {
                beta = beta.min(reach);
            }

            // if alpha >= beta {
            //     let flag = if cp == camp {
            //         self.beta_cut += 1;
            //         Lower
            //     } else {
            //         self.alpha_cut += 1;
            //         Upper
            //     };
            //     self.tt_stores += 1;

            //     self.tt.put(Entry::new(
            //         engine.current_hash,
            //         depth as u8,
            //         Self::score_to_tt(reach, ply),
            //         None,
            //         true,
            //         flag,
            //     ));
            //     return reach;
            // }
            if alpha >= beta {
                if cp == camp {
                    self.beta_cut += 1;
                } else {
                    self.alpha_cut += 1;
                }

                return reach;
            }
        }

        let qply = self.max_depth_quies - depth;
        let allow_checks = qply < 3;

        if !check {
            mvs.retain(|mv| {
                let en_passant = engine.pass == Some(mv.to)
                    && mv.from.j != mv.to.j
                    && engine.get(&mv.from).is_some_and(|p| p.kind == Type::Pawn);

                if engine.get(&mv.to).is_some() || mv.prom.is_some() || en_passant {
                    return true;
                }

                if allow_checks {
                    let ctx = engine.do_mv(mv);

                    let gives_check = engine.check(!cp);

                    engine.undo_mv(mv, ctx);

                    return gives_check;
                }

                false
            });
        }

        if mvs.is_empty() {
            return reach;
        }

        self.tt_read += 1;
        let entry_ = self.tt.get(engine.tt_hash(), true);

        if let Some(entry) = entry_ {
            self.tt_hits += 1;

            if entry.depth as u64 >= depth {
                let score = Self::score_from_tt(entry.score, ply);

                match entry.flag {
                    Flag::Exact => {
                        self.tt_cutoffs += 1;
                        return score;
                    }
                    Flag::Lower if score >= beta => {
                        self.tt_cutoffs += 1;
                        return score;
                    }
                    Flag::Upper if score <= alpha => {
                        self.tt_cutoffs += 1;
                        return score;
                    }
                    _ => {}
                }
            }
        }

        // sort all the move insted of each vector of piece
        self.ordering_moves_tt(&mut mvs, engine, entry_.and_then(|e| e.bestmove));

        let mut bestmove = None;

        for mv in mvs {
            // call quieasch
            let ctx = engine.do_mv(&mv);

            let value = self.tt_quiesearch(depth - 1, ply + 1, engine, !cp, camp, alpha, beta);
            if self.stop.load(Ordering::SeqCst) {
                engine.undo_mv(&mv, ctx);
                return -1.0;
            }
            //let value = self.alpha_beta_order_(depth - 1, engine, !cp, camp, alpha, beta);
            if cp != camp {
                // min node
                beta = beta.min(value);
                if alpha >= beta {
                    engine.undo_mv(&mv, ctx);
                    self.tt_stores += 1;
                    self.alpha_cut += 1;
                    self.tt.put(Entry::new(
                        engine.tt_hash(),
                        depth as u8,
                        Self::score_to_tt(beta, ply),
                        Some(mv),
                        true,
                        Upper,
                    ));
                    return beta;
                }
            } else {
                // max node
                alpha = alpha.max(value);
                if alpha >= beta {
                    engine.undo_mv(&mv, ctx);
                    self.tt_stores += 1;
                    self.beta_cut += 1;
                    self.tt.put(Entry::new(
                        engine.tt_hash(),
                        depth as u8,
                        Self::score_to_tt(alpha, ply),
                        Some(mv),
                        true,
                        Lower,
                    ));
                    return alpha;
                }
            }

            if (cp == camp && value > reach) || (cp != camp && value < reach) {
                reach = value;
                bestmove = Some(mv);
            }

            engine.undo_mv(&mv, ctx);
        }

        let flag = if reach <= alpha_orig {
            Flag::Upper
        } else if reach >= beta_orig {
            Flag::Lower
        } else {
            Flag::Exact
        };

        self.tt_stores += 1;
        self.tt.put(Entry::new(
            engine.tt_hash(),
            depth as u8,
            Self::score_to_tt(reach, ply),
            bestmove,
            true,
            flag,
        ));

        reach
    }

    fn ordering_moves_tt(&mut self, mvs: &mut Vec<Move>, engine: &Engine, bestmove: Option<Move>) {
        mvs.sort_by(|a, b| {
            self.predict_move(b, engine)
                .total_cmp(&self.predict_move(a, engine))
        });
        if let Some(best) = bestmove {
            if let Some(index) = mvs.iter().position(|mv| *mv == best) {
                mvs[..=index].rotate_right(1); // place first in vec
            }
        }
    }

    fn score_to_tt(score: f32, ply: usize) -> f32 {
        if score >= MATE_THRESHOLD {
            score + ply as f32
        } else if score <= -MATE_THRESHOLD {
            score - ply as f32
        } else {
            score
        }
    }

    fn score_from_tt(score: f32, ply: usize) -> f32 {
        if score >= MATE_THRESHOLD {
            score - ply as f32
        } else if score <= -MATE_THRESHOLD {
            score + ply as f32
        } else {
            score
        }
    }

    pub fn evaluate(&self, engine: &Engine, camp: bool) -> f32 {
        return match self.level {
            1 => self.evaluate_v1(engine, camp),
            2 => self.evaluate_v2(engine, camp),
            3 => self.evaluate_v3(engine, camp),
            4 => self.evaluate_v4(engine, camp),
            5 => self.evaluate_v5(engine, camp),
            _ => self.evaluate_v6(engine, camp),
        };
    }

    /**
     * Just material
     */
    pub fn evaluate_v1(&self, engine: &Engine, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                if let Some(p) = engine.get(&Pos::is(i, j)) {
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
    pub fn evaluate_v2(&self, engine: &Engine, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                if let Some(p) = engine.get(&Pos::is(i, j)) {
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
    pub fn evaluate_v3(&self, engine: &Engine, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                let head = Pos::is(i, j);
                if let Some(p) = engine.get(&head) {
                    let y = if p.color { i as usize } else { 7 - i as usize };
                    let x = j as usize;
                    let pv = match p.kind {
                        crate::chess::Type::Rook => ROOK_TABLE[y][x],
                        crate::chess::Type::Knight => KNIGHT_TABLE[y][x],
                        crate::chess::Type::Bishop => BISHOP_TABLE[y][x],
                        crate::chess::Type::King => KING_TABLE[y][x],
                        crate::chess::Type::Queen => QUEEN_TABLE[y][x],
                        crate::chess::Type::Pawn => {
                            PAWN_TABLE[y][x] + self.pawn_structure(engine, &head, p.color)
                        }
                    };
                    let value = pv + p.value();

                    sum += if p.color == camp { value } else { -value };
                }
            }
        }
        return sum;
    }

    fn pawn_structure(&self, engine: &Engine, head: &Pos, camp: bool) -> f32 {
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
            noleft &= match engine.get(&look.from(i, -1)) {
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
            noright &= match engine.get(&look.from(i, 1)) {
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
            match engine.get(&look.from(i, 0)) {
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
                passed &= match engine.get(&look.from(index_i, -1)) {
                    Some(Piece {
                        color: p,
                        kind: Type::Pawn,
                        ..
                    }) => !(p ^ camp),
                    _ => passed,
                };
                passed &= match engine.get(&look.from(index_i, 0)) {
                    Some(Piece {
                        color: p,
                        kind: Type::Pawn,
                        ..
                    }) => !(p ^ camp),
                    _ => passed,
                };
                passed &= match engine.get(&look.from(index_i, 1)) {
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
        if engine
            .get(&head.from(side, 1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }
        if engine
            .get(&head.from(side, -1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }

        // is protected
        if engine
            .get(&head.from(-side, 1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }
        if engine
            .get(&head.from(-side, -1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[0];
        }

        // aside
        if engine
            .get(&head.from(0, 1))
            .is_some_and(|p| !(p.color ^ camp) && p.kind == Type::Pawn)
        {
            score += CONNECTED_PAWNS[1];
        }
        if engine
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
    pub fn evaluate_v4(&self, engine: &Engine, camp: bool) -> f32 {
        let mut sum = 0.0f32;
        for i in 0..SIZE {
            for j in 0..SIZE {
                let head = Pos::is(i, j);
                if let Some(p) = engine.get(&head) {
                    let y = if p.color { i as usize } else { 7 - i as usize };
                    let x = j as usize;
                    let pv = match p.kind {
                        crate::chess::Type::Bishop => {
                            BISHOP_TABLE[y][x] + engine.mobility(&head) as f32 * MOBILITYS_CELL[0]
                        }
                        crate::chess::Type::Knight => {
                            KNIGHT_TABLE[y][x] + engine.mobility(&head) as f32 * MOBILITYS_CELL[1]
                        }
                        crate::chess::Type::Rook => {
                            ROOK_TABLE[y][x] + engine.mobility(&head) as f32 * MOBILITYS_CELL[2]
                        }
                        crate::chess::Type::Queen => {
                            QUEEN_TABLE[y][x] + engine.mobility(&head) as f32 * MOBILITYS_CELL[3]
                        }
                        crate::chess::Type::King => KING_TABLE[y][x],
                        crate::chess::Type::Pawn => {
                            PAWN_TABLE[y][x] + self.pawn_structure(engine, &head, p.color)
                        }
                    };
                    let value = pv + p.value();

                    sum += if p.color == camp { value } else { -value };
                }
            }
        }
        return sum;
    }

    pub fn evaluate_v5(&self, engine: &Engine, camp: bool) -> f32 {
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
                if let Some(p) = engine.get(&head) {
                    let y = if p.color { i } else { 7 - i } as usize;
                    let sign = if !(p.color ^ camp) { 1.0 } else { -1.0 };
                    let flt_b: f32 = match p.kind {
                        Type::Bishop => {
                            bishops += 1;
                            opening_bonus += BISHOP_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += BISHOP_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += BISHOP_TABLE_EG[y as usize][j as usize] * sign;

                            engine.mobility(&head) as f32 * MOBILITYS_CELL[0]
                        }
                        Type::Knight => {
                            knights += 1;
                            opening_bonus += KNIGHT_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += KNIGHT_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += KNIGHT_TABLE_EG[y as usize][j as usize] * sign;

                            engine.mobility(&head) as f32 * MOBILITYS_CELL[1]
                        }
                        Type::Rook => {
                            rooks += 1;
                            opening_bonus += ROOK_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += ROOK_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += ROOK_TABLE_EG[y as usize][j as usize] * sign;

                            engine.mobility(&head) as f32 * MOBILITYS_CELL[2]
                        }
                        Type::Queen => {
                            queens += 1;
                            opening_bonus += QUEEN_TABLE_OP[y as usize][j as usize] * sign;
                            middlegame_bonus += QUEEN_TABLE_MG[y as usize][j as usize] * sign;
                            endgame_bonus += QUEEN_TABLE_EG[y as usize][j as usize] * sign;

                            engine.mobility(&head) as f32 * MOBILITYS_CELL[3]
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
                            self.pawn_structure(engine, &head, p.color)
                        }
                    };
                    let value = flt_b + p.value();
                    sum += if p.color == camp { value } else { -value };
                }
            }
        }

        let material_phase = Self::material_phase(knights, bishops, rooks, queens);
        let game = GamePhase::new(material_phase, engine.halfmove);

        if engine.check(!camp) {
            sum += 0.05;
        }

        if engine.check(camp) {
            sum -= 0.05;
        }

        sum + (opening_bonus * game.opening
            + middlegame_bonus * game.middlegame
            + endgame_bonus * game.endgame)
    }

    pub fn material_phase(knights: usize, bishops: usize, rooks: usize, queens: usize) -> f32 {
        let phase = knights + bishops + rooks * 2 + queens * 4;

        (phase as f32 / 24.0).clamp(0.0, 1.0)
    }

    pub fn evaluate_v6(&self, engine: &Engine, camp: bool) -> f32 {
        self.evaluate_v5(engine, camp) + self.king_safety(engine, camp)
            - self.king_safety(engine, !camp)
    }

    fn king_safety(&self, engine: &Engine, camp: bool) -> f32 {
        let shield = self.pawn_shield(engine, camp);
        let files = self.king_open_files(engine, camp);
        let danger = self.king_attack_danger(engine, camp);

        let phase = self.enemy_material_phase(engine, camp);

        (shield + files + danger) * phase
    }

    fn pawn_shield(&self, engine: &Engine, camp: bool) -> f32 {
        let mut sum = 0.0;
        let pos_king = if camp {
            engine.white.king
        } else {
            engine.black.king
        };
        for i in 0..2 {
            for j in -1..=1 {
                let look = pos_king.from(if camp { -i } else { i }, j);
                if look.i > SIZE - 1 || look.i < 0 || look.j > SIZE - 1 || look.j < 0 {
                    continue;
                }
                if let Some(p) = engine.get(&look) {
                    if p.color == camp {
                        match p.kind {
                            Type::Pawn => sum += 0.15 / (i + 1) as f32,
                            _ => (),
                        }
                    }
                } else {
                    sum -= 0.15;
                }
            }
        }
        sum
    }

    fn king_open_files(&self, engine: &Engine, camp: bool) -> f32 {
        const OPEN_KING_FILE: f32 = -0.20;
        const OPEN_ADJ_FILE: f32 = -0.15;

        const SEMI_OPEN_KING_FILE: f32 = -0.10;
        const SEMI_OPEN_ADJ_FILE: f32 = -0.05;

        let mut sum = 0.0;

        let pos_king = if camp {
            engine.white.king
        } else {
            engine.black.king
        };

        for j in -1..=1 {
            let col = pos_king.j + j;

            if col < 0 || col >= SIZE {
                continue;
            }

            let mut ally_pawn = false;
            let mut enemy_pawn = false;

            for i in 0..SIZE {
                let look = Pos::is(i, col);

                if let Some(p) = engine.get(&look) {
                    if p.kind == Type::Pawn {
                        if p.color == camp {
                            ally_pawn = true;
                            break;
                        } else {
                            enemy_pawn = true;
                        }
                    }
                }
            }

            if ally_pawn {
                continue;
            }

            if enemy_pawn {
                // Semi-open file
                sum += if j == 0 {
                    SEMI_OPEN_KING_FILE
                } else {
                    SEMI_OPEN_ADJ_FILE
                };
            } else {
                // Open file
                sum += if j == 0 {
                    OPEN_KING_FILE
                } else {
                    OPEN_ADJ_FILE
                };
            }
        }

        sum
    }

    fn king_attack_danger(&self, engine: &Engine, camp: bool) -> f32 {
        const ATTACKER_WEIGHT: [f32; 6] = [0.0, 0.5, 1.0, 1.5, 2.0, 2.5];

        const ATTACK_UNIT_VALUE: f32 = 0.02;

        let mut attack_units = 0;
        let mut all_attackers = 0u64;
        let pos_king = if camp {
            engine.white.king
        } else {
            engine.black.king
        };
        for i in 0..=2 {
            for j in -1..=1 {
                if i == 0 && j == 0 {
                    continue;
                }
                let look = pos_king.from(if camp { -i } else { i }, j);
                if look.i >= SIZE || look.i < 0 || look.j >= SIZE || look.j < 0 {
                    continue;
                }
                let mut attackers = engine.get_attackers(&look, !camp);

                while attackers != 0 {
                    // Retrieve the first attacker
                    let index = attackers.trailing_zeros();

                    // Remove its bit
                    attackers &= attackers - 1;

                    let pos = Pos::is((index / 8) as _, (index % 8) as _);

                    if let Some(p) = engine.get(&pos) {
                        let weight = match p.kind {
                            Type::Pawn => 1,
                            Type::Knight => 2,
                            Type::Bishop => 2,
                            Type::Rook => 3,
                            Type::Queen => 5,
                            Type::King => 0,
                        };

                        if weight > 0 {
                            attack_units += weight;

                            // Register distinct attackers
                            all_attackers |= 1u64 << index;
                        }
                    }
                }
            }
        }
        let count = all_attackers.count_ones() as usize;
        -(attack_units as f32) * ATTACK_UNIT_VALUE * ATTACKER_WEIGHT[count.min(5)]
    }

    fn enemy_material_phase(&self, engine: &Engine, camp: bool) -> f32 {
        let mut knights = 0;
        let mut bishops = 0;
        let mut rooks = 0;
        let mut queens = 0;

        engine.board.iter().for_each(|cell| {
            if let Some(piece) = cell {
                if piece.color == camp {
                    match piece.kind {
                        Type::Knight => knights += 1,
                        Type::Bishop => bishops += 1,
                        Type::Rook => rooks += 1,
                        Type::Queen => queens += 1,
                        _ => (),
                    }
                }
            }
        });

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

const MOBILITYS_CELL: [f32; 4] = [0.05f32, 0.05f32, 0.025f32, 0.01f32];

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
