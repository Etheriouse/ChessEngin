use std::{
    io::{self, BufRead, Write},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use crate::{
    chess::Type,
    config::Config,
    engine::{Engine, Move},
    robot::{Robot, TypeSearch},
};

struct ActiveSearch {
    stop: Arc<AtomicBool>,
    // true si la recherche a fini sans interruption potentiellement dangereuse.
    handle: JoinHandle<bool>,
}

pub struct UniversalChessInterface {
    config: Config,
    chess: Engine,
    position_valid: bool,
    active_search: Option<ActiveSearch>,
    // Le Robot persistant possede la TT partagee entre les go.
    ia: Option<Robot>,
    tt_camp: Option<bool>,
    position_moves: Vec<String>,
}

impl UniversalChessInterface {
    pub fn run(config: Config) {
        let mut uci = Self {
            config,
            chess: Engine::classic(true),
            position_valid: true,
            active_search: None,
            ia: None,
            tt_camp: None,
            position_moves: Vec::new(),
        };
        uci.run_uci();
    }

    fn run_uci(&mut self) {
        for line in io::stdin().lock().lines() {
            let Ok(line) = line else { break };
            let args: Vec<&str> = line.split_whitespace().collect();

            match args.as_slice() {
                ["uci"] => {
                    println!("id name AyaEngin");
                    println!("id author zezeriouze");
                    println!(
                        "option name EvalLevel type spin default {} min 1 max 6",
                        self.config.game.ia_level.clamp(1, 6)
                    );
                    println!("option name Clear Hash type button");
                    println!("uciok");
                }
                ["isready"] => println!("readyok"),
                ["ucinewgame"] => {
                    self.stop_search();
                    self.clear_tt();
                    self.position_moves.clear();
                    self.chess = Engine::classic(true);
                    self.position_valid = true;
                }
                ["setoption", "name", "EvalLevel", "value", level] => {
                    if let Ok(level) = level.parse::<u8>() {
                        if (1..=6).contains(&level) {
                            self.stop_search();
                            if self.config.game.ia_level != level {
                                self.config.game.ia_level = level;
                                self.clear_tt();
                            }
                        }
                    }
                }
                ["setoption", "name", "Clear", "Hash"] => {
                    self.stop_search();
                    self.clear_tt();
                }
                ["position", "startpos"] => self.position(&[]),
                ["position", "startpos", "moves", moves @ ..] => self.position(moves),
                ["position", "fen", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR", "w", "KQkq", "-", "0", "1"] => self.position(&[]),
                ["position", "fen", "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR", "w", "KQkq", "-", "0", "1", "moves", moves @ ..] => self.position(moves),
                ["position", ..] => {
                    self.stop_search();
                    self.position_valid = false;
                    self.clear_tt();
                    self.position_moves.clear();
                    eprintln!("Position UCI non prise en charge : {line}");
                }
                ["go", args @ ..] => self.go(args),
                ["stop"] => self.stop_search(),
                ["quit"] => {
                    self.stop_search();
                    break;
                }
                _ => (),
            }

            if io::stdout().flush().is_err() {
                break;
            }
        }
        self.stop_search();
    }

    fn position(&mut self, moves: &[&str]) {
        self.stop_search();

        // Une autre variante ou un retour en arriere ne prolonge pas
        // la partie precedente. Ne pas reutiliser sa TT.
        let same_game = moves.len() >= self.position_moves.len()
            && self.position_moves.iter().zip(moves.iter())
                .all(|(old, new)| old.as_str() == *new);
        if !same_game || !self.position_valid {
            self.clear_tt();
        }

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
                self.clear_tt();
                self.position_moves.clear();
                return;
            };

            // Engine::mv ne modifie pas played. Le hash de ton moteur
            // utilise halfmove, que do_mv met deja a jour.
            self.chess.played = !camp;
            self.chess.mv(&mv, camp, false);
        }
        self.position_moves = moves.iter().map(|m| (*m).to_owned()).collect();
    }

    fn clear_tt(&mut self) {
        self.ia = None;
        self.tt_camp = None;
    }

    fn stop_search(&mut self) {
        if let Some(search) = self.active_search.take() {
            search.stop.store(true, Ordering::SeqCst);
            match search.handle.join() {
                Ok(true) => (),
                // tt_quiesearch peut enregistrer des bornes apres stop.
                // Sans modifier robot.rs, on doit jeter cette TT.
                Ok(false) => self.clear_tt(),
                Err(_) => {
                    self.clear_tt();
                    eprintln!("Erreur dans le thread de recherche UCI");
                }
            }
        }
    }

    fn go(&mut self, args: &[&str]) {
        self.stop_search();

        if !self.position_valid {
            Self::print_bestmove(None);
            return;
        }

        if args.iter().any(|arg| {
            matches!(*arg, "nodes" | "mate" | "searchmoves" | "ponder")
        }) {
            eprintln!("Limite UCI non prise en charge");
            Self::print_bestmove(None);
            return;
        }

        let camp = self.chess.played;
        let read_arg = |name: &str| -> Option<u64> {
            args.windows(2)
                .find(|pair| pair[0] == name)
                .and_then(|pair| pair[1].parse::<u64>().ok())
        };

        let depth = read_arg("depth").map(|d| d.clamp(1, u8::MAX as u64) as u8);
        let infinite = args.contains(&"infinite");
        let movetime = read_arg("movetime");
        let remaining_time = if camp { read_arg("wtime") } else { read_arg("btime") };
        let increment = if camp { read_arg("winc") } else { read_arg("binc") }
            .unwrap_or(0);
        let moves_to_go = read_arg("movestogo").unwrap_or(30).max(1);

        let mut time_limit = movetime.or_else(|| {
            remaining_time.map(|remaining| {
                let available = remaining.saturating_sub(50).max(1);
                let target = (remaining / moves_to_go)
                    .saturating_add(increment.saturating_mul(3) / 4);
                target.clamp(1, available)
            })
        });

        if depth.is_none() && time_limit.is_none() && !infinite
            && self.config.engine.iterative_deepening
        {
            time_limit = Some(self.config.engine.duration);
        }

        let iterative = self.config.engine.iterative_deepening
            || time_limit.is_some() || infinite;
        let max_depth = depth.unwrap_or_else(|| {
            if time_limit.is_some() || infinite {
                u8::MAX
            } else {
                self.config.engine.depth.max(1)
            }
        });
        let wait_for_stop = infinite && depth.is_none() && time_limit.is_none();

        let which = self.config.engine.search;
        // Les scores TT sont relatifs au camp racine : ne jamais
        // reutiliser la table si le camp change.
        if self.ia.is_none() || self.tt_camp != Some(camp) {
            self.ia = Some(Robot::level(
                self.config.game.ia_level,
                self.config.engine.max_depth_quies,
                self.config.game.tt_pow,
                self.config.game.bucket_size
            ));
            self.tt_camp = Some(camp);
        }
        // Robot::clone partage la TT (Arc), sans dupliquer les entrees.
        let mut search = self.ia.as_ref().unwrap().clone();
        let mut engine = self.chess.clone();

        // Un signal neuf pour chaque go. Ne jamais le remettre a false
        // apres avoir demarre le thread : stop pourrait deja etre arrive.
        let stop = Arc::new(AtomicBool::new(false));
        let thread_stop = Arc::clone(&stop);

        let handle = thread::spawn(move || {
            let start = Instant::now();

            // Equivalent UCI du timer de Robot::iterative_deepening.
            // recv_timeout permet de l'annuler si la recherche finit avant.
            let timer = time_limit.map(|ms| {
                let timer_stop = Arc::clone(&thread_stop);
                let (tx, rx) = mpsc::channel::<()>();
                let budget = Duration::from_millis(ms);
                let remaining = budget.saturating_sub(start.elapsed());
                let handle = thread::spawn(move || {
                    if matches!(rx.recv_timeout(remaining), Err(mpsc::RecvTimeoutError::Timeout)) {
                        timer_stop.store(true, Ordering::SeqCst);
                    }
                });
                (tx, handle)
            });

            // Meme TT entre les go compatibles et entre les iterations.
            // Nouveau signal stop et nouvelle generation pour chaque go.
            search.stop = Arc::clone(&thread_stop);
            search.tt.next_generation();
            search.reset_stats();

            // Si stop arrive avant la premiere profondeur, il faut tout de
            // meme retourner un coup legal, sauf en position terminale.
            let fallback = engine.legal_moves(camp, false).into_iter().next();
            let bestmove = if fallback.is_none() {
                None
            } else if iterative {
                Self::iterative_deepening_uci(&mut search, &mut engine, camp, which, max_depth, start)
            } else {
                Self::search_uci(&mut search, &mut engine, camp, which, max_depth, start)
            };

            // Capturer avant l'attente de stop de go infinite : un stop
            // apres la fin du calcul ne contamine pas la TT.
            let tt_reusable = !thread_stop.load(Ordering::SeqCst);

            if wait_for_stop {
                while !thread_stop.load(Ordering::SeqCst) {
                    thread::sleep(Duration::from_millis(5));
                }
            }

            if let Some((tx, handle)) = timer {
                let _ = tx.send(());
                let _ = handle.join();
            }

            Self::print_bestmove(bestmove.or(fallback));
            tt_reusable
        });

        self.active_search = Some(ActiveSearch { stop, handle });
    }

    // Reprend Robot::search_ sans son thread supplementaire ni ses logs.
    fn search_uci(
        search: &mut Robot,
        engine: &mut Engine,
        camp: bool,
        which: TypeSearch,
        depth: u8,
        start: Instant,
    ) -> Option<Move> {
        if search.stop.load(Ordering::SeqCst) {
            return None;
        }

        let bm = Self::search_depth(search, engine, camp, which, depth);

        if search.stop.load(Ordering::SeqCst) {
            return None;
        }

        if let Some(mv) = &bm {
            Self::print_info(depth, start.elapsed(), mv);
        }
        bm
    }

    // Meme boucle que Robot::iterative_deepening, adaptee aux limites UCI.
    // Le timer est gere par go(), le signal stop est deja partage.
    fn iterative_deepening_uci(
        search: &mut Robot,
        engine: &mut Engine,
        camp: bool,
        which: TypeSearch,
        max_depth: u8,
        start: Instant,
    ) -> Option<Move> {
        let mut bestmove = None;
        let mut depth = 1u8;

        loop {
            if search.stop.load(Ordering::SeqCst) {
                break;
            }

            let bm = Self::search_depth(search, engine, camp, which, depth);

            // Identique a ton moteur : ne jamais garder une iteration arretee.
            if search.stop.load(Ordering::SeqCst) {
                break;
            }

            if bm.is_none() {
                break;
            }

            bestmove = bm;
            if let Some(mv) = &bestmove {
                Self::print_info(depth, start.elapsed(), mv);
            }

            // Respecte go depth et evite le debordement de u8.
            if depth >= max_depth {
                break;
            }
            depth += 1;
        }

        bestmove
    }

    // Exactement les appels de Robot::search_ / iterative_deepening.
    // Aucun changement aux algorithmes, a l'evaluation, a Rayon ou a la TT.
    fn search_depth(
        search: &mut Robot,
        engine: &mut Engine,
        camp: bool,
        which: TypeSearch,
        depth: u8,
    ) -> Option<Move> {
        match which {
            TypeSearch::Minmax => search.minmax(depth, engine, camp),
            TypeSearch::AlphaBeta => search.alpha_beta(depth, engine, camp),
            TypeSearch::Orderring => search.orderring(depth, engine, camp),
            TypeSearch::Quiesearch => search.quiescence(depth, 0, engine, camp),
            TypeSearch::TranspositionTable => search.tt_quiescence(depth, 0, engine, camp),
        }
    }

    fn print_info(depth: u8, elapsed: Duration, mv: &Move) {
        println!("info depth {} time {} pv {}", depth, elapsed.as_millis(), Self::move_to_uci(mv));
        let _ = io::stdout().flush();
    }

    fn print_bestmove(bestmove: Option<Move>) {
        match bestmove {
            Some(mv) => println!("bestmove {}", Self::move_to_uci(&mv)),
            None => println!("bestmove 0000"),
        }
        let _ = io::stdout().flush();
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
