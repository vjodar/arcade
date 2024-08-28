mod piece;
mod board;
mod bubble;

use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
	utils::*,
	match3::{
		board::*,
	}
};


enum State {
	Title,
	Play,
	Gameover {
		gameover_text: String,
		score: usize,
	},
}

// Special Pieces: 
//	- Horizontal (breaks all elements in the row)
//	- Vertical (breaks all elements in the column)
// 	- Cross (breaks all elements in a diagonal cross intersected at bomb)
// 	- Color (breaks all elements of a randomly chosen color)
//
// Matching Rules:
// 	- 4 in a line results in Vertical/Horizontal Bomb
// 	- 5+ in a line results in a Color Bomb 
// 	- 5+ in T or L results in an Cross Bomb
pub struct Match3 {
	state: State,
	board: Board,
}

impl Match3 {
	pub fn new() -> Self {
		return Self {
			state: State::Title,
			board: Board::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {	
		
			State::Title => {
				if is_key_pressed(KeyCode::Space) {
					self.state = State::Play;
				}
				
                let Vec2 { x, y } = SCREEN_RECT.center();
				text("Match 3", x, y * 0.5, 32);
				text("*Swap pieces and match 3", x, y * 0.7, 16);
				text(" in a row to score points", x, y * 0.9, 16);
				text("*Match 4 or more for", x, y * 1.1, 16);
				text(" special bomb pieces", x, y * 1.3, 16);
				text("Start: SPACEBAR", x, y * 1.5, 16);	
			},
			
			State::Play => {				
				let res = self.board.update();
				self.board.draw();
				
				if let Some((gameover_text, score)) = res {
					self.state = State::Gameover { gameover_text, score };
				}
			},
			
			State::Gameover { ref gameover_text, ref score } => {
				let score_text = &format!("{} bubbles popped", score);
				text(gameover_text, 100.0, 50.0, 32);
				text(score_text, 100.0, 75.0, 16);
				text("Play Again: SPACEBAR", 100.0, 100.0, 16);
				text("Main Menu: BACKSPACE", 100.0, 115.0, 16);
				
				if is_key_pressed(KeyCode::Space) {
					*self = Self::new();
					self.state = State::Play;
				}
			},
		}
		
		return match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
}