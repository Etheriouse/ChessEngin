use std::{eprintln, io, println, time::Duration};

use crate::{config::Config, engin::Engin, robot::Robot};

// GUI → Engine
//     uci
//     isready
//     ucinewgame
//     position startpos
//     position fen
//     position ... moves
//     go depth
//     go movetime
//     go wtime btime winc binc
//     go infinite
//     stop
//     quit

// Engine → GUI
//     id name
//     id author
//     uciok
//     readyok
//     bestmove
//     info depth
//     info score cp
//     info score mate
//     info nodes
//     info nps
//     info time
//     info pv

pub struct UniversalChessInterface {
    ia: Robot,
    chess: Engin,
}

impl UniversalChessInterface {
    pub fn run(config: Config) {
        // let r_settings = RobotSetting::new(config.engin.depth, config.engin.search);

        let mut uci = UniversalChessInterface::new(
            Robot::level(config.game.ia_level, config.engin.max_depth_quies),
            Engin::classic(config.game.played),
        );
        uci.run_uci();
    }

    fn new(ia: Robot, chess: Engin) -> Self {
        Self { ia, chess }
    }

    fn run_uci(&mut self) {
        loop {
            let mut buf = String::new();
            let res = io::stdin().read_line(&mut buf);
            match res {
                Err(_) => eprintln!("error while reading line uci"),
                _ => (),
            }

            if self.decrypt_cmd(&buf.trim()) {
                break;
            }
        }
    }

    fn decrypt_cmd(&mut self, cmd: &str) -> bool {
        match cmd {
            "quit" => return true,
            "uci" => println!("uciok"),
            "ucinewgame" => self.chess.restart(),
            "isready" => println!("readyok"),
            "stop" => {
                std::thread::sleep(Duration::new(5, 0));
                // self.ia.stop(); todo
            }
            s => {
                if s.contains("setoption") {
                    let str: Vec<&str> = s.split(" ").collect();
                    self.set(str[2], str[4]);
                }
                if s.contains("position") {
                    let str: Vec<&str> = s.split(" ").collect();
                    self.pos(str[2], str[4]);
                }
                if s.contains("go") {
                    self.go();
                }
            }
        }
        false
    }

    fn set(&mut self, id: &str, value: &str) {
        match id {
            "Threads" => {
                let x = value.parse::<usize>();
                if x.is_err() {
                    eprintln!("Cannot parse value {} for setoption {}", value, id);
                }
                let cores = std::thread::available_parallelism()
                    .unwrap()
                    .get()
                    .max(x.unwrap());

                rayon::ThreadPoolBuilder::new()
                    .num_threads(cores.saturating_sub(1).max(1))
                    .build_global()
                    .unwrap();
            }
            _ => (),
        }
    }

    fn pos(&mut self, id: &str, value: &str) {
        match id {
            "startpos" => self.chess.restart(),
            _ => ()
        }
    }

    fn go(&mut self) {}
}
