mod piece;
mod board;
mod bubble;

use macroquad::prelude::*;
use crate::{
	utils::*,
	match3::{
		board::*,
	}
};


enum State {
	Title,
	Play,
	Gameover {
		text: String,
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
				
				let center = TextAlign::Center;
				draw_text_aligned("Match 3", 200.0, 100.0, 50, center);
				draw_text_aligned("*Swap pieces and match 3", 200.0, 140.0, 30, center);
				draw_text_aligned(" in a row to score points", 200.0, 160.0, 30, center);
				draw_text_aligned("*Match 4 or more for", 200.0, 185.0, 30, center);
				draw_text_aligned(" special bomb pieces", 200.0, 205.0, 30, center);
				draw_text_aligned("Start: SPACEBAR", 200.0, 230.0, 25, center);	
			},
			
			State::Play => {				
				let res = self.board.update();
				self.board.draw();
				
				if let Some((text, score)) = res {
					self.state = State::Gameover { text, score };
				}
			},
			
			State::Gameover { ref text, ref score } => {				
				let center = TextAlign::Center;
				let score_text = &format!("{} bubbles popped", score);
				draw_text_aligned(text, 200.0, 100.0, 50, center);
				draw_text_aligned(score_text, 200.0, 150.0, 30, center);
				draw_text_aligned("Play Again: SPACEBAR", 200.0, 200.0, 25, center);
				draw_text_aligned("Main Menu: BACKSPACE", 200.0, 230.0, 25, center);
				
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