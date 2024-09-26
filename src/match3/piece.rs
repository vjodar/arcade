use macroquad::prelude::*;
use crate::{
	FRAMERATE,
};

const PIECE_SPRITE_SIZE: f32 = 9.0;
const PIECE_BORDER: f32 = 3.5; // Space between pieces 	
const COLORS: [Color; 6] = [RED, LIME, BLUE, VIOLET, ORANGE, GRAY];

#[derive(Copy, Clone, PartialEq)]
pub enum Bomb {
	Horizontal,
	Vertical,
	Cross,
	Color,
}

#[derive(PartialEq, Copy, Clone)]
pub enum PieceType {
	Color(Color),
	Bomb(Bomb),
}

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
	pub piece_type: PieceType,
}

impl Piece {
	pub const SIZE: f32 = PIECE_SPRITE_SIZE + PIECE_BORDER;
	pub const MIN_SPEED: f32 = 1.0 * FRAMERATE;
	pub const ACCEL: f32 = 4.0 * FRAMERATE;
	pub const SWAP_SPEED: f32 = 1.5 * FRAMERATE;
	
	pub fn new(x: f32, y: f32, piece_type: PieceType) -> Self {		
		return Self {
			state: PieceState::Fall,
			x, y,
			speed: Self::MIN_SPEED,
			piece_type,
		}
	}
	
	// Draw piece to screen at given scale. Scale is used to draw pieces that user selects larger.
	pub fn draw(&self, scale: Option<f32>) {
		let scale = scale.unwrap_or(1.0);
		let size = PIECE_SPRITE_SIZE * scale;
		let (x, y) = (self.x, self.y);
		
		match self.piece_type {
			PieceType::Color(c) => {
				let s = size * 0.3;
				draw_circle(x, y, size, c, None);
				draw_circle(x - s, y - s, s, WHITE, None);
			},
			
			PieceType::Bomb(Bomb::Horizontal) => {
				draw_circle(x, y, size, DARKGRAY, None);
				draw_rect(x, y, size, 0.0, None);
			},
			
			PieceType::Bomb(Bomb::Vertical) => {
				draw_circle(x, y, size, DARKGRAY, None);
				draw_rect(x, y, size, f32::to_radians(90.0), None);
			},
			
			PieceType::Bomb(Bomb::Cross) => {
				draw_circle(x, y, size, DARKGRAY, None);
				draw_rect(x, y, size, f32::to_radians(45.0), None);
				draw_rect(x, y, size, f32::to_radians(-45.0), None);
			},
			
			PieceType::Bomb(Bomb::Color) => {
				for (i, c) in COLORS.into_iter().enumerate() {
					let i = i as f32;
					let size = size - i * 3.0;
					let y = y + i * 3.0;
					draw_circle(x, y, size, c, None);
				}
			},
		}
		
		// Draw outline
		draw_circle_lines(x, y, size + 0.0, 2.0, WHITE, None);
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
	
	// Returns a random piece color
	pub fn rnd_color() -> Color {		
		return COLORS[rand::gen_range(0, COLORS.len())];
	}
	
	// Returns a random piece color that isn't in given except set.
	pub fn rnd_color_except(except: Vec<Color>) -> Color {
		let colors: Vec<Color> = COLORS.into_iter().filter(|c| !except.contains(c)).collect();
		return colors[rand::gen_range(0, colors.len())];
	}
}

// Helper function to draw the rectangles on Horizontal, Vertical, and Cross Bombs
fn draw_rect(x: f32, y: f32, piece_size: f32, rotation: f32, draw_order: Option<DrawOrder>) {
	draw_rectangle_ex(
		x, y,		
		piece_size * 2.0, 
		piece_size * 0.5,
		DrawRectangleParams {
			rotation,
			offset: vec2(0.5, 0.5),
			color: YELLOW,
		},
        draw_order,
	);
}