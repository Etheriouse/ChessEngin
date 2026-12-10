#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")"

cargo build --release

ENGINE="$(pwd)/target/release/chess_engin"
OPENINGS="$(pwd)/openings/openings.pgn"

LEVELS=(1 2 3 4 5 6)
ELO=1850

ROUNDS=1
GAMES=2
TC="60+0.6"
CONCURRENCY=1

OUTPUT="stats/evolution_$(date +%Y%m%d_%H%M%S)"
mkdir -p "$OUTPUT"

ENGINES=()

for LEVEL in "${LEVELS[@]}"; do
    ENGINES+=(
        -engine
        "name=AyaEngin-V${LEVEL}"
        "cmd=$ENGINE"
        "option.EvalLevel=$LEVEL"
    )
done

ENGINES+=(
    -engine
    "name=Stockfish${ELO}"
    "cmd=/usr/games/stockfish"
    "option.UCI_LimitStrength=true"
    "option.UCI_Elo=$ELO"
    "option.Threads=1"
    "option.Hash=64"
)

fastchess \
    "${ENGINES[@]}" \
    -each proto=uci tc="$TC" timemargin=500 \
    -tournament roundrobin \
    -openings file="$OPENINGS" format=pgn order=sequential plies=8 \
    -rounds "$ROUNDS" \
    -games "$GAMES" \
    -repeat \
    -concurrency "$CONCURRENCY" \
    -ratinginterval 1 \
    -scoreinterval 1 \
    -pgnout file="$OUTPUT/tournament.pgn" append=false \
    -log file="$OUTPUT/tournament.log" engine=true \
    | tee "$OUTPUT/results.txt"