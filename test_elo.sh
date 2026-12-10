#!/usr/bin/env bash
set -euo pipefail

# Placer ce script a la racine de ChessEngin.
cd "$(dirname "$0")"

ENGINE="$(pwd)/target/release/chess_engin"
STOCKFISH="/usr/games/stockfish"
OPENINGS="$(pwd)/openings/openings.pgn"

LEVELS=(5 6)
ELOS=(1700 1850 2000 2150 2300)

# ./test_elo.sh 5 permet de changer le nombre de rondes.
ROUNDS="${1:-2}"
GAMES=2
TC="60+0.6"
CONCURRENCY=1

if [[ ! "$ROUNDS" =~ ^[1-9][0-9]*$ ]]; then
    echo "Usage : $0 [nombre de rondes positif]" >&2
    exit 1
fi

command -v fastchess >/dev/null || { echo "FastChess introuvable." >&2; exit 1; }
[[ -x "$STOCKFISH" ]] || { echo "Stockfish introuvable : $STOCKFISH" >&2; exit 1; }
[[ -r "$OPENINGS" ]] || { echo "Ouvertures introuvables : $OPENINGS" >&2; exit 1; }

cargo build --release
[[ -x "$ENGINE" ]] || { echo "AyaEngin introuvable : $ENGINE" >&2; exit 1; }

OUTPUT="$(pwd)/stats/elo_$(date +%Y%m%d_%H%M%S)"
mkdir -p "$OUTPUT"

# Un seul PGN pour toutes les confrontations (compatible Ordo).
PGN="$OUTPUT/tournament.pgn"

# References nominales, utilisables ensuite avec Ordo -m.
for ELO in "${ELOS[@]}"; do
    printf '"Stockfish%s",%s\n' "$ELO" "$ELO"
done > "$OUTPUT/anchors.csv"

# Une confrontation par paire de versions Aya, puis Aya contre chaque SF.
NUM_AYA=${#LEVELS[@]}
NUM_SF=${#ELOS[@]}
MATCHES=$(( NUM_AYA * (NUM_AYA - 1) / 2 + NUM_AYA * NUM_SF ))
TOTAL=$(( MATCHES * ROUNDS * GAMES ))

printf 'Cadence : %s | Confrontations : %s | Parties : %s\n' "$TC" "$MATCHES" "$TOTAL" | tee "$OUTPUT/results.txt"

run_match() {
    local label="$1"
    shift

    printf '\n========== %s ==========\n' "$label" | tee -a "$OUTPUT/results.txt"

    fastchess \
        "$@" \
        -each proto=uci tc="$TC" timemargin=500 \
        -tournament roundrobin \
        -openings file="$OPENINGS" format=pgn order=sequential plies=8 \
        -rounds "$ROUNDS" \
        -games "$GAMES" \
        -repeat \
        -concurrency "$CONCURRENCY" \
        -ratinginterval 1 \
        -scoreinterval 1 \
        -pgnout file="$PGN" append=true \
        -log file="$OUTPUT/${label}.log" engine=true \
        2>&1 | tee -a "$OUTPUT/results.txt"
}

# Chaque paire de versions Aya s'affronte exactement une fois.
for ((i=0; i<NUM_AYA; i++)); do
    for ((j=i+1; j<NUM_AYA; j++)); do
        A="${LEVELS[i]}"
        B="${LEVELS[j]}"
        run_match "V${A}_vs_V${B}" \
            -engine "name=AyaEngin-V${A}" "cmd=$ENGINE" "option.EvalLevel=$A" \
            -engine "name=AyaEngin-V${B}" "cmd=$ENGINE" "option.EvalLevel=$B"
    done
done

# Chaque version Aya affronte tous les Stockfish ; aucun match SF vs SF.
for ELO in "${ELOS[@]}"; do
    for LEVEL in "${LEVELS[@]}"; do
        run_match "V${LEVEL}_vs_Stockfish${ELO}" \
            -engine "name=AyaEngin-V${LEVEL}" "cmd=$ENGINE" "option.EvalLevel=$LEVEL" \
            -engine "name=Stockfish${ELO}" "cmd=$STOCKFISH" \
                option.UCI_LimitStrength=true "option.UCI_Elo=$ELO" \
                option.Threads=1 option.Hash=64
    done
done

printf '\nTournoi termine. Resultats : %s\n' "$OUTPUT" | tee -a "$OUTPUT/results.txt"