use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	collision::{self, *},
	utils::{
		rnd_sign,
	},
	pong:: {
		player::Player,
		enemy::Enemy,
	},
};

const BALL_SIZE: f32 = 14.0;
const BALL_SPAWN_X: f32 = (WINDOW_WIDTH - BALL_SIZE) * 0.5;
const BALL_SPAWN_Y: f32 = (WINDOW_HEIGHT - BALL_SIZE) * 0.5;
const BALL_COLOR: Color = WHITE;
const BALL_MIN_SPEED: f32 = 2.5 * FRAMERATE;
const BALL_MAX_SPEED: f32 = 3.0 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;

pub enum State {
	Idle,
	Move,
}

pub struct Ball {
	state: State,
	collider: Rect,
	speed: f32,
	velocity: Vec2,
	serve_timer: f32,
}

impl Ball {
	pub fn new() -> Self {
		let x = BALL_SPAWN_X;
		let y = BALL_SPAWN_Y;
		let w = BALL_SIZE;
		let h = BALL_SIZE;			
		
		let speed = rand::gen_range(BALL_MIN_SPEED, BALL_MAX_SPEED);
		let angle = rand::gen_range(-0.25 * PI, 0.25 * PI);
		let vx = angle.cos() * speed * rnd_sign();
		let vy = angle.sin() * speed;
		
		Self {
			state: State::Idle,
			collider: Rect::new(x, y, w, h),
			speed,
			velocity: Vec2::new(vx, vy),
			serve_timer: BALL_SERVE_TIMER,
		}
	}
	
	pub fn update(&mut self, player: &mut Player, enemy: &mut Enemy) {
		match self.state {
			State::Idle => self.update_idle(),
			State::Move => self.update_move(player, enemy),
		}
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, BALL_COLOR);
	}
	
	pub fn get_pos(&self) -> Vec2 {
		self.collider.center()
	}
	
	pub fn speed(&self) -> f32 {
		self.speed
	}
	
	pub fn velocity(&self) -> &Vec2 {
		&self.velocity
	}
	
	pub fn state(&self) -> &State {
		&self.state
	}
	
	fn update_idle(&mut self) {
		self.serve_timer -= get_frame_time();
		if self.serve_timer < 0.0 {
			self.serve_timer = BALL_SERVE_TIMER;
			self.state = State::Move;
		}
	}
	
	fn update_move(&mut self, player: &mut Player, enemy: &mut Enemy) {		
		// Update position, resolve any paddle collisions
		self.update_position(player, enemy);
		
		// Bounce off ceiling and floor
		self.resolve_wall_collision();
		
		// Check goals
		self.check_goals(player, enemy);
	}
	
	fn update_position(&mut self, player: &Player, enemy: &Enemy) {
		let dt = get_frame_time();
		let x = self.collider.x + self.velocity.x * dt;
		let y = self.collider.y + self.velocity.y * dt;
		let dest = (x, y);
		let paddles = [player.paddle(), enemy.paddle()].to_vec();
		
		if let Some(result) = collision::resolve(&self.collider, dest, &paddles) {
			self.collider.move_to(result.position);		
			self.bounce_off_paddle(&paddles, &result);
			
		} else {
			self.collider.move_to(vec2(x, y));
		}
	}
	
	// Increase speed each bounce, adjust angle based on where ball hit paddle
	fn bounce_off_paddle(&mut self, paddles: &Vec<&Rect>, result: &ResolutionResult) {
		self.bounce(&result.direction);
		
		let paddle = paddles.get(result.index).unwrap();
		self.speed *= 1.1;
		let adjust = (self.collider.center().y - paddle.center().y) * 3.0;
		self.velocity += adjust;
		let normalized = self.velocity.normalize();
		self.velocity.x = normalized.x * self.speed;
		self.velocity.y = normalized.y * self.speed;
	}
	
	fn bounce(&mut self, dir: &Direction) {
		let (vx, vy) = (self.velocity.x, self.velocity.y);
		match dir {
			Direction::Left => self.velocity.x = vx.copysign(-1.0),
			Direction::Right => self.velocity.x = vx.copysign(1.0),
			Direction::Up => self.velocity.y = vy.copysign(-1.0),
			Direction::Down => self.velocity.y = vy.copysign(1.0),
		}
	}
	
	fn resolve_wall_collision(&mut self) {
		if self.collider.top() < 0.0 {
			self.collider.y = 0.0;
			self.velocity.y = -self.velocity.y;
			
		} else if self.collider.bottom() > WINDOW_HEIGHT {
			self.collider.y = WINDOW_HEIGHT - self.collider.h;
			self.velocity.y = -self.velocity.y;
		}
	}
	
	fn check_goals(&mut self, player: &mut Player, enemy: &mut Enemy) {
		if self.collider.right() < 0.0 {
			enemy.increase_score();
			self.reset();
			
		} else if self.collider.left() > WINDOW_WIDTH {
			player.increase_score();
			self.reset();
		}
	}
	
	fn reset(&mut self) {
		*self = Self::new();
	}
}