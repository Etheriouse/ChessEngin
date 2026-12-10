// use std::collections::HashMap;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use std::{format, vec};

use sola_raylib::consts::TextureFilter;
use sola_raylib::core::texture::RaylibTexture2D;

use sola_raylib::{
    RaylibHandle, RaylibThread,
    color::Color,
    drawing::RaylibDraw,
    ffi::MouseButton,
    math::{Rectangle, Vector2},
    texture::Texture2D,
};

use crate::chess::Piece;
use crate::interface::ResultGame::{BlackMat, Stalemate, WhiteMat};
use crate::robot::{GamePhase, TypeSearch};
use crate::{
    chess::{Pos, SIZE, Type},
    engine::{Engine, Move},
    robot::Robot,
};

// Application
const BACKGROUND: Color = Color::new(32, 32, 32, 255);
const BACKGROUND_PROMOTION: Color = Color::new(191, 175, 144, 255);

// Échiquier
const LIGHT: Color = Color::new(201, 185, 154, 255);
const DARK: Color = Color::new(56, 56, 56, 255);

// Pièces
const WHITE_PIECE: Color = Color::new(226, 222, 212, 255);
const BLACK_PIECE: Color = Color::new(68, 72, 76, 255);

// Interactions
const POSSIBLE: Color = Color::new(150, 145, 138, 160);

const SELECTED: Color = Color::new(172, 147, 112, 255);

const LAST_MOVE_FROM: Color = Color::new(117, 138, 96, 255);
const LAST_MOVE_TO: Color = Color::new(150, 156, 115, 255);

const PRE_SELECTED: Color = Color::new(115, 78, 85, 255);
const PRE_MOVE_FROM: Color = Color::new(135, 75, 80, 255);
const PRE_MOVE_TO: Color = Color::new(175, 95, 100, 255);

const CHECK: Color = Color::new(120, 72, 68, 255);
const CHECKMATE: Color = Color::new(72, 30, 36, 255);
const STALEMATE: Color = Color::new(119, 142, 158, 190);

// textes
const TEXT_PRIMARY: Color = Color::new(226, 222, 212, 255); // #E2DED4
const TEXT_SECONDARY: Color = Color::new(160, 158, 150, 255); // #A09E96
const TEXT_DISABLE: Color = Color::new(100, 100, 96, 255); // #646460

const POSSIBLE_PROMOTION: [Type; 4] = [Type::Queen, Type::Rook, Type::Bishop, Type::Knight];

pub struct RobotSetting {
    pub depth: u8,
    pub algorithm: TypeSearch,
    pub iterative: bool,
    pub durartion: Duration,
}

pub enum ResultGame {
    WhiteMat,
    BlackMat,
    Stalemate,
}

impl RobotSetting {
    pub fn new(depth: u8, algorithm: TypeSearch, iterative: bool, durartion: Duration) -> Self {
        Self {
            depth,
            algorithm,
            iterative,
            durartion,
        }
    }
}

pub struct Settings {
    f3: bool,
}

impl Settings {
    pub fn new(f3: bool) -> Self {
        Self { f3 }
    }
}

pub struct Window<'a> {
    chess: &'a mut Engine,
    width: i32,
    height: i32,
    pub rl: RaylibHandle,
    thrd: RaylibThread,
    textures: Vec<Texture2D>,
    sprite_size: i32,
    xstart_chess: i32,
    ystart_chess: i32,

    who_play: bool,
    ia_vs_ia: bool,
    ia_play: bool,

    select_cell: Option<Pos>,
    select_cell_move: Vec<Move>,

    pre_select_cell: Option<Pos>,
    pre_select_move: Option<Move>,
    pre_possible_move: Vec<Move>,

    pub if_prom_in_select: bool,
    promotion: Option<Type>,
    to_prom: Option<Pos>,
    last_mv: Option<Move>,
    r_settings: RobotSetting,
    settings: Settings,

    time_white: Duration,
    time_black: Duration,
    p_start: Instant,

    result_game: Option<ResultGame>,

    dyna_evaluation: f32,
    showed_eval: f32,
    min: u64,
    handle_robot: Option<JoinHandle<Option<Move>>>,

    handle_stockfish: Option<JoinHandle<std::io::Result<f32>>>,
    last_eval_halfmove: Option<u16>,
}

impl<'a> Window<'a> {
    pub fn new(
        chess: &'a mut Engine,
        width: i32,
        height: i32,
        ia_play: bool,
        ia_vs_ia: bool,
        r_settings: RobotSetting,
        settings: Settings,
        min: u64,
    ) -> Self {
        let (rl, thrd) = sola_raylib::init()
            .size(width, height)
            .title("Chess")
            .resizable()
            .build();

        let sprite_size =
            (((if width > height { height } else { width }) / 8) as f32 * 0.90) as i32;
        let xstart_chess = (width - sprite_size * 8) / 4;
        let ystart_chess = (height - (sprite_size * 8)) / 4;

        Self {
            chess,
            width,
            height,
            rl,
            thrd,
            textures: vec![],
            sprite_size,
            xstart_chess,
            ystart_chess,
            select_cell: None,
            select_cell_move: vec![],
            who_play: true,
            if_prom_in_select: false,
            promotion: None,
            to_prom: None,
            ia_play,
            last_mv: None,
            ia_vs_ia,
            r_settings,
            settings,
            handle_robot: None,
            min,
            time_black: Duration::new(60 * min, 0),
            time_white: Duration::new(60 * min, 0),
            p_start: Instant::now(),
            dyna_evaluation: 0.0f32,
            showed_eval: 0.0f32,
            result_game: None,
            pre_select_cell: None,
            pre_select_move: None,
            pre_possible_move: vec![],
            handle_stockfish: None,
            last_eval_halfmove: None,
        }
    }

    pub fn should_close(&self) -> bool {
        return self.rl.window_should_close();
    }

    pub fn set_fps(&mut self, fps: u32) {
        self.rl.set_target_fps(fps);
    }

    pub fn load_textures(&mut self) {
        self.textures.push(
            self.rl
                .load_texture(&self.thrd, "assets/king.png")
                .expect("Impossible de charger la texture"),
        );
        self.textures.push(
            self.rl
                .load_texture(&self.thrd, "assets/queen.png")
                .expect("Impossible de charger la texture"),
        );
        self.textures.push(
            self.rl
                .load_texture(&self.thrd, "assets/rook.png")
                .expect("Impossible de charger la texture"),
        );
        self.textures.push(
            self.rl
                .load_texture(&self.thrd, "assets/bishop.png")
                .expect("Impossible de charger la texture"),
        );
        self.textures.push(
            self.rl
                .load_texture(&self.thrd, "assets/knight.png")
                .expect("Impossible de charger la texture"),
        );
        self.textures.push(
            self.rl
                .load_texture(&self.thrd, "assets/pawn.png")
                .expect("Impossible de charger la texture"),
        );

        for texture in &self.textures {
            texture.set_texture_filter(&self.thrd, TextureFilter::TEXTURE_FILTER_BILINEAR);
        }
    }

    pub fn handler(&mut self, robot: &mut Robot, delta: f32) {
        if self.rl.is_window_resized() {
            self.width = self.rl.get_render_width();
            self.height = self.rl.get_render_height();
            self.sprite_size = (((if self.width > self.height {
                self.height
            } else {
                self.width
            }) / 8) as f32
                * 0.90) as i32;
            self.xstart_chess = (self.width - self.sprite_size * 8) / 4;
            self.ystart_chess = (self.height - (self.sprite_size * 8)) / 4;
        }

        if self.result_game.is_some() {
            if self.rl.is_key_pressed(sola_raylib::ffi::KeyboardKey::KEY_R) {
                self.restart();
                robot.tt.clear();
            }
            return;
        }

        if self.who_play == !self.chess.played && self.ia_play && !self.ia_vs_ia {
            if !self.chess.stalemate(self.who_play) && !self.chess.checkmate(self.who_play) {
                if self.handle_robot.is_none() {
                    self.handle_robot = Some(robot.search(
                        self.r_settings.depth,
                        self.r_settings.durartion,
                        &mut self.chess,
                        self.who_play,
                        self.r_settings.algorithm,
                        self.r_settings.iterative,
                    ));
                } else {
                    if self.handle_robot.as_ref().is_some_and(|h| h.is_finished()) {
                        if let Some(handle) = self.handle_robot.take() {
                            match handle.join() {
                                Ok(Some(mv)) => {
                                    self.chess.mv(&mv, self.who_play, true);
                                    self.last_mv = Some(mv);
                                    self.who_play = !self.who_play;
                                }
                                Ok(None) => (),
                                Err(_) => {
                                    std::eprintln!("Error in thread thinking during the thread")
                                }
                            }
                        }
                    }
                }
            }
        }

        if self.ia_vs_ia {
            if !self.chess.stalemate(self.who_play) && !self.chess.checkmate(self.who_play) {
                if self.handle_robot.is_none() {
                    self.handle_robot = Some(robot.search(
                        self.r_settings.depth,
                        self.r_settings.durartion,
                        &mut self.chess,
                        self.who_play,
                        self.r_settings.algorithm,
                        self.r_settings.iterative,
                    ));
                } else {
                    if self.handle_robot.as_ref().is_some_and(|h| h.is_finished()) {
                        if let Some(handle) = self.handle_robot.take() {
                            match handle.join() {
                                Ok(Some(mv)) => {
                                    self.chess.mv(&mv, self.who_play, true);
                                    self.last_mv = Some(mv);
                                    self.who_play = !self.who_play;
                                }
                                Ok(None) => (),
                                Err(_) => {
                                    std::eprintln!("Error in thread thinking during the thread")
                                }
                            }
                        }
                    }
                }
            }
        }

        if self.ia_play && !self.ia_vs_ia && self.who_play == self.chess.played {
            if let Some(mv) = self.pre_select_move.take() {
                self.play_if_legal(mv);
            }
        }

        self.handle_player_input();
        self.maj_evaluation(robot);

        if self.who_play == self.chess.played {
            if let Some(mv) = self.pre_select_move {
                self.to_prom = None;
                self.promotion = None;
                if self.pre_possible_move.contains(&mv) {
                    self.chess.mv(&mv, self.who_play, true);
                    self.who_play = !self.who_play;
                    self.last_mv = Some(mv);
                }
                self.pre_select_move = None;
                self.pre_select_cell = None;
                self.who_play = !self.who_play;
            }
        }

        if self.showed_eval != self.dyna_evaluation {
            let speed: f32 = 8.0;
            let alpha = 1.0 - (-speed * delta).exp();

            self.showed_eval += (self.dyna_evaluation - self.showed_eval) * alpha;

            if (self.dyna_evaluation - self.showed_eval).abs() < 0.001 {
                self.showed_eval = self.dyna_evaluation;
            }
            // self.showed_eval = Self::round(self.showed_eval, 2);
        }

        if self.who_play {
            self.time_white = self.time_white.saturating_sub(self.p_start.elapsed());
        } else {
            self.time_black = self.time_black.saturating_sub(self.p_start.elapsed());
        }
        self.p_start = Instant::now();

        if self.time_black.is_zero() && self.time_white.is_zero()
            || self.chess.stalemate(self.who_play)
        {
            self.result_game = Some(Stalemate);
        }

        if self.time_white.is_zero() || self.chess.checkmate(true) {
            self.result_game = Some(WhiteMat);
        }

        if self.time_black.is_zero() || self.chess.checkmate(false) {
            self.result_game = Some(BlackMat);
        }
    }

    fn maj_evaluation(&mut self, robot: &mut Robot) {
        if self
            .handle_stockfish
            .as_ref()
            .is_some_and(|h| h.is_finished())
        {
            let handle = self.handle_stockfish.take().unwrap();
            let result = handle.join();

            if self.last_eval_halfmove == Some(self.chess.halfmove) {
                match result {
                    Ok(Ok(v)) => {
                        let v = if self.chess.played { v } else { -v };
                        // println!("Stockfish evaluation: {}", v);

                        self.dyna_evaluation = Self::round(v, 3);
                    }

                    _ => {
                        self.dyna_evaluation = Self::round(
                            robot.evaluate(self.chess, self.chess.played)
                                - robot.evaluate(self.chess, !self.chess.played),
                            2,
                        );
                    }
                }
            }
        }

        if self.handle_stockfish.is_none() && self.last_eval_halfmove != Some(self.chess.halfmove) {
            let engine = (*self.chess).clone();

            self.last_eval_halfmove = Some(self.chess.halfmove);

            self.handle_stockfish = Some(std::thread::spawn(move || engine.stockfish_evaluate()));
        }
    }

    fn restart(&mut self) {
        self.chess.restart();
        self.select_cell = None;
        self.select_cell_move = vec![];
        self.who_play = true;
        self.if_prom_in_select = false;
        self.promotion = None;
        self.to_prom = None;
        self.handle_robot = None;
        self.time_black = Duration::new(60 * self.min, 0);
        self.time_white = Duration::new(60 * self.min, 0);
        self.p_start = Instant::now();
        self.dyna_evaluation = 0.0f32;
        self.showed_eval = 0.0f32;
        self.result_game = None;
        self.pre_select_cell = None;
        self.pre_select_move = None;
        self.last_mv = None;
        self.handle_stockfish = None;
        self.last_eval_halfmove = None;
    }

    pub fn round(value: f32, decimals: u32) -> f32 {
        let factor = 10.0_f32.powi(decimals as i32);
        (value * factor).round() / factor
    }

    pub fn render(&mut self, _: f32) {
        let mut buffer = self.rl.begin_drawing(&self.thrd);
        buffer.clear_background(BACKGROUND);

        // tmp
        let texture_size = 256;

        for i in 0..SIZE {
            buffer.draw_text(
                &(8 - i).to_string(),
                self.xstart_chess - (self.sprite_size as f32 * 0.6) as i32,
                i as i32 * self.sprite_size
                    + self.ystart_chess
                    + (self.sprite_size as f32 * 0.2) as i32,
                50,
                TEXT_SECONDARY,
            );

            for j in 0..SIZE {
                let look = Pos::is(i, j);
                let x = (j as i32 * self.sprite_size) + self.xstart_chess;
                let y = (i as i32 * self.sprite_size) + self.ystart_chess;

                let color_cell = if self.pre_select_cell.is_some_and(|p| p == look) {
                    PRE_SELECTED
                } else if self
                    .pre_select_move
                    .as_ref()
                    .is_some_and(|mv| mv.from == look)
                {
                    PRE_MOVE_FROM
                } else if self
                    .pre_select_move
                    .as_ref()
                    .is_some_and(|mv| mv.to == look)
                {
                    PRE_MOVE_TO
                } else {
                    Self::what_color_is_the_cell(
                        &look,
                        &self.select_cell,
                        &self.last_mv,
                        &mut *self.chess,
                    )
                };

                buffer.draw_rectangle(x, y, self.sprite_size, self.sprite_size, color_cell);

                if let Some(p) = self.chess.get(&look) {
                    let color_filter = if p.color { WHITE_PIECE } else { BLACK_PIECE };
                    let texture: &Texture2D = match p.kind {
                        crate::chess::Type::King => &self.textures[0],
                        crate::chess::Type::Queen => &self.textures[1],
                        crate::chess::Type::Rook => &self.textures[2],
                        crate::chess::Type::Bishop => &self.textures[3],
                        crate::chess::Type::Knight => &self.textures[4],
                        crate::chess::Type::Pawn => &self.textures[5],
                    };

                    buffer.draw_texture_pro(
                        texture,
                        Rectangle::new(0.0, 0.0, texture_size as f32, texture_size as f32),
                        Rectangle::new(
                            x as f32,
                            y as f32,
                            self.sprite_size as f32,
                            self.sprite_size as f32,
                        ),
                        Vector2::new(0.0, 0.0),
                        0.0,
                        color_filter,
                    );
                }

                if self.select_cell.is_some() {
                    if self
                        .select_cell_move
                        .iter()
                        .filter(|a| a.to == look)
                        .count()
                        > 0
                    {
                        buffer.draw_circle(
                            (j as i32 * self.sprite_size + self.xstart_chess)
                                + (self.sprite_size as f32 * 0.5f32) as i32,
                            ((i as i32 * self.sprite_size) + self.ystart_chess)
                                + (self.sprite_size as f32 * 0.5f32) as i32,
                            self.sprite_size as f32 * 0.2f32,
                            POSSIBLE,
                        );
                    }
                }
            }
        }
        for i in 0..8 {
            buffer.draw_text(
                &((b'a' + i) as char).to_string(),
                self.xstart_chess
                    + (self.sprite_size as f32 * 0.4) as i32
                    + self.sprite_size * i as i32,
                self.ystart_chess + self.sprite_size * 8 + self.sprite_size / 8,
                50,
                TEXT_SECONDARY,
            );
        }

        if self.if_prom_in_select {
            let width_rect = (self.sprite_size * 4 + self.sprite_size / 2)
                + (self.sprite_size as f32 * 0.3f32) as i32;
            let height_rect = self.sprite_size + self.sprite_size / 2;

            let x = (self.width / 2) - (width_rect / 2);
            let y = (self.height / 2) - (height_rect / 2);

            buffer.draw_rectangle(
                x - (self.sprite_size as f32 * 0.1f32) as i32,
                y - (self.sprite_size as f32 * 0.1f32) as i32,
                width_rect + (self.sprite_size as f32 * 0.2f32) as i32,
                height_rect + (self.sprite_size as f32 * 0.2f32) as i32,
                BACKGROUND,
            );
            buffer.draw_rectangle(x, y, width_rect, height_rect, BACKGROUND_PROMOTION);

            let player_color = if self.ia_play {
                self.chess.played
            } else {
                self.who_play
            };

            let tint_piece = if player_color {
                WHITE_PIECE
            } else {
                BLACK_PIECE
            };

            let mut j = 0.0f32;
            for tp in POSSIBLE_PROMOTION {
                let txtr = match tp {
                    Type::Queen => &self.textures[1],
                    Type::Rook => &self.textures[2],
                    Type::Bishop => &self.textures[3],
                    Type::Knight => &self.textures[4],
                    _ => todo!(),
                };
                buffer.draw_texture_pro(
                    txtr,
                    Rectangle::new(0.0, 0.0, texture_size as f32, texture_size as f32),
                    Rectangle::new(
                        x as f32 + self.sprite_size as f32 * 0.25f32 + j * self.sprite_size as f32,
                        y as f32 + self.sprite_size as f32 * 0.25f32,
                        self.sprite_size as f32,
                        self.sprite_size as f32,
                    ),
                    Vector2::zero(),
                    0.0f32,
                    tint_piece,
                );
                j += 1.1f32;
            }
        }

        // calcule height from self.dyna_evaluate
        let inf = 0.0f32;
        let sup = 1.0f32;
        let total_height = self.sprite_size * 8;
        let normalize_evaluate = Self::normalize(self.showed_eval, inf, sup, 5.0f32);
        let adverse_eval_h = (sup - normalize_evaluate) * total_height as f32;
        let my_eval_h = normalize_evaluate * total_height as f32;
        let (adverse_color, my_color) = if self.chess.played {
            (BLACK_PIECE, WHITE_PIECE)
        } else {
            (WHITE_PIECE, BLACK_PIECE)
        };

        buffer.draw_rectangle(
            self.xstart_chess - (self.sprite_size + self.sprite_size / 3),
            self.ystart_chess,
            self.sprite_size / 4,
            adverse_eval_h as i32,
            adverse_color,
        );
        buffer.draw_rectangle(
            self.xstart_chess - (self.sprite_size + self.sprite_size / 3),
            self.ystart_chess + adverse_eval_h as i32,
            self.sprite_size / 4,
            my_eval_h as i32,
            my_color,
        );

        let font_s = (self.sprite_size as f32 * 0.5f32) as i32;
        let txt = &format!("{:.2}", self.showed_eval);
        let text_width = buffer.measure_text(&txt, font_s);
        let x = ((self.sprite_size / 8) + self.xstart_chess
            - (self.sprite_size + self.sprite_size / 3))
            - text_width / 2;
        buffer.draw_text(
            txt,
            x,
            self.ystart_chess + (adverse_eval_h + my_eval_h + (self.width as f32) * 0.01f32) as i32,
            (self.sprite_size as f32 * 0.5f32) as i32,
            TEXT_PRIMARY,
        );

        let (my_time, ad_time) = if self.chess.played {
            (self.time_white.as_secs(), self.time_black.as_secs())
        } else {
            (self.time_black.as_secs(), self.time_white.as_secs())
        };

        buffer.draw_text(
            &format!("{}min {}s", ad_time / 60, ad_time % 60),
            self.xstart_chess + (self.sprite_size * 8 + self.sprite_size / 2),
            self.ystart_chess,
            font_s,
            TEXT_PRIMARY,
        );

        buffer.draw_text(
            &format!("{}min {}s", my_time / 60, my_time % 60),
            self.xstart_chess + (self.sprite_size * 8 + self.sprite_size / 2),
            self.ystart_chess
                + (adverse_eval_h + my_eval_h + (self.height as f32) * 0.01f32) as i32,
            font_s,
            TEXT_PRIMARY,
        );

        if let Some(res) = &self.result_game {
            let txt = match res {
                WhiteMat => "Black wins",
                BlackMat => "White wins",
                Stalemate => "Draw",
            };

            buffer.draw_text(
                &format!("Result:\n{}", txt),
                self.xstart_chess + (self.sprite_size * 8 + self.sprite_size / 8),
                ((self.height as f32) * 0.5f32) as i32,
                font_s,
                TEXT_SECONDARY,
            );
        }

        if self.settings.f3 {
            let mut knights = 0;
            let mut bishops = 0;
            let mut rooks = 0;
            let mut queens = 0;
            for i in 0..SIZE {
                for j in 0..SIZE {
                    let head = Pos::is(i, j);
                    if let Some(p) = self.chess.get(&head) {
                        match p.kind {
                            Type::Rook => rooks += 1,
                            Type::Knight => knights += 1,
                            Type::Bishop => bishops += 1,
                            Type::Queen => queens += 1,
                            _ => (),
                        }
                    }
                }
            }

            let material_phase = Robot::material_phase(knights, bishops, rooks, queens);
            let gp = GamePhase::new(material_phase, self.chess.halfmove);
            buffer.draw_text(&format!("op: {}", gp.opening), 0, 0, 20, TEXT_DISABLE);
            buffer.draw_text(&format!("mg: {}", gp.middlegame), 0, 20, 20, TEXT_DISABLE);
            buffer.draw_text(&format!("eg: {}", gp.endgame), 0, 40, 20, TEXT_DISABLE);
            buffer.draw_text(
                &format!("hm: {}", self.chess.halfmove),
                0,
                60,
                20,
                TEXT_DISABLE,
            );
        }

        let font_ss = (font_s as f32 * 0.50) as i32;
        let x = (self.width as f32 * 0.85) as i32;
        let spacing = font_ss * 3;
        let spacing_ = font_ss * 2;

        for (n, moves) in self.chess.history().chunks(2).enumerate() {
            let y = self.ystart_chess + n as i32 * font_ss;

            // Coup des Blancs
            buffer.draw_text(&format!("{}:", n), x, y, font_ss, TEXT_SECONDARY);
            buffer.draw_text(&moves[0], x + spacing_, y, font_ss, TEXT_SECONDARY);

            // Coup des Noirs, s'il existe
            if let Some(mv) = moves.get(1) {
                buffer.draw_text(mv, x + spacing_ + spacing, y, font_ss, TEXT_SECONDARY);
            }
        }

        // draw eating piece
        let mut black: Vec<&Piece> = self
            .chess
            .black
            ._eat
            .iter()
            .map(|(piece, _)| piece)
            .collect();

        let mut white: Vec<&Piece> = self
            .chess
            .white
            ._eat
            .iter()
            .map(|(piece, _)| piece)
            .collect();

        black.sort_unstable_by_key(|p| p.kind);
        white.sort_unstable_by_key(|p| p.kind);

        let spacing = self.sprite_size as f32 * 0.2;

        let x = self.xstart_chess as f32 + self.sprite_size as f32 * 8.2;

        let groups = [
            (black, self.height as f32 * 0.1),
            (white, self.height as f32 * 0.8),
        ];

        let group_spacing = spacing * 0.90;

        for (pieces, y) in groups {
            let mut offset = 0.0;
            let mut last_kind: Option<Type> = None;

            for piece in pieces {
                if last_kind.is_some_and(|kind| kind != piece.kind) {
                    offset += group_spacing;
                }

                let texture = match piece.kind {
                    Type::King => &self.textures[0],
                    Type::Queen => &self.textures[1],
                    Type::Rook => &self.textures[2],
                    Type::Bishop => &self.textures[3],
                    Type::Knight => &self.textures[4],
                    Type::Pawn => &self.textures[5],
                };

                let color = if piece.color {
                    WHITE_PIECE
                } else {
                    BLACK_PIECE
                };

                buffer.draw_texture_pro(
                    texture,
                    Rectangle::new(0.0, 0.0, texture_size as f32, texture_size as f32),
                    Rectangle::new(
                        x + offset,
                        y,
                        self.sprite_size as f32 * 0.6,
                        self.sprite_size as f32 * 0.6,
                    ),
                    Vector2::zero(),
                    0.0f32,
                    color,
                );

                offset += spacing;
                last_kind = Some(piece.kind);
            }
        }
    }

    pub fn normalize(value: f32, inf: f32, sup: f32, scale: f32) -> f32 {
        assert!(sup > inf);
        assert!(scale > 0.0);

        let normalized = (value / scale).atan() / std::f32::consts::PI + 0.5;

        inf + normalized * (sup - inf)
    }

    fn what_color_is_the_cell(
        whr: &Pos,
        selc: &Option<Pos>,
        last: &Option<Move>,
        chess: &mut Engine,
    ) -> Color {
        // check if last move

        if let Some(p) = chess.get(whr) {
            if selc.is_some_and(|from| from == *whr) {
                return SELECTED;
            }

            match p.kind {
                Type::King => {
                    if chess.stalemate(p.color) {
                        return STALEMATE;
                    }
                    if chess.checkmate(p.color) {
                        return CHECKMATE;
                    }
                    if chess.check(p.color) {
                        return CHECK;
                    }
                }
                _ => (),
            }
        }
        if last.is_some_and(|mv| mv.from == *whr) {
            return LAST_MOVE_FROM;
        }

        if last.is_some_and(|mv| mv.to == *whr) {
            return LAST_MOVE_TO;
        }
        // check if stalemate checkmate mate

        // even white
        if (whr.i + whr.j) % 2 == 0 {
            LIGHT
        } else {
            DARK
        }
    }

    fn play_if_legal(&mut self, mv: Move) -> bool {
        if !self
            .chess
            .get(&mv.from)
            .is_some_and(|p| p.color == self.who_play)
        {
            return false;
        }

        let legal_moves = self.chess.moves(&mv.from, false);

        if !legal_moves.contains(&mv) {
            return false;
        }

        self.chess.mv(&mv, self.who_play, true);
        self.last_mv = Some(mv);
        self.who_play = !self.who_play;

        true
    }

    fn submit_player_move(&mut self, mv: Move) {
        self.select_cell = None;
        self.select_cell_move.clear();

        self.pre_select_cell = None;
        self.pre_select_move = None;

        self.if_prom_in_select = false;
        self.to_prom = None;

        if self.ia_play && self.who_play != self.chess.played {
            self.pre_select_move = Some(mv);
        } else {
            self.play_if_legal(mv);
        }
    }

    fn handle_player_input(&mut self) {
        if self.ia_vs_ia {
            return;
        }

        if self
            .rl
            .is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT)
        {
            self.pre_select_cell = None;
            self.pre_select_move = None;

            self.select_cell = None;
            self.select_cell_move.clear();

            self.if_prom_in_select = false;
            self.to_prom = None;

            return;
        }

        let premove = self.ia_play && self.who_play != self.chess.played;

        let player_color = if self.ia_play {
            self.chess.played
        } else {
            self.who_play
        };

        if !premove && !self.if_prom_in_select {
            if let Some(from) = self.pre_select_cell.take() {
                if self
                    .chess
                    .get(&from)
                    .is_some_and(|p| p.color == player_color)
                {
                    self.select_cell = Some(from);
                    self.select_cell_move = self.chess.moves(&from, false);
                }
            }
        }

        if !self
            .rl
            .is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
        {
            return;
        }

        let mouse = self.rl.get_mouse_position();

        if self.sprite_size <= 0 {
            return;
        }

        let size = self.sprite_size as f32;

        if self.if_prom_in_select {
            let width_rect = (self.sprite_size * 4 + self.sprite_size / 2) + (size * 0.3) as i32;

            let height_rect = self.sprite_size + self.sprite_size / 2;

            let x = (self.width / 2) - (width_rect / 2);
            let y = (self.height / 2) - (height_rect / 2);

            for j in 0..4 {
                let px = x as f32 + size * 0.25 + j as f32 * size * 1.1;

                let py = y as f32 + size * 0.25;

                if mouse.x >= px && mouse.x < px + size && mouse.y >= py && mouse.y < py + size {
                    let from = self.pre_select_cell.or(self.select_cell);

                    if let (Some(from), Some(to)) = (from, self.to_prom) {
                        let mv = Move {
                            from,
                            to,
                            prom: Some(POSSIBLE_PROMOTION[j]),
                        };

                        self.submit_player_move(mv);
                    }

                    return;
                }
            }

            return;
        }

        let x = mouse.x - self.xstart_chess as f32;
        let y = mouse.y - self.ystart_chess as f32;

        let board_size = size * SIZE as f32;

        if x < 0.0 || y < 0.0 || x >= board_size || y >= board_size {
            return;
        }

        let i = (y / size) as i8;
        let j = (x / size) as i8;

        let look = Pos::is(i, j);

        let own_piece = self
            .chess
            .get(&look)
            .is_some_and(|p| p.color == player_color);

        if own_piece {
            if premove {
                self.pre_select_move = None;
                self.pre_select_cell = Some(look);
            } else {
                self.select_cell = Some(look);
                self.select_cell_move = self.chess.moves(&look, false);
            }

            return;
        }

        let from = if premove {
            self.pre_select_cell
        } else {
            self.select_cell
        };

        let Some(from) = from else {
            return;
        };

        if !premove && !self.select_cell_move.iter().any(|mv| mv.to == look) {
            self.select_cell = None;
            self.select_cell_move.clear();

            return;
        }

        let promotion_rank = if player_color { 0 } else { SIZE - 1 };

        let needs_promotion =
            self.chess.get(&from).is_some_and(|p| p.kind == Type::Pawn) && look.i == promotion_rank;

        if needs_promotion {
            self.if_prom_in_select = true;
            self.to_prom = Some(look);

            return;
        }

        let mv = Move {
            from,
            to: look,
            prom: None,
        };

        self.submit_player_move(mv);
    }
}
