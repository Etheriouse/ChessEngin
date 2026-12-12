// all things about manipulation of board

use core::fmt;
use std::{hash::Hash, vec, write};

use crate::api::ApiErr;
use crate::chess::{Piece, Pos, SIZE, Type};

const ROOK: &[[i8; 2]] = &[[1, 0], [-1, 0], [0, 1], [0, -1]];
const BISHOP: &[[i8; 2]] = &[[1, 1], [1, -1], [-1, 1], [-1, -1]];
const QUEEN: &[[i8; 2]] = &[
    [1, 1],
    [1, -1],
    [-1, 1],
    [-1, -1],
    [1, 0],
    [-1, 0],
    [0, 1],
    [0, -1],
];
const KNIGHT: &[[i8; 2]] = &[
    [2, 1],
    [2, -1],
    [-2, 1],
    [-2, -1],
    [1, 2],
    [1, -2],
    [-1, 2],
    [-1, -2],
];

const START_WHITE_PAWN: i8 = 6;
const START_BLACK_PAWN: i8 = 1;

const START_WHITE_ROOK: i8 = 7;
const START_BLACK_ROOK: i8 = 0;

pub const START_FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Data {
    pub king: Pos,
    pub _eat: Vec<(Piece, Pos)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Engine {
    pub board: [Option<Piece>; (SIZE * SIZE) as usize],
    pub played: bool,

    pub(crate) white: Data,
    pub(crate) black: Data,

    halfmove_clock: u16,
    pub(crate) halfmove: u16,
    pub(crate) pass: Option<Pos>,
    pub(crate) castle_rule: [bool; 4],

    history_san: Vec<String>,
    history_uci: Vec<String>,

    history_play: Vec<(Move, UndoCtx)>,

    pos_history: Vec<u64>,
    pub current_hash: u64,

    initial_fen: String,
}

/**
 * Movement
 */
impl Engine {
    pub fn moves(&mut self, from: &Pos, quiesearch: bool) -> Vec<Move> {
        let Some(p) = self.board[from.index()] else {
            return vec![];
        };

        let mut base = vec![];

        for to in self.theoretical_moves(from) {
            let target = self.board[to.index()];

            if target.is_some_and(|p| p.kind == Type::King) {
                continue;
            }

            let en_passant =
                p.kind == Type::Pawn && from.j != to.j && target.is_none() && self.pass == Some(to);
            let promotion = p.kind == Type::Pawn && (to.i == 0 || to.i == SIZE - 1);

            if quiesearch && target.is_none() && !promotion && !en_passant {
                continue;
            }

            let proms: &[Option<Type>] = if promotion {
                &[
                    Some(Type::Knight),
                    Some(Type::Rook),
                    Some(Type::Bishop),
                    Some(Type::Queen),
                ]
            } else {
                &[None]
            };

            for &prom in proms {
                let mv = Move {
                    from: from.clone(),
                    to: to.clone(),
                    prom,
                };
                let ctx = self.do_mv(&mv);
                let verify = self.check(p.color);
                self.undo_mv(&mv, ctx);
                if !verify {
                    base.push(mv);
                }
            }
        }
        base
    }

    fn theoretical_moves(&self, from: &Pos) -> Vec<Pos> {
        let mut base = vec![];

        match self.board[from.index()] {
            None => (),
            Some(Piece { color, kind }) => match kind {
                Type::Rook => self.move_line(from, &mut base, color, &ROOK),
                Type::Bishop => self.move_line(from, &mut base, color, &BISHOP),
                Type::Knight => self.patern(from, &mut base, color, &KNIGHT),
                Type::King => self.king(from, &mut base, color),
                Type::Queen => self.move_line(from, &mut base, color, &QUEEN),
                Type::Pawn => self.pawn(from, &mut base, color),
            },
        }

        return base;
    }

    fn move_line(&self, from: &Pos, base: &mut Vec<Pos>, color_piece: bool, dir: &[[i8; 2]]) {
        for d in dir {
            let mut look = from.from(d[0], d[1]);
            while look.i < 8 && look.j < 8 && look.i >= 0 && look.j >= 0 {
                match self.board[look.index()] {
                    Some(Piece { color, kind: _ }) => {
                        if color ^ color_piece {
                            // adverse color
                            base.push(look.clone());
                        }
                        break;
                    }

                    None => base.push(look.clone()),
                }
                look.i += d[0];
                look.j += d[1];
            }
        }
    }

    fn patern(&self, from: &Pos, base: &mut Vec<Pos>, color_piece: bool, dir: &[[i8; 2]]) {
        for d in dir {
            let i: i8 = from.i + d[0];
            let j: i8 = from.j + d[1];
            if !(i < 8 && j < 8 && i >= 0 && j >= 0) {
                continue;
            }
            match self.board[(i * 8 + j) as usize] {
                Some(Piece { color, kind: _ }) => {
                    if color ^ color_piece {
                        base.push(Pos::is(i, j));
                        continue;
                    }
                }
                None => base.push(Pos::is(i, j)),
            }
        }
    }

    fn pawn(&self, from: &Pos, base: &mut Vec<Pos>, color_piece: bool) {
        // todo
        // faire la pass

        let dir = if color_piece { -1 } else { 1 }; // vertical movement (i axis)
        let start = if color_piece { 6 } else { 1 }; // row 

        if let Some(pass) = self.pass {
            if pass.i == from.i + dir
                && (pass.j - from.j).abs() == 1
                && self.get(&pass).is_none()
                && self
                    .get(&Pos::is(from.i, pass.j))
                    .is_some_and(|p| p.kind == Type::Pawn && p.color != color_piece)
            {
                base.push(pass);
            }
        }

        if from.j > 0 {
            match self.board[from.indexa(dir, -1)] {
                None => (),
                Some(piece) => {
                    if piece.color ^ color_piece {
                        base.push(from.from(dir, -1));
                    }
                }
            }
        }

        if from.j < SIZE - 1 {
            match self.board[from.indexa(dir, 1)] {
                None => (),
                Some(piece) => {
                    if piece.color ^ color_piece {
                        base.push(from.from(dir, 1));
                    }
                }
            }
        }

        let look = from.i + dir;
        if (0..SIZE).contains(&look) {
            if self.board[from.indexa(dir, 0)].is_none() {
                base.push(from.from(dir, 0));
                let look = from.i + dir * 2;
                if (0..SIZE).contains(&look)
                    && from.i == start
                    && self.board[from.indexa(dir * 2, 0)].is_none()
                {
                    base.push(from.from(dir * 2, 0));
                }
            }
        }
    }

    fn king(&self, from: &Pos, base: &mut Vec<Pos>, color_piece: bool) {
        // the things with the castle
        for i in -1..2 {
            for j in -1..2 {
                if i == 0 && j == 0 {
                    continue;
                }
                let look = from.from(i, j);
                if !((0..8).contains(&look.i) && (0..8).contains(&look.j)) {
                    continue;
                }
                match self.board[look.index()] {
                    Some(p) if !(color_piece ^ p.color) => continue,
                    Some(Piece {
                        kind: Type::King, ..
                    }) => continue,
                    _ => base.push(look),
                }
            }
        }

        // first two bit // white // two last bit // black
        // (left) big castle little casle (right)
        // little castle white

        if self.check(color_piece) {
            return;
        }

        let color_index = if color_piece { 0 } else { 2 };

        let little = 0;
        let big = 1;

        let row = if color_piece {
            START_WHITE_ROOK
        } else {
            START_BLACK_ROOK
        };
        let posi = |j: i8| Pos::is(row, j).index();
        let pos = |j: i8| Pos::is(row, j);

        // castle_rule show that tower and king not moved
        if self.castle_rule[little + color_index]
            && self.board[posi(5)].is_none()
            && self.board[posi(6)].is_none()
            && !self.is_attack(&pos(5), color_piece)
            && !self.is_attack(&pos(6), color_piece)
        {
            base.push(pos(6));
        }

        if self.castle_rule[big + color_index]
            && self.board[posi(1)].is_none()
            && self.board[posi(2)].is_none()
            && self.board[posi(3)].is_none()
            && !self.is_attack(&pos(2), color_piece)
            && !self.is_attack(&pos(3), color_piece)
        {
            base.push(pos(2));
        }
    }

    pub fn mobility(&self, from: &Pos) -> usize {
        let mut base = 0;

        base += match self.board[from.index()] {
            None => 0,
            Some(Piece { color, kind }) => match kind {
                Type::Rook => self.mobility_line(from, color, &ROOK),
                Type::Bishop => self.mobility_line(from, color, &BISHOP),
                Type::Knight => self.mobility_line(from, color, &KNIGHT),
                Type::Queen => self.mobility_line(from, color, &QUEEN),
                _ => 0,
            },
        };

        base
    }

    fn mobility_line(&self, from: &Pos, color_piece: bool, dir: &[[i8; 2]]) -> usize {
        let mut count = 0;

        for d in dir {
            let mut look = from.from(d[0], d[1]);

            while (0..SIZE).contains(&look.i) && (0..SIZE).contains(&look.j) {
                match self.board[look.index()] {
                    Some(p) => {
                        if p.color != color_piece {
                            count += 1;
                        }
                        break;
                    }

                    None => count += 1,
                }

                look.i += d[0];
                look.j += d[1];
            }
        }

        count
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UndoCtx {
    pub eat: Option<(Pos, Piece)>,
    pass: Option<Pos>,
    castle: [bool; 4], // little white -> big black
    white_king: Pos,
    black_king: Pos,
    moved: Piece,
    halfmove_clock: u16, // if 100 -> match nulle (remi a 0 si joue pawn or capture sinon +1)
    halfmove: u16,
    // hash: u64,
}

#[derive(Copy, Clone, PartialEq, Eq, Hash, uniffi::Record)]
pub struct Move {
    pub from: Pos,
    pub to: Pos,
    pub prom: Option<Type>,
}

/**
 * Controls
 */

impl Engine {
    pub fn is_attack(&self, look: &Pos, me: bool) -> bool {
        // check aussi si la 1er case croiser est un roi
        let dir = if me { -1 } else { 1 }; // vertical movement (i axis)

        for d in ROOK {
            let mut distance = 1;
            let mut head = look.from(d[0], d[1]);
            while head.i < 8 && head.j < 8 && head.i >= 0 && head.j >= 0 {
                match self.board[head.index()] {
                    Some(Piece {
                        color,
                        kind: Type::Queen | Type::Rook,
                    }) => {
                        if color ^ me {
                            return true;
                        }
                        break;
                    }
                    Some(Piece {
                        color,
                        kind: Type::King,
                    }) if color ^ me && distance == 1 => return true,

                    Some(_) => break,
                    None => (),
                }
                head.i += d[0];
                head.j += d[1];
                distance += 1;
            }
        }

        // pareil roi mais aussi pawn inverse
        for d in BISHOP {
            let mut distance = 1;
            let mut head = look.from(d[0], d[1]);
            while head.i < 8 && head.j < 8 && head.i >= 0 && head.j >= 0 {
                match self.board[head.index()] {
                    Some(Piece {
                        color,
                        kind: Type::Queen | Type::Bishop,
                    }) => {
                        if color ^ me {
                            return true;
                        }
                        break;
                    }

                    Some(Piece {
                        color,
                        kind: Type::King,
                    }) if color ^ me && distance == 1 => return true,

                    Some(Piece {
                        color,
                        kind: Type::Pawn,
                    }) if color ^ me && distance == 1 && d[0] == dir => return true,
                    Some(_) => break,
                    None => (),
                }
                head.i += d[0];
                head.j += d[1];
                distance += 1;
            }
        }

        for d in KNIGHT {
            let i: i8 = look.i + d[0];
            let j: i8 = look.j + d[1];
            if !(i < 8 && j < 8 && i >= 0 && j >= 0) {
                continue;
            }
            match self.board[(i * 8 + j) as usize] {
                Some(Piece {
                    color,
                    kind: Type::Knight,
                }) => {
                    if color ^ me {
                        return true;
                    }
                }
                _ => (),
            }
        }
        return false;
    }

    pub fn get_attackers(&self, pos: &Pos, camp: bool) -> u64 {
        let mut attackers = 0u64;

        let valid = |p: &Pos| p.i >= 0 && p.i < SIZE && p.j >= 0 && p.j < SIZE;

        let mut add = |p: &Pos| {
            attackers |= 1u64 << (p.i * 8 + p.j);
        };

        // ==================== PAWNS ====================

        let side = if camp { 1 } else { -1 };

        for j in [-1, 1] {
            let look = pos.from(side, j);

            if valid(&look)
                && self
                    .get(&look)
                    .is_some_and(|p| p.color == camp && p.kind == Type::Pawn)
            {
                add(&look);
            }
        }

        // ==================== KNIGHTS ====================

        const KNIGHT_DIRS: [(i32, i32); 8] = [
            (-2, -1),
            (-2, 1),
            (-1, -2),
            (-1, 2),
            (1, -2),
            (1, 2),
            (2, -1),
            (2, 1),
        ];

        for (i, j) in KNIGHT_DIRS {
            let look = pos.from(i as _, j as _);

            if valid(&look)
                && self
                    .get(&look)
                    .is_some_and(|p| p.color == camp && p.kind == Type::Knight)
            {
                add(&look);
            }
        }

        // ============== SLIDING PIECES + KING ==============

        const DIRS: [(i32, i32); 8] = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (-1, 1),
            (1, -1),
            (1, 1),
        ];

        for (i, j) in DIRS {
            let diagonal = i != 0 && j != 0;

            for distance in 1..8 {
                let look = pos.from((i * distance) as _, (j * distance) as _);

                if !valid(&look) {
                    break;
                }

                if let Some(p) = self.get(&look) {
                    if p.color == camp {
                        let attacks = match p.kind {
                            Type::Queen => true,
                            Type::Bishop => diagonal,
                            Type::Rook => !diagonal,
                            Type::King => distance == 1,
                            _ => false,
                        };

                        if attacks {
                            add(&look);
                        }
                    }

                    // Toute pièce bloque le rayon.
                    break;
                }
            }
        }

        attackers
    }

    pub fn check(&self, camp: bool) -> bool {
        let king = if camp {
            &self.white.king
        } else {
            &self.black.king
        };
        return self.is_attack(king, camp);
    }

    pub fn checkmate(&mut self, camp: bool) -> bool {
        self.check(camp) && !self.has_legal_moves(camp)
    }

    pub fn stalemate(&mut self, camp: bool) -> bool {
        if self.fifty_move_rule() {
            return true;
        }
        if self.auto_draw() {
            return true;
        }
        return !self.check(camp) && !self.has_legal_moves(camp);
    }

    pub fn legal_moves(&mut self, camp: bool, quiesearch: bool) -> Vec<Move> {
        let mut mvs = Vec::with_capacity(64);

        for i in 0..SIZE {
            for j in 0..SIZE {
                let from = Pos::is(i, j);

                if self.board[from.index()].is_some_and(|p| p.color == camp) {
                    mvs.extend(self.moves(&from, quiesearch));
                }
            }
        }

        mvs
    }

    pub fn has_legal_moves(&mut self, color: bool) -> bool {
        for i in 0..SIZE {
            for j in 0..SIZE {
                let pos = Pos::is(i, j);

                if self.board[pos.index()].is_some_and(|p| p.color == color)
                    && !self.moves(&pos, false).is_empty()
                {
                    return true;
                }
            }
        }

        false
    }

    pub fn fifty_move_rule(&self) -> bool {
        self.halfmove_clock >= 100
    }

    fn count_repetition(&self) -> usize {
        return self
            .pos_history
            .iter()
            .filter(|h| **h == self.current_hash)
            .count();
    }

    pub fn draw_possible(&self) -> bool {
        return self.count_repetition() >= 3;
    }

    pub fn auto_draw(&self) -> bool {
        return self.count_repetition() >= 5;
    }

    pub fn undo_mv(&mut self, mv: &Move, ctx: UndoCtx) {
        let to = mv.to.index();
        let from = mv.from.index();

        // self.board[from] = Some(ctx.moved);
        // self.board[to] = ctx.eat.map(|(_, p)| p);

        self.board[from] = Some(ctx.moved);
        self.board[to] = None;

        if let Some((pos, piece)) = ctx.eat {
            self.board[pos.index()] = Some(piece);

            let captures = if ctx.moved.color {
                &mut self.white._eat
            } else {
                &mut self.black._eat
            };

            let last = captures.pop();
            debug_assert_eq!(last, Some((piece, pos)));
        }

        if ctx.moved.kind == Type::King && mv.from.i == mv.to.i && (mv.to.j - mv.from.j).abs() == 2
        {
            let row = mv.from.i;

            let (rook_from, rook_to) = if mv.to.j == 6 {
                (Pos::is(row, 7), Pos::is(row, 5)) // Petit roque
            } else {
                (Pos::is(row, 0), Pos::is(row, 3)) // Grand roque
            };

            self.board[rook_from.index()] = self.board[rook_to.index()].take();
        }

        self.castle_rule = ctx.castle;
        self.pass = ctx.pass;

        self.halfmove_clock = ctx.halfmove_clock;
        self.halfmove = ctx.halfmove;
        self.white.king = ctx.white_king;
        self.black.king = ctx.black_king;

        self.pos_history.pop();
        self.current_hash = *self.pos_history.last().unwrap();
    }

    pub fn do_mv(&mut self, mv: &Move) -> UndoCtx {
        let to = mv.to.index();
        let from = mv.from.index();

        let moved = self.board[from].expect("No pieces on the starting cell");

        // let capture = self.board[to].map(|piece| (mv.to, piece));

        let capture = if moved.kind == Type::Pawn
            && mv.from.j != mv.to.j
            && self.board[to].is_none()
            && self.pass == Some(mv.to)
        {
            let pos = Pos::is(mv.from.i, mv.to.j);
            self.board[pos.index()].map(|piece| (pos, piece))
        } else {
            self.board[to].map(|piece| (mv.to, piece))
        };

        let ctx = UndoCtx {
            eat: capture,
            pass: self.pass,
            castle: self.castle_rule,
            white_king: self.white.king,
            black_king: self.black.king,
            moved,
            halfmove_clock: self.halfmove_clock,
            halfmove: self.halfmove,
            // hash: self.current_hash,
        };

        self.current_hash ^= self.hash_state();

        self.halfmove += 1;

        let head = match mv.prom {
            Some(kind) if moved.kind == Type::Pawn => Piece {
                color: moved.color,
                kind,
            },
            _ => moved,
        };

        self.pass = None;

        let little = 0;
        let big = 1;

        match moved.kind {
            Type::Pawn => {
                if mv.from.i
                    == (if moved.color {
                        START_WHITE_PAWN
                    } else {
                        START_BLACK_PAWN
                    })
                    && (mv.from.i - mv.to.i).abs() == 2
                {
                    self.pass = Some(mv.to.from(if moved.color { 1 } else { -1 }, 0));
                }
            }

            Type::Rook => {
                // if moved => cancel side rook castle_rule for color
                let color_index = if moved.color { 0 } else { 2 };
                let start_index = if moved.color {
                    START_WHITE_ROOK
                } else {
                    START_BLACK_ROOK
                };

                if mv.from.j == 0 && mv.from.i == start_index {
                    // left
                    self.castle_rule[big + color_index] = false;
                } else if mv.from.j == 7 && mv.from.i == start_index {
                    // right
                    self.castle_rule[little + color_index] = false;
                }
            }
            Type::King => {
                let color_index = if moved.color { 0 } else { 2 };
                self.castle_rule[color_index] = false;
                self.castle_rule[color_index + 1] = false;

                let is_castle = moved.kind == Type::King
                    && mv.from.i == mv.to.i
                    && (mv.to.j - mv.from.j).abs() == 2;

                if is_castle {
                    let row = mv.from.i;

                    let (rook_from, rook_to) = if mv.to.j == 6 {
                        (Pos::is(row, 7), Pos::is(row, 5)) // Petit roque : h -> f
                    } else {
                        (Pos::is(row, 0), Pos::is(row, 3)) // Grand roque : a -> d
                    };

                    let rook = self.board[rook_from.index()];

                    self.set_hashed(rook_from.index(), None);
                    self.set_hashed(rook_to.index(), rook);

                    // self.board[rook_to.index()] = self.board[rook_from.index()].take();
                }
            }
            _ => (),
        }

        match capture {
            Some((p, piece)) => {
                match piece.kind {
                    Type::Rook => {
                        let color_index = if piece.color { 0 } else { 2 };
                        let start_index = if piece.color {
                            START_WHITE_ROOK
                        } else {
                            START_BLACK_ROOK
                        };
                        if p.i == start_index {
                            // left
                            if p.j == 0 {
                                self.castle_rule[big + color_index] = false;
                            }
                            // right
                            if p.j == 7 {
                                self.castle_rule[little + color_index] = false;
                            }
                        }
                    }
                    _ => (),
                }
            }
            None => (),
        }

        // if king moved > 1 => castle

        if let Some((pos, piece)) = capture {
            self.set_hashed(pos.index(), None);

            let captures = if moved.color {
                &mut self.white._eat
            } else {
                &mut self.black._eat
            };

            captures.push((piece, pos));
        }

        self.set_hashed(from, None);
        self.set_hashed(to, Some(head));

        // self.board[to] = Some(head);
        // self.board[from] = None;

        if moved.kind == Type::King {
            if moved.color {
                self.white.king = mv.to;
            } else {
                self.black.king = mv.to;
            }
        }

        if moved.kind == Type::Pawn || capture.is_some() {
            self.halfmove_clock = 0;
        } else {
            self.halfmove_clock += 1;
        }

        self.current_hash ^= self.hash_state();
        self.pos_history.push(self.current_hash);

        return ctx;
    }

    fn set_hashed(&mut self, index: usize, piece: Option<Piece>) {
        if let Some(old) = self.board[index] {
            self.current_hash ^= Self::piece_key(old, index);
        }

        if let Some(new) = piece {
            self.current_hash ^= Self::piece_key(new, index);
        }

        self.board[index] = piece;
    }
}

/**
 * Reel move
 */
impl Engine {
    // /**
    //  * notation: true = san false = uci
    //  */
    // pub fn mv(&mut self, mv: &Move, camp: bool, notation: bool) {
    //     let p = self.board[mv.from.index()].expect("nothing here");
    //     let mut nmv: String = String::new() + p.san();
    //     nmv += &self.san_ambiguity(mv, camp);
    //     let ctx = self.do_mv(mv);
    //     if ctx.eat.is_some() {
    //         nmv += "x";
    //     }
    //     nmv += mv.to.to_string().as_str();
    //     if let Some(t) = mv.prom {
    //         nmv += "=";
    //         nmv += t.san();
    //     }

    //     if p.kind == Type::King && mv.from.i == mv.to.i {
    //         if mv.to.j == mv.from.j + 2 {
    //             nmv = "O-O".to_owned();
    //         } else if mv.from.j == mv.to.j + 2 {
    //             nmv = "O-O-O".to_owned();
    //         }
    //     }

    //     if self.check(!camp) {
    //         nmv += "+";
    //     }
    //     if self.checkmate(!camp) {
    //         nmv += "#";
    //     }

    //     self.history.push(if notation {
    //         nmv
    //     } else {
    //         mv.from.to_string() + &mv.to.to_string()
    //     });
    // }

    fn san_ambiguity(&mut self, mv: &Move, camp: bool) -> String {
        let p = self.board[mv.from.index()].expect("nothing here");

        // No disambiguation for pawns
        if p.san().is_empty() || p.san() == "P" {
            return String::new();
        }

        let from = mv.from.to_string();

        let mut ambiguous = false;
        let mut same_file = false;
        let mut same_rank = false;

        for i in 0..SIZE {
            for j in 0..SIZE {
                let pos = Pos::is(i, j);

                if pos.index() == mv.from.index() {
                    continue;
                }

                let Some(other) = self.board[pos.index()] else {
                    continue;
                };

                if other.color != p.color || other.san() != p.san() {
                    continue;
                }

                for candidate in self.moves(&pos, false) {
                    if candidate.to.index() != mv.to.index() {
                        continue;
                    }

                    let ctx = self.do_mv(&candidate);
                    let legal = !self.check(camp);
                    self.undo_mv(&candidate, ctx);

                    if legal {
                        ambiguous = true;

                        let other_from = pos.to_string();

                        same_file |= other_from.as_bytes()[0] == from.as_bytes()[0];
                        same_rank |= other_from.as_bytes()[1] == from.as_bytes()[1];
                        break;
                    }
                }
            }
        }

        if !ambiguous {
            String::new()
        } else if !same_file {
            from[0..1].to_string()
        } else if !same_rank {
            from[1..2].to_string()
        } else {
            from
        }
    }

    // pub fn perft(&mut self, depth: u8, camp: bool) -> u64 {
    //     if depth == 0 {
    //         return 1;
    //     }

    //     let moves = self.legal_moves(camp, false);

    //     if depth == 1 {
    //         return moves.len() as u64;
    //     }

    //     let mut nodes = 0;

    //     for mv in moves {
    //         let ctx = self.do_mv(&mv);
    //         nodes += self.perft(depth - 1, !camp);
    //         self.undo_mv(&mv, ctx);
    //     }

    //     nodes
    // }
}

/**
 * Constructor
 */

impl Engine {
    pub fn classic(played: bool) -> Self {
        let mut base = [None; (SIZE * SIZE) as usize];
        let white = [
            Some(Piece::new(true, Type::Rook)),
            Some(Piece::new(true, Type::Knight)),
            Some(Piece::new(true, Type::Bishop)),
            Some(Piece::new(true, Type::Queen)),
            Some(Piece::new(true, Type::King)),
            Some(Piece::new(true, Type::Bishop)),
            Some(Piece::new(true, Type::Knight)),
            Some(Piece::new(true, Type::Rook)),
        ];
        let black = [
            Some(Piece::new(false, Type::Rook)),
            Some(Piece::new(false, Type::Knight)),
            Some(Piece::new(false, Type::Bishop)),
            Some(Piece::new(false, Type::Queen)),
            Some(Piece::new(false, Type::King)),
            Some(Piece::new(false, Type::Bishop)),
            Some(Piece::new(false, Type::Knight)),
            Some(Piece::new(false, Type::Rook)),
        ];
        base[0..8].copy_from_slice(&black);
        base[8..16].copy_from_slice(&[Some(Piece::new(false, Type::Pawn)); SIZE as usize]);
        base[48..56].copy_from_slice(&[Some(Piece::new(true, Type::Pawn)); SIZE as usize]);
        base[56..64].copy_from_slice(&white);

        let mut engine = Self {
            board: base,
            played,
            white: Data {
                king: Pos::at("e1"),
                // king: Pos::is(7, 3),
                _eat: Vec::new(),
            },
            black: Data {
                king: Pos::at("e8"),
                // king: Pos::is(0, 3),
                _eat: Vec::new(),
            },
            halfmove_clock: 0,
            halfmove: 0,
            castle_rule: [true; 4],
            pass: None,
            history_play: vec![],
            history_san: vec![],
            history_uci: vec![],
            pos_history: vec![0],
            current_hash: 0,
            initial_fen: START_FEN.to_string(),
        };

        engine.current_hash = engine.hash_board();
        engine.pos_history.push(engine.current_hash);

        engine
    }

    pub fn _empty(played: bool) -> Self {
        Self {
            board: [None; (SIZE * SIZE) as usize],
            played,
            white: Data {
                king: Pos::is(10, 10),
                // king: Pos::is(7, 3),
                _eat: Vec::new(),
            },
            black: Data {
                king: Pos::is(10, 10),
                // king: Pos::is(0, 3),
                _eat: Vec::new(),
            },
            halfmove: 0,
            halfmove_clock: 0,
            castle_rule: [false; 4],
            pass: None,
            history_play: vec![],
            history_san: vec![],
            history_uci: vec![],
            pos_history: vec![],
            current_hash: 0,
            initial_fen: format!("8/8/8/8/8/8/8/8 {} - - 0 1", if played { "w" } else { "b" }),
        }
    }

    /**
     * Outisde of board considered as None
     */
    pub fn get(&self, p: &Pos) -> Option<Piece> {
        if (0..SIZE).contains(&p.i) && (0..SIZE).contains(&p.j) {
            self.board[p.index()]
        } else {
            None
        }
    }

    pub fn restart(&mut self) {
        let mut base = [None; (SIZE * SIZE) as usize];
        let white = [
            Some(Piece::new(true, Type::Rook)),
            Some(Piece::new(true, Type::Knight)),
            Some(Piece::new(true, Type::Bishop)),
            Some(Piece::new(true, Type::Queen)),
            Some(Piece::new(true, Type::King)),
            Some(Piece::new(true, Type::Bishop)),
            Some(Piece::new(true, Type::Knight)),
            Some(Piece::new(true, Type::Rook)),
        ];
        let black = [
            Some(Piece::new(false, Type::Rook)),
            Some(Piece::new(false, Type::Knight)),
            Some(Piece::new(false, Type::Bishop)),
            Some(Piece::new(false, Type::Queen)),
            Some(Piece::new(false, Type::King)),
            Some(Piece::new(false, Type::Bishop)),
            Some(Piece::new(false, Type::Knight)),
            Some(Piece::new(false, Type::Rook)),
        ];
        base[0..8].copy_from_slice(&black);
        base[8..16].copy_from_slice(&[Some(Piece::new(false, Type::Pawn)); SIZE as usize]);
        base[48..56].copy_from_slice(&[Some(Piece::new(true, Type::Pawn)); SIZE as usize]);
        base[56..64].copy_from_slice(&white);

        self.board = base;
        self.white = Data {
            king: Pos::at("e1"),
            // king: Pos::is(7, 3),
            _eat: Vec::new(),
        };
        self.black = Data {
            king: Pos::at("e8"),
            // king: Pos::is(0, 3),
            _eat: Vec::new(),
        };
        self.halfmove_clock = 0;
        self.halfmove = 0;
        self.castle_rule = [true; 4];
        self.pass = None;
        self.history_play = vec![];
        self.history_san = vec![];
        self.history_uci = vec![];
        self.pos_history.clear();
        self.current_hash = self.hash_board();
        self.pos_history.push(self.current_hash);
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();

        for i in 0..SIZE {
            let mut empty = 0;

            for j in 0..SIZE {
                match self.board[(i * SIZE + j) as usize] {
                    None => empty += 1,

                    Some(piece) => {
                        if empty > 0 {
                            fen.push_str(&empty.to_string());
                            empty = 0;
                        }

                        let c = match piece.kind {
                            Type::Pawn => 'p',
                            Type::Knight => 'n',
                            Type::Bishop => 'b',
                            Type::Rook => 'r',
                            Type::Queen => 'q',
                            Type::King => 'k',
                        };

                        fen.push(if piece.color {
                            c.to_ascii_uppercase()
                        } else {
                            c
                        });
                    }
                }
            }

            if empty > 0 {
                fen.push_str(&empty.to_string());
            }

            if i < SIZE - 1 {
                fen.push('/');
            }
        }

        let turn = if self.halfmove % 2 == 0 { "w" } else { "b" };

        let mut castle = String::new();

        for (i, c) in ['K', 'Q', 'k', 'q'].iter().enumerate() {
            if self.castle_rule[i] {
                castle.push(*c);
            }
        }

        if castle.is_empty() {
            castle.push('-');
        }

        let pass = match self.pass {
            Some(pos) => pos.to_string(),
            None => "-".to_string(),
        };

        let fullmove = self.halfmove as u32 / 2 + 1;

        format!(
            "{} {} {} {} {} {}",
            fen, turn, castle, pass, self.halfmove_clock, fullmove
        )
    }
}

// Hash

impl Engine {
    pub fn tt_hash(&self) -> u64 {
        self.current_hash ^ ZOBRIST[781 + self.halfmove_clock.min(100) as usize]
    }

    fn hash_board(&self) -> u64 {
        let mut hash = self.hash_state();

        for (index, piece) in self.board.iter().enumerate() {
            if let Some(p) = piece {
                hash ^= Self::piece_key(*p, index);
            }
        }

        hash
    }

    fn piece_key(piece: Piece, index: usize) -> u64 {
        let kind = match piece.kind {
            Type::Pawn => 0,
            Type::Knight => 1,
            Type::Bishop => 2,
            Type::Rook => 3,
            Type::Queen => 4,
            Type::King => 5,
        };

        let color = if piece.color { 0 } else { 6 };

        ZOBRIST[(color + kind) * 64 + index]
    }

    fn hash_state(&self) -> u64 {
        let mut hash = 0;

        if self.halfmove % 2 != 0 {
            hash ^= ZOBRIST[768];
        }

        for i in 0..4 {
            if self.castle_rule[i] {
                hash ^= ZOBRIST[769 + i];
            }
        }

        if let Some(pass) = self.pass {
            hash ^= ZOBRIST[773 + pass.j as usize];
        }

        hash
    }
}

const fn generate_keys() -> [u64; 882] {
    let mut keys = [0u64; 882];
    let mut seed = 0x123456789ABCDEF0u64;
    let mut i = 0;

    while i < 882 {
        seed = seed.wrapping_add(0x9E3779B97F4A7C15);

        let mut z = seed;

        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);

        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);

        keys[i] = z ^ (z >> 31);
        i += 1;
    }

    keys
}

pub static ZOBRIST: [u64; 882] = generate_keys();

/**
 * Manipulation
 */
impl Engine {
    pub fn _set(&mut self, p: Piece, to: &Pos) {
        self.board[to.index()] = Some(p);
        if p.kind == Type::King {
            if p.color {
                self.white.king = *to;
            } else {
                self.black.king = *to;
            }
        }
    }
}

/**
 * Pretty print
 */
impl fmt::Display for Engine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for i in 0..SIZE {
            let row = if self.played { i } else { SIZE - 1 - i };
            write!(f, "{}", SIZE - row)?;

            for j in 0..SIZE {
                let col = if self.played { j } else { SIZE - 1 - j };

                let index = (row * SIZE + col) as usize;

                match self.board[index] {
                    Some(p) => write!(f, " {}", p.icon())?,
                    None => write!(f, " □")?, // do something with parity ■
                }
            }
            writeln!(f, "")?;
        }

        write!(f, " ")?;
        for j in 0..SIZE {
            let col = if self.played { j } else { SIZE - 1 - j };
            write!(f, " {}", (b'a' + col as u8) as char)?;
        }
        writeln!(f, "")?;

        if self.check(true) {
            writeln!(f, "white in check")?;
        }
        if self.check(false) {
            writeln!(f, "black in check")?;
        }

        Ok(())
    }
}

impl fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}->{}", self.from, self.to)?;
        if let Some(kind) = self.prom {
            write!(f, " ({})", kind)?;
        }
        Ok(())
    }
}

impl fmt::Debug for Move {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[derive(Debug, uniffi::Enum)]
pub enum Notation {
    San,
    Uci,
}

// Special api
impl Engine {
    pub fn move_piece(&mut self, mv: Move) -> Result<(), ApiErr> {
        let p = self.board[mv.from.index()].ok_or(ApiErr::PieceNotFound)?;
        let white = p.color;
        let mut nmv: String = String::new() + p.san();
        nmv += &self.san_ambiguity(&mv, white);
        let ctx = self.do_mv(&mv);
        if ctx.eat.is_some() {
            nmv += "x";
        }
        nmv += mv.to.to_string().as_str();
        if let Some(t) = mv.prom {
            nmv += "=";
            nmv += t.san();
        }

        if p.kind == Type::King && mv.from.i == mv.to.i {
            if mv.to.j == mv.from.j + 2 {
                nmv = "O-O".to_owned();
            } else if mv.from.j == mv.to.j + 2 {
                nmv = "O-O-O".to_owned();
            }
        }

        if self.check(!white) {
            nmv += "+";
        }
        if self.checkmate(!white) {
            nmv += "#";
        }

        self.history_san.push(nmv);
        self.history_uci
            .push(mv.from.to_string() + &mv.to.to_string());
        self.history_play.push((mv, ctx));

        Ok(())
    }

    pub fn history(&self, notation: Notation) -> Vec<String> {
        match notation {
            Notation::San => self.history_san.clone(),
            Notation::Uci => self.history_uci.clone(),
        }
    }

    pub fn undo(&mut self) -> Result<(), ApiErr> {
        let (mv, ctx) = self.history_play.pop().ok_or(ApiErr::NoUndoFirstMove)?;
        self.undo_mv(&mv, ctx);
        Ok(())
    }

    pub fn get_fen(&self) -> String {
        let mut fen = String::with_capacity(96);

        // Board
        for (i, row) in self.board.chunks(SIZE as usize).enumerate() {
            let mut empty = 0u8;

            for square in row {
                match square {
                    Some(piece) => {
                        if empty > 0 {
                            fen.push((b'0' + empty) as char);
                            empty = 0;
                        }

                        fen.push(piece.to_fen());
                    }

                    None => empty += 1,
                }
            }

            if empty > 0 {
                fen.push((b'0' + empty) as char);
            }

            if i < SIZE as usize - 1 {
                fen.push('/');
            }
        }

        // Active color
        fen.push_str(if self.played { " w " } else { " b " });

        // Castling rights
        if self.castle_rule.iter().any(|&right| right) {
            for (right, c) in self.castle_rule.iter().zip(['K', 'Q', 'k', 'q']) {
                if *right {
                    fen.push(c);
                }
            }
        } else {
            fen.push('-');
        }

        fen.push(' ');

        // En passant
        match self.pass {
            Some(pos) => fen.push_str(&pos.to_string()),
            None => fen.push('-'),
        }

        // Halfmove clock and fullmove number
        fen.push_str(&format!(
            " {} {}",
            self.halfmove_clock,
            self.halfmove / 2 + 1
        ));

        fen
    }

    pub fn load_fen(&mut self, fen: &str) -> Result<(), ApiErr> {
        let fields: Vec<&str> = fen.split_whitespace().collect();

        if fields.len() != 6 {
            return Err(ApiErr::IncorectFen);
        }

        let mut board = [None; (SIZE * SIZE) as usize];

        let mut white_king = None;
        let mut black_king = None;

        // ========================
        // Board
        // ========================

        let rows: Vec<&str> = fields[0].split('/').collect();

        if rows.len() != SIZE as usize {
            return Err(ApiErr::IncorectFen);
        }

        for (i, row) in rows.iter().enumerate() {
            let mut j = 0i8;

            for c in row.chars() {
                if ('1'..='8').contains(&c) {
                    j += c.to_digit(10).unwrap() as i8;

                    if j > SIZE {
                        return Err(ApiErr::IncorectFen);
                    }

                    continue;
                }

                if j >= SIZE {
                    return Err(ApiErr::IncorectFen);
                }

                let piece = Piece::from_fen(c).ok_or(ApiErr::IncorectFen)?;

                let pos = Pos::is(i as i8, j);

                // Locate kings
                if piece.kind == Type::King {
                    let king = if piece.color {
                        &mut white_king
                    } else {
                        &mut black_king
                    };

                    if king.replace(pos).is_some() {
                        return Err(ApiErr::IncorectFen);
                    }
                }

                // Pawns cannot be on the first or last rank
                if piece.kind == Type::Pawn && (pos.i == 0 || pos.i == SIZE - 1) {
                    return Err(ApiErr::IncorectFen);
                }

                board[pos.index()] = Some(piece);

                j += 1;
            }

            if j != SIZE {
                return Err(ApiErr::IncorectFen);
            }
        }

        let white_king = white_king.ok_or(ApiErr::IncorectFen)?;
        let black_king = black_king.ok_or(ApiErr::IncorectFen)?;

        // Kings cannot be adjacent
        if (white_king.i - black_king.i).abs() <= 1 && (white_king.j - black_king.j).abs() <= 1 {
            return Err(ApiErr::IncorectFen);
        }

        // ========================
        // Active color
        // ========================

        let played = match fields[1] {
            "w" => true,
            "b" => false,
            _ => return Err(ApiErr::IncorectFen),
        };

        // ========================
        // Castling rights
        // ========================

        let mut castle_rule = [false; 4];

        if fields[2] != "-" {
            for c in fields[2].chars() {
                let index = match c {
                    'K' => 0,
                    'Q' => 1,
                    'k' => 2,
                    'q' => 3,
                    _ => return Err(ApiErr::IncorectFen),
                };

                if castle_rule[index] {
                    return Err(ApiErr::IncorectFen);
                }

                castle_rule[index] = true;
            }
        }

        // Check king and rook positions
        for (index, color, king, rook) in [
            (0, true, "e1", "h1"),
            (1, true, "e1", "a1"),
            (2, false, "e8", "h8"),
            (3, false, "e8", "a8"),
        ] {
            if castle_rule[index]
                && (board[Pos::at(king).index()] != Some(Piece::new(color, Type::King))
                    || board[Pos::at(rook).index()] != Some(Piece::new(color, Type::Rook)))
            {
                return Err(ApiErr::IncorectFen);
            }
        }

        // ========================
        // En passant
        // ========================

        let pass = if fields[3] == "-" {
            None
        } else {
            let pos = Pos::at(fields[3]);

            let expected_i = if played { 2 } else { 5 };

            if pos.i != expected_i || board[pos.index()].is_some() {
                return Err(ApiErr::IncorectFen);
            }

            let pawn_pos = pos.from(if played { 1 } else { -1 }, 0);

            if board[pawn_pos.index()] != Some(Piece::new(!played, Type::Pawn)) {
                return Err(ApiErr::IncorectFen);
            }

            Some(pos)
        };

        // ========================
        // Move counters
        // ========================

        let halfmove_clock = fields[4].parse::<u16>().map_err(|_| ApiErr::IncorectFen)?;

        let fullmove = fields[5].parse::<u32>().map_err(|_| ApiErr::IncorectFen)?;

        let halfmove = fullmove
            .checked_sub(1)
            .and_then(|n| n.checked_mul(2))
            .and_then(|n| n.checked_add(if played { 0 } else { 1 }))
            .and_then(|n| u16::try_from(n).ok())
            .ok_or(ApiErr::IncorectFen)?;

        // ========================
        // Update engine
        // ========================

        self.board = board;
        self.played = played;

        self.white.king = white_king;
        self.black.king = black_king;

        self.white._eat.clear();
        self.black._eat.clear();

        self.halfmove_clock = halfmove_clock;
        self.halfmove = halfmove;

        self.pass = pass;
        self.castle_rule = castle_rule;

        // Reset history
        self.history_san.clear();
        self.history_uci.clear();
        self.history_play.clear();
        self.pos_history.clear();

        // Recompute Zobrist hash
        self.current_hash = self.hash_board();
        self.pos_history.push(self.current_hash);

        // Save starting position
        self.initial_fen = self.get_fen();

        Ok(())
    }

    pub fn get_pgn(&self) -> String {
        let mut pgn = String::with_capacity(256 + self.history_san.len() * 8);

        let result = "*";

        // Headers
        pgn.push_str("[Event \"Casual Game\"]\n");
        pgn.push_str("[Site \"?\"]\n");
        pgn.push_str("[Date \"????.??.??\"]\n");
        pgn.push_str("[Round \"?\"]\n");
        pgn.push_str("[White \"White\"]\n");
        pgn.push_str("[Black \"Black\"]\n");
        pgn.push_str(&format!("[Result \"{}\"]\n", result));

        // Custom starting position
        if self.initial_fen != START_FEN {
            pgn.push_str("[SetUp \"1\"]\n");
            pgn.push_str(&format!("[FEN \"{}\"]\n", self.initial_fen));
        }

        pgn.push('\n');

        // Initial color and move number
        let mut fields = self.initial_fen.split_whitespace();

        let mut white = fields.nth(1).unwrap_or("w") == "w";

        let mut number = fields
            .nth(3)
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(1);

        // Move history
        for (index, san) in self.history_san.iter().enumerate() {
            if white {
                pgn.push_str(&format!("{}. ", number));
            } else if index == 0 {
                pgn.push_str(&format!("{}... ", number));
            }

            pgn.push_str(san);
            pgn.push(' ');

            if !white {
                number += 1;
            }

            white = !white;
        }

        pgn.push_str(result);

        pgn
    }
}

#[cfg(test)]
#[path = "tests/test.rs"]
mod test;
