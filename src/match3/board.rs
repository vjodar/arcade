use std::collections::HashSet;
use macroquad::prelude::*;
use crate::{
	get_virtual_mouse,
	match3::piece::*,
};

const BOARD_W: i32 = 8;
const BOARD_H: i32 = 6;

// All valid piece colors
const COLORS: [Color; 3] = [RED, LIME, BLUE];
// const COLORS: [Color; 6] = [RED, LIME, BLUE, VIOLET, ORANGE, WHITE];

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
	// Pieces are falling into place 
	PiecesFalling, 	
	
	// Check for and remove all match3s on board
	CheckAll, 	
	
	// Waiting for player input 
	Idle,
	
	// Cursor is hovering over a piece 
	Hover(usize),
	
	// Player has clicked on a piece to swap
	Selected {
		index: usize,
		adj: HashSet<usize>,
	},
	
	// Target piece selected and cursor is hovering over an adjacent piece 
	SelectedHoverAdjacent(usize, usize),
	
	// Swapping two pieces 
	Swap(usize, usize),
}

pub struct Board {
	state: BoardState,	
	pieces: Vec<Piece>,
}

impl Board {
	pub fn new() -> Self {
		let capacity = (BOARD_W * BOARD_H) as usize;
		let mut pieces = Vec::with_capacity(capacity);
		
		// Initial Layout for testing
		let debug = true;
		let layout = [
			0, 1, 0, 1, 0, 1, 0, 1,
			1, 0, 1, 0, 1, 0, 1, 0,
			0, 1, 0, 1, 0, 1, 0, 1,
			1, 0, 1, 0, 1, 0, 1, 0,
			0, 1, 0, 1, 0, 1, 0, 1,
			1, 0, 1, 0, 1, 0, 1, 0,
		];
		let get_color = |i| COLORS[layout[i]];
		
		for i in 0 .. capacity {
			let (bx, by) = to_position(i);
			let board_x = bx as f32;
			let board_y = by as f32;
			let x = (board_x + 1.0) * Piece::SIZE * 2.0;
			// let y = board_y - Piece::SIZE * i as f32;
			let y = (board_y + 1.0) * Piece::SIZE * 2.0 - 50.0;
			let color = if debug { get_color(i) } else { rnd_color() };
			pieces.push(Piece::new(x, y, color));
		}
		
		return Self {
			state: BoardState::PiecesFalling,
			pieces,
		};
	}
	
	pub fn update(&mut self) {
		match self.state {
			BoardState::PiecesFalling => {
				self.update_piecesfalling();
				self.draw_pieces(None);
			},
			
			BoardState::CheckAll => {
				self.update_check_all();
				self.draw_pieces(None);
			},
			
			BoardState::Idle => {
				self.update_idle();
				self.draw_pieces(None);
			},
			
			BoardState::Hover(i) => {
				self.update_hover(i);
				self.draw_pieces(Some((i, 1.1)));
			},
			
			BoardState::Selected { .. } => {
				self.update_selected();
			},
			
			BoardState::SelectedHoverAdjacent(target, adjacent) => {
				self.update_selected_hover_adjacent(target, adjacent);
			},
			
			BoardState::Swap(p1, p2) => {
				self.update_swap(p1, p2);
			},
		}
	}
	
	fn draw_pieces(&self, focused_piece: Option<(usize, f32)>) {		
		match focused_piece {
			Some((index, scale)) => {				
				for (i, p) in self.pieces.iter().enumerate() {
					p.draw(if i == index { Some(scale) } else { None });
				}
			},
			None => self.pieces.iter().for_each(|p| p.draw(None)),
		}
	}
	
	// Swap two pieces' sprites. Once swap is completed, swap their positions in
	// pieces vec and transition to check_points state 
	fn update_swap(&mut self, p1: usize, p2: usize) {
		
	}
	
	// Once mouse is hovering over a piece, transition to Hover state
	fn update_idle(&mut self) {		
		let (mx, my) = get_virtual_mouse();
		let mouse_over = self.pieces.iter().position(|p| p.contains_point(mx, my));
		if let Some(i) = mouse_over {
			self.state = BoardState::Hover(i);
		}
	}
	
	// If mouse moves away from hovering piece, transition to Idle state.
	// Otherwise if mouse is clicked over hovering piece, transition to Selected state.
	fn update_hover(&mut self, hover_piece_index: usize) {
		let (mx, my) = get_virtual_mouse();	
		let (x, y) = to_position(hover_piece_index);
		let piece = self.get_piece_mut(x, y);			
		let mouse_moved_away = !piece.contains_point(mx, my);
		let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
		
		if mouse_moved_away {
			self.state = BoardState::Idle;
			
		} else if mouse_pressed {
			self.state = BoardState::Selected { 
				index: hover_piece_index, 
				adj: get_adjacent_indexes(hover_piece_index), 
			};
		}
	}
	
	// Once user hovers over an adjacent piece, transition to SelectedHoverAdjacent
	fn update_selected(&mut self) {
		let BoardState::Selected { index, ref adj } = self.state else { panic!() };
		
		// Draw Pieces, draw selected piece at 1.2x and adjacent pieces at 1.1x
		for (i, p) in self.pieces.iter().enumerate() {
			if i == index {
				p.draw(Some(1.2));
				
			} else if adj.contains(&i) {
				p.draw(Some(1.1));
				
			} else {
				p.draw(None);
			}
		}
		
		// Get the index of piece the mouse is on, if any 
		let (mx, my) = get_virtual_mouse();
		let cursor_piece = self.pieces.iter().position(|p| p.contains_point(mx, my));
		
		if let Some(i) = cursor_piece {
			// Cursor has moved over an adjacent piece
			if adj.contains(&i) {
				self.state = BoardState::SelectedHoverAdjacent(index, i);
				return;
			}
			
			// Not click, return early
			if !is_mouse_button_pressed(MouseButton::Left) { return }		
			
			// Clicked on already selected piece, return to Hover state .
			if i == index {
				self.state = BoardState::Hover(i);
				return;
			} 
			
			// Clicked on some other piece, select it instead.
			self.state = BoardState::Selected { 
				index: i, 
				adj: get_adjacent_indexes(i), 
			};
		}
	}
	
	// If cursor leaves adjacent, return to Selected state. 
	// If player clicks on adjacent, switch to swap state 
	fn update_selected_hover_adjacent(&mut self, target: usize, adjacent: usize) {
		for (i, p) in self.pieces.iter().enumerate() {
			match i == target || i == adjacent {
				true => p.draw(Some(1.2)),
				false => p.draw(None),
			}
		}
		
		let (mx, my) = get_virtual_mouse();
		if !self.pieces[adjacent].contains_point(mx, my) {
			self.state = BoardState::Selected { 
				index: target, 
				adj: get_adjacent_indexes(target), 
			};
			return;
		}
		
		if is_mouse_button_pressed(MouseButton::Left) {
			self.state = BoardState::Swap(target, adjacent);
		}
	}
	
	// Move any falling piece down until all are in their resting position, then
	// transition to Check state.
	fn update_piecesfalling(&mut self) {
		let query = self.pieces 
			.iter_mut()
			.enumerate()
			.filter(|(_, p)| p.state == PieceState::Fall)
			.map(|(i, p)| (&mut p.state, &mut p.speed, &mut p.y, index_to_y_pos(i)));
			
		let dt = get_frame_time();
		for (state, speed, y_current, y_final) in query {
			*speed += Piece::ACCEL * dt;
			let dist = y_final - *y_current;
			let vy = *speed * dt;
			let dy = dist.clamp(-vy, vy);
			*y_current += dy;
			
			if *y_current == y_final {
				*speed = Piece::MIN_SPEED;
				*state = PieceState::Idle;
			}
		}
		
		// Once all pieces are idle, switch to BoardState::Idle
		if self.pieces.iter().all(|p| p.state == PieceState::Idle) {			
			self.state = BoardState::CheckAll;
		}
	}
	
	// Check for match3's. If none, transition to Idle state. Otherwise, remove all 
	// pieces in a match3, place them above the screen, transition to PiecesFalling state.
	fn update_check_all(&mut self) {
		let match3_all = self.match3_check_all();
		
		if match3_all.is_empty() {
			self.state = BoardState::Idle;
			return;
		}
		
		for match3 in match3_all.iter() {
			for pos in match3 {
				let (x, y_initial) = *pos;
				
				// Set piece to be above the topmost piece and change to a random color.
				let topmost = self.get_piece(x, 0).y;
				let piece = self.get_piece_mut(x, y_initial);
				piece.y = topmost - Piece::SIZE * 2.0;
				piece.color = Some(rnd_color());
				
				// For each piece in the match3, 'bubble' it up by swapping  
				// it with the piece above until it's in the top row.
				for y in (1 ..= y_initial).rev() {
					self.pieces.swap(to_index(x, y), to_index(x, y - 1));
				}
				
				// Set all affected pieces to Fall state 
				for y in 0 ..= y_initial {
					self.get_piece_mut(x, y).state = PieceState::Fall;
				}
			}
		}
		
		// Transition board to Falling state 
		self.state = BoardState::PiecesFalling;
	}
	
	fn get_piece(&self, x: i32, y: i32) -> &Piece {
		return self.pieces.get(to_index(x, y)).unwrap();
	}
	
	fn get_piece_mut(&mut self, x: i32, y: i32) -> &mut Piece {
		return self.pieces.get_mut(to_index(x, y)).unwrap();
	}
	
	// Breaks the grid up into its subgraphs, returns a list containing all subgraphs.
	// Each subgraph is a grouping of matching adjacent colored board pieces.
	fn get_subgraphs_all(&self) -> Vec<HashSet<(i32, i32)>> {
		let mut subgraphs = Vec::new();
		let mut visited = HashSet::new();
		
		for i in 0 .. self.pieces.len() {
			let (x, y) = {
				let pos = to_position(i);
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
		let cur_color = self.get_piece(x, y).color?;
		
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
					let (x, y) = pos;
					if let Some(adj_color) = self.get_piece(x, y).color {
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

// Returns the index of the element in the flat array given its grid position 
fn to_index(x: i32, y: i32) -> usize {
	return (y * BOARD_W + x) as usize;
}

// Returns the grid position of an element given its index in the flat array
fn to_position(index: usize) -> (i32, i32) {
	let i = index as i32;
	return (i % BOARD_W, i / BOARD_W);
}

// Given an index in pieces vec, return that piece's resting y-position
fn index_to_y_pos(index: usize) -> f32 {
	let board_y = (index as i32 / BOARD_W) as f32;
	let y = (board_y + 1.0) * Piece::SIZE * 2.0;
	return y;
}

// Return a random color
fn rnd_color() -> Color {
	return COLORS[rand::gen_range(0, COLORS.len())];
}
	
// Returns the indexes of the pieces adjacent to given piece's index as a HashSet
fn get_adjacent_indexes(index: usize) -> HashSet<usize> {
	let (x, y) = to_position(index);
	return [(-1, 0), (1, 0), (0, -1), (0, 1)]
		.into_iter()
		.map(|(off_x, off_y)| (x + off_x, y + off_y))
		.filter(|(x, y)| within_bounds(*x, *y))
		.map(|(x, y)| to_index(x, y))
		.collect();
}

// Given a subgraph, return the match3 by removing any piece that isn't a part of any 
// vertical or horizontal match3 configuration.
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