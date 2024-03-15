mod piece {
	use macroquad::prelude::*;
	
	const PIECE_SPRITE_SIZE: f32 = 18.0;
	const PIECE_BORDER: f32 = 4.0; // Space between pieces 	
	
	pub const PIECE_SIZE: f32 = PIECE_SPRITE_SIZE + PIECE_BORDER;
	
	pub enum Bomb {
		Horizontal,
		Vertical,
		Adjacent,
		Color,
	}
	
	pub enum PieceState {
		Idle,
		Fall,
	}
	
	pub struct Piece {
		state: PieceState,
		position: (f32, f32),
		pub color: Option<Color>,
		bomb: Option<Bomb>,
	}
	
	impl Piece {
		// Spawn new regular piece with a random color 
		pub fn new(x: f32, y: f32) -> Self {
			let colors = [RED, LIME, BLUE];
			// let colors = [RED, LIME, BLUE, VIOLET, ORANGE, WHITE];
			let c = colors[rand::gen_range(0, colors.len())];
			
			return Self {
				state: PieceState::Idle,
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

mod board {
	use std::collections::HashMap;
	use crate::match3::piece::*;
	
	const BOARD_W: usize = 8;
	const BOARD_H: usize = 6;
	
	enum BoardState {
		Idle,
		PiecesFalling,
	}
	
	pub struct Board {
		state: BoardState,
		pieces: Vec<Piece>,
	}
	
	impl Board {
		pub fn new() -> Self {
			let capacity = BOARD_W * BOARD_H;
			let mut pieces = Vec::with_capacity(capacity);
			
			for i in 0 .. capacity {
				let board_x = (i % BOARD_W) as f32;
				let board_y = (i / BOARD_W) as f32;
				let x = (board_x + 1.0) * PIECE_SIZE * 2.0;
				let y = (board_y + 1.0) * PIECE_SIZE * 2.0;				
				pieces.push(Piece::new(x, y));
			}
			
			let mut board = Self {
				state: BoardState::Idle,
				pieces,
			};
			
			board.check_matches();
			
			return board;
		}
		
		pub fn draw(&self) {
			self.pieces.iter().for_each(Piece::draw);
		}
		
		fn get_piece(&self, x: usize, y: usize) -> &Piece {
			let i = y * BOARD_W + x;
			return self.pieces.get(i).unwrap();
		}
		
		// Traverse grid first by columns then rows. For each piece, iterate through remaining
		// pieces below or to the right to see how many other pieces match the first piece's 
		// color, if any. Finally, combine any vertical and horizontal matches at their shared
		// piece and return a list of all matches as lists of piece positions.
		fn check_matches(&mut self) -> Vec<Vec<(usize, usize)>>{
			let mut matches = Vec::new();			
			let mut pos_to_matches_index = HashMap::new();
			
			// By columns
			for x in 0 .. BOARD_W {
				let mut y1 = 0;
				
				while y1 <= BOARD_H - 2 {					
					let y1_color = match self.get_piece(x, y1).color {
						Some(c) => c,
						None => {
							y1 += 1;
							continue;
						}
					};
					
					let mut m = vec![(x, y1)];
					
					for y2 in y1 + 1 .. BOARD_H {						
						let y2_color = match self.get_piece(x, y2).color {
							Some(c) => c,
							None => {
								y1 = y2;
								break;
							}
						};
						
						if y1_color == y2_color {
							m.push((x, y2));							
						} else {
							y1 = y2;
							break;
						}
						
						if y2 == BOARD_H - 1 {
							y1 = BOARD_H;
							break;
						}
					}
					
					if m.len() > 2 {
						// Record which 'matches vec' each position belongs to
						let m_index = matches.len();
						for pos in m.iter() {
							pos_to_matches_index.insert(*pos, m_index);
						}
						
						matches.push(m);
					}
				}
			}
			
			// By rows
			for y in 0 .. BOARD_H {
				let mut x1 = 0;
				
				while x1 <= BOARD_W - 2 {					
					let x1_color = match self.get_piece(x1, y).color {
						Some(c) => c,
						None => {
							x1 += 1;
							continue;
						}
					};
					
					let mut m = vec![(x1, y)];
					
					for x2 in x1 + 1 .. BOARD_W { 
						let x2_color = match self.get_piece(x2, y).color {
							Some(c) => c,
							None => {
								x1 = x2;
								break;
							}
						};
						
						if x1_color == x2_color {
							m.push((x2, y));
						} else {
							x1 = x2;
							break;
						}
						
						if x2 == BOARD_W - 1 {
							x1 = BOARD_W;
							break;
						}
					}
					
					if m.len() > 2 {
						let mut should_combine = None;
						
						// Iterate through each position in match, see if it already belongs 
						// to an existing 'matches vec'. 
						for (i, pos) in m.iter().enumerate() {
							if let Some(match_index) = pos_to_matches_index.get(pos) {								
								should_combine = Some((i, match_index));
								break;
							}
						}
						
						// Append pieces to existing 'match' if necessary, remove duplicate.
						// Otherwise simply add to matches vec to create a new 'match'.
						match should_combine {
							Some((duplicate_index, match_index)) => {
								m.swap_remove(duplicate_index);
								let existing = matches.get_mut(*match_index).unwrap();
								existing.append(&mut m);
							},
							
							None => matches.push(m),
						}
					}
				}
			}
			
			println!("MATCHES:");
			for (i, m) in matches.iter().enumerate() {
				println!(" {i}");
				for (x, y) in m {
					println!("  ({}, {})", x, y);
				}
			}
			
			return matches;
		}
	}	
}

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