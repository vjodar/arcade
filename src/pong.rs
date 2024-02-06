mod ball;
mod player;
mod enemy;

use macroquad::prelude::*;
use ball::Ball;
use player::Player;
use enemy::Enemy;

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
}

impl Pong {
    pub fn new() -> Self {
        Self {
			state: State::Title,
			ball: Ball::new(),
			player: Player::new(),
			enemy: Enemy::new(),
		}
    }
	
	pub fn update(&mut self) {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::GameOver => self.update_gameover(),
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
		self.enemy.update();
		self.ball.update(&self.player, &self.enemy);
		
		self.player.draw();
		self.enemy.draw();
		self.ball.draw();
	}

	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play
		}
		
		draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
	}
}