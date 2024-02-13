use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	utils::resolve_rect_collision,
	breakout::{
		paddle::Paddle,
		bricks::Bricks,
	},
};

const BALL_SIZE: f32 = 12.;
const BALL_SPEED: f32 = 2.5 * FRAMERATE;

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
	
	pub fn update(&mut self, paddle: &Paddle, bricks: &mut Bricks) -> bool {
		self.update_position();
		self.resolve_paddle_collision(&paddle);	
		self.resolve_brick_collision(bricks);
		self.resolve_wall_collision();
		
		// Return true to retain() as long as ball is above ground
		return self.collider.top() < WINDOW_HEIGHT;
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
		if let Some(delta) = resolve_rect_collision(&self.collider, &paddle.collider()) {
			self.resolve_delta(&delta);	
		}
	}
	
	fn resolve_brick_collision(&mut self, bricks: &mut Bricks) {
		bricks.grid.retain_mut(
			|brick| match resolve_rect_collision(&self.collider, &brick.collider()) {
				None => true,
				
				Some(delta) => {
					self.resolve_delta(&delta);
					return brick.take_damage();
				},
			}
		);
	}
	
	fn resolve_wall_collision(&mut self) {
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
		}
	}
}