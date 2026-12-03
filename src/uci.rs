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
            Robot::level(config.game.ia_level),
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
                    self.set(str[1], str[2], str[3]);
                }
                if s.contains("position") {
                    self.pos();
                }
                if s.contains("go") {
                    self.go();
                }
            }
        }
        false
    }

    fn set(&mut self, name: &str, id: &str, value: &str) {

    }

    fn pos(&mut self) {}

    fn go(&mut self) {}
}
