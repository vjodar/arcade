mod piece;
mod board;
mod bubble;

use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
    text::TextParams,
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
                TextParams::new(x, y * 0.5).font_size(32).draw("Match 3", None);
                TextParams::new(x, y * 0.7).draw("*Swap pieces and match 3", None);
                TextParams::new(x, y * 0.9).draw(" in a row to score points", None);
                TextParams::new(x, y * 1.1).draw("*Match 4 or more for", None);
                TextParams::new(x, y * 1.3).draw(" special bomb pieces", None);
                TextParams::new(x, y * 1.5).draw("Start: SPACEBAR", None);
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
                let x = SCREEN_RECT.center().x;
                TextParams::new(x, 50.0).font_size(32).draw(gameover_text, None);
                TextParams::new(x, 75.0).draw(score_text, None);
                TextParams::new(x, 100.0).draw("Play Again: SPACEBAR", None);
                TextParams::new(x, 115.0).draw("Main Menu: BACKSPACE", None);
				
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