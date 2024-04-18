use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	utils::*,
	shmup::*,
};

enum State {
	ChoosePattern,
	Idle,
}

pub struct BulletPatternEditor {
	state: State,
	patterns: Vec<PatternData>,
	current_pattern: usize,
}

impl BulletPatternEditor {
	pub async fn new() -> Self {
		let patterns = vec![
			PatternData::new(),
			PatternData {
				offset: vec2(0.0, 10.0),
				speed: 120.0,
				angle: Some(-1.5),
				modifiers: vec![],
			}
		];
		
		Self {
			state: State::ChoosePattern,
			patterns,
			current_pattern: 0,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::ChoosePattern => {
				draw_text_aligned("Select Pattern", 200.0, 150.0, 32, TextAlign::Center);
				
				if is_key_pressed(KeyCode::Space) {
					self.current_pattern = 0;
					self.state = State::Idle;
				}
			}
			
			State::Idle => {
				draw_text_aligned("Hello", 200.0, 150.0, 32, TextAlign::Center);
			}
		}
		
		None
	}
}

pub enum PatternModifier {
	// Split a bullet into two or more bullets.
	// Original bullet will remain if count is odd.
	Split { count: i32, angle_variance: f32 },
	
	// Repeats the pattern
	Repeat { count: i32, interval: f32 },
	
	// Turns a bullet into a cluster of bullets
	Burst { count: i32, radius: f32, angle_variance: f32 },
}

// A Bullet Pattern starts as a single bullet with a given speed traveling at a given Optional
// angle or toward the player if None.
// From there, modifiers can be added to change the amount of bullets, spread, etc.
pub struct PatternData {
	offset: Vec2,		// Offset from center of enemy
	speed: f32,			// Movespeed
	angle: Option<f32>, // Angle of travel. If None, angle to player 
	modifiers: Vec<PatternModifier>
}

impl PatternData {
	fn new() -> Self {
		Self {
			offset: Vec2::ZERO,
			speed: 60.0,
			angle: Some(-PI * 0.5),
			modifiers: Vec::new(),
		}
	}
}