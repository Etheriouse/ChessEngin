# ♟️ AyaEngin

**AyaEngin** is a native chess engine written in Rust, designed to be embedded in desktop and mobile applications. It provides chess rules, move generation and multithreaded AI search through a library named `aya_engine`.

The engine uses classical search and handcrafted evaluation. It does not require Stockfish, neural networks or machine learning to select moves.

[**Downloads & platform support**](DOWNLOADS.md) · [GitHub Releases](https://github.com/Etheriouse/AyaEngin/releases) · [Integration](#integration) · [Build from source](#build-from-source)

## Download

Choose the library matching your application's operating system and CPU architecture.

| Platform | Native library | Architectures | Files |
| :--- | :--- | :--- | :--- |
| Windows | `aya_engine.dll` | x64, ARM64, x86 | [Windows downloads](DOWNLOADS.md#windows) |
| Linux | `libaya_engine.so` | x64, ARM64, x86, ARMv7, RISC-V, PowerPC, s390x | [Linux downloads](DOWNLOADS.md#linux) |
| Android | `libaya_engine.so` | ARM64, ARMv7, x64, x86 | [Android downloads](DOWNLOADS.md#android) |
| macOS | `libaya_engine.dylib` | Intel, Apple Silicon, Universal | [macOS downloads](DOWNLOADS.md#macos) |
| iOS / iPadOS | `libaya_engine.a` | ARM64 devices, ARM64 and x64 simulators | [iOS downloads](DOWNLOADS.md#ios--ipados) |

See the [complete download list](DOWNLOADS.md) for individual binary paths, build prerequisites and packaging notes. Prebuilt files can be distributed through GitHub Releases or the `dist/` directory; availability depends on the files actually built and published.

## Features

- Legal move generation, check, checkmate, stalemate, castling, promotion and en passant.
- Repetition tracking, fifty-move rule, reversible moves and move history.
- FEN export and SAN/UCI move notation history.
- Minimax, Alpha-Beta pruning, move ordering, quiescence search and iterative deepening.
- Parallel root search with Rayon, incremental Zobrist hashing and a shared transposition table.
- Six handcrafted evaluation versions, from material balance to phase-aware king safety.
- Configurable search depth, time budget, thread count and transposition-table size.

## Integration

AyaEngin uses UniFFI for its native API. The intended entry point is the `Api` object, which encapsulates the chess engine, AI search and configuration.

To integrate AyaEngin into a Kotlin Multiplatform project:

1. Obtain the native binary for each target you intend to support.
2. Obtain the Kotlin bindings and, where required, C headers generated for the **same version** of AyaEngin and UniFFI. For shared KMP bindings, use a compatible generator such as Gobley.
3. Add the generated bindings and native libraries to your project according to its target configuration.
4. Construct the API with the generated configuration types and call its exposed methods. Run long-running searches off the UI thread.

| Target | Integration approach |
| :--- | :--- |
| Android | Include the `.so` files in ABI-specific `jniLibs` directories (for example `src/androidMain/jniLibs/` in a conventional KMP Android module). |
| Desktop JVM | Use the generated JVM-compatible bindings and make the matching `.dll`, `.so` or `.dylib` available to their native library loader. |
| iOS | Link the static `.a` for the appropriate device or simulator target, using generated C headers and Kotlin/Native interop configuration. An XCFramework is another packaging option. |

A native binary by itself is not a complete Kotlin SDK. The generated bindings are required; the Makefiles below compile the native libraries but do not generate those bindings.

For API signatures, refer to [`src/api.rs`](src/api.rs) and the generated bindings. The generated configuration types define the settings available to callers. Keep the bindings and native binaries from the same build or compatible release.

### Engine configuration

Example engine configuration:

```toml
search = "TranspositionTable"
threads = 20
depth = 8
evaluation_function = 6
depth_of_quiesearch = 20
transposition_table_size_by_pow_2 = 18
bucket_size = 16
```

| Setting | Description |
| :--- | :--- |
| `search` | Search algorithm. `TranspositionTable` is the recommended option. |
| `threads` | CPU thread budget for parallel search. |
| `depth` | Search depth in plies (half-moves). |
| `evaluation_function` | Handcrafted evaluation version (1–6), not an Elo rating. |
| `depth_of_quiesearch` | Maximum quiescence search depth. |
| `transposition_table_size_by_pow_2` | Transposition-table bucket count exponent: `2^18 = 262,144` buckets in this example. |
| `bucket_size` | Maximum number of entries per transposition-table bucket. |

Supported search algorithms: `Minmax`, `AlphaBeta`, `Orderring`, `Quiesearch` and `TranspositionTable` (case-sensitive).

The transposition-table settings control its capacity, not a fixed memory limit in bytes. Actual memory usage depends on the entry size and allocation strategy. The example uses a desktop-oriented thread budget; on mobile, start with fewer threads and a smaller transposition table to reduce memory usage, heat and battery consumption.

## Build from source

Building requires a recent Rust toolchain supporting edition 2024, GNU Make and the platform-specific toolchains listed in [Downloads](DOWNLOADS.md#build-prerequisites).

```sh
git clone https://github.com/Etheriouse/AyaEngin.git
cd AyaEngin
cargo build --release --lib
```

For all supported architectures of a given platform, run the corresponding Makefile from the repository root:

| Platform | Command | Build host |
| :--- | :--- | :--- |
| Windows | `make -f Makefile.windows` | Windows |
| Linux | `make -f Makefile.linux` | Linux / WSL |
| Android | `make -f Makefile.android` | Windows / Linux / macOS |
| macOS and iOS | `make -f Makefile.apple` | macOS with Xcode |

Each Makefile places the distribution binaries under `dist/`. See [Downloads](DOWNLOADS.md) for single-architecture build commands and the complete output layout.

Do not use `target-cpu=native` for portable distribution binaries.

