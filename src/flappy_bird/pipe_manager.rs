mod pipe_pair;

use macroquad::prelude::*;
use crate::flappy_bird::{Bird, Scoreboard};
use pipe_pair::PipePair;

const PIPE_SPAWN_RATE: f32 = 1.0;

pub struct PipeManager {
	pipe_pairs: Vec<PipePair>,
	spawn_timer: f32,
}

impl PipeManager {	
	pub fn new() -> Self {		
		Self {
			pipe_pairs: Vec::new(),
			spawn_timer: PIPE_SPAWN_RATE,
		}
	}
	
	pub fn update(&mut self, bird: &mut Bird, scoreboard: &mut Scoreboard) {
		self.spawn_timer += get_frame_time();
		if self.spawn_timer > PIPE_SPAWN_RATE {
			self.spawn_timer = 0.0;
			self.spawn_pipe_pair();
		}
		
		self.pipe_pairs.retain_mut(|pair| pair.update(bird, scoreboard));
		self.draw();
	}
	
	pub fn draw(&self) {
		for pairs in &self.pipe_pairs {
			pairs.draw();
		}
	}
	
	fn spawn_pipe_pair(&mut self) {
		self.pipe_pairs.push(PipePair::new());
	}
}