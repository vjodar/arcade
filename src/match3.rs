mod piece {
	use macroquad::prelude::*;
	
	const PIECE_SPRITE_SIZE: f32 = 20.0;
	const PIECE_BORDER: f32 = 2.0; // Space between pieces 	
	pub const PIECE_SIZE: f32 = PIECE_SPRITE_SIZE + PIECE_BORDER;
	
	enum Bomb {
		Horizontal,
		Vertical,
		Adjacent,
		Color,
	}
	
	pub struct Piece {
		position: (f32, f32),
		color: Option<Color>,
		bomb: Option<Bomb>,
	}
	
	impl Piece {
		// Spawn new regular piece with a random color 
		pub fn new(x: f32, y: f32) -> Self {
			let colors = [RED, LIME, BLUE, VIOLET, ORANGE, WHITE];
			let c = colors[rand::gen_range(0, colors.len())];
			
			return Self {
				position: (x, y),
				color: Some(c),
				bomb: None,
			}
		}
		
		pub fn draw(&self) {
			if let Some(c) = self.color {
				let (x, y) = self.position;
				draw_circle(x, y, PIECE_SPRITE_SIZE, c);
			}
		}
	}
}

use macroquad::prelude::*;
use crate::{
	utils::{
		text,
	},
	match3::{
		piece::*,
	}
};

const BOARD_W: usize = 8;
const BOARD_H: usize = 6;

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
	board: Vec<Piece>,
}

impl Match3 {
	pub fn new() -> Self {
		return Self {
			state: State::Title,
			board: Vec::with_capacity(BOARD_W * BOARD_H),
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
			// Fill board with pieces
			for i in 0 .. self.board.capacity() {
				let board_x = (i % BOARD_W) as f32;
				let board_y = (i / BOARD_W) as f32;
				let x = (board_x + 1.0) * PIECE_SIZE * 2.0;
				let y = (board_y + 1.0) * PIECE_SIZE * 2.0;
				self.board.push(Piece::new(x, y));
			}
			
			self.state = State::Play;
		}
		
		text("Match 3", 200.0, 100.0, 50);
		text("Start: SPACEBAR", 200.0, 220.0, 25);	
	}
	
	fn update_play(&mut self) {		
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Gameover;
		}
		
		self.board.iter().for_each(Piece::draw);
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