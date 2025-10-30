use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    Empty,
    Black,
    White,
}

#[derive(Debug, Clone)]
pub struct Board {
    grid: [[Piece; 8]; 8],
}

impl Board {
    pub fn new() -> Self {
        let mut grid = [[Piece::Empty; 8]; 8];
        grid[3][3] = Piece::White;
        grid[3][4] = Piece::Black;
        grid[4][3] = Piece::Black;
        grid[4][4] = Piece::White;
        Board { grid }
    }

    fn get_piece(&self, x: usize, y: usize) -> Piece {
        self.grid[y][x]
    }

    fn set_piece(&mut self, x: usize, y: usize, piece: Piece) {
        self.grid[y][x] = piece;
    }

    fn check_move(&self, mov: (usize, usize), player: Piece) -> bool {
        if self.get_piece(mov.0, mov.1) == Piece::Empty {
            if mov.0 >= 8 || mov.1 >= 8 {
                return false;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let mut x = mov.0 as isize + dx;
                    let mut y = mov.1 as isize + dy;
                    let mut found_opponent = false;
                    while x >= 0 && x < 8 && y >= 0 && y < 8 {
                        match self.get_piece(x as usize, y as usize) {
                            Piece::Empty => break,
                            p if p != player => found_opponent = true,
                            p if p == player => {
                                if found_opponent {
                                    return true;
                                } else {
                                    break;
                                }
                            }
                            _ => break,
                        }
                        x += dx;
                        y += dy;
                    }
                }
            }
        }
        false
    }

    pub fn get_valid_moves(&self, player: Piece) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();
        for y in 0..8 {
            for x in 0..8 {
                if self.check_move((x, y), player) {
                    moves.push((x, y));
                }
            }
        }
        moves
    }

    pub fn make_move(&mut self, mov: (usize, usize), player: Piece) -> bool {
        if !self.check_move(mov, player) {
            return false;
        }
        self.set_piece(mov.0, mov.1, player);
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let mut x = mov.0 as isize + dx;
                let mut y = mov.1 as isize + dy;
                let mut pieces_to_flip = Vec::new();
                while x >= 0 && x < 8 && y >= 0 && y < 8 {
                    match self.get_piece(x as usize, y as usize) {
                        Piece::Empty => break,
                        p if p != player => pieces_to_flip.push((x as usize, y as usize)),
                        p if p == player => {
                            for (fx, fy) in pieces_to_flip {
                                self.set_piece(fx, fy, player);
                            }
                            break;
                        }
                        _ => break,
                    }
                    x += dx;
                    y += dy;
                }
            }
        }
        true
    }

    pub fn get_scores(&self) -> (usize, usize) {
        let mut black_score = 0;
        let mut white_score = 0;
        for y in 0..8 {
            for x in 0..8 {
                match self.get_piece(x, y) {
                    Piece::Black => black_score += 1,
                    Piece::White => white_score += 1,
                    _ => {}
                }
            }
        }
        (black_score, white_score)
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  0 1 2 3 4 5 6 7")?;
        for (i, row) in self.grid.iter().enumerate() {
            write!(f, "{} ", i)?;
            for piece in row {
                let symbol = match piece {
                    Piece::Empty => " ",
                    Piece::Black => "■",
                    Piece::White => "□",
                };
                write!(f, "{} ", symbol)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

// test
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_check_move() {
        let board = Board::new();
        assert!(board.check_move((2, 3), Piece::Black));
        assert!(!board.check_move((0, 0), Piece::Black));
    }

    #[test]
    fn test_get_valid_moves() {
        let board = Board::new();
        let black_moves = board.get_valid_moves(Piece::Black);
        let white_moves = board.get_valid_moves(Piece::White);
        assert_eq!(black_moves.len(), 4);
        assert_eq!(white_moves.len(), 4);
        assert!(black_moves.contains(&(3, 2)));
        assert!(white_moves.contains(&(3, 5)));
    }

    #[test]
    fn test_make_move() {
        let mut board = Board::new();
        assert!(board.make_move((2, 3), Piece::Black));
        assert_eq!(board.get_piece(2, 3), Piece::Black);
        assert_eq!(board.get_piece(3, 3), Piece::Black);
        assert!(!board.make_move((0, 0), Piece::Black));
        assert!(!board.make_move((2, 3), Piece::White));
        assert!(!board.make_move((3, 2), Piece::White));
        assert!(!board.make_move((4, 5), Piece::White));
    }
}
