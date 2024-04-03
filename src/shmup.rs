mod player {
	use macroquad::prelude::*;
	
	const SPAWN_POSITION: Vec2 = vec2(200.0, 150.0);
	const SPEED: f32 = 60.0 * 2.0;
	
	pub struct Player {
		position: Vec2,
	}
	
	impl Player {
		pub fn new() -> Self {
			return Self {
				position: SPAWN_POSITION,
			}
		}
		
		pub fn update_position(&mut self) {
			let (mut vx, mut vy) = (0.0, 0.0);
			let speed = SPEED * get_frame_time();
			if is_key_down(KeyCode::Left) { vx -= 1.0; }
			if is_key_down(KeyCode::Right) { vx += 1.0; }
			if is_key_down(KeyCode::Up) { vy -= 1.0; }
			if is_key_down(KeyCode::Down) { vy += 1.0; }
			let velocity = vec2(vx, vy).normalize_or_zero() * vec2(speed, speed);
			self.position += velocity;
		}
		
		pub fn draw(&self) {			
			let offset = 14.0;
			let v1 = self.position + vec2(0.0, -offset);
			let v2 = self.position + vec2(-offset, offset);
			let v3 = self.position + vec2(offset, offset);
			draw_triangle(v1, v2, v3, WHITE);
		}
	}
}

use macroquad::prelude::*;
use crate::{
	// utils::*,
	shmup::{
		player::*,	
	},
};

enum GameState {
	// Title,
	Play,
	// Gameover,
}

pub struct Shmup {
	state: GameState,
	player: Player,
}

impl Shmup {
	pub fn new() -> Self {
		return Self {
			state: GameState::Play,
			player: Player::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			// GameState::Title => {
				// draw_text_aligned("Shoot 'Em Up!", 200.0, 100.0, 50, TextAlign::Center);
				// draw_text_aligned("Start: SPACEBAR", 200.0, 230.0, 25, TextAlign::Center);	
			// }
			
			GameState::Play => {
				// Update 
				self.player.update_position();
				
				// Draw
				self.player.draw();
			}
			
			// GameState::Gameover => {
				
			// }
		}
		
		return match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
	
	
}