mod paddle;
mod balls;
mod bricks;
mod powerup;

use macroquad::prelude::*;
use crate::{
    SCREEN_RECT,
	draw::TextParams,
	breakout::{
		paddle::Paddle,
		balls::Balls,
		bricks::Bricks,
		powerup::Powerup,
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
	balls: Balls,
	powerups: Vec<Powerup>,
	gameover_text: String,
}

impl Breakout {
	pub fn new() -> Self {
		Self { 
			state: State::Title, 
			paddle: Paddle::new(), 
			bricks: Bricks::new(), 
			balls: Balls::new(),
			powerups: Vec::new(),
			gameover_text: String::from("")
		}
	}
	
	pub fn update(&mut self) -> Option<&'static str> {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover => self.update_gameover(),
		}
		
		if is_key_pressed(KeyCode::Backspace) { Some("MainMenu") } else { None }
	}
	
	fn update_title(&mut self) {		
		if is_key_pressed(KeyCode::Space) {
			self.balls.serve_new_ball();
			self.state = State::Play;
			return;
		}
		
        let Vec2 { x, y } = SCREEN_RECT.center();
        TextParams::new().font_size(32).draw("Breakout", vec2(x, y * 0.8), None);
        TextParams::new().draw("Move paddle with ARROW KEYS", vec2(x, y), None);
        TextParams::new().draw("Start: SPACEBAR", vec2(x, y * 1.2), None);
	}
	
	fn update_play(&mut self) {		
		self.paddle.update();
		self.balls.update(&mut self.paddle, &mut self.bricks);
		self.bricks.update(&mut self.powerups);
		self.update_powerups();
		
		if self.balls.is_empty() {
			self.state = State::Gameover;
			self.gameover_text = String::from("You Lost!");
			return;
		}
		
		if self.bricks.grid.is_empty() {
			self.state = State::Gameover;
			self.gameover_text = String::from("You Win!");
			return;
		}
		
		self.paddle.draw();
		self.balls.draw();
		self.bricks.draw();
		self.draw_powerups();
	}
	
	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.paddle = Paddle::new();
			self.bricks = Bricks::new();
			self.balls = Balls::new();
			self.powerups = Vec::new();
			
			self.balls.serve_new_ball();
			self.state = State::Play;
		}
		
        let Vec2 { x, y } = SCREEN_RECT.center();
        TextParams::new().font_size(32).draw(&self.gameover_text, vec2(x, y * 0.8), None);
        TextParams::new().draw("Play Again: SPACEBAR", vec2(x, y), None);
        TextParams::new().draw("Main Menu: BACKSPACE", vec2(x, y * 1.2), None);
	}
	
	fn update_powerups(&mut self) {
		self.powerups.retain_mut(|p| p.update(&mut self.paddle, &mut self.balls));
	}
	
	fn draw_powerups(&self) {
		self.powerups.iter().for_each(|p| p.draw());
	}
}