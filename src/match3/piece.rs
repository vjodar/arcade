use macroquad::prelude::*;

const PIECE_SPRITE_SIZE: f32 = 18.0;
const PIECE_BORDER: f32 = 4.0; // Space between pieces 	
const PIECE_SPEED: f32 = 10.0 * 60.0;

pub const PIECE_SIZE: f32 = PIECE_SPRITE_SIZE + PIECE_BORDER;

// pub enum Bomb {
	// Horizontal,
	// Vertical,
	// Adjacent,
	// Color,
// }

#[derive(PartialEq)]
pub enum PieceState {
	Idle,
	Fall,
}

pub struct Piece {
	pub state: PieceState,
	pub x: f32,
	pub y: f32,
	pub speed: f32,
	pub color: Option<Color>,
	// bomb: Option<Bomb>,
}

impl Piece {
	// Spawn new regular piece with given color
	pub fn new(x: f32, y: f32, color: Color) -> Self {		
		return Self {
			state: PieceState::Fall,
			x, y,
			speed: PIECE_SPEED,
			color: Some(color),
			// bomb: None,
		}
	}
	
	pub fn draw(&self) {
		if let Some(c) = self.color {
			draw_circle(self.x, self.y, PIECE_SPRITE_SIZE, c);
		}
	}
}