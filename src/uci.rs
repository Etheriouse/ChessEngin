use std::io::{self, BufRead, Write};

use crate::{
    chess::Type,
    config::Config,
    engine::{Engine, Move},
    robot::{Robot, TypeSearch},
};

pub struct UniversalChessInterface {
    ia: Robot,
    chess: Engine,
    depth: u8,
    algorithm: TypeSearch,
    position_valid: bool,
}

impl UniversalChessInterface {
    pub fn run(config: Config) {
        let algorithm = config.engine.search;
        assert!(
            !matches!(algorithm, TypeSearch::ZobristHashing | TypeSearch::TranspositionTable),
            "Algorithme de recherche non implemente"
        );

        let mut uci = Self {
            ia: Robot::level(config.game.ia_level, config.engine.max_depth_quies),
            chess: Engine::classic(true),
            depth: (config.engine.depth as usize).clamp(1, u8::MAX as usize) as u8,
            algorithm,
            position_valid: true,
        };
        uci.run_uci();
    }

    fn run_uci(&mut self) {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            let args: Vec<&str> = line.split_whitespace().collect();

            match args.as_slice() {
                ["uci"] => {
                    println!("id name {}", "AyaEngin");
                    println!("id author {}", "zezeriouze");
                    println!("uciok");
                }
                ["isready"] => println!("readyok"),
                ["ucinewgame"] => {
                    self.chess = Engine::classic(true);
                    self.position_valid = true;
                }
                ["position", "startpos"] => self.position(&[]),
                ["position", "startpos", "moves", moves @ ..] => self.position(moves),
                // Certains gestionnaires envoient la FEN initiale plutot que startpos.
                ["position", "fen", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR", "w", "KQkq", "-", "0", "1"] => self.position(&[]),
                ["position", "fen", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR", "w", "KQkq", "-", "0", "1", "moves", moves @ ..] => self.position(moves),
                ["position", ..] => {
                    self.position_valid = false;
                    eprintln!("Position UCI non prise en charge : {line}");
                }
                ["go"] => self.go(self.depth),
                ["go", rest @ ..] => {
                    let depth = rest.windows(2)
                        .find(|pair| pair[0] == "depth")
                        .and_then(|pair| pair[1].parse::<u8>().ok())
                        .filter(|&d| d > 0);
                    if let Some(depth) = depth {
                        self.go(depth);
                    } else {
                        eprintln!("Seule la recherche a profondeur fixe est disponible : {line}");
                        println!("bestmove 0000");
                    }
                }
                ["stop"] | ["setoption", ..] => (),
                ["quit"] => break,
                _ => (),
            }

            if io::stdout().flush().is_err() {
                break;
            }
        }
    }

    fn position(&mut self, moves: &[&str]) {
        self.chess = Engine::classic(true);
        self.position_valid = true;

        for &text in moves {
            let camp = self.chess.played;
            let mv = self.chess.legal_moves(camp, false)
                .into_iter()
                .find(|mv| Self::move_to_uci(mv) == text);

            let Some(mv) = mv else {
                eprintln!("Coup UCI illegal ou non implemente : {text}");
                self.position_valid = false;
                return;
            };

            // Engine::mv ne change pas played. Le hash calcule par mv doit
            // correspondre a la position obtenue, avec le prochain camp au trait.
            self.chess.played = !camp;
            self.chess.mv(&mv, camp, false);
        }
    }

    fn go(&mut self, depth: u8) {
        if !self.position_valid {
            println!("bestmove 0000");
            return;
        }

        let camp = self.chess.played;
        let mut chess = self.chess.clone();
        let mut ia = self.ia;

        // Appels directs : Robot::search affiche des logs non UCI sur stdout.
        let best = match self.algorithm {
            TypeSearch::Minmax => ia.minmax(depth, &mut chess, camp),
            TypeSearch::AlphaBeta => ia.alpha_beta(depth, &mut chess, camp),
            TypeSearch::Orderring => ia.orderring(depth, &mut chess, camp),
            TypeSearch::Quiesearch => ia.quiescence(depth, 0, &mut chess, camp),
            _ => unreachable!(),
        };

        match best {
            Some(mv) => println!("bestmove {}", Self::move_to_uci(&mv)),
            None => println!("bestmove 0000"),
        }
    }

    fn move_to_uci(mv: &Move) -> String {
        let mut text = format!("{}{}", mv.from, mv.to);
        match mv.prom {
            Some(Type::Queen) => text.push('q'),
            Some(Type::Rook) => text.push('r'),
            Some(Type::Bishop) => text.push('b'),
            Some(Type::Knight) => text.push('n'),
            _ => (),
        }
        text
    }
}