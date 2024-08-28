mod ball;

use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
	breakout::{
		balls::ball::Ball,
		paddle::Paddle,
		bricks::Bricks,
	},
};

pub struct Balls {
	array: Vec<Ball>,
}

impl Balls {
	pub fn new() -> Self {
		Self {
			array: Vec::new(),
		}
	}
	
	pub fn update(&mut self, paddle: &mut Paddle, bricks: &mut Bricks) {
		self.array.retain_mut(|b| b.update(paddle, bricks));		
	}
	
	pub fn draw(&self) {
		self.array.iter().for_each(|ball| ball.draw());
	}	
	
	pub fn serve_new_ball(&mut self) {
		let pi = std::f32::consts::PI;
		let angle = rand::gen_range(1.1 * pi, 1.9 * pi);
        let x = SCREEN_RECT.center().x;
        let y = SCREEN_RECT.bottom() * 0.9;
		self.array.push(Ball::new(x, y, angle));
	}
	
	pub fn is_empty(&self) -> bool {
		return self.array.is_empty();
	}
	
	pub fn grow(&mut self) {
		self.array.iter_mut().for_each(|ball| ball.grow());
	}
	
	pub fn split(&mut self) {
		let mut new_balls: Vec<Ball> = Vec::with_capacity(self.array.len());
		self.array.iter_mut().for_each(|ball| {
			if ball.shrink() == true {
				new_balls.push(ball.split());				
			}
		});
		self.array.append(&mut new_balls);
	}
}