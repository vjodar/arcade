mod ball;
mod player;
mod enemy;
mod scoreboard;

use macroquad::prelude::*;
use ball::Ball;
use player::Player;
use enemy::Enemy;

const MATCH_POINT: i32 = 3;

enum State {
	Title,
	Play,
	GameOver,
}

pub struct Pong {
	state: State,
    ball: Ball,
	player: Player,
	enemy: Enemy,
	gameover_text: String,
}

impl Pong {
    pub fn new() -> Self {		
        Self {
			state: State::Title,
			ball: Ball::new(),
			player: Player::new(),
			enemy: Enemy::new(),
			gameover_text: String::new(),
		}
    }
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::GameOver => self.update_gameover(),
		};
		
		if is_key_pressed(KeyCode::Backspace) {
			Some("MainMenu")
		} else {
			None 
		}
	}

	fn update_title(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
		}
		
		draw_text("Start!", 50.0, 50.0, 50.0, WHITE);
	}

	fn update_play(&mut self) {	
		self.player.update();
		self.enemy.update(&self.ball);
		self.ball.update(&mut self.player, &mut self.enemy);
		
		if self.player.score() == MATCH_POINT {
			self.state = State::GameOver;
			self.gameover_text = String::from("You Win!");
			return;
		}
		
		if self.enemy.score() == MATCH_POINT {
			self.state = State::GameOver;
			self.gameover_text = String::from("You Lose!");
			return;
		}
		
		self.player.draw();
		self.enemy.draw();
		self.ball.draw();
	}

	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
			self.ball = Ball::new();
			self.player = Player::new();
			self.enemy = Enemy::new();
			self.gameover_text = String::new()
		}
		
		draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
		draw_text(&self.gameover_text, 50.0, 100.0, 50.0, WHITE);
	}
}