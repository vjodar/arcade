mod pipe_pair;

use crate::flappy_bird::{Bird, Scoreboard};
use macroquad::prelude::*;
use pipe_pair::PipePair;

pub struct PipeManager {
	pipe_pairs: Vec<PipePair>
}

impl PipeManager {	
	pub fn new() -> Self {		
		let pipe_width = 50.0;
		let pipe_height = screen_height();
		let pipe_gap_vertical = 100.0;
		let pipe_gap_horizontal = 200.0;
		let pipe_y_min = 125.0;
		let pipe_y_max = screen_height() - 25.0;
		
		let pipes_per_screen = f32::ceil(screen_width() / (pipe_width + pipe_gap_horizontal));
		let mut pipe_pairs: Vec<PipePair> = Vec::with_capacity(pipes_per_screen as usize);
		
		let pipe_respawn_y_range = (pipe_y_min, pipe_y_max);
		let pipe_respawn_x = (pipe_width + pipe_gap_horizontal) * pipes_per_screen - pipe_width;
		
		for i in 0 .. pipes_per_screen as i32 {
			let x = screen_width() + (pipe_width + pipe_gap_horizontal) * i as f32;
			let y_bot = rand::gen_range(pipe_y_min, pipe_y_max);
			
			pipe_pairs.push(
				PipePair::new(
					x, y_bot, pipe_width, pipe_height, pipe_gap_vertical,
					pipe_respawn_x, pipe_respawn_y_range
				)
			);
		}
		
		Self {
			pipe_pairs
		}
	}
	
	pub fn update(&mut self, bird: &mut Bird, scoreboard: &mut Scoreboard, dt: f32) {
		for pairs in &mut self.pipe_pairs {
			pairs.update(bird, scoreboard, dt);
			pairs.draw();
		}
	}
	
	pub fn draw(&self) {
		for pairs in &self.pipe_pairs {
			pairs.draw();
		}
	}
}