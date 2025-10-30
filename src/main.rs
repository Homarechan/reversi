use reversi::ai::{AiPlayer, RandomAi};
use reversi::game::{self, Game};
use std::io;

fn main() {
    let mut game = Game::new();
    let ai_player = RandomAi;

    loop {
        println!("{}", game.board);
        if game.current_player == game::Player::Black {
            println!("Black's turn. Enter your move (e.g., '3 2'):");
            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");
            let parts: Vec<&str> = input.trim().split_whitespace().collect();
            if parts.len() != 2 {
                println!("Invalid input. Please enter two numbers.");
                continue;
            }

            let row: usize = match parts[0].parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Invalid input. Please enter valid numbers.");
                    continue;
                }
            };
            let col: usize = match parts[1].parse() {
                Ok(num) => num,
                Err(_) => {
                    println!("Invalid input. Please enter valid numbers.");
                    continue;
                }
            };
            if !game.make_move((row, col)) {
                println!("Invalid move. Try again.");
                continue;
            }
        } else {
            println!("White's turn (AI).");
            if let Some(mov) = ai_player.find_best_move(&game) {
                game.make_move(mov);
                println!("AI played at: {} {}", mov.0, mov.1);
            } else {
                println!("AI has no valid moves. Skipping turn.");
            }
        }
        if game.is_game_over() {
            game.get_scores();
            break;
        }
    }
}
