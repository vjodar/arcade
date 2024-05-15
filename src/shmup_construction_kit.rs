mod bullet;
mod bullet_pattern_definitions;
mod bullet_pattern_editor;
mod emitter_definitions;
mod emitter_editor;

use macroquad::{
	prelude::*,
	ui::root_ui,
};
use crate::{
	SCREEN_RECT,
	TEXTURE_SCALE,
	utils::*,
	utils::TextParams,
	shmup_construction_kit::{
		bullet::Bullet,
		emitter_editor::*,
		bullet_pattern_editor::*,
	},
};

// (400x300) offset by 200px to leave space for left hand menu
const CANVAS_RECT: Rect = Rect { x: 200., y: 0., w: 400., h: 300. };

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
	pub fn new() -> Self {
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
				
				if is_key_pressed(KeyCode::Key1) { self.state = State::EditEmitters };
				if is_key_pressed(KeyCode::Key2) { self.state = State::EditBulletPatterns };
			},
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
}

fn update_bullet(bullet: &mut Bullet) {
	let pos = bullet.body.point() + bullet.velocity * Vec2::splat(get_frame_time());
	bullet.body.move_to(pos);
}

fn canvas_image(texture: &Texture2D, pos: Vec2, flip_y: bool) {
	let size = texture.size() * TEXTURE_SCALE;
	let [w, mut h] = size.to_array();
	let Vec2 { x, mut y } = pos - size * vec2(0.5, 0.5);
	if flip_y { 
		(y, h) = (y + h, -h);
	}
	root_ui().canvas().image(Rect::new(x, y, w, h), texture);
}

fn draw_bullet(bullet: &Bullet) {	
	canvas_image(&bullet.texture, bullet.body.center(), false);
}

fn draw_enemy(texture: &Texture2D, position: Vec2) {
	canvas_image(texture, position, true);
}

fn draw_bullet_trajectory(
	emitter: &Emitter, 
	emitter_position: Vec2, 
	enemy_position: Vec2, 
	target_position: Vec2
) {
	let dist = CANVAS_RECT.w;
	let Vec2 { x: target_x, y: target_y } = target_position - (enemy_position + emitter_position);
	let aim_angle = match emitter.aim {
		Aim::Angle(a) => a,
		Aim::Target => f32::atan2(target_y, target_x),
	};	
	for (_, b_pos, b_angle) in emitter.bullet_data.iter() {
		let Vec2 { x, y } = enemy_position + emitter_position + *b_pos;
		let x2 = x + (aim_angle + b_angle).cos() * dist;
		let y2 = y + (aim_angle + b_angle).sin() * dist;
		root_ui().canvas().line(vec2(x, y), vec2(x2, y2), Color::new(0.00, 0.62, 0.18, 0.3));
	}
}