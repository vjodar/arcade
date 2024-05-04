mod emitter_definitions;
mod emitter_editor;
mod bullet_pattern_editor;

use macroquad::prelude::*;
use crate::shmup_construction_kit::{
	emitter_editor::*,
	bullet_pattern_editor::*,
};

struct TestBullet {
	position: Vec2,
	velocity: Vec2,	
}

impl TestBullet {
	fn new(position: Vec2, velocity: Vec2) -> Self {
		Self { position, velocity }
	}
	
	fn update(&mut self) {
		self.position += self.velocity * Vec2::splat(get_frame_time());
	}
	
	fn draw(&self) {
		let Vec2 { x, y } = self.position;
		draw_circle(x, y, 6.0, BLACK);
		draw_circle(x, y, 5.0, WHITE);
	}
}

enum State {
	EditEmitters,
	EditBulletPatterns,
}

pub struct ShmupConstructionKit {
	state: State,
	emitter_editor: EmitterEditor,
	bullet_pattern_editor: BulletPatternEditor,
}

impl ShmupConstructionKit {
	pub async fn new() -> Self {
		Self {
			state: State::EditBulletPatterns,
			emitter_editor: EmitterEditor::new(),
			bullet_pattern_editor: BulletPatternEditor::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::EditEmitters => self.emitter_editor.update(),
			State::EditBulletPatterns => self.bullet_pattern_editor.update(),
		}
		
		None
	}
}