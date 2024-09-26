use macroquad::prelude::*;
use crate::{
	WINDOW_HEIGHT, FRAMERATE,
	breakout::{
		paddle::Paddle,
		balls::Balls,
	},
};

const FALL_SPEED: f32 = 1. * FRAMERATE;
const POWERUP_WIDTH: f32 = 10.;
const POWERUP_HEIGHT: f32 = 5.;

enum Effect {
	BigBall,
	Split,
	Expand,	
}

impl Effect {
	fn apply(&self, paddle: &mut Paddle, balls: &mut Balls) {
		match self {
			Effect::BigBall => balls.grow(),
			Effect::Expand => paddle.expand(),
			Effect::Split => balls.split(),
		}
	}
}

pub struct Powerup {
	collider: Rect,
	effect: Effect,
	color: Color,
}

impl Powerup {
	pub fn new(x: f32, y: f32) -> Self {
		let (w, h) = (POWERUP_WIDTH, POWERUP_HEIGHT);
		let x = x - w * 0.5;
		let y = y - h * 0.5;
		
		let (effect, color) = match rand::gen_range(0, 4) {
			1 => (Effect::BigBall, RED),
			2 => (Effect::Split, BLUE),
			_ => (Effect::Expand, GREEN),
		};
		
		Self {
			collider: Rect::new(x, y, w, h),
			effect,
			color,
		}
	}
	
	pub fn update(&mut self, paddle: &mut Paddle, balls: &mut Balls) -> bool {		
		self.collider.y += FALL_SPEED * get_frame_time();
		
		if self.collider.overlaps(paddle.collider()) {
			self.effect.apply(paddle, balls);
			return false;
		}
		
		return self.collider.top() < WINDOW_HEIGHT;
	}
	
	pub fn draw(&self) {
		let Rect { x, y, w, h } = self.collider;
		draw_rectangle(x, y, w, h, self.color, None);
	}
}