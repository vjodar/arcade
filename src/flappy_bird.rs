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

fn update_title(game: &mut FlappyBird) {
	if is_key_pressed(KeyCode::Space) {
		game.gamestate = GameState::Play;
	}
	
	draw_text("Start!", 50.0, 50.0, 50.0, WHITE);
}

fn update_play(game: &mut FlappyBird) {
	if is_key_pressed(KeyCode::Space) {
		game.bird.jump();
	}
	
	game.bird.update();
	game.pipe_manager.update(&mut game.bird, &mut game.scoreboard);
	
	if game.bird.is_dead {
		game.gamestate = GameState::GameOver;
	}

	game.scoreboard.draw(50.0, 30.0);
}

fn update_gameover(game: &mut FlappyBird) {
	if is_key_pressed(KeyCode::Space) {
		game.gamestate = GameState::Play;
		game.bird = Bird::new();
		game.pipe_manager = PipeManager::new();
		game.scoreboard = Scoreboard::new();
	}
	
	game.bird.draw();
	game.pipe_manager.draw();
	
	draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
	game.scoreboard.draw(50.0, 90.0);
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
		match self.gamestate {	
			GameState::Title => update_title(self),			
			GameState::Play => update_play(self),			
			GameState::GameOver => update_gameover(self),
		};
	}
}