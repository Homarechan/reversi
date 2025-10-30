use crate::board::{Board, Piece};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Player {
    Black,
    White,
}

impl Player {
    fn to_piece(self) -> Piece {
        match self {
            Player::Black => Piece::Black,
            Player::White => Piece::White,
        }
    }

    fn opponent(self) -> Player {
        match self {
            Player::Black => Player::White,
            Player::White => Player::Black,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Game {
    pub board: Board,
    pub current_player: Player,
}

impl Game {
    pub fn new() -> Self {
        Self {
            board: Board::new(),
            current_player: Player::Black,
        }
    }

    fn switch_player(&mut self) {
        let next_player = self.current_player.opponent();
        if !self.get_valid_moves_for(next_player).is_empty() {
            // Switch to the next player if they have valid moves
            self.current_player = next_player;
        } else {
            // Otherwise, check if the current player has valid moves
            if self.get_valid_moves_for(self.current_player).is_empty() {
                // No valid moves for either player, the game is over
                self.game_over();
                return;
            }
            println!(
                "Player {:?} has no valid moves, skipping turn.",
                next_player
            );
        }
    }

    pub fn is_game_over(&self) -> bool {
        self.get_valid_moves_for(Player::Black).is_empty()
            && self.get_valid_moves_for(Player::White).is_empty()
    }

    pub fn get_scores(&self) -> (usize, usize) {
        self.board.get_scores()
    }

    fn get_valid_moves_for(&self, player: Player) -> Vec<(usize, usize)> {
        self.board.get_valid_moves(player.to_piece())
    }

    pub fn get_valid_moves(&self) -> Vec<(usize, usize)> {
        self.get_valid_moves_for(self.current_player)
    }

    pub fn make_move(&mut self, mov: (usize, usize)) -> bool {
        let valid_moves = self.get_valid_moves();
        if !valid_moves.contains(&mov) {
            return false;
        }
        self.board.make_move(mov, self.current_player.to_piece());
        self.switch_player();
        true
    }

    fn game_over(&self) {
        let scores = self.get_scores();
        println!(
            "Game over! Final scores - Black: {}, White: {}",
            scores.0, scores.1
        );
    }
}
