mod bird;
mod pipe_manager;
mod scoreboard;

use macroquad::prelude::*;
use bird::Bird;
use pipe_manager::PipeManager;
use scoreboard::Scoreboard;

const FRAMERATE: f32 = 60.0;

enum GameState {
	Title,
	Play,
	GameOver,
}

pub struct FlappyBird {
	gamestate: GameState,
	bird: Bird,
	pipe_manager: PipeManager,
	scoreboard: Scoreboard,
}

impl FlappyBird {
	pub fn new() -> Self {
		Self {
			gamestate: GameState::Title,
			bird: Bird::new(),
			pipe_manager: PipeManager::new(),
			scoreboard: Scoreboard::new(),
		}
	}
	
	pub fn update(&mut self) {
		let dt = get_frame_time();
				
		match self.gamestate {	
			GameState::Title => {
				if is_key_pressed(KeyCode::Space) {
					self.gamestate = GameState::Play;
				}
				
				draw_text("Start!", 50.0, 50.0, 50.0, WHITE);
			},
			
			GameState::Play => {
				if is_key_pressed(KeyCode::Space) {
					self.bird.jump();
				}
				
				self.bird.update(dt);
				self.pipe_manager.update(&mut self.bird, &mut self.scoreboard, dt);
				
				if self.bird.is_dead {
					self.gamestate = GameState::GameOver;
				}

				self.scoreboard.draw(50.0, 30.0);
			},
			
			GameState::GameOver => {
				if is_key_pressed(KeyCode::Space) {
					self.gamestate = GameState::Play;
					self.bird = Bird::new();
					self.pipe_manager = PipeManager::new();
					self.scoreboard = Scoreboard::new();
				}
				
				self.bird.draw();
				self.pipe_manager.draw();
				
				draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
				self.scoreboard.draw(50.0, 90.0);
			},
		};
	}
}