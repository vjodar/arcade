use macroquad::prelude::*;
use crate::{WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE};

const ENEMY_WIDTH: f32 = 10.0;
const ENEMY_HEIGHT: f32 = 50.0;
const ENEMY_SPAWN_X: f32 = WINDOW_WIDTH - 20.0 - ENEMY_WIDTH;
const ENEMY_SPAWN_Y: f32 = (WINDOW_HEIGHT - ENEMY_HEIGHT) * 0.5;
const ENEMY_COLOR: Color = WHITE;
const ENEMY_SPEED: f32 = 4.0 * FRAMERATE;

enum State {
	Idle,
	Move {
		y_target: f32,
	},
}

pub struct Enemy {
	paddle: Rect,
	state: State,
}

impl Enemy {
	pub fn new() -> Self {
		let x = ENEMY_SPAWN_X;
		let y = ENEMY_SPAWN_Y;
		let w = ENEMY_WIDTH;
		let h = ENEMY_HEIGHT;
		
		Self {
			paddle: Rect::new(x, y, w, h),
			// state: State::Idle,
			state: State::Move { y_target: 250.0 },
		}
	}
	
	pub fn update(&mut self) {
		match self.state {
			State::Idle => self.update_idle(),
			State::Move { y_target } => self.update_move(y_target),
		}
	}
	
	pub fn draw(&self) {			
		let Rect { x, y, w, h } = self.paddle;
		draw_rectangle(x, y, w, h, ENEMY_COLOR);
	}
	
	fn update_idle(&mut self) {
		
	}
	
	fn update_move(&mut self, y_target: f32) {
		let dt = get_frame_time();
		let dist = y_target - self.paddle.center().y;
		
		// Reached target, return to idle state 
		if dist == 0.0 {
			self.state = State::Idle;
			return;
		}
		
		// Move to target, clamp to ensure paddle doesn't overshoot target
		let vy = ENEMY_SPEED * dt;
		let dy = f32::clamp(dist, -vy, vy);
		self.paddle.y += dy;
	}
}