use macroquad::prelude::*;
use crate::FRAMERATE;
use crate::flappy_bird::{Bird, Scoreboard};

const PIPE_VX: f32 = -4.0 * FRAMERATE;

pub struct Pipe {
	collider: Rect,
	color: Color,
}

impl Pipe {
	pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
		Self {
			collider: Rect::new(x, y, w, h),
			color: GRAY,
		}
	}
	
	pub fn draw(&self) {
		draw_rectangle(
			self.collider.x, self.collider.y,
			self.collider.w, self.collider.h,
			self.color
		)
	}
}

pub struct PipePair {
	top_pipe: Pipe,
	bot_pipe: Pipe,
	top_pipe_y_offset: f32,
	respawn_x: f32,
	respawn_y_range: (f32, f32),
	is_passed_bird: bool,
}

impl PipePair {
	pub fn new(
		x: f32, y_bot: f32, pipe_width: f32, pipe_height: f32, 
		vertial_gap: f32, respawn_x: f32, respawn_y_range: (f32, f32)
	) -> Self {
		let top_pipe_y_offset = -(pipe_height + vertial_gap);
		let y_top = y_bot + top_pipe_y_offset;
		
		Self {
			top_pipe: Pipe::new(x, y_top, pipe_width, pipe_height),
			bot_pipe: Pipe::new(x, y_bot, pipe_width, pipe_height),
			top_pipe_y_offset, respawn_x, respawn_y_range, is_passed_bird: false
		}
	}
	
	pub fn update(&mut self, bird: &mut Bird, scoreboard: &mut Scoreboard) {
		self.move_left();
		
		if self.has_passed_bird(bird) {
			scoreboard.increase();
			self.is_passed_bird = true;
		}
		
		if self.overlaps(bird) {
			bird.is_dead = true;
		}
	}
	
	pub fn draw(&self) {
		self.top_pipe.draw();
		self.bot_pipe.draw();
	}
	
	pub fn move_left(&mut self) {
		let dx = PIPE_VX * get_frame_time();
		self.top_pipe.collider.x += dx;
		self.bot_pipe.collider.x += dx;
		
		// Once offscreen, reset back to right of screen at a random y-pos
		if self.bot_pipe.collider.right() < 0.0 { 
			let (y_min, y_max) = self.respawn_y_range;
			let y_bot = rand::gen_range(y_min, y_max);
			let y_top = y_bot + self.top_pipe_y_offset;
			
			self.bot_pipe.collider.x = self.respawn_x;
			self.bot_pipe.collider.y = y_bot;
			
			self.top_pipe.collider.x = self.respawn_x;
			self.top_pipe.collider.y = y_top;
			
			self.is_passed_bird = false;
		}
	}
	
	
	pub fn overlaps(&self, bird: &Bird) -> bool {
		return self.top_pipe.collider.overlaps(&bird.collider)
			|| self.bot_pipe.collider.overlaps(&bird.collider);
	}
	
	// Returns true if bird has passed this pipe pair 
	pub fn has_passed_bird(&self, bird: &Bird) -> bool {
		
		// Already passed the bird 
		if self.is_passed_bird {
			return false;
		}
		
		bird.collider.left() > self.bot_pipe.collider.right()
	}
}