use super::*;

fn assert_moves(chess: &mut Engine, from: &str, expected: &[&str]) {
    let moves = chess.moves(&Pos::at(from), false);

    assert_eq!(
        moves.len(),
        expected.len(),
        "Mauvais nombre de coups depuis {from}. Obtenus : {moves:?}"
    );

    for &square in expected {
        assert!(
            moves.iter().any(|mv| mv.to == Pos::at(square)),
            "Coup {from} -> {square} manquant. Obtenus : {moves:?}"
        );
    }
}

mod bishop;
mod is_attack;
mod king;
mod knight;
mod pawn;
mod queen;
mod rook;
mod pawn_struct;

mod endgame;
