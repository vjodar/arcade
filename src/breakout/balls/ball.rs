use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	collision::{self, *},
	breakout::{
		paddle::Paddle,
		bricks::Bricks,
	},
};

const BALL_SIZE: f32 = 12.;
const SIZE_INCREMENT: f32 = 3.;
const MIN_SIZE: f32 = BALL_SIZE - SIZE_INCREMENT * 3.;
const MAX_SIZE: f32 = BALL_SIZE + SIZE_INCREMENT * 3.;

const BALL_SPEED: f32 = 4. * FRAMERATE;
const SPEED_INCREMENT: f32 = 0.5 * FRAMERATE;
const MIN_SPEED: f32 = BALL_SPEED - SPEED_INCREMENT * 3.;
const MAX_SPEED: f32 = BALL_SPEED + SPEED_INCREMENT * 3.;

const SERVE_TIMER: f32 = 1.;

enum State {
	Serve,
	Move,
	Dead,
}

pub struct Ball {
	state: State,
	collider: Rect,
	velocity: Vec2,
	speed: f32,
	serve_timer: f32,
}

impl Ball {
	pub fn new(center_x: f32, center_y: f32, angle: f32) -> Self {
		let offset = -BALL_SIZE * 0.5;
		let (x, y) = (center_x + offset, center_y + offset);
		let speed = BALL_SPEED;
		let vx = angle.cos() * speed;
		let vy = angle.sin() * speed;
		
		Self { 
			state: State::Serve,
			collider: Rect::new(x, y, BALL_SIZE, BALL_SIZE), 
			velocity: vec2(vx, vy),
			speed,
			serve_timer: SERVE_TIMER,
		}
	}
	
	pub fn update(&mut self, paddle: &Paddle, bricks: &mut Bricks) -> bool {
		match self.state {
			State::Serve => self.update_serve(),
			State::Move => self.update_move(paddle, bricks),
			State::Dead => return false,
		}
		
		return true;
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, WHITE);
	}
	
	pub fn grow(&mut self) {
		if self.collider.w == MAX_SIZE { return; }
		self.adjust_size(SIZE_INCREMENT);
	}
	
	pub fn shrink(&mut self) -> bool {
		if self.collider.w == MIN_SIZE { return false; }
		self.adjust_size(-SIZE_INCREMENT);	
		return true;
	}
	
	// Split ball into another identical ball.
	// Balls angle of travel is PI/10 deviation from original angle.
	pub fn split(&mut self) -> Self {
		let Rect { x, y, w, h } = self.collider;
		let speed = self.speed;
		let angle = f32::atan2(self.velocity.y, self.velocity.x);
		let da = PI * 0.1;
		let (angle_a, angle_b) = (angle + da, angle - da);
		let velocity_a = vec2(angle_a.cos() * speed, angle_a.sin() * speed);
		let velocity_b = vec2(angle_b.cos() * speed, angle_b.sin() * speed);
		
		self.velocity = velocity_a;
		
		Self {
			state: State::Move,
			collider: Rect::new(x, y, w, h),
			velocity: velocity_b,
			speed,
			serve_timer: SERVE_TIMER,
		}
	}
	
	fn update_serve(&mut self) {
		self.serve_timer -= get_frame_time();
		if self.serve_timer < 0. {
			self.state = State::Move;
		}
	}
	
	fn update_move(&mut self, paddle: &Paddle, bricks: &mut Bricks) {
		// Update position, resolve collisions 
		self.update_position(paddle, bricks);
		
		// Bounce off walls 
		self.resolve_wall_collision();
		
		if self.collider.top() > WINDOW_HEIGHT {
			self.state = State::Dead;
		};
	}
	
	fn update_position(&mut self, paddle: &Paddle, bricks: &mut Bricks) {		
		let dt = get_frame_time();
		let x = self.collider.x + self.velocity.x * dt;
		let y = self.collider.y + self.velocity.y * dt;
		let paddle_colliders = vec![paddle.collider()];
		let brick_colliders: Vec<&Rect> = bricks.grid.iter().map(|b| b.collider()).collect();
		
		// Resolve collision with paddle 
		if let Some(result) = collision::resolve(&self.collider, (x, y), &paddle_colliders) {
			self.collider.move_to(result.position);
			self.bounce(result.direction);
			
			// Influence ball's velocity if hit on outer thirds of paddle 
			let ball_center = self.collider.center();
			let paddle_center = paddle.collider().center();
			let dx = ball_center.x - paddle_center.x;
			let dy = ball_center.y - paddle_center.y;
			
			if dx.abs() > paddle.collider().w * 0.2 {
				let paddle_angle = f32::atan2(dy, dx);
				let ball_angle = f32::atan2(self.velocity.y, self.velocity.x);
				let mid_angle = (paddle_angle + ball_angle) * 0.5;
				
				self.velocity.x = mid_angle.cos() * self.speed;
				self.velocity.y = mid_angle.sin() * self.speed;				
			}
			
		// No collision with paddle, resolve collisions with bricks 
		} else if let Some(result) = collision::resolve(&self.collider, (x, y), &brick_colliders) {
			self.collider.move_to(result.position);
			
			let size = self.collider.w;			
			if size != MAX_SIZE { 
				self.bounce(result.direction); 
			}
			
			let damage = if size >= MAX_SIZE - SIZE_INCREMENT { 2 } else { 1 };
			bricks.grid.get_mut(result.index).unwrap().take_damage(damage);
			
		// No collision, move freely to destination
		} else {
			self.collider.move_to(vec2(x, y));
		}
	}
	
	fn bounce(&mut self, dir: Direction) {
		let (vx, vy) = (self.velocity.x, self.velocity.y);
		match dir {
			Direction::Left => self.velocity.x = vx.copysign(-1.0),
			Direction::Right => self.velocity.x = vx.copysign(1.0),
			Direction::Up => self.velocity.y = vy.copysign(-1.0),
			Direction::Down => self.velocity.y = vy.copysign(1.0),
		}
	}
	
	fn adjust_size(&mut self, amount: f32) {
		self.collider.w += amount;
		self.collider.h += amount;
		self.collider.x -= amount * 0.5;
		self.collider.y -= amount * 0.5;

		self.adjust_speed(SPEED_INCREMENT * -amount.signum());
	}
	
	fn adjust_speed(&mut self, delta: f32) {
		self.speed = (self.speed + delta).clamp(MIN_SPEED, MAX_SPEED);
		let angle = f32::atan2(self.velocity.y, self.velocity.x);
		let vx = angle.cos() * self.speed;
		let vy = angle.sin() * self.speed;
		self.velocity.x = vx;
		self.velocity.y = vy;
	}
		
	fn resolve_wall_collision(&mut self) {
		if self.collider.left() < 0. {
			self.collider.x = 0.;
			self.bounce(Direction::Right);
			
		} else if self.collider.right() > WINDOW_WIDTH {
			self.collider.x = WINDOW_WIDTH - self.collider.w;
			self.bounce(Direction::Left);
		}
		
		if self.collider.top() < 0. {
			self.collider.y = 0.;
			self.bounce(Direction::Down);
		}
	}
}