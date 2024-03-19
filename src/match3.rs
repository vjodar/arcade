mod piece;
mod board;

use macroquad::prelude::*;
use crate::{
	utils::{
		text,
	},
	match3::{
		board::*,
	}
};


enum State {
	Title,
	Play,
	Gameover,
}

// Special Pieces: 
//	- Horizontal (breaks all elements in the row)
//	- Vertical (breaks all elements in the column)
// 	- Bomb (breaks all adjacent elements)
// 	- Color (breaks all elements of a randomly chosen color)
//
// Matching Rules:
// 	- 4 in a line results in Vertical/Horizontal piece
// 	- 5+ in a line results in a Color piece 
// 	- 5+ in T or L results in a Bomb piece 
//
// Spawning Special Pieces:
// 	- If user swap caused the match, spawn special piece at swap position
// 	- If match was caused by pieces falling, spawn special piece in a center point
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
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover => self.update_gameover(),
		}
		
		return match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
	
	fn update_title(&mut self) {
		if !is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
		}
		
		text("Match 3", 200.0, 100.0, 50);
		text("Start: SPACEBAR", 200.0, 220.0, 25);	
	}
	
	fn update_play(&mut self) {		
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Gameover;
		}
		
		self.board.update();
		self.board.draw();
	}
	
	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			*self = Self::new();
			self.state = State::Play
		}
		
		text("Game Over!", 200.0, 100.0, 50);
		text("Play Again: SPACEBAR", 200.0, 200.0, 25);
		text("Main Menu: BACKSPACE", 200.0, 230.0, 25);
	}
}