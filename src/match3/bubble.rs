use std::iter::Iterator;
use macroquad::prelude::*;
use rand::gen_range as rnd;
use crate::match3::piece::*;

const COUNTS: (usize, usize) = (5, 10);
fn gen_count() -> usize {
	let (min, max) = COUNTS;
	return rnd(min, max);
}

const SIZE: (f32, f32) = (3.0, 9.0);
fn gen_size() -> f32 {
	let (min, max) = SIZE;
	return rnd(min, max);
}

const POSITION_RANGE: (f32, f32) = (-12.0, 12.0);
fn gen_position(x: f32, y: f32) -> Vec2 {
	let (min, max) = POSITION_RANGE;
	let x = x + rnd(min, max);
	let y = y + rnd(min, max);
	return vec2(x, y);
}

const FLOAT_SPEED_X: (f32, f32) = (-30.0, 30.0);
const FLOAT_SPEED_Y: (f32, f32) = (-240.0, -120.0);
fn gen_float_velocity() -> Vec2 {
	let (min_x, max_x) = FLOAT_SPEED_X;
	let (min_y, max_y) = FLOAT_SPEED_Y;
	let vx = rnd(min_x, max_x);
	let vy = rnd(min_y, max_y);
	return vec2(vx, vy);
}

pub struct Bubble {
	position: Vec2,
	velocity: Vec2,
	size: f32,
	color: Color,	
}

impl Bubble {
	// Spawn a burst of colored bubbles around given position
	pub fn burst(x: f32, y: f32, piece_type: PieceType) -> impl Iterator<Item=Self> {	
		let new_bubble = move |_| Self {
			position: gen_position(x, y),
			velocity: gen_float_velocity(),
			size: gen_size(),
			color: {
				let Color { r, g, b, .. } = match piece_type {
					PieceType::Color(c) => c,
					PieceType::Bomb(Bomb::Color) => Piece::rnd_color(),
					PieceType::Bomb(_) => if rnd(0, 2) > 0 { DARKGRAY} else { YELLOW },
				};			
				Color::new(r, g, b, 0.6)
			}			
		};
		
		return (0..gen_count()).map(new_bubble);
	}
	
	// Returns false to retain() when bubble is offscreen
	pub fn update(&mut self) -> bool {
		let dt = Vec2::splat(get_frame_time());
		self.position += self.velocity * dt;
		return self.position.y + self.size > 0.0;
	}
	
	pub fn draw(&self) {
		let [x, y] = self.position.to_array();
		let s = self.size * 0.3;
		draw_circle(x, y, self.size, self.color, None);
		draw_circle(x - s, y - s, s, WHITE, None);
		draw_circle_lines(x, y, self.size + 1.0, 2.0, WHITE, None);
	}
}