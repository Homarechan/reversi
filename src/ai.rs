use crate::game::Game;
use rand::seq::SliceRandom;

pub trait AiPlayer {
    fn find_best_move(&self, game: &Game) -> Option<(usize, usize)>;
}

pub struct RandomAi;

impl AiPlayer for RandomAi {
    fn find_best_move(&self, game: &Game) -> Option<(usize, usize)> {
        let valid_moves = game.get_valid_moves();
        if valid_moves.is_empty() {
            None
        } else {
            let mut rng = rand::thread_rng();
            Some(*valid_moves.choose(&mut rng).unwrap())
        }
    }
}
