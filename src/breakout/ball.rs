use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	breakout::{
		paddle::Paddle,
		bricks::Bricks,
		collision,
	},
};

const BALL_SIZE: f32 = 14.;
const BALL_SPEED: f32 = 4. * FRAMERATE;

pub struct Ball {
	collider: Rect,
	velocity: Vec2,
}

impl Ball {
	pub fn new(center_x: f32, center_y: f32, angle: f32) -> Self {
		let offset = -BALL_SIZE * 0.5;
		let (x, y) = (center_x + offset, center_y + offset);
		let collider = Rect::new(x, y, BALL_SIZE, BALL_SIZE);
		
		let vx = f32::cos(angle) * BALL_SPEED;
		let vy = f32::sin(angle) * BALL_SPEED;
		let velocity = vec2(vx, vy);
		
		Self { collider, velocity }
	}
	
	pub fn update(&mut self, paddle: &Paddle, bricks: &mut Bricks) {
		self.update_position();
		self.resolve_paddle_collision(&paddle);	
		self.resolve_brick_collision(bricks);
		self.bounce();
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, WHITE);
	}
	
	fn update_position(&mut self) {		
		let dt = get_frame_time();
		self.collider.x += self.velocity.x * dt;
		self.collider.y += self.velocity.y * dt;
	}
	
	fn resolve_delta(&mut self, delta: &Vec2) {
		self.collider.x += delta.x;
		self.collider.y += delta.y;
		if delta.x != 0. { self.velocity.x = self.velocity.x.copysign(delta.x); }
		if delta.y != 0. { self.velocity.y = self.velocity.y.copysign(delta.y); }		
	}
	
	fn resolve_paddle_collision(&mut self, paddle: &Paddle) {
		if let Some(delta) = collision::resolve(&self.collider, &paddle.collider()) {
			self.resolve_delta(&delta);			
		}
	}
	
	fn resolve_brick_collision(&mut self, bricks: &mut Bricks) {
		let active_bricks = bricks.iter_mut().filter(|b| b.is_active());
		
		for brick in active_bricks {
			if let Some(delta) = collision::resolve(&self.collider, &brick.collider()) {
				self.resolve_delta(&delta);
				brick.take_damage();
			}
		}
	}
	
	fn bounce(&mut self) {
		if self.collider.left() < 0. {
			self.collider.x = 0.;
			self.velocity.x = -self.velocity.x;
			
		} else if self.collider.right() > WINDOW_WIDTH {
			self.collider.x = WINDOW_WIDTH - self.collider.w;
			self.velocity.x = -self.velocity.x;
		}
		
		if self.collider.top() < 0. {
			self.collider.y = 0.;
			self.velocity.y = -self.velocity.y;
			
		} else if self.collider.bottom() > WINDOW_HEIGHT { 
			self.collider.y = WINDOW_HEIGHT - self.collider.h;
			self.velocity.y = -self.velocity.y;
		}		
	}	
}