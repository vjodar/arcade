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
	// Spawn new regular piece with given color
	pub fn new(x: f32, y: f32, color: Color) -> Self {		
		return Self {
			state: PieceState::Idle,
			position: (x, y),
			color: Some(color),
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