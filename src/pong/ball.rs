use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	utils::{
		rnd_sign,
		resolve_rect_collision,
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
		let dt = get_frame_time();
		
		self.collider.x += self.velocity.x * dt;
		self.collider.y += self.velocity.y * dt;
		
		// Resolve paddle collision
		self.resolve_collision(player.paddle());
		self.resolve_collision(enemy.paddle());
		
		// Bounce off ceiling and floor
		self.resolve_wall_collision();
		
		// Check goals
		self.check_goals(player, enemy);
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
	
	fn resolve_collision(&mut self, paddle: &Rect) {
		if let Some(delta) = resolve_rect_collision(&self.collider, paddle) {
			let (dx, dy) = (delta.x, delta.y);
			
			self.collider.x += dx;
			self.collider.y += dy;			
			
			// Bounce off paddle 
			if dx != 0.0 {
				self.velocity.x = self.velocity.x.copysign(dx);
				
			} else if dy != 0.0 {
				self.velocity.y = self.velocity.y.copysign(dy);				
			}
			
			// Increase speed each bounce, adjust angle based on where ball hit paddle
			self.speed *= 1.1;
			let adjust = (self.collider.center().y - paddle.center().y) * 3.0;
			self.velocity += adjust;
			let normalized = self.velocity.normalize();
			self.velocity.x = normalized.x * self.speed;
			self.velocity.y = normalized.y * self.speed;
		}
	}
}