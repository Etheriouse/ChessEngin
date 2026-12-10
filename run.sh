#!/bin/bash

# fastchess \
#     -engine name=ChessEngin cmd=./target/release/chess_engin depth=4 \
#     -engine name=Stockfish cmd=/usr/games/stockfish depth=2 \
#     -each proto=uci \
#     -rounds 5 \
#     -games 2 \
#     -concurrency 1 \
#     -pgnout file=results.pgn \
#     -debug

# fastchess \
#     -engine name=MonMoteur cmd=./target/release/chess_engin depth=4 \
#     -engine name=Stockfish cmd=/usr/games/stockfish depth=2 \
#     -each proto=uci \
#     -rounds 1 \
#     -games 2 \
#     -concurrency 1 \
#     -pgnout file=results.pgn \
#     -log file=debug.log level=trace engine=true

# cargo build --release || exit 1

# fastchess \
#     -engine name=MonMoteur cmd=./target/release/chess_engin depth=4 \
#     -engine name=Stockfish cmd=/usr/games/stockfish depth=2 \
#     -each proto=uci \
#     -openings file=openings.pgn format=pgn order=random plies=8 \
#     -rounds 50 \
#     -games 2 \
#     -repeat \
#     -concurrency 1 \
#     -pgnout file=results.pgn

# fastchess \
#     -engine name=AyaEngin cmd=./target/release/chess_engin depth=4 \
#     -engine name=Stockfish1500 cmd=/usr/games/stockfish \
#         option.UCI_LimitStrength=true \
#         option.UCI_Elo=1500 \
#         option.Threads=1 \
#         tc=5+0.05 \
#     -each proto=uci \
#     -openings file=openings.pgn format=pgn order=sequential plies=8 \
#     -rounds 50 \
#     -games 2 \
#     -repeat \
#     -concurrency 1 \
#     -pgnout file=results_1500.pgn append=false

fastchess.exe `
    -engine name=AyaEngin-V5 cmd=target/release/chess_engin.exe option.EvalLevel=5 `
    -engine name=AyaEngin-V6 cmd=target/release/chess_engin.exe option.EvalLevel=6 `
    -each proto=uci st=5 timemargin=500 `
    -rounds 50 `
    -games 2 `
    -repeat `
    -concurrency 1 `
    -pgnout file=V5_vs_V6.pgn

