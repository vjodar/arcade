mod paddle;
mod ball;
mod bricks;

use macroquad::prelude::*;
use crate::{
	utils::*,
	breakout::{
		paddle::Paddle,
		ball::Ball,
		bricks::Bricks,
	},
};

enum State {
	Title,
	Play,
	Gameover,
}

pub struct Breakout {
	state: State,
	paddle: Paddle,
	bricks: Bricks,
	balls: Vec<Ball>,
}

impl Breakout {
	pub fn new() -> Self {
		let state = State::Title;
		let paddle = Paddle::new();
		let bricks = Bricks::new();
		let balls = Vec::new();
		
		Self { state, paddle, bricks, balls }
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover => self.update_gameover(),
		}
		
		if is_key_pressed(KeyCode::Backspace) { Some("MainMenu") } else { None }
	}
	
	fn update_title(&mut self) {		
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
		}
		
		text("Breakout", 200., 100., 50);
		text("Move paddle with ARROW KEYS", 200., 160., 25);
		text("Start: SPACEBAR", 200., 220., 25);
	}
	
	fn update_play(&mut self) {		
		// testing
		if is_key_down(KeyCode::Space) {
			let pi = std::f32::consts::PI;
			let angle = rand::gen_range(1.1 * pi, 1.9 * pi);
			self.balls.push(Ball::new(200., 250., angle));
		}
		// testing
		
		self.paddle.update();
		self.balls.retain_mut(|ball| ball.update(&self.paddle, &mut self.bricks));
		self.bricks.update();
		
		if self.bricks.grid.is_empty() {
			self.state = State::Gameover;
			return;
		}
		
		self.paddle.draw();
		self.balls.iter().for_each(|ball| ball.draw());
		self.bricks.draw();
	}
	
	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Title;
			self.paddle = Paddle::new();
			self.bricks = Bricks::new();
			self.balls = Vec::new();
			self.state = State::Play;
		}
		
		text("Game Over", 200., 100., 50);
		text("Play Again: SPACEBAR", 200., 220., 25);
	}
}