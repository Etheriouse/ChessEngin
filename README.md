# ♟ ChessEngin

![Rust](https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white)
![Raylib](https://img.shields.io/badge/Graphics-Raylib-555555?logo=raylib&logoColor=white)
![UCI](https://img.shields.io/badge/Protocol-UCI-356859)

**ChessEngin** is a personal chess engine written in Rust, combining classical game-tree search, handcrafted position evaluation and a graphical chess application.

The project aims to explore chess programming, artificial intelligence, multithreading and performance optimization by building a chess engine from scratch, without relying on machine learning for its own decision-making.

The engine can be played through its Raylib interface or controlled through the Universal Chess Interface (UCI). Stockfish can optionally provide an external evaluation for the graphical interface, independently of ChessEngin's own search.

## Features

### Search engine

- Minimax and Alpha-Beta pruning.
- Move ordering to improve pruning efficiency.
- Quiescence search to reduce the horizon effect in tactical positions.
- Incremental Zobrist hashing for position identification.
- Transposition table to reuse previously searched positions and avoid redundant computations.
- Parallel exploration of root moves using Rayon.
- Adaptive search depth based on the number of remaining pieces in the graphical game mode.
- Configurable search depth and quiescence depth limit.

### Position evaluation

ChessEngin uses a classical, handcrafted evaluation function with five selectable evaluation levels:

| Level | Evaluation features |
| --- | --- |
| 1 | Material balance |
| 2 | Material and piece-square tables (PST) |
| 3 | Pawn structure |
| 4 | Piece mobility |
| 5 | Phase-dependent positional evaluation |

Each successive level extends the previous approach. The most advanced evaluation blends opening, middlegame and endgame piece-square tables based on the remaining material and the progress of the game. Pawn structure includes isolated, doubled, connected and passed pawns.

### Chess rules and board management

- Legal move generation and attack detection.
- Castling, en passant and promotion.
- Check, checkmate and stalemate detection.
- Position repetition tracking and fifty-move rule detection.
- Reversible moves (`do_mv` / `undo_mv`) for recursive search.
- Captured-piece tracking and move history.
- FEN export and SAN / UCI-style move notation.

### Graphical interface

- Resizable chessboard with piece textures.
- Human vs engine, engine vs engine and local two-player modes.
- Legal move indicators, last-move highlights and check indicators.
- Premove selection and promotion interface.
- Captured pieces grouped by type.
- Chess clocks and game result display.
- Animated evaluation bar with optional Stockfish analysis.
- Asynchronous engine search and external evaluation.
- Debug information for game-phase evaluation.

## Getting started

### Requirements

- [Rust and Cargo](https://rustup.rs/) with support for Rust edition 2024 (Rust 1.85 or newer; dependencies may require a newer toolchain).
- A native build environment compatible with the [sola-raylib](https://crates.io/crates/sola-raylib) crate.
- [Stockfish](https://stockfishchess.org/download/) (optional, for external position analysis).

### Build and run

```sh
git clone https://github.com/Etheriouse/ChessEngin.git
cd ChessEngin
cargo run --release
```

Run the application from the repository root so it can locate `config.toml` and the `assets/` directory.

To build the executable without launching it:

```sh
cargo build --release
```

On Linux/macOS, a build optimized for the current CPU can be produced with:

```sh
RUSTFLAGS="-C target-cpu=native" cargo build --release
```

On Windows (PowerShell):

```powershell
$env:RUSTFLAGS = "-C target-cpu=native"
cargo build --release
```

The resulting executable is located in `target/release/` (`chess_engin.exe` on Windows). Native CPU optimizations can reduce portability to other machines.

## Configuration

The application reads its settings from `config.toml` at startup. Example configuration:

```toml
[window]
width = 1600
height = 900
fps = 60

[engine]
depth = 6
threads = 8
search = "Quiesearch"
max_depth_quies = 30
uci_protocol = false

[game]
played = true
f3 = false
ia_play = true
ia_self = false
ia_level = 5
min = 40
```

### Engine settings

| Parameter | Description |
| --- | --- |
| `depth` | Base search depth in plies (half-moves). |
| `threads` | Configured CPU thread limit for the graphical search. |
| `search` | Search algorithm. |
| `max_depth_quies` | Maximum quiescence search depth. |
| `uci_protocol` | Switch between the graphical application and UCI mode. |
| `ia_level` | Evaluation function level (1–5), not an Elo rating. |

Search algorithm identifiers (case-sensitive):

| Identifier | Search approach |
| --- | --- |
| `Minmax` | Classical Minimax |
| `AlphaBeta` | Minimax with Alpha-Beta pruning |
| `Orderring` | Alpha-Beta with move ordering |
| `Quiesearch` | Ordered search with quiescence search |
| `TranspositionTable` | Search with a Zobrist-keyed transposition table |

The identifiers intentionally follow the Rust enum naming. Search depth can have a substantial impact on runtime; lower depths are recommended for shorter time controls.

### Game modes

| Mode | `ia_play` | `ia_self` |
| --- | --- | --- |
| Human vs engine | `true` | `false` |
| Engine vs engine | `false` | `true` |
| Human vs human | `false` | `false` |

`played` selects the human player's color (`true` for White, `false` for Black). `min` sets the starting clock in minutes per side, and `f3` enables game-phase debug information. The two AI mode flags must not both be enabled.

### Controls

| Input | Action |
| --- | --- |
| Left click | Select a piece, choose a destination or select a promotion piece |
| Right click | Cancel a selection or premove |
| R | Restart after the game ends |

## UCI mode

ChessEngin includes a basic implementation of the Universal Chess Interface, allowing external chess tools to communicate with the engine through standard input and output.

Enable UCI mode in `config.toml`:

```toml
uci_protocol = true
```

Then run `cargo run --release` from the repository root, or configure an external chess GUI to launch the compiled executable with the repository root as its working directory.

Example UCI session (commands sent to the engine):

```text
uci
isready
ucinewgame
position startpos moves e2e4 e7e5
go depth 6
```

The engine responds to the handshake and returns a `bestmove` in coordinate notation. Send `quit` to exit.

The current UCI interface focuses on fixed-depth search and positions reconstructed from the standard starting position. Arbitrary FEN imports, full UCI time controls, configurable UCI options and interruptible search are not yet supported.

## Optional Stockfish integration

Stockfish is used as an independent reference for the graphical evaluation bar. It receives the current position in FEN format and analyzes it in a separate thread. If the external analysis fails, the interface falls back to ChessEngin's own evaluation.

The current implementation looks for the Stockfish executable at:

| Platform | Executable |
| --- | --- |
| Windows | `C:\Stockfish\stockfish.exe` |
| Linux/macOS | `stockfish` (available in `PATH`) |

If necessary, adjust `STOCKFISH_PATH` in `src/engine.rs` to match your installation. On Linux, a package-manager installation may place the executable in `/usr/games/stockfish`.

Stockfish is not required for ChessEngin's move selection. The engine's own search remains independent of Stockfish and its NNUE evaluation.

## Project structure

```text
ChessEngin/
├── assets/           # Chess piece textures and graphical resources
├── src/
│   ├── main.rs       # Application startup and game loop
│   ├── chess.rs      # Piece, position and move-related primitives
│   ├── engine.rs     # Board state, chess rules, move generation and hashing
│   ├── robot.rs      # Search algorithms and handcrafted evaluation
│   ├── interface.rs  # Raylib graphical interface and input handling
│   ├── config.rs     # TOML configuration structures
│   ├── uci.rs        # Universal Chess Interface
│   └── benchmark.rs  # Search and evaluation benchmarks
├── Cargo.toml        # Dependencies and build profiles
└── config.toml       # Runtime configuration
```

## Testing and performance

Run the Rust test suite with:

```sh
cargo test --release
```

The project includes Perft functionality for testing move generation and benchmark helpers for comparing evaluation and search implementations.

Graphical engine searches report search depth, elapsed time, nodes per second (NPS), main-search node count and quiescence node count. The release build enables compiler optimization, link-time optimization (LTO) and a single code generation unit.

Performance depends on the position, evaluation level, search algorithm, hardware and configured depth. No verified Elo rating is currently claimed.

## Roadmap

- [ ] Iterative deepening and reliable time management.

## Technologies

- [Rust](https://www.rust-lang.org/) — engine and application logic.
- [Raylib / sola-raylib](https://crates.io/crates/sola-raylib) — graphical interface.
- [Rayon](https://crates.io/crates/rayon) — parallel computation.
- [Serde](https://serde.rs/) and [TOML](https://crates.io/crates/toml) — configuration.
- [Stockfish](https://stockfishchess.org/) — optional external analysis.

## Project history

ChessEngin originally began in C++, was explored in Java, and was subsequently rebuilt in Rust. It is an ongoing personal project dedicated to understanding how chess engines work, from move generation to search efficiency and positional evaluation.