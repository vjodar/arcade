use macroquad::prelude::*;
use crate::{WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE};
use crate::pong::player::Player;
use crate::pong::enemy::Enemy;

const BALL_SIZE: f32 = 14.0;
const BALL_SPAWN_X: f32 = (WINDOW_WIDTH - BALL_SIZE) * 0.5;
const BALL_SPAWN_Y: f32 = (WINDOW_HEIGHT - BALL_SIZE) * 0.5;
const BALL_COLOR: Color = WHITE;
const BALL_MAX_SPEED: f32 = 2.5 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;

fn rnd_sign() -> f32 {
	if rand::gen_range(-1.0, 1.0) > 0.0 { 1.0 } else { -1.0 }
}

enum State {
	Idle,
	Move,
}

pub struct Ball {
	state: State,
	collider: Rect,
	velocity: Vec2,
	serve_timer: f32,
}

impl Ball {
	pub fn new() -> Self {
		let x = BALL_SPAWN_X;
		let y = BALL_SPAWN_Y;
		let w = BALL_SIZE;
		let h = BALL_SIZE;			
		
		let speed = BALL_MAX_SPEED;
		let vx = speed * rnd_sign();
		let vy = rand::gen_range(speed * 0.25, speed) * rnd_sign();
		
		Self {
			state: State::Idle,
			collider: Rect::new(x, y, w, h),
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
		self.resolve_paddle_collision(player, enemy);
		
		// Bounce off ceiling and floor
		self.bounce();
		
		// Check goals
		self.check_goals(player, enemy);
	}
	
	fn bounce(&mut self) {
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
	
	fn resolve_paddle_collision(&mut self, player: &Player, enemy: &Enemy) {		
		self.resolve_collision(&player.get_paddle());
		self.resolve_collision(&enemy.get_paddle());
	}
	
	fn resolve_collision(&mut self, paddle: &Rect) {
		if self.collider.overlaps(paddle) == false {
			return;
		}
		
		let Rect { x, y, w, h } = self.collider;
		let ball = Rect::new(x, y, w, h);
		
		let dl = paddle.left() - ball.right();
		let dr = paddle.right() - ball.left();
		let dt = paddle.top() - ball.bottom();
		let db = paddle.bottom() - ball.top();
		
		let mut smallest = dl;
		for dir in [dr, dt, db] {
			if dir.abs() < smallest.abs() {
				smallest = dir;
			}
		}
		
		if smallest == dl || smallest == dr {
			self.collider.x += smallest;
			self.velocity.x = self.velocity.x.copysign(smallest);
			
			// Speed up vx on each bounce, adjust vy based on angle ball hit paddle
			let adjust = ball.center().y - paddle.center().y;
			self.velocity.x *= 1.1;
			self.velocity.y += adjust * 2.0;
			
		} else if smallest == dt || smallest == db {
			self.collider.y += smallest;
			self.velocity.y = self.velocity.y.copysign(smallest);
		}
	}
}