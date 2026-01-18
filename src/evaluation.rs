use chess::{Board, Color, Piece, Square, Game, ChessMove, MoveGen, BoardStatus};

// Piece values
const PAWN_VALUE: i32 = 100;
const KNIGHT_VALUE: i32 = 320;
const BISHOP_VALUE: i32 = 330;
const ROOK_VALUE: i32 = 500;
const QUEEN_VALUE: i32 = 900;
const KING_VALUE: i32 = 20000;

// Piece-Square Tables (PST) - Simplified PeSTO tables
// Oriented for White. For Black, we mirror the rank.
#[rustfmt::skip]
const PAWN_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    50, 50, 50, 50, 50, 50, 50, 50,
    10, 10, 20, 30, 30, 20, 10, 10,
     5,  5, 10, 25, 25, 10,  5,  5,
     0,  0,  0, 20, 20,  0,  0,  0,
     5, -5,-10,  0,  0,-10, -5,  5,
     5, 10, 10,-20,-20, 10, 10,  5,
     0,  0,  0,  0,  0,  0,  0,  0 // Ranked 0-7, 7 is rank 8 (promotion) which is irrelevant here as it's a diff piece
];

#[rustfmt::skip]
const KNIGHT_PST: [i32; 64] = [
    -50,-40,-30,-30,-30,-30,-40,-50,
    -40,-20,  0,  0,  0,  0,-20,-40,
    -30,  0, 10, 15, 15, 10,  0,-30,
    -30,  5, 15, 20, 20, 15,  5,-30,
    -30,  0, 15, 20, 20, 15,  0,-30,
    -30,  5, 10, 15, 15, 10,  5,-30,
    -40,-20,  0,  5,  5,  0,-20,-40,
    -50,-40,-30,-30,-30,-30,-40,-50,
];

#[rustfmt::skip]
const BISHOP_PST: [i32; 64] = [
    -20,-10,-10,-10,-10,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5, 10, 10,  5,  0,-10,
    -10,  5,  5, 10, 10,  5,  5,-10,
    -10,  0, 10, 10, 10, 10,  0,-10,
    -10, 10, 10, 10, 10, 10, 10,-10,
    -10,  5,  0,  0,  0,  0,  5,-10,
    -20,-10,-10,-10,-10,-10,-10,-20,
];

#[rustfmt::skip]
const ROOK_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
     5, 10, 10, 10, 10, 10, 10,  5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
    -5,  0,  0,  0,  0,  0,  0, -5,
     0,  0,  0,  5,  5,  0,  0,  0,
];

#[rustfmt::skip]
const QUEEN_PST: [i32; 64] = [
    -20,-10,-10, -5, -5,-10,-10,-20,
    -10,  0,  0,  0,  0,  0,  0,-10,
    -10,  0,  5,  5,  5,  5,  0,-10,
     -5,  0,  5,  5,  5,  5,  0, -5,
      0,  0,  5,  5,  5,  5,  0, -5,
    -10,  5,  5,  5,  5,  5,  0,-10,
    -10,  0,  5,  0,  0,  0,  0,-10,
    -20,-10,-10, -5, -5,-10,-10,-20,
];

#[rustfmt::skip]
const KING_PST_MID: [i32; 64] = [
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -30,-40,-40,-50,-50,-40,-40,-30,
    -20,-30,-30,-40,-40,-30,-30,-20,
    -10,-20,-20,-20,-20,-20,-20,-10,
     20, 20,  0,  0,  0,  0, 20, 20,
     20, 30, 10,  0,  0, 10, 30, 20,
];

pub fn evaluate_board(board: &Board) -> i32 {
    let mut score = 0;
    
    if board.status() == BoardStatus::Checkmate {
        if board.side_to_move() == Color::White {
             return -30000;
        } else {
             return 30000;
        }
    } else if board.status() == BoardStatus::Stalemate {
        return 0;
    }

    // Material and PSQT loop
    // chess crate iterates 0..63.
    // Rank 0 is index 0-7 (White's backrank).
    // Rank 7 is index 56-63 (Black's backrank).
    
    for sq_idx in 0..64 {
        let sq = unsafe { Square::new(sq_idx) }; // Safe because 0..64
        if let Some(piece) = board.piece_on(sq) {
            let color = board.color_on(sq).unwrap();
            
            let mut value = match piece {
                Piece::Pawn => PAWN_VALUE,
                Piece::Knight => KNIGHT_VALUE,
                Piece::Bishop => BISHOP_VALUE,
                Piece::Rook => ROOK_VALUE,
                Piece::Queen => QUEEN_VALUE,
                Piece::King => KING_VALUE,
            };

            // PST Lookup
            // If white, use index as is (Rank 0 at bottom). 
            // If black, we need to flip the rank: index ^ 56
            
            let pst_idx = if color == Color::White {
                sq.to_index()
            } else {
                sq.to_index() ^ 56 
            };
            
             let pst_val = match piece {
                Piece::Pawn => PAWN_PST[pst_idx],
                Piece::Knight => KNIGHT_PST[pst_idx],
                Piece::Bishop => BISHOP_PST[pst_idx],
                Piece::Rook => ROOK_PST[pst_idx],
                Piece::Queen => QUEEN_PST[pst_idx],
                Piece::King => KING_PST_MID[pst_idx], // Simplified to MID game always for now
            };
            
            value += pst_val;

            if color == Color::White {
                score += value;
            } else {
                score -= value;
            }
        }
    }
    
    score
}
