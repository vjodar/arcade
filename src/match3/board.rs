use macroquad::prelude::*;
use std::collections::HashSet;
use crate::match3::piece::*;

const BOARD_W: i32 = 8;
const BOARD_H: i32 = 6;

// While evaluating a piece, these offsets are used to get the 
// other two pieces of a potential match3
const MATCH3_CONFIGURATIONS: [[(i32, i32); 2]; 6] = [
	[(-1, 0), (-2, 0)], // two pieces to the left
	[(1, 0), (2, 0)], 	// two pieces to the right
	[(0, -1), (0, -2)], // two pieces above 
	[(0, 1), (0, 2)], 	// two pieces below
	[(-1, 0), (1, 0)], 	// middle of two pieces horizontally
	[(0, -1), (0, 1)], 	// middle of two pieces vertically
];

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
		let mut pieces = Vec::with_capacity(capacity as usize);
		
		// Initial Layout for testing
		let debug = true;
		let colors = [RED, LIME, BLUE, VIOLET, ORANGE, WHITE];
		let layout = [
			0, 1, 0, 1, 0, 1, 0, 1,
			1, 0, 1, 0, 1, 0, 1, 0,
			0, 1, 0, 1, 0, 1, 0, 1,
			1, 0, 1, 0, 1, 0, 1, 0,
			0, 1, 0, 1, 0, 1, 0, 1,
			1, 0, 1, 0, 1, 0, 1, 0,
		];
		let get_color = |i| colors[layout[i as usize]];
		let rnd_color = || colors[rand::gen_range(0, colors.len())];
		
		for i in 0 .. capacity {
			let board_x = (i % BOARD_W) as f32;
			let board_y = (i / BOARD_W) as f32;
			let x = (board_x + 1.0) * PIECE_SIZE * 2.0;
			let y = board_y - 30.0 * i as f32;
			let color = if debug { get_color(i) } else { rnd_color() };
			pieces.push(Piece::new(x, y, color));
		}
		
		let board = Self {
			state: BoardState::PiecesFalling,
			pieces,
		};
		
		// testing 
		println!("ALL MATCH3:");
		let match3_all = board.match3_check_all();
		for (i, m) in match3_all.iter().enumerate() {
			println!(" {i}");
			for (x, y) in m {
				println!("  ({}, {})", x, y);
			}
		}
		println!("MATCH3 AT (0, 0):");
		let match3_piece = board.match3_check_piece(0, 0);
		if let Some(m) = match3_piece {
			for (x, y) in m {
				println!(" ({}, {})", x, y);
			}
		}
		// testing 
		
		return board;
	}
	
	pub fn update(&mut self) {
		match self.state {
			BoardState::Idle => (),
			BoardState::PiecesFalling => self.update_piecesfalling(),
		}
	}
	
	fn update_piecesfalling(&mut self) {
		let query = self.pieces 
			.iter_mut()
			.enumerate()
			.filter(|(_, p)| p.state == PieceState::Fall)
			.map(|(i, p)| (&mut p.state, &p.speed, &mut p.y, index_to_y_pos(i)));
			
		for (state, speed, y_current, y_final) in query {
			let dist = y_final - *y_current;
			let vy = speed * get_frame_time();
			let dy = dist.clamp(-vy, vy);
			*y_current += dy;
			
			if *y_current == y_final {
				*state = PieceState::Idle;
			}
		}
		
		// Once all pieces are idle, switch to BoardState::Idle
		if self.pieces.iter().all(|p| p.state == PieceState::Idle) {
			println!("Switching to BoardState::Idle");
			self.state = BoardState::Idle;
		}
	}
	
	pub fn draw(&self) {
		self.pieces.iter().for_each(Piece::draw);
	}	
	
	fn get_piece(&self, pos: (i32, i32)) -> Option<&Piece> {
		let (x, y) = pos;
		if !within_bounds(x, y) { return None }
		
		let i = (y * BOARD_W + x) as usize;
		return self.pieces.get(i);
	}
	
	// Breaks the grid up into its subgraphs, returns a list containing all subgraphs.
	// Each subgraph is a grouping of matching adjacent colored board pieces.
	fn get_subgraphs_all(&self) -> Vec<HashSet<(i32, i32)>> {
		let mut subgraphs = Vec::new();
		let mut visited = HashSet::new();
		
		for i in 0 .. self.pieces.len() {
			let (x, y) = {
				let i = i as i32;
				let x = i % BOARD_W;
				let y = i / BOARD_W;
				let pos = (x, y);
				if visited.insert(pos) == false { continue }
				pos
			};
			
			if let Some(subgraph) = self.get_subgraph(x, y) {
				for pos in subgraph.iter() { visited.insert(*pos); }
				subgraphs.push(subgraph);					
			}
		}
		
		return subgraphs;
	}
	
	// Perform a DFS traversal on a board piece given its position to find its subgraph.
	// Will not include any subgraphs of non-colored (bomb) pieces.
	// subgraphs are returned as HashSets
	fn get_subgraph(&self, x: i32, y: i32) -> Option<HashSet<(i32, i32)>> {
		let cur_color = self.get_piece((x, y)).unwrap().color?;
		
		let mut subgraph = HashSet::from([(x, y)]);
		let mut open = vec![(x, y)];
		let mut closed = HashSet::new();
		
		while let Some((cur_x, cur_y)) = open.pop() {					
			let adj_pos = [(-1, 0), (1, 0), (0, -1), (0, 1)]
				.into_iter()
				.map(|(off_x, off_y)| (cur_x + off_x, cur_y + off_y))
				.filter(|(x, y)| within_bounds(*x, *y));
				
			for pos in adj_pos {
				if closed.insert(pos) {							
					if let Some(adj_color) = self.get_piece(pos).unwrap().color {
						if cur_color == adj_color {
							open.push(pos);
							subgraph.insert(pos);
						}
					}
				} 
			}
			
			closed.insert((cur_x, cur_y));
		}
		
		// Convert subgraph Vec into HashSet and return
		return Some(subgraph);
	}
	
	// Return the match3 connected to a piece at given position, if any.
	fn match3_check_piece(&self, x: i32, y: i32) -> Option<Vec<(i32, i32)>> {		
		let subgraph = self.get_subgraph(x, y)?;
		return get_match3(&subgraph).map(|m| m.into_iter().collect());
	}
	
	// Return a list of all match3's on the board.
	fn match3_check_all(&self) -> Vec<Vec<(i32, i32)>> {
		let subgraphs = self.get_subgraphs_all();
		let mut matchings = Vec::new();
		
		for subgraph in subgraphs.iter() {
			if let Some(matching) = get_match3(subgraph) {
				let v: Vec<(i32, i32)> = matching.into_iter().collect();
				matchings.push(v);
			}
		}

		return matchings;
	}
}

// Returns true if given position is within board bounds
fn within_bounds(x: i32, y: i32) -> bool {
	return !(x < 0 || y < 0 || x >= BOARD_W || y >= BOARD_H);
}

// Given an index in pieces vec, return that piece's resting y-position
fn index_to_y_pos(index: usize) -> f32 {
	let board_y = (index as i32 / BOARD_W) as f32;
	let y = (board_y + 1.0) * PIECE_SIZE * 2.0;
	return y;
}

// Given a subgraph, return the match3 by removing any piece that isn't a part of any 
// vartical or horizontal match3 configuration.
fn get_match3(subgraph: &HashSet<(i32, i32)>) -> Option<HashSet<(i32, i32)>> {
	if subgraph.len() < 3 { return None }	
		
	let mut valid = HashSet::new();
	
	// Iterate over every piece of the subgraph. If piece is a part of any valid 
	// match3 configuration, add it to valid set and continue to next piece.
	for (x, y) in subgraph.iter() {
		for offsets in MATCH3_CONFIGURATIONS.iter() {
			if offsets.into_iter()
				.all(|(off_x, off_y)| subgraph.contains(&(x + off_x, y + off_y))) 
			{
				valid.insert((*x, *y));
				break;								
			}
		}
	}
	
	if valid.len() < 3 { return None } 
	
	return Some(valid);
}