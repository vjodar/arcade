use macroquad::prelude::*;
use crate::{WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE};
use crate::pong::{scoreboard::Scoreboard, ball::Ball};

const WIDTH: f32 = 10.0;
const HEIGHT: f32 = 50.0;
const SPAWN_X: f32 = WINDOW_WIDTH - 20.0 - WIDTH;
const SPAWN_Y: f32 = (WINDOW_HEIGHT - HEIGHT) * 0.5;
const COLOR: Color = WHITE;
const SPEED: f32 = 4.0 * FRAMERATE;
const REFRESH_TARGET_RATE: f32 = 0.3;

enum State {
	Idle,
	Move,
}

pub struct Enemy {
	state: State,
	paddle: Rect,
	scoreboard: Scoreboard,
	y_target: f32,
	refresh_target_timer: f32,
}

impl Enemy {
	pub fn new() -> Self {
		let x = SPAWN_X;
		let y = SPAWN_Y;
		let w = WIDTH;
		let h = HEIGHT;
		
		Self {
			state: State::Idle,
			paddle: Rect::new(x, y, w, h),
			scoreboard: Scoreboard::new(280.0, 50.0),
			y_target: 0.0,
			refresh_target_timer: 0.0,
		}
	}
	
	pub fn update(&mut self, ball: &Ball) {
		self.refresh_target_timer += get_frame_time();
		if self.refresh_target_timer > REFRESH_TARGET_RATE {
			self.refresh_target_timer = rand::gen_range(0.0, 0.3);
			self.y_target = ball.get_pos().y + rand::gen_range(-30.0, 30.0);
			self.state = State::Move;
		}
		
		match self.state {
			State::Idle => (),
			State::Move => self.update_move(),
		}
	}
	
	pub fn draw(&self) {
		self.scoreboard.draw();
		
		let Rect { x, y, w, h } = self.paddle;
		draw_rectangle(x, y, w, h, COLOR);
	}
	
	pub fn increase_score(&mut self) {
		self.scoreboard.increase();
	}
	
	fn update_move(&mut self) {	
		let dt = get_frame_time();		
		let dist = self.y_target - self.paddle.center().y;
		
		// Reached target, return to idle state 
		if dist == 0.0 {
			self.state = State::Idle;
			return;
		}
		
		// Move to target, clamp to ensure paddle doesn't overshoot target
		// Another clamp to screen bounds
		let vy = SPEED * dt;
		let dy = dist.clamp(-vy, vy);
		self.paddle.y = self.paddle.y.clamp(0.0, WINDOW_HEIGHT - HEIGHT) + dy;
	}
	
	pub fn score(&self) -> i32 {
		return self.scoreboard.get_score();
	}
	
	pub fn get_paddle(&self) -> Rect {
		return self.paddle;
	}
}