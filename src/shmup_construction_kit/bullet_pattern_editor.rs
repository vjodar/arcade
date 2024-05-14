use macroquad::prelude::*;
use macroquad::ui::{ hash, root_ui };
use std::{ io, fs };
use crate::{
	utils::*,
	shmup_construction_kit::*,
};

// Maximum amount of emitters per bullet pattern 
const MAX_EMITTER_COUNT: usize = 5;

enum State {
	EditEntries,
	EditId(usize),
	EditPosition(usize),
	EditStartTime(usize),
}

pub struct BulletPatternEditor {
	state: State,
	pattern_data: Vec<[Option<EmitterEntry>; MAX_EMITTER_COUNT]>,
	patterns: Vec<BulletPattern>,
	current_i: usize,
	bullets: Vec<TestBullet>,
	enemy_position: Vec2,
	bullet_texture: Texture2D,
}

impl BulletPatternEditor {
	pub fn new(assets: &Assets) -> Self {
		let defs = bullet_pattern_definitions::DATA;
		let pattern_data = match defs.len() > 0 {
			true => defs.to_vec(),
			false => vec![new_pattern_data()],
		};
		let patterns = pattern_data.iter().map(BulletPattern::new).collect();
		
		Self {
			state: State::EditEntries,
			pattern_data,
			patterns,
			current_i: 0,
			bullets: Vec::new(),
			enemy_position: CANVAS_RECT.center(),
			bullet_texture: assets.get_texture("shmup_bullet"),
		}
	}
	
	pub fn update(&mut self) {
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export(&self.pattern_data) { panic!("{e}") }
		}
		
		let (mx, my) = mouse_position();
		let enemy_position = self.enemy_position;
		let target = vec2(mx, my);
		let mut current_i = self.current_i;
		let mut rebuild = false;
		
		// Update currently selected bullet pattern and all bullets 
		let pattern = &mut self.patterns[self.current_i];
		let mut new_bullets = pattern.update(&enemy_position, &target)
			.into_iter()
			.map(|(p, v)| TestBullet::new(p, v, self.bullet_texture.weak_clone()))
			.collect();
		self.bullets.append(&mut new_bullets);
		self.bullets.iter_mut().for_each(TestBullet::update);
		self.bullets.retain(|b| CANVAS_RECT.overlaps(&b.border));
		self.bullets.iter().for_each(TestBullet::draw);
		for (ref emitter, pos, _) in pattern.0.iter() {
			draw_bullet_trajectory(emitter, *pos, enemy_position, target);
		}
		
		// Left panel: General info, Select or Add Bullet Pattern
		root_ui().window(hash!(), vec2(0., 0.), vec2(200., 300.), |ui| {
			ui.label(None, &format!("Pattern ID: {}", current_i));
			ui.label(None, &format!("FPS: {}", get_fps()));
			ui.label(None, &format!("Bullets: {}", self.bullets.len()));
			
			ui.label(None, "Select Pattern");
			ui.group(hash!(), vec2(85., 100.), |ui| {
				for i in 0..self.pattern_data.len() {
					if ui.button(None, format!("Pattern {i}")) {
						current_i = i;
					}
				}
			});
			
			if ui.button(None, "New Pattern") {
				let new_data = new_pattern_data();
				self.patterns.push(BulletPattern::new(&new_data));
				self.pattern_data.push(new_data);
				current_i = self.patterns.len() - 1;
			}
		});
		
		// Clear bullets and reset emitters when switching to different emitter 
		if self.current_i != current_i {
			self.current_i = current_i;
			self.bullets.clear();
			for BulletPattern(ref mut emitter_entries) in self.patterns.iter_mut() {
				for (emitter, _, timer) in emitter_entries.iter_mut() {
					emitter.reset();
					timer.reset();
					timer.start();
				}
			}
			self.state = State::EditEntries;
		}
		
		// Right panel: Edit Emitter Entries in current bullet pattern 
		root_ui().window(hash!(), vec2(600., 0.), vec2(200., 300.), |ui| {
			let pattern_data = &mut self.pattern_data[current_i];
			
			match self.state {
				State::EditEntries => {
					for (i, entry) in pattern_data.iter_mut().enumerate() {
						if let Some(emitter) = entry {
							ui.label(None, &format!("Emitter Entry #{i}"));
							
							let EmitterEntry { id, x, y, start_time } = emitter;
							let next_state = if ui.button(None, format!("Emitter ID: {id}")) {
								Some(State::EditId(i))
							} else if ui.button(None, format!("Position: ({x}, {y})")) {
								Some(State::EditPosition(i))
							} else if ui.button(None, format!("Start Time: {start_time:.2}")) {
								Some(State::EditStartTime(i))
							} else {
								None
							};
							
							if let Some(s) = next_state {
								self.state = s;
							}
						}
					}
					
					// Add a new emitter if there's space
					if self.patterns[current_i].0.len() < 5 && ui.button(None, "Add Emitter") {
						if let Some(i) = pattern_data.iter().position(|e| e.is_none()) {
							pattern_data[i] = Some(EmitterEntry::default());
							rebuild = true;
						}	
					}
				},
				
				State::EditId( entry_i) => {
					ui.label(None, "Select Emitter ID");
					ui.label(None, "SPACE to confirm selection");
					
					for i in 0..emitter_definitions::DATA.len() {
						if ui.button(None, format!("Emitter ID: {i}")) {
							if let Some(ref mut emitter) = pattern_data[entry_i] {
								emitter.id = i;
								rebuild = true;
							}
						}
					}	

					if is_key_pressed(KeyCode::Space) {
						self.state = State::EditEntries;
					}
				},
				
				State::EditPosition(entry_i) => {
					ui.label(None, "Click to position emitter");
					ui.label(None, "SPACE to confirm position");
					
					if is_mouse_button_pressed(MouseButton::Left) {
						if let Some(ref mut emitter) = pattern_data[entry_i] {
							[emitter.x, emitter.y] = (target - enemy_position).to_array();
							rebuild = true;
						}
					}

					if is_key_pressed(KeyCode::Space) {
						self.state = State::EditEntries;
					}
				},
				
				State::EditStartTime(entry_i) => {
					ui.label(None, "Adjust start delay");
					ui.label(None, "SPACE to confirm");
					if let Some(ref mut emitter) = pattern_data[entry_i] {
						let prev = emitter.start_time;
						ui.slider(hash!(), "[1 .. 10]", 1.0..10.0, &mut emitter.start_time);
						if prev != emitter.start_time {
							rebuild = true;
						}
					}
					
					if is_key_pressed(KeyCode::Space) {
						self.state = State::EditEntries;
					}
				},
			}			
		});
		
		// Recreate current bullet pattern with updated pattern data 
		if rebuild {
			self.patterns[current_i] = BulletPattern::new(&self.pattern_data[current_i]);
			self.bullets.clear();
		}
	}
}

// Default pattern data: a single default emitter
fn new_pattern_data() -> [Option<EmitterEntry>; MAX_EMITTER_COUNT] {
	let mut entries: [Option<EmitterEntry>; MAX_EMITTER_COUNT] = Default::default();
	entries[0] = Some(EmitterEntry::default());
	entries
}

struct BulletPattern(Vec<(Emitter, Vec2, Timer)>);
impl BulletPattern {	
	fn new(emitter_entries: &[Option<EmitterEntry>; MAX_EMITTER_COUNT]) -> Self {
		Self(emitter_entries
			.iter()
			.filter_map(|e| e.as_ref())
			.map(|EmitterEntry { id, x, y, start_time }| (
				Emitter::new(&emitter_definitions::DATA[*id]),
				vec2(*x, *y),
				Timer::new(*start_time, true),
			))
			.collect()
		)
	}
	
	fn update(&mut self, enemy_position: &Vec2, target: &Vec2) -> Vec<(Vec2, Vec2)> {
		let BulletPattern(ref mut pattern) = self;
		let mut new_bullets = Vec::new();
		
		for (emitter, position, timer) in pattern.iter_mut() {
			match timer.update() {
				TimerResult::Elapsed => timer.stop(),
				TimerResult::Running => (),
				TimerResult::Stopped => {
					let position = *position + *enemy_position;
					new_bullets.append(&mut emitter.update(&position, &target));
				},
			}
		}
		
		new_bullets 
	}
}

#[derive(Debug, Clone, Default)]
pub struct EmitterEntry {
	pub id: usize,
	pub x: f32,
	pub y: f32,
	pub start_time: f32,
}

fn export(pattern_data: &[[Option<EmitterEntry>; MAX_EMITTER_COUNT]]) -> io::Result<()> {
	let contents = format!(
"use crate::shmup_construction_kit::bullet_pattern_editor::*;

pub const DATA: [[Option<EmitterEntry>; {}]; {}] = {:#?};", 
	MAX_EMITTER_COUNT, pattern_data.len(), pattern_data);
	
	let path = "src/shmup_construction_kit/bullet_pattern_definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully");
	Ok(())
}