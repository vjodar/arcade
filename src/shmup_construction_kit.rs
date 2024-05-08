mod emitter_definitions;
mod emitter_editor;
mod bullet_pattern_definitions;
mod bullet_pattern_editor;

use macroquad::prelude::*;
use crate::{
	SCREEN_RECT,
	utils::*,
	utils::TextParams,
	shmup_construction_kit::{
		emitter_editor::*,
		bullet_pattern_editor::*,
	},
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
	ChooseEditor,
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
		// Increase screen size to allow space for GUI
		request_new_screen_size(800.0, 300.0);
		
		Self {
			state: State::ChooseEditor,
			emitter_editor: EmitterEditor::new(),
			bullet_pattern_editor: BulletPatternEditor::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {			
			State::EditEmitters => self.emitter_editor.update(),
			State::EditBulletPatterns => self.bullet_pattern_editor.update(),
			State::ChooseEditor => {
				let y_pos = |n: usize| n as f32 * 20.0 + 20.0;
				let Vec2 { x, .. } = SCREEN_RECT.center();
				let size = 32;
				let texts = [
					"Edit Emitters",
					"Edit Bullet Patterns",
				];
				
				for (i, t) in texts.iter().enumerate() {
					let t = format!("{i} {t}");
					let y = y_pos(i);
					text_ex(&t, TextParams { x, y, size, ..Default::default() });
				}
				
				if !is_key_pressed(KeyCode::Key1) { self.state = State::EditEmitters };
				if is_key_pressed(KeyCode::Key2) { self.state = State::EditBulletPatterns };
			},
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
}