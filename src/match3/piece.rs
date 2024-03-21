use macroquad::prelude::*;
use crate::{
	FRAMERATE,
};

const PIECE_SPRITE_SIZE: f32 = 18.0;
const PIECE_BORDER: f32 = 4.0; // Space between pieces 	

// pub enum Bomb {
	// Horizontal,
	// Vertical,
	// Adjacent,
	// Color,
// }

#[derive(PartialEq)]
pub enum PieceState {
	Idle,			// Piece is doing nothing
	Fall,			// Piece is falling into position
	Hover,			// Piece is under the mouse, but not selected
	Selected,		// Piece has been clicked on 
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
	pub const SIZE: f32 = PIECE_SPRITE_SIZE + PIECE_BORDER;
	pub const MIN_SPEED: f32 = 2.0 * FRAMERATE;
	pub const ACCEL: f32 = 8.0 * FRAMERATE;
	
	// Spawn new regular piece with given color
	pub fn new(x: f32, y: f32, color: Color) -> Self {		
		return Self {
			state: PieceState::Fall,
			x, y,
			speed: Self::MIN_SPEED,
			color: Some(color),
			// bomb: None,
		}
	}
	
	// Draw piece to screen at given scale. Scale is used to draw pieces that user selects larger.
	pub fn draw(&self) {
		if let Some(c) = self.color {
			let scale = match self.state {
				PieceState::Hover => 1.2,
				PieceState::Selected => 1.35,
				_ => 1.0,
			};
			draw_circle(self.x, self.y, PIECE_SPRITE_SIZE * scale, c);
		}
	}
	
	// Returns true if a given point is within bounds of piece.
	// Used to find which piece player's mouse is on.
	pub fn contains_point(&self, x: f32, y: f32) -> bool {
		let (x_min, y_min, x_max, y_max) = (
			self.x - Self::SIZE,
			self.y - Self::SIZE,
			self.x + Self::SIZE,
			self.y + Self::SIZE,
		);		
		
		return !(x < x_min || y < y_min || x > x_max || y > y_max);
	}
}