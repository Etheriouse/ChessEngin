# ♟️ AyaEngin

**AyaEngin** is a chess programming project written in Rust. It combines a chess rules engine, a multithreaded chess AI, and an interactive graphical application built with Raylib.

AyaEngin uses classical game-tree search and handcrafted position evaluation. Its move selection is independent of Stockfish, neural networks and machine learning. Stockfish is used separately as an optional analysis engine and as a reference opponent in testing.

The project explores search algorithms, chess evaluation, concurrency, and performance optimization, with six selectable evaluation versions for controlled experiments.

## Features

### Search and optimization

- Minimax and Alpha-Beta pruning.
- Heuristic move ordering, including prioritization of moves stored in the transposition table.
- Quiescence search covering captures, promotions and en passant, with legal evasions when in check before the depth limit.
- Iterative deepening with a time budget and retention of the last completed iteration.
- Parallel root search using Rayon, with an atomic shared alpha bound across workers.
- Incremental Zobrist hashing and reversible moves for recursive search.
- Shared, thread-safe transposition table for main search and quiescence, with exact scores, lower and upper bounds, depth-aware replacement and generation-based aging.
- Distance-sensitive mate scores, normalized when stored in the transposition table.
- Configurable depth, quiescence limit and transposition-table bucket count.
- Search diagnostics and a built-in benchmark mode.

### Handcrafted evaluation

Each evaluation version builds on the preceding approach, making it possible to measure the impact of individual improvements without maintaining separate executables.

| Version | Added evaluation features |
| :--- | :--- |
| V1 | Material balance |
| V2 | Piece-square tables (PST) |
| V3 | Pawn structure: isolated, doubled, connected and passed pawns |
| V4 | Piece mobility |
| V5 | Opening, middlegame and endgame interpolation based on material and game progress |
| **V6** | **King safety: pawn shield, open and semi-open files, and weighted attacks near the king** |

V6 scales king safety according to the opponent's remaining attacking material, reducing its influence as the game approaches an endgame.

The evaluation level is an algorithm selector, not an Elo setting. It can be changed through `config.toml` or the UCI `EvalLevel` option.

### Chess rules and graphical application

- Legal move generation, attack detection, check, checkmate and stalemate.
- Castling, promotion, en passant, repetition tracking and the fifty-move rule.
- FEN export, move history and reversible board updates.
- Human vs engine, engine vs engine and local two-player games.
- Resizable board, piece textures, legal-move indicators, move highlights and promotion selection.
- Premoves, chess clocks, captured pieces and game-result display.
- Animated evaluation bar with optional Stockfish analysis.
- Asynchronous engine search and external position analysis.

## Getting started

### Requirements

- A recent stable [Rust toolchain and Cargo](https://rustup.rs/) supporting edition 2024 and the APIs used by the current source.
- Native build dependencies for [sola-raylib](https://crates.io/crates/sola-raylib) on your platform.
- [Stockfish](https://stockfishchess.org/download/) (optional, for analysis and reference matches).
- [FastChess](https://github.com/Disservin/fastchess) and [Ordo](https://github.com/michiguel/Ordo) (optional, for engine testing).

### Build

```sh
git clone https://github.com/Etheriouse/AyaEngin.git
cd AyaEngin
cargo build --release
```

The executable is `target/release/aya_engine` on Linux/macOS and `target/release/aya_engine.exe` on Windows. Run it from the repository root so it can locate `config.toml` and `assets/`.

For a CPU-specific optimized build, optionally set `RUSTFLAGS`:

```sh
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

On Windows PowerShell:

```powershell
$env:RUSTFLAGS = "-C target-cpu=native"
cargo build --release
```

CPU-specific binaries may not run on older processors. The release profile already enables optimization and link-time optimization (LTO).

### Launch the graphical application

Set `uci_protocol = false` and `bench = false` under `[engine]` in `config.toml`, then run:

```sh
cargo run --release
```

## Configuration

The application loads its settings from `config.toml`. Here is an example for playing against V6 with a five-second search budget per move:

```toml
[window]
width = 1600
height = 900
fps = 60

[engine]
depth = 8
threads = 20
search = "TranspositionTable"
max_depth_quies = 20
iterative_deepening = true
duration = 5000
uci_protocol = false
bench = false

[game]
played = true
f3 = false
ia_play = true
ia_self = false
tt_pow = 18
bucket_size = 8
ia_level = 6
min = 40
```

### Engine and evaluation settings

| Setting | Description |
| :--- | :--- |
| `depth` | Fixed search depth in plies (half-moves). |
| `threads` | CPU thread budget for graphical and benchmark modes; the application reserves one thread when possible. |
| `search` | Search algorithm (see below). |
| `max_depth_quies` | Maximum quiescence depth. |
| `iterative_deepening` | Enable time-budgeted iterative deepening in normal play. |
| `duration` | Search budget in milliseconds when iterative deepening is used. |
| `uci_protocol` | Start in UCI mode instead of the graphical application. |
| `bench` | Run the built-in search benchmark instead of the GUI when UCI is disabled. |
| `tt_pow` | Transposition-table bucket count exponent: `2^tt_pow`. |
| `bucket_size` | Transposition-table bucket limit size: `bucket_size`. |
| `ia_level` | Evaluation version, from 1 to 6. |

The transposition table uses dynamically allocated buckets, so `tt_pow` does not specify a hard memory limit. Monitor memory usage when increasing the setting. The UCI entry point currently runs before the graphical thread-pool setup, so its Rayon thread count is not controlled by `threads` in the same way.

Supported search identifiers (case-sensitive, matching the Rust enum):

| Identifier | Search approach |
| :--- | :--- |
| `Minmax` | Classical Minimax |
| `AlphaBeta` | Minimax with Alpha-Beta pruning |
| `Orderring` | Alpha-Beta with move ordering |
| `Quiesearch` | Ordered search with quiescence |
| `TranspositionTable` | Advanced search with a shared transposition table and root alpha |

`TranspositionTable` is the recommended algorithm for competitive testing and timed play.

### Game modes and controls

| Mode | `ia_play` | `ia_self` |
| :--- | :---: | :---: |
| Human vs engine | `true` | `false` |
| Engine vs engine | `false` | `true` |
| Human vs human | `false` | `false` |

Set `played = true` for White or `false` for Black. `min` sets the starting clock in minutes per side; `f3` enables game-phase debugging. The two AI mode flags are mutually exclusive.

| Input | Action |
| :--- | :--- |
| Left click | Select a piece, destination or promotion piece |
| Right click | Cancel selection or premove |
| R | Restart after the game ends |

## UCI mode

AyaEngin implements the Universal Chess Interface for external chess GUIs and automated engine tournaments.

Under `[engine]`, set `uci_protocol = true`, `bench = false` and preferably `search = "TranspositionTable"`. Then run the release executable from the repository root.

Example interactive session (send each command separately and wait for `bestmove` before starting another search):

```text
uci
isready
setoption name EvalLevel value 6
ucinewgame
position startpos moves e2e4 e7e5
go depth 7
```

For a fixed one-second search:

```text
go movetime 1000
```

For a game with 60 seconds per side and a 600 ms increment:

```text
go wtime 60000 btime 60000 winc 600 binc 600
```

### Supported commands and options

| Command / option | Purpose |
| :--- | :--- |
| `uci`, `isready`, `ucinewgame`, `quit` | Initialization and lifecycle |
| `position startpos [moves ...]` | Reconstruct a position from the standard starting board |
| `go depth N` | Search to a fixed maximum depth |
| `go movetime N` | Search for a fixed time in milliseconds |
| `go wtime ... btime ... winc ... binc ...` | Clock-based search with increments |
| `movestogo` | Optional number of moves until the next time control |
| `go infinite`, `stop` | Start and interrupt an analysis search |
| `setoption name EvalLevel value N` | Select V1–V6 |
| `setoption name Clear Hash` | Discard the cached search table |

Time-controlled searches automatically use iterative deepening. The clock-based allocator estimates a move budget from the remaining time, moves to go (30 by default), and 75% of the increment, with a small safety margin.

The UCI worker shares the transposition table between compatible searches and invalidates it on relevant changes, including evaluation version, root side or a new game. The current implementation also discards it after interrupted searches when reuse cannot be guaranteed.

### Current UCI limitations

- Arbitrary FEN imports are not yet supported; the standard starting FEN is accepted.
- `nodes`, `mate`, `searchmoves` and pondering are not implemented as search limits.
- Search reporting contains depth, elapsed time and the first move of the principal variation, but not a full PV or `score cp` / `score mate` output yet.
- Standard UCI `Threads` and `Hash` options are not exposed.
- Clock allocation and interrupt handling are still being refined; use a time margin in tournament managers.

## Testing and performance

### Built-in benchmarks

Set `uci_protocol = false`, `bench = true` and `iterative_deepening = false` for fixed-depth comparisons. The benchmark entry point compares search algorithms, skipping slower algorithms at higher depths.

```sh
cargo run --release
cargo test --release
```

Search diagnostics include completed depth, main-search and quiescence nodes, NPS, elapsed time, Alpha-Beta cutoffs, TT probes and hits, cutoff rates, stored entries, generations and estimated TT memory usage. Compare equivalent positions, time controls and evaluation versions; timing and node counters are still under refinement.

### Automated engine matches

[FastChess](https://github.com/Disservin/fastchess) can compare two evaluation versions using the same compiled executable. [Ordo](https://github.com/michiguel/Ordo) can estimate their relative strength from the resulting PGN.

Example Linux match from the repository root (UCI mode enabled):

```bash
ENGINE="$(pwd)/target/release/aya_engine"
OPENINGS="$(pwd)/openings/openings.pgn"

fastchess \
    -engine name=AyaEngin-V5 cmd="$ENGINE" option.EvalLevel=5 \
    -engine name=AyaEngin-V6 cmd="$ENGINE" option.EvalLevel=6 \
    -engine name=Stockfish1850 cmd=/usr/games/stockfish \
        option.UCI_LimitStrength=true option.UCI_Elo=1850 \
        option.Threads=1 option.Hash=64 \
    -each proto=uci tc=60+0.6 timemargin=500 \
    -tournament roundrobin \
    -openings file="$OPENINGS" format=pgn order=sequential plies=8 \
    -rounds 5 -games 2 -repeat -concurrency 1 \
    -pgnout file=tournament.pgn append=false
```

Adjust the Stockfish and opening-book paths to your installation (some checkouts use a root-level `openings.pgn`). Verify that the Stockfish version supports the requested `UCI_Elo`.

```sh
ordo -p tournament.pgn -a 1850 -A Stockfish1850 -D \
    -s 1000 -o ratings.txt -c ratings.csv
```

Use paired openings with reversed colors, identical time controls and a sufficiently large number of games. The built-in `run.sh` is a separate example tournament workflow; check its configured levels, paths and cadence before running it.

### Preliminary playing-strength results

A development tournament on **December 10, 2026** compared V5 and V6 against Stockfish configured at nominal Elo levels 1700, 1850, 2000, 2150 and 2300. The engines also played against each other, for 44 games in total at 60 seconds + 0.6 seconds per move.

| Evaluation | Games | Points | Score | Local Ordo estimate |
| :--- | ---: | ---: | ---: | ---: |
| V5 | 24 | 4.5 | 18.75% | 1660.7 |
| V6 | 24 | 9.5 | 39.58% | 1850.0 |

The preliminary rating difference is **+189.3 Elo** in favor of V6. In the direct four-game comparison, V6 scored 2.5/4.

These are experimental local ratings, not certified FIDE, Chess.com or CCRL ratings. The sample is small, no confidence intervals were obtained, and Ordo required a forced calculation because Stockfish2300 won every game. The undefeated reference was not retained at its nominal fixed rating in the final output. Further matches are needed to confirm the improvement.

## Optional Stockfish analysis

The graphical evaluation bar can use a separate Stockfish process. AyaEngin exports the board as FEN, requests a 500 ms search and converts the returned score to White's perspective. The GUI can fall back to its own evaluation if external analysis fails.

The executable path is defined by `STOCKFISH_PATH` in [`src/engine.rs`](src/engine.rs):

| Platform | Default path |
| :--- | :--- |
| Windows | `C:\Stockfish\stockfish.exe` |
| Linux/macOS | `stockfish` in `PATH` |

Adjust this constant if needed. Stockfish is never required for AyaEngin's own move selection.

## Project structure

```text
AyaEngin/
├── assets/           # Graphical resources and chess piece textures
├── src/
│   ├── main.rs       # Entry point, mode selection and application loop
│   ├── chess.rs      # Chess primitives and piece definitions
│   ├── engine.rs     # Board state, rules, moves, hashing and FEN export
│   ├── robot.rs      # Search algorithms and evaluation V1–V6
│   ├── table.rs      # Shared transposition table and entry management
│   ├── interface.rs  # Raylib GUI and user interactions
│   ├── config.rs     # Runtime configuration structures
│   ├── uci.rs        # UCI commands, time allocation and search workers
│   └── bench.rs      # Search benchmarks
├── Cargo.toml        # Dependencies and release build profile
├── config.toml       # Runtime settings
└── run.sh            # FastChess / Ordo tournament workflow
```
