use std::collections::{
	HashSet,
	HashMap,
};
use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
    text::{ TextParams, TextAlign::* },
	utils::{ Timer, TimerResult },
	get_virtual_mouse,
	match3::{
		piece::*,
		bubble::*,
	},
};

const BOARD_W: i32 = 7;
const BOARD_H: i32 = 7;
const TIME_LIMIT: f32 = 100.0;

// While evaluating a piece in a subgraph, these offsets are used to get the 
// other two pieces of a potential match3
const MATCH3_CONFIGURATIONS: [[(i32, i32); 2]; 6] = [
	[(-1, 0), (-2, 0)], // two pieces to the left
	[(1, 0), (2, 0)], 	// two pieces to the right
	[(0, -1), (0, -2)], // two pieces above 
	[(0, 1), (0, 2)], 	// two pieces below
	[(-1, 0), (1, 0)], 	// middle of two pieces horizontally
	[(0, -1), (0, 1)], 	// middle of two pieces vertically
];

// These offsets are used to determine if a piece can be swapped into a match3
// . . . o . . .
// . . o o o . .
// . o o 3 o o .
// o o 1 p 2 o o
// . o o 4 o o .
// . . o o o . .
// . . . o . . .
const VALID_SWAP_CONFIGURATIONS: [[(i32, i32); 2]; 16] = [
	[(-3, 0), (-2, 0)], [(-1, -1), (-1, 1)], [(-1, -1), (-1, -2)], [(-1, 1), (-1, 2)],
	[(3, 0), (2, 0)], [(1, -1), (1, 1)], [(1, -1), (1, -2)], [(1, 1), (1, 2)],
	[(0, -3), (0, -2)], [(-1, -1), (1, -1)], [(-1, -1), (-2, -1)], [(1, -1), (2, -1)],
	[(0, 3), (0, 2)], [(-1, 1), (1, 1)], [(-1, 1), (-2, 1)], [(1, 1), (2, 1)],
];

enum SwapDirection {
	Forward,	// After a Forward swap, board will check for Match3s.
	Backward,	// After a Backward swap, board will return to Idle.
}

enum BoardState {
	// Pieces are falling into place 
	PiecesFalling, 	
	
	// Check for and remove all match3s on board
	CheckAll,
	
	// Check for an remove all match3s resulting from swapping two pieces.
	CheckPieces(usize, usize),
	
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
	Swap {
		p1_index: usize,
		p1_dest: (f32, f32),
		p2_index: usize,
		p2_dest: (f32, f32),
		swap_dir: SwapDirection,
	},
	
	// Pieces will complete a popping animation before being removed 
	Pop {
		pieces: Vec<usize>,
		bombs: HashMap<usize, Bomb>,
		scale: f32,
		duration: f32,
	},
	
	Gameover {
		pop_timer: Timer,
		scale: f32,
		gameover_text: String,
	},
}

impl BoardState {	
	fn selected(index: usize) -> Self {
		return Self::Selected { 
			index, 
			adj: get_adjacent_indexes(index),
		};
	}
	
	fn swap(p1: usize, p2: usize, direction: SwapDirection) -> Self {
		return Self::Swap {
			p1_index: p1,
			p1_dest: to_screen_pos(p2),
			p2_index: p2,
			p2_dest: to_screen_pos(p1),
			swap_dir: direction,
		}
	}
	
	fn pop(mut pieces: Vec<usize>, bombs: HashMap<usize, Bomb>) -> Self {
		let scale = 1.0;
		let duration = 0.3;
		pieces.sort_unstable();
		return Self::Pop { scale, duration, pieces, bombs };
	}
	
	fn pop_pieces(piece_positions: Vec<(i32, i32)>) -> Self {
		return Self::pop(
			piece_positions.into_iter().map(|(x, y)| to_index(x, y)).collect(), 
			HashMap::new()
		);
	}
	
	// Given a list of match3s, go through them to find which are 
	fn pop_match3s(match3s: Vec<Vec<(i32, i32)>>) -> Self {
		let mut pieces = Vec::new();
		let mut bombs = HashMap::new();
		
		// If a match3 is a match4/5+, remove from match3 and set as appropriate bomb
		for match3 in match3s {			
			let count = match3.len();
			if count > 3 {
				let (x_min, y_min, x_max, y_max) = get_bounds(&match3);
				let bomb = match (count, y_min == y_max, x_min == x_max) {
					(4, true, _) => Bomb::Horizontal,
					(4, _, true) => Bomb::Vertical,
					(5.., false, false) => Bomb::Cross,
					(5.., _, _) => Bomb::Color,
					_ => panic!(),
				};
				
				// Mark piece as a bomb
				let (bx, by) = match3[0];
				bombs.insert(to_index(bx, by), bomb);
			}
			
			// Move everything from match3 into pieces
			match3.into_iter().map(|(x, y)| to_index(x, y)).for_each(|i| pieces.push(i));
		}	
		
		return Self::pop(pieces, bombs);
	}
	
	fn gameover(gameover_text: String) -> Self {
		return Self::Gameover {
			pop_timer: Timer::new(0.3, true),
			scale: 1.0,
			gameover_text,
		}
	}
}

pub struct Board {
	state: BoardState,	
	pieces: Vec<Piece>,
	bubbles: Vec<Bubble>,
	score: usize,
	timer: Timer,
}

impl Board {	
	pub fn new() -> Self {		
		let capacity = (BOARD_W * BOARD_H) as usize;
		
		// Initial Layout for testing
		let debug = false;		
		let r = PieceType::Color(RED);
		let g = PieceType::Color(LIME);
		let b = PieceType::Color(BLUE);
		let p = PieceType::Color(VIOLET);
		let o = PieceType::Color(ORANGE);
		let w = PieceType::Color(GRAY);
		let h = PieceType::Bomb(Bomb::Horizontal);
		let v = PieceType::Bomb(Bomb::Vertical);
		let x = PieceType::Bomb(Bomb::Cross);
		let c = PieceType::Bomb(Bomb::Color);
		let debug_layout = vec![
			r, g, r, g, r, g, r, r,
			g, r, g, r, g, r, g, r,
			r, g, r, g, r, g, r, g,
			g, r, v, r, g, r, g, r,
			r, g, r, g, r, g, x, g,
			b, p, h, o, w, r, g, c,
		];
		
		let layout = match debug {
			true => debug_layout,
			false => starting_layout(),
		};
		
		let mut board = Self {
			state: BoardState::PiecesFalling,
			pieces: (0..capacity)
				.map(|i| (i, to_screen_pos(i)))
				.map(|(i, (x, y))| Piece::new(x, y - Piece::SIZE * i as f32, layout[i]))
				// .map(|(i, (x, y))| Piece::new(x, y - 50.0, layout[i]))
				.collect(),
			bubbles: Vec::new(),
			score: 0,
			timer: Timer::new(TIME_LIMIT, false),
		};
		
		// On the rare occasion that the starting layout has no available moves,
		// convert a random piece to a color bomb!
		if board.has_remaining_moves() == false {
			board.pieces[rand::gen_range(0, capacity)].piece_type = PieceType::Bomb(Bomb::Color);
		}
		
		return board;
	}
	
	// Update game, when game is over, return Gameover text and score
	pub fn update(&mut self) -> Option<(String, usize)> {		
		if let TimerResult::Elapsed = self.timer.update() {
			self.timer.stop();
			self.state = BoardState::gameover(String::from("Time's Up!"));
		}
		
		// Update bubble particles, remove any that return false 
		self.bubbles.retain_mut(Bubble::update);
		
		match self.state {
			// Move any falling piece down until all are in their resting position, then
			// transition to Check state.
			BoardState::PiecesFalling => {
				let query = self.pieces 
					.iter_mut()
					.enumerate()
					.filter(|(_, p)| p.state == PieceState::Fall)
					.map(|(i, p)| (&mut p.state, &mut p.speed, &mut p.y, to_screen_y(i)));
					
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
			},
			
			// Check for match3's. If none, transition to Idle state. Otherwise, remove all 
			// pieces in a match3, place them above the screen, transition to PiecesFalling state.
			BoardState::CheckAll => {				
				let match3s = self.match3_check_all();				
				if match3s.is_empty() {					
					if self.has_remaining_moves() {
						self.state = BoardState::Idle;
						if !self.timer.is_running() { self.timer.start(); }
						return None;
					}
					
					self.state = BoardState::gameover(String::from("No More Moves!"));
					self.timer.stop();
					return None;
				}
				
				self.state = BoardState::pop_match3s(match3s);
			},
			
			// Check for match3s after swapping two pieces. If none swap them back.
			// Otherwise remove pieces in match3 and transition to PiecesFalling state.
			BoardState::CheckPieces(p1, p2) => {
				let match3s: Vec<Vec<(i32, i32)>> = [p1, p2]
					.into_iter()
					.map(|i| to_board_pos(i))
					.filter_map(|(x, y)| self.match3_check_piece(x, y))
					.collect();
					
				self.state = match match3s.is_empty() {
					true => BoardState::swap(p1, p2, SwapDirection::Backward),
					false => BoardState::pop_match3s(match3s),
				};			
			}
			
			// Once duration is elapsed, move all popped colored pieces to top of screen,
			// and giving them a new random color. Convert any piece marked as a bomb.
			// Update pieces Vec accordingly, transition to PiecesFalling state. 
			BoardState::Pop { ref mut scale, ref mut duration, ref pieces, ref bombs } => {
				let dt = get_frame_time();
				*scale += dt * 3.0;
				*duration -= dt;
				
				if *duration < 0.0 { 		
					for i in pieces {
						let index = *i;
						let (x, y_initial) = to_board_pos(index);
						let topmost = self.get_piece(x, 0).y;
						let piece = &mut self.pieces[index];
						
						// If bomb, convert piece and continue to next
						// Spawn bubbles, matching the piece's previous color 
						if let Some(b) = bombs.get(i) {
							piece.piece_type = PieceType::Bomb(*b);
							continue;							
						}
						
						// Spawn bubbles
						let (px, py, ptype) = (piece.x, piece.y, piece.piece_type);
						self.bubbles.extend(Bubble::burst(px, py, ptype));
						
						// Set piece to be above the topmost piece and change to a random color.
						piece.y = topmost - Piece::SIZE * 2.0;
						piece.piece_type = PieceType::Color(Piece::rnd_color());
						
						// For each piece in the match3, 'bubble' it up by swapping  
						// it with the piece above until it's in the top row.
						for y in (1 ..= y_initial).rev() { 
							self.pieces.swap(to_index(x, y), to_index(x, y - 1));
						}
						
						// Set all affected pieces to Fall state 
						for y in 0 ..= y_initial {
							self.pieces[to_index(x, y)].state = PieceState::Fall;
						}
					}
					
					self.score += pieces.len();					
					self.state = BoardState::PiecesFalling;
				}
			},
			
			// Once mouse is hovering over a piece, transition to Hover state
			BoardState::Idle => {
				let (mx, my) = get_virtual_mouse();
				let mouse_over = self.pieces.iter().position(|p| p.contains_point(mx, my));
				if let Some(i) = mouse_over {
					self.state = BoardState::Hover(i);
				}
			},
			
			// If mouse moves away from hovering piece, transition to Idle state.
			// Otherwise if mouse is clicked over hovering piece, transition to Selected state
			// for regular colored pieces, or activate if piece is a bomb.
			BoardState::Hover(i) => {				
				let (mx, my) = get_virtual_mouse();	
				let (x, y) = to_board_pos(i);			
				let piece = &mut self.pieces[i];			
				let mouse_moved_away = !piece.contains_point(mx, my);
				let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
				
				if mouse_moved_away {
					self.state = BoardState::Idle;
					return None;
				} 
				
				if !mouse_pressed { return None }
				
				// Clicked on piece, activate if bomb, select if regular colored piece
				if let PieceType::Bomb(b) = self.pieces[i].piece_type {
					let pieces = self.activate_bomb(x, y, &b);
					self.state = BoardState::pop_pieces(pieces);
					return None;
				}
				
				self.state = BoardState::selected(i);				
			},
			
			// Once user hovers over an adjacent piece, transition to SelectedHoverAdjacent
			BoardState::Selected { index, ref adj } => {
				let (mx, my) = get_virtual_mouse();
				let cursor_piece = self.pieces.iter().position(|p| p.contains_point(mx, my));				
				if let Some(i) = cursor_piece {
					// Cursor has moved over an adjacent piece
					if adj.contains(&i) {
						self.state = BoardState::SelectedHoverAdjacent(index, i);
						return None;
					}
					
					// Not click, return early
					if !is_mouse_button_pressed(MouseButton::Left) { return None }		
					
					// Clicked on already selected piece, return to Hover state.
					if i == index {
						self.state = BoardState::Hover(i);
						return None;
					} 
					
					// Clicked on some other piece, select it instead.
					self.state = BoardState::selected(i);
				}
			},
			
			// If cursor leaves adjacent, return to Selected state. 
			// If player clicks on adjacent, switch to swap state 
			BoardState::SelectedHoverAdjacent(target, adjacent) => {				
				let (mx, my) = get_virtual_mouse();
				if !self.pieces[adjacent].contains_point(mx, my) {
					self.state = BoardState::Selected { 
						index: target, 
						adj: get_adjacent_indexes(target), 
					};
					return None;
				}
				
				if is_mouse_button_pressed(MouseButton::Left) {
					self.state = BoardState::swap(target, adjacent, SwapDirection::Forward);
				}
			},
			
			// Swap two pieces' sprites. Once swap is completed, swap their positions in
			// pieces vec and transition to check_points state 
			BoardState::Swap { p1_index, p1_dest, p2_index, p2_dest, ref swap_dir } => {
				let dt = get_frame_time();
				let done = [(p1_index, p1_dest), (p2_index, p2_dest)]
					.into_iter()
					.map(|(i, (dest_x, dest_y))| {
						let p = &mut self.pieces[i];
						let (dist_x, dist_y) = (dest_x - p.x, dest_y - p.y);
						let vel = Piece::SWAP_SPEED * dt;
						let dx = dist_x.clamp(-vel, vel);
						let dy = dist_y.clamp(-vel, vel);
						p.x += dx;
						p.y += dy;
						
						p.x == dest_x && p.y == dest_y
					})
					.filter(|e| *e)
					.count() == 2;
				
				if done {
					self.pieces.swap(p1_index, p2_index);
					self.state = match swap_dir {
						SwapDirection::Forward => BoardState::CheckPieces(p1_index, p2_index),
						SwapDirection::Backward => BoardState::Idle,
					};
				}
			},
		
			// Pop all pieces into bubbles. Once all bubbles are offscreen, return game over 
			// text and final score to switch to game over screen.
			BoardState::Gameover { ref mut pop_timer, ref mut scale, ref gameover_text } => {				
				match pop_timer.update() {					
					TimerResult::Running => *scale += get_frame_time() * 3.0,
					
					TimerResult::Stopped => if self.bubbles.len() == 0 {
						return Some((String::from(gameover_text), self.score));
					},
					
					TimerResult::Elapsed => {
						for Piece { x, y, piece_type, .. } in self.pieces.iter() {
							self.bubbles.extend(Bubble::burst(*x, *y, *piece_type));
						}
						pop_timer.stop();
					},
				}
			}
		}
		
		return None;
	}
	
	pub fn draw(&self) {
		if self.timer.is_running() {
			let time = (TIME_LIMIT - self.timer.current()) as i32 + 1;
			let timer_text = &format!("Time: {}", time);
			let score_text = &format!("Score: {}", self.score);
            let (x, y) = (SCREEN_RECT.right() - 1.0, 1.0);
            TextParams::new(x, y).font_size(16).align(TopRight).draw(timer_text, None);
            TextParams::new(1.0, y).font_size(16).align(TopLeft).draw(score_text, None);
		}
		
		match self.state {
			BoardState::PiecesFalling => self.draw_pieces(None),
			BoardState::CheckAll => self.draw_pieces(None),
			BoardState::CheckPieces(..) => self.draw_pieces(None),
			BoardState::Idle => self.draw_pieces(None),
			BoardState::Hover(i) => self.draw_pieces(Some((i, 1.1))),
			BoardState::Selected { index, ref adj } => {
				for (i, p) in self.pieces.iter().enumerate() {
					match (i == index, adj.contains(&i)) {
						(false, false) => p.draw(None),
						(true, _) => p.draw(Some(1.2)),
						(_, true) => p.draw(Some(1.1)),
					}
				}
			},
			BoardState::SelectedHoverAdjacent(target, adjacent) => {
				for (i, p) in self.pieces.iter().enumerate() {
					match i == target || i == adjacent {
						true => p.draw(Some(1.2)),
						false => p.draw(None),
					}
				}
			},
			BoardState::Swap { .. } => self.draw_pieces(None),
			BoardState::Pop { scale, ref pieces, .. } => {				
				for (i, p) in self.pieces.iter().enumerate() {
					p.draw(if pieces.contains(&i) { Some(scale) } else { None });
				}
			}
			BoardState::Gameover { scale, ref pop_timer, ref gameover_text } => {
				match pop_timer.is_running() {
					true => self.pieces.iter().for_each(|p| p.draw(Some(scale))),
					false => {
						let score_text = &format!("{} bubbles popped", self.score);
                        let x = 100.0;
                        TextParams::new(x, 50.0).font_size(32).draw(gameover_text, None);
                        TextParams::new(x, 75.0).font_size(16).draw(score_text, None);
					},
				}
			}
		}
		
		self.bubbles.iter().for_each(Bubble::draw);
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
	
	// Activates bomb at position, returning a list of affected pieces.
	fn activate_bomb(&mut self, bx: i32, by: i32, bomb: &Bomb) -> Vec<(i32, i32)> {		
		return match bomb {			
			// Horizontal: Remove all colored pieces in row
			Bomb::Horizontal => {
				(0..BOARD_W)
					.into_iter()
					.filter_map(|x| match self.get_piece(x, by).piece_type {
						PieceType::Color(_) => Some((x, by)),
						PieceType::Bomb(_) => None,
					})
					.chain([(bx, by)])
					.collect()
			},
			
			// Vertical: Remove all colored pieces in column
			Bomb::Vertical => {
				(0..BOARD_H)
					.into_iter()
					.filter_map(|y| match self.get_piece(bx, y).piece_type {
						PieceType::Color(_) => Some((bx, y)),
						PieceType::Bomb(_) => None,
					})
					.chain([(bx, by)])
					.collect()
			},
			
			// Cross: Remove all colored pieces in a diagonal cross intersecting at bomb
			Bomb::Cross => {
				let mut res = vec![(bx, by)];
				for (off_x, off_y) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
					let (mut x, mut y) = (bx + off_x, by + off_y);
					while within_bounds(x, y) {
						match self.get_piece(x, y).piece_type {
							PieceType::Color(_) => res.push((x, y)),
							PieceType::Bomb(_) => (),
						}
						x += off_x;
						y += off_y;
					}
				}
				res
			},
			
			// Color: Remove all pieces of a randomly selected color
			Bomb::Color => {
				let c = Piece::rnd_color();
				self.pieces
					.iter()
					.enumerate()
					.filter(|(_, p)| p.piece_type == PieceType::Color(c))
					.map(|(i, _)| to_board_pos(i))
					.chain([(bx, by)])
					.collect()
			},
		};
	}
	
	// Returns an immutable referece to the piece at given board position.
	fn get_piece(&self, x: i32, y: i32) -> &Piece {
		return self.pieces.get(to_index(x, y)).unwrap();
	}
	
	// Breaks the grid up into its subgraphs, returns a list containing all subgraphs.
	// Each subgraph is a grouping of matching adjacent colored board pieces.
	fn get_subgraphs_all(&self) -> Vec<HashSet<(i32, i32)>> {
		let mut subgraphs = Vec::new();
		let mut visited = HashSet::new();
		
		for i in 0 .. self.pieces.len() {
			let (x, y) = {
				let pos = to_board_pos(i);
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
		let PieceType::Color(cur_color) = self.get_piece(x, y).piece_type else { return None };
		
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
					if let PieceType::Color(adj_color) = self.get_piece(x, y).piece_type {
						if cur_color == adj_color {
							open.push(pos);
							subgraph.insert(pos);
						}
					}
				} 
			}
			
			closed.insert((cur_x, cur_y));
		}
		
		return Some(subgraph);
	}
	
	// Return the match3 connected to a piece at given position, if any.
	fn match3_check_piece(&self, x: i32, y: i32) -> Option<Vec<(i32, i32)>> {
		return get_match3(self.get_subgraph(x, y)?);
	}
	
	// Return a list of all match3's on the board.
	fn match3_check_all(&self) -> Vec<Vec<(i32, i32)>> {
		return self.get_subgraphs_all()
			.into_iter()
			.filter_map(|s| get_match3(s))
			.collect();
	}
	
	// Returns true if board has any of the following remaining moves:
	//   - Any bomb pieces
	//   - Any valid swaps that can be made which result in a match3
	fn has_remaining_moves(&self) -> bool {
		use PieceType as PT;
		
		let is_bomb = |p: &Piece| if let PT::Bomb(_) = p.piece_type { true } else { false };
		if self.pieces.iter().any(is_bomb) { return true }
		
		for i in 0..self.pieces.len() {
			let PieceType::Color(c1) = self.pieces[i].piece_type else { continue };
			let (x1, y1) = to_board_pos(i);
			let has_valid_swap = VALID_SWAP_CONFIGURATIONS
				.into_iter()
				.any(|[(off_x2, off_y2), (off_x3, off_y3)]| {
					let (x2, y2) = (x1 + off_x2, y1 + off_y2);
					let (x3, y3) = (x1 + off_x3, y1 + off_y3);
					if !within_bounds(x2, y2) || !within_bounds(x3, y3) { return false }
					let PT::Color(c2) = self.get_piece(x2, y2).piece_type else { return false };
					let PT::Color(c3) = self.get_piece(x3, y3).piece_type else { return false };
					c1 == c2 && c1 == c3
				});
			
			if has_valid_swap { return true }
		}
		
		return false;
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

// Returns the board position of a Piece given its index in the pieces array
fn to_board_pos(index: usize) -> (i32, i32) {
	let i = index as i32;
	return (i % BOARD_W, i / BOARD_W);
}

// Returns the screen position of a Piece given its index in pieces array 
fn to_screen_pos(index: usize) -> (f32, f32) {
	let (bx, by) = to_board_pos(index);
	let sx = (bx + 1) as f32 * Piece::SIZE * 2.0;
	let sy = (by + 1) as f32 * Piece::SIZE * 2.0;
	return (sx, sy);
} 

// Returns the y-position in screen coordinates of a piece given its index 
fn to_screen_y(index: usize) -> f32 {
	let (_, sy) = to_screen_pos(index);
	return sy;	
}
	
// Returns the indexes of the pieces adjacent to given piece's index as a HashSet
fn get_adjacent_indexes(index: usize) -> HashSet<usize> {
	let (x, y) = to_board_pos(index);
	return [(-1, 0), (1, 0), (0, -1), (0, 1)]
		.into_iter()
		.map(|(off_x, off_y)| (x + off_x, y + off_y))
		.filter(|(x, y)| within_bounds(*x, *y))
		.map(|(x, y)| to_index(x, y))
		.collect();
}

// Given a subgraph, return the match3 by removing any piece that isn't a part of any 
// vertical or horizontal match3 configuration.
fn get_match3(subgraph: HashSet<(i32, i32)>) -> Option<Vec<(i32, i32)>> {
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
	
	return Some(valid.into_iter().collect());
}

// Returns the bounding board positions of a given match3 
fn get_bounds(match3: &Vec<(i32, i32)>) -> (i32, i32, i32, i32) {
	let x_min = match3.iter().map(|(x, _)| *x).min().unwrap();
	let x_max = match3.iter().map(|(x, _)| *x).max().unwrap();
	let y_min = match3.iter().map(|(_, y)| *y).min().unwrap();
	let y_max = match3.iter().map(|(_, y)| *y).max().unwrap();
	return (x_min, y_min, x_max, y_max);
}

// Returns a starting board layout of PieceTypes which ensures no match3s so player can 
// immediately start playing instead of waiting for any match3s to be removed.
fn starting_layout() -> Vec<PieceType> {
	let mut colors = [Piece::rnd_color(); (BOARD_W * BOARD_H) as usize];
	
	for i in 0..colors.len() {
		let (x, y) = to_board_pos(i);
		let left_color = colors.get(to_index(x - 1, y));
		let top_color = colors.get(to_index(x, y - 1));
		match (left_color, top_color) {
			(Some(c1), Some(c2)) => colors[i] = Piece::rnd_color_except(vec![*c1, *c2]),
			(Some(c), None) => colors[i] = Piece::rnd_color_except(vec![*c]),
			(None, Some(c)) => colors[i] = Piece::rnd_color_except(vec![*c]),
			(None, None) => (),
		}
	}
	
	return colors.into_iter().map(|c| PieceType::Color(c)).collect();
}