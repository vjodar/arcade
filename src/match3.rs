use macroquad::prelude::*;
use crate::{
	utils::{
		text,
	},
};

enum State {
	Title,
	Play,
	Gameover,
}

pub struct Match3 {
	state: State,
}

impl Match3 {
	pub fn new() -> Self {
		return Self {
			state: State::Title,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {	
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover => self.update_gameover(),
		}
		
		return match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
	
	fn update_title(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
		}
		
		text("Match 3", 200.0, 100.0, 50);
		text("Start: SPACEBAR", 200.0, 220.0, 25);		
	}
	
	fn update_play(&mut self) {		
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Gameover;
		}
		
		text("Play State", 200.0, 100.0, 50);
	}
	
	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			*self = Self::new();
			self.state = State::Play
		}
		
		text("Game Over!", 200.0, 100.0, 50);
		text("Play Again: SPACEBAR", 200.0, 200.0, 25);
		text("Main Menu: BACKSPACE", 200.0, 230.0, 25);
	}
}