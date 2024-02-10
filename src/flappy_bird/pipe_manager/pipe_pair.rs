use macroquad::prelude::*;
use crate::{WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE};
use crate::flappy_bird::{Bird, Scoreboard};

const PIPE_WIDTH: f32 = 50.0;
const PIPE_VX: f32 = -4.0 * FRAMERATE;
const GAP_HEIGHT: f32 = 100.0;
const GAP_Y_MIN: f32 = 25.0;
const GAP_Y_MAX: f32 = 175.0;

pub struct PipePair {
	top_pipe: Rect,
	bot_pipe: Rect,
	is_passed_bird: bool,
}

impl PipePair {
	pub fn new() -> Self {
		let gap_y = rand::gen_range(GAP_Y_MIN, GAP_Y_MAX);
		
		Self {
			top_pipe: Rect::new(WINDOW_WIDTH, 0.0, PIPE_WIDTH, gap_y),
			bot_pipe: Rect::new(WINDOW_WIDTH, gap_y + GAP_HEIGHT, PIPE_WIDTH, WINDOW_HEIGHT),
			is_passed_bird: false
		}
	}
	
	pub fn update(&mut self, bird: &mut Bird, scoreboard: &mut Scoreboard) -> bool {
		let dx = PIPE_VX * get_frame_time();
		self.top_pipe.x += dx;
		self.bot_pipe.x += dx;
		
		if self.has_passed_bird(bird) {
			scoreboard.increase();
			self.is_passed_bird = true;
		}
		
		if self.overlaps(bird) {
			bird.is_dead = true;
		}
		
		return self.is_onscreen();
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.top_pipe;
		draw_rectangle(x, y, w, h, GRAY);
		
		let Rect { x, y, w, h } = self.bot_pipe;
		draw_rectangle(x, y, w, h, GRAY);
	}
	
	fn overlaps(&self, bird: &Bird) -> bool {
		return self.top_pipe.overlaps(&bird.collider) || self.bot_pipe.overlaps(&bird.collider);
	}
	
	// Returns true if bird has passed this pipe pair 
	fn has_passed_bird(&self, bird: &Bird) -> bool {
		
		// Already passed the bird 
		if self.is_passed_bird {
			return false;
		}
		
		bird.collider.left() > self.bot_pipe.right()
	}
	
	fn is_onscreen(&self) -> bool {
		self.top_pipe.right() > 0.0
	}
}