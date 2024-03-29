use macroquad::prelude::*;

const ALPHA: f32 = 0.8;
const WHITE: Color = Color::new(1.0, 1.0, 1.0, ALPHA);
const BLACK: Color = Color::new(0.0, 0.0, 0.0, 0.5);

const COUNTS: (usize, usize) = (3, 6);
fn gen_count() -> usize {
	let (min, max) = COUNTS;
	return 1 + rand::gen_range(min, max);
}

const SIZE: (f32, f32) = (5.0, 15.0);
fn gen_size() -> f32 {
	let (min, max) = SIZE;
	return rand::gen_range(min, max);
}

const POSITION_RANGE: (f32, f32) = (-10.0, 10.0);
fn gen_position(x: f32, y: f32) -> (f32, f32) {
	let (min, max) = POSITION_RANGE;
	let x = x + rand::gen_range(min, max);
	let y = y + rand::gen_range(min, max);
	return (x, y);
}

pub struct Bubble {
	x: f32,
	y: f32,
	size: f32,
	color: Color,	
}

impl Bubble {
	// Spawn a burst of colored bubbles around given position
	pub fn burst(x: f32, y: f32, mut color: Color) -> Vec<Self> {		
		let new_bubble = |_| {
			color.a = ALPHA;
			let size = gen_size();
			let (x, y) = gen_position(x, y);
			
			return Self {
				x, y,
				color,
				size,			
			}
		};
		
		return (0..gen_count()).map(new_bubble).collect();
	}
	
	pub fn update(&mut self) -> bool {
		let dt = get_frame_time();
		
		self.y -= 60.0 * dt;
		
		// Returns false when bubble is offscreen
		return self.y + self.size > 0.0;
	}
	
	pub fn draw(&self) {
		let s = self.size * 0.35;
		draw_circle(self.x, self.y, self.size, self.color);
		draw_circle(self.x - s, self.y - s, s, WHITE);
		draw_circle_lines(self.x, self.y, self.size + 1.0, 2.0, BLACK);
	}
}