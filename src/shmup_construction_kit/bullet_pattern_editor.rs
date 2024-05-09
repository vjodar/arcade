use macroquad::prelude::*;
use macroquad::ui::{ hash, root_ui };
use std::{ io, fs };
use crate::{
	utils::*,
	shmup_construction_kit::*,
};

// Maximum amount of emitters per bullet pattern 
const MAX_EMITTER_COUNT: usize = 5;

pub struct BulletPatternEditor {
	pattern_data: Vec<[Option<EmitterEntry>; MAX_EMITTER_COUNT]>,
	patterns: Vec<BulletPattern>,
	current_i: usize,
	bullets: Vec<TestBullet>,
	enemy_position: Vec2,
}

impl BulletPatternEditor {
	pub fn new() -> Self {
		let defs = bullet_pattern_definitions::DATA;
		let pattern_data = match defs.len() > 0 {
			true => defs.to_vec(),
			false => vec![new_pattern_data()],
		};
		let patterns = pattern_data.iter().map(BulletPattern::new).collect();
		
		Self {
			pattern_data,
			patterns,
			current_i: 0,
			bullets: Vec::new(),
			enemy_position: CANVAS_RECT.center(),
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
		
		// Update currently selected bullet pattern and all bullets 
		let mut new_bullets = self.patterns[current_i].update(&enemy_position, &target);
		self.bullets.append(&mut new_bullets);
		self.bullets.iter_mut().for_each(TestBullet::update);
		self.bullets.retain(|b| CANVAS_RECT.overlaps(&b.border));
		self.bullets.iter().for_each(TestBullet::draw);
		
		// Left panel: General info, Select or Add Bullet Pattern
		root_ui().window(hash!(), vec2(0., 0.), vec2(200., 300.), |ui| {
			ui.label(None, &format!("Pattern ID: {}", current_i));
			ui.label(None, &format!("FPS: {}", get_fps()));
			ui.label(None, &format!("Bullets: {}", self.bullets.len()));
			
			ui.label(None, "Select Pattern");
			ui.group(hash!(), vec2(50., 100.), |ui| {
				for i in 0..self.pattern_data.len() {
					if ui.button(None, i.to_string()) {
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
		
		root_ui().window(hash!(), vec2(600., 0.), vec2(200., 300.), |ui| {
			ui.label(None, "Hello there!");
		});
		
		// Clear bullets and reset previous emitter when switching to different emitter 
		if self.current_i != current_i {
			self.rebuild_patterns();
			self.current_i = current_i;
		}
	}
	
	fn rebuild_patterns(&mut self) {
		for BulletPattern(ref mut emitter_entries) in self.patterns.iter_mut() {
			for (emitter, _, timer) in emitter_entries.iter_mut() {
				emitter.reset();
				timer.reset();
				timer.start();
			}
		}
		self.bullets.clear();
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
	
	fn update(&mut self, enemy_position: &Vec2, target: &Vec2) -> Vec<TestBullet> {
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