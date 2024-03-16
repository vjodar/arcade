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
			// let colors = [RED, LIME, BLUE, VIOLET, ORANGE, WHITE];
			let colors = [RED, LIME, BLUE];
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
	use std::collections::HashSet;
	use crate::match3::piece::*;
	
	const BOARD_W: usize = 8;
	const BOARD_H: usize = 6;
	
	enum BoardState {
		Idle,
		PiecesFalling,
	}
	
	pub struct Board {
		state: BoardState,
		w: i32, h: i32,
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
				w: BOARD_W as i32,
				h: BOARD_H as i32,
				pieces,
			};
			
			board.check_matches();
			
			return board;
		}
		
		pub fn draw(&self) {
			self.pieces.iter().for_each(Piece::draw);
		}
		
		fn within_bounds(&self, x: i32, y: i32) -> bool {
			return !(x < 0 || y < 0 || x >= self.w || y >= self.h);
		}
		
		fn get_piece(&self, pos: (i32, i32)) -> Option<&Piece> {
			let (x, y) = pos;
			if !self.within_bounds(x, y) { return None }
			
			let i = (y * self.w + x) as usize;
			return self.pieces.get(i);
		}
		
		// Breaks the grid up into its subgraphs, returns a list containing all subgraphs.
		// Each subgraph is a grouping of matching adjacent colored board pieces.
		fn get_subgraphs_all(&self) -> Vec<HashSet<(i32, i32)>> {
			let mut connections = Vec::new();
			let mut visited = HashSet::new();
			
			for i in 0 .. self.pieces.len() {
				let (x, y) = {
					let i = i as i32;
					let x = i % self.w;
					let y = i / self.w;
					let pos = (x, y);
					if visited.insert(pos) == false { continue }
					pos
				};
				
				if let Some(subgraph) = self.get_subgraph(x, y) {
					for pos in subgraph.iter() { visited.insert(*pos); }
					connections.push(subgraph);					
				}
			}
			
			return connections;
		}
		
		// Perform a DFS traversal on a board piece given its position to find its subgraph.
		// Will not include any subgraphs of non-colored (bomb) pieces.
		// subgraphs are returned as HashSets
		fn get_subgraph(&self, x: i32, y: i32) -> Option<HashSet<(i32, i32)>> {
			let cur_color = self.get_piece((x, y)).unwrap().color?;
			
			let mut subgraph = vec![(x, y)];
			let mut open = vec![(x, y)];
			let mut closed = HashSet::new();
			
			while let Some((cur_x, cur_y)) = open.pop() {					
				let adj_pos = [(-1, 0), (1, 0), (0, -1), (0, 1)]
					.into_iter()
					.map(|(off_x, off_y)| (cur_x + off_x, cur_y + off_y))
					.filter(|(x, y)| self.within_bounds(*x, *y));
					
				for pos in adj_pos {
					if closed.insert(pos) {							
						if let Some(adj_color) = self.get_piece(pos).unwrap().color {
							if cur_color == adj_color {
								open.push(pos);
								subgraph.push(pos);
							}
						}
					} 
				}	
				
				closed.insert((cur_x, cur_y));
			}
			
			// Convert subgraph Vec into HashSet and return
			return Some(subgraph.into_iter().collect());
		}
		
		// Remove any pieces that aren't a part of a vertical or horizontal match 3
		// configuration from each subgraph in board to find all valid matchings.
		fn check_matches(&self) -> Vec<Vec<(i32, i32)>> {
			let subgraphs = self.get_subgraphs_all();
			let mut matchings = Vec::new();
			
			let match3_configurations = [
				[(-1, 0), (-2, 0)], // two pieces to the left
				[(1, 0), (2, 0)], 	// two pieces to the right
				[(0, -1), (0, -2)], // two pieces above 
				[(0, 1), (0, 2)], 	// two pieces below
				[(-1, 0), (1, 0)], 	// middle of two pieces horizontally
				[(0, -1), (0, 1)], 	// middle of two pieces vertically
			];
			
			for subgraph in subgraphs.iter() {
				if subgraph.len() < 3 { continue }
				
				let mut valid = HashSet::new();
				
				// Iterate over every piece of the subgraph. If piece is a part of any valid 
				// match3 configuration, add it to valid set and continue to next piece.
				'piece: for (x, y) in subgraph.iter() {
					for offsets in match3_configurations.iter() {
						if offsets.into_iter()
							.all(|(off_x, off_y)| subgraph.contains(&(x + off_x, y + off_y))) 
						{
							valid.insert((*x, *y));
							continue 'piece;								
						}
					}
				}
				
				if valid.len() > 0 {
					let v: Vec<(i32, i32)> = valid.into_iter().collect();
					matchings.push(v);					
				}
			}
			
			println!("MATCHES:");
			for (i, m) in matchings.iter().enumerate() {
				println!(" {i}");
				for (x, y) in m {
					println!("  ({}, {})", x, y);
				}
			}

			return matchings;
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