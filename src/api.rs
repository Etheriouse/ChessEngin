use crate::{config::Config, engine::{Engine, Move}, robot::Robot};

#[derive(uniffi::Record)]
use crate::{chess::{Pos, Type}, engine::{Move}, config::Config};

uniffi::setup_scaffolding!();

#[derive(uniffi::Object)]
pub struct Api {
    chess: Engine,
    robot: Robot,
    conf: Config,
}

#[uniffi::export]
impl Api {

    #[uniffi::constructor]
    pub fn new(conf: Config) -> Self {
        Self {
            chess: Engine::classic(true),
            robot: Robot::level(
                conf.game.ia_level,
                conf.engine.max_depth_quies,
                conf.game.tt_pow,
                conf.game.bucket_size,
            ),
            conf
        }
    }

    pub fn new_game(&mut self) {
        self.chess.restart();
    } //Nouvelle partie

    pub fn get_state(&self) -> [i8; 64] {
        self.chess.board.map(|cell| {
            if let Some(p) = cell {
                (if p.color {-1} else {1} ) * match p.kind {
                    crate::chess::Type::King => 6,
                    crate::chess::Type::Queen => 5,
                    crate::chess::Type::Rook => 4,
                    crate::chess::Type::Knight => 3,
                    crate::chess::Type::Bishop => 2,
                    crate::chess::Type::Pawn => 1,
                }
            } else {
                0
            }
        })
    } //Récupérer l'état complet

    pub fn get_legal_moves(&mut self, white: bool) -> Vec<Move> {
        self.chess.legal_moves(white, false)
    } //Tous les coups légaux

    pub fn get_legal_moves_from(&mut self, from: Pos) -> Vec<Move> {
        self.chess.moves(&from, false)
    } //	Coups possibles d'une pièce

    pub fn play_move(&mut self, mv: Move) {
        self.chess.move_piece(mv);
    } //Jouer un coup
    
    pub fn undo() {

    } //Annuler un coup
    
    pub fn load_fen(&mut self, fen: String) {

    } //Charger une position
    
    pub fn get_fen() -> String {
        
    } //Exporter une position
    
    pub fn get_pgn() -> String {

    } //Exporter une partie
    
    pub fn get_history(&self, notation: Notation) -> Vec<String> {
        self.chess.history(notation)
    } //Historique des coups
    
    pub fn search() {} //Chercher le meilleur coup
    
    pub fn stop_search() {} //Interrompre la recherche
    
    pub fn set_config(&mut self, config: Config) {
        self.conf = config;
    } //Configurer le moteur
    
    pub fn get_config(&self) -> Config {
        self.conf.clone()
    } //Récupérer sa configuration
}

// [lib]
// name = "aya_engine"
// crate-type = ["cdylib", "staticlib"]

// [dependencies]
// uniffi = "0.29.4"
