mod player;

use macroquad::prelude::*;
use crate::{
	shmup::player::Player,
};

enum State {
	Title,
	Play,
	Gameover,
}

pub struct Shmup {
	state: State,
	player: Player,
}

impl Shmup {
	pub fn new() -> Self {		
		return Self {
			state: State::Play,
			player: Player::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover => self.update_gameover(),
		}	
		
		if is_key_pressed(KeyCode::Backspace) {
			return Some("MainMenu");
		} else {
			return None;
		}
	}
	
	fn update_title(&mut self) {
		
	}
	
	fn update_play(&mut self) {
		self.player.update();
		
		self.player.draw();
	}
	
	fn update_gameover(&mut self) {
		
	}
}