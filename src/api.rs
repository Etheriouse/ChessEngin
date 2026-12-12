use rayon::ThreadPool;
use std::{
    sync::{Arc, Mutex},
    thread::JoinHandle,
};

use crate::{
    chess::Pos,
    config::Config,
    engine::{Engine, Move, Notation},
    robot::Robot,
};

#[derive(uniffi::Object)]
pub struct Api {
    state: Mutex<ApiState>,
    tp: Arc<ThreadPool>,
}

struct ApiState {
    chess: Engine,
    robot: Robot,
    handle: Option<JoinHandle<Option<Move>>>,
    conf: Config,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum ApiErr {
    #[error("Unable to create a pool threads")]
    ThreadPoolCreation,

    #[error("Unable to found a piece to the position wanted")]
    PieceNotFound,

    #[error("Unable to undo a move, there is no move played before")]
    NoUndoFirstMove,

    #[error("The given fen is incorrect")]
    IncorectFen,

    #[error("No search was run befoire")]
    NoSearchRun,
}

#[uniffi::export]
impl Api {
    #[uniffi::constructor]
    pub fn new(conf: Config) -> Result<Self, ApiErr> {
        let cores = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1)
            .min(conf.threads as usize)
            .max(1);

        let threads = cores.saturating_sub(1).max(1);

        println!("Threads disponibles : {}", cores);
        println!("{}", cores.saturating_sub(1).max(1));

        let tp = Arc::new(
            rayon::ThreadPoolBuilder::new()
                .num_threads(threads)
                .build()
                .map_err(|_| ApiErr::ThreadPoolCreation)?,
        );

        Ok(Self {
            state: Mutex::new(ApiState {
                chess: Engine::classic(true),
                robot: Robot::new(
                    conf.evaluation_function,
                    conf.depth_of_quiesearch,
                    conf.transposition_table_size_by_pow_2,
                    conf.bucket_size,
                ),
                conf,
                handle: None,
            }),
            tp,
        })
    }

    pub fn new_game(&self) {
        self.state.lock().unwrap().chess.restart();
    } //Nouvelle partie

    pub fn get_state(&self) -> Vec<i8> {
        self.state
            .lock()
            .unwrap()
            .chess
            .board
            .map(|cell| {
                if let Some(p) = cell {
                    (if p.color { -1 } else { 1 })
                        * match p.kind {
                            crate::chess::Type::King => 6,
                            crate::chess::Type::Queen => 5,
                            crate::chess::Type::Rook => 4,
                            crate::chess::Type::Knight => 3,
                            crate::chess::Type::Bishop => 2,
                            crate::chess::Type::Pawn => 1,
                        } as i8
                } else {
                    0 as i8
                }
            })
            .to_vec()
    } //Récupérer l'état complet

    pub fn get_legal_moves(&self, white: bool) -> Vec<Move> {
        self.state.lock().unwrap().chess.legal_moves(white, false)
    } //Tous les coups légaux

    pub fn get_legal_moves_from(&self, from: Pos) -> Vec<Move> {
        self.state.lock().unwrap().chess.moves(&from, false)
    } //	Coups possibles d'une pièce

    pub fn play_move(&self, mv: Move) -> Result<(), ApiErr> {
        self.state.lock().unwrap().chess.move_piece(mv)
    } //Jouer un coup

    pub fn undo(&self) -> Result<(), ApiErr> {
        self.state.lock().unwrap().chess.undo()
    } //Annuler un coup

    pub fn load_fen(&self, fen: String) -> Result<(), ApiErr> {
        self.state.lock().unwrap().chess.load_fen(&fen)
    } //Charger une position

    pub fn get_fen(&self) -> String {
        self.state.lock().unwrap().chess.to_fen()
    } //Exporter une position

    pub fn get_pgn(&self) -> String {
        self.state.lock().unwrap().chess.get_pgn()
    } //Exporter une partie

    pub fn get_history(&self, notation: Notation) -> Vec<String> {
        self.state.lock().unwrap().chess.history(notation)
    } //Historique des coups

    pub fn search(&self, white: bool) {
        let chess = &mut self.state.lock().unwrap().chess;
        let conf = &self.state.lock().unwrap().conf;
        self.state.lock().unwrap().handle = Some(
            self.state
                .lock()
                .unwrap()
                .robot
                .infinite_iterative_deepening(chess, white, conf.search, &self.tp),
        );
    } //Chercher le meilleur coup

    pub fn stop_search(&self) -> Result<Option<Move>, ApiErr> {
        if let Some(handle) = self.state.lock().unwrap().handle.take() {
            Ok(self.state.lock().unwrap().robot.stop_infinite(handle))
        } else {
            Err(ApiErr::NoSearchRun)
        }
    } //Interrompre la recherche

    pub fn set_config(&self, config: Config) {
        self.state.lock().unwrap().conf = config;
    } //Configurer le moteur

    pub fn get_config(&self) -> Config {
        self.state.lock().unwrap().conf.clone()
    } //Récupérer sa configuration
}

// [lib]
// name = "aya_engine"
// crate-type = ["cdylib", "staticlib"]

// [dependencies]
// uniffi = "0.29.4"
