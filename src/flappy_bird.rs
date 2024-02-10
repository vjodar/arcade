mod bird;
mod pipe_manager;
mod scoreboard;

use macroquad::prelude::*;
use bird::Bird;
use pipe_manager::PipeManager;
use scoreboard::Scoreboard;

enum State {
	Title,
	Play,
	GameOver,
}

pub struct FlappyBird {
	state: State,
	bird: Bird,
	pipe_manager: PipeManager,
	scoreboard: Scoreboard,
}

impl FlappyBird {
	pub fn new() -> Self {
		Self {
			state: State::Title,
			bird: Bird::new(),
			pipe_manager: PipeManager::new(),
			scoreboard: Scoreboard::new(),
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
		if is_key_pressed(KeyCode::Space) {
			self.bird.jump();
		}
		
		self.bird.update();
		self.pipe_manager.update(&mut self.bird, &mut self.scoreboard);
		
		if self.bird.is_dead {
			self.state = State::GameOver;
		}

		self.scoreboard.draw(50.0, 30.0);
	}

	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
			self.bird = Bird::new();
			self.pipe_manager = PipeManager::new();
			self.scoreboard = Scoreboard::new();
		}
		
		self.bird.draw();
		self.pipe_manager.draw();
		
		draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
		self.scoreboard.draw(50.0, 90.0);
	}
}
