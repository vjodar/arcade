use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	pong:: {
		scoreboard::Scoreboard, 
		ball::{
			Ball,
			State as BallState,
		},
	},
};

const WIDTH: f32 = 10.0;
const HEIGHT: f32 = 50.0;
const SPAWN_X: f32 = WINDOW_WIDTH - 20.0 - WIDTH;
const SPAWN_Y: f32 = (WINDOW_HEIGHT - HEIGHT) * 0.5;
const COLOR: Color = WHITE;
const BASE_SPEED: f32 = 1.0 * FRAMERATE;
const REFRESH_TARGET_RATE: f32 = 0.3;

enum State {
	Idle,
	Move,
}

pub struct Enemy {
	state: State,
	paddle: Rect,
	speed: f32,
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
			speed: BASE_SPEED,
			scoreboard: Scoreboard::new(280.0, 50.0),
			y_target: 0.0,
			refresh_target_timer: 0.0,
		}
	}
	
	pub fn update(&mut self, ball: &Ball) {
		if let BallState::Idle = ball.state() {
			return;
		}
		
		self.refresh_target_timer += get_frame_time();
		if self.refresh_target_timer > REFRESH_TARGET_RATE {
			self.refresh_target_timer = rand::gen_range(0.0, 0.1);
			self.set_y_target(ball);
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
	
	pub fn score(&self) -> i32 {
		return self.scoreboard.get_score();
	}
	
	pub fn paddle(&self) -> &Rect {
		return &self.paddle;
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
		let vy = self.speed * dt;
		let dy = dist.clamp(-vy, vy);
		self.paddle.y = (self.paddle.y + dy).clamp(0.0, WINDOW_HEIGHT - HEIGHT);
	}
	
	// Target ball's y-position.
	// Paddle speed and error margin increases as ball speed increases.
	fn set_y_target(&mut self, ball: &Ball) {
		let ball_speed = ball.speed() * 0.8;
		self.speed = BASE_SPEED + ball_speed;
		
		let error_margin = ball_speed * 0.2;
		let tx = (self.paddle.x - ball.get_pos().x) / ball.velocity().x;
		let dy = ball.velocity().y * tx;
		self.y_target = ball.get_pos().y + dy + rand::gen_range(-error_margin, error_margin);
	}
}