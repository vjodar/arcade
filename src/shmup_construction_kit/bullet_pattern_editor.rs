use macroquad::prelude::*;
use std::{
	io,
	fs,
};
use crate::{
	SCREEN_RECT,
	get_virtual_mouse,
	utils::*,
	shmup_construction_kit::*,
};

enum BulletPatternEditorState {
	SelectPattern,
}

pub struct BulletPatternEditor {
	state: BulletPatternEditorState,
	pattern_data: Vec<[Option<EmitterEntry>; 5]>,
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
			false => vec![[Some(EmitterEntry::default()), None, None, None, None]],
		};
		let patterns = pattern_data.iter().map(BulletPattern::new).collect();
		
		Self {
			state: BulletPatternEditorState::SelectPattern,
			pattern_data,
			patterns,
			current_i: 0,
			bullets: Vec::new(),
			enemy_position: SCREEN_RECT.center(),
		}
	}
	
	pub fn update(&mut self) {
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export(&self.pattern_data) { panic!("{e}") }
		}
		
		let (mx, my) = get_virtual_mouse();
		let enemy_position = self.enemy_position;
		let target = vec2(mx, my);
		
		// Update currently selected bullet pattern and all bullets 
		let mut new_bullets = self.patterns[self.current_i].update(&enemy_position, &target);
		self.bullets.append(&mut new_bullets);
		self.bullets.iter_mut().for_each(TestBullet::update);
		self.bullets.retain(|b| SCREEN_RECT.contains(b.position));		
		self.bullets.iter().for_each(TestBullet::draw);
		
		use BulletPatternEditorState as State;
		match self.state {
			State::SelectPattern => {
				// Select previous or next bullet pattern to edit 
				let (prev, next) = (is_key_pressed(KeyCode::A), is_key_pressed(KeyCode::D));
				let i = self.current_i;
				let max = self.pattern_data.len() - 1;
				let new_i = match (prev, next, i == 0, i == max) {
					(true, _, false, _) => Some(i - 1),
					(true, _, true, _) => Some(max),
					(_, true, _, false) => Some(i + 1),
					(_, true, _, true) => Some(0),
					_ => None,
				};
				
				if let Some(i) = new_i {
					self.current_i = i;
					self.rebuild_patterns();
				}
			},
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

struct BulletPattern(Vec<(Emitter, Vec2, Timer)>);
impl BulletPattern {
	fn new(emitter_entries: &[Option<EmitterEntry>; 5]) -> Self {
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

fn export(pattern_data: &[[Option<EmitterEntry>; 5]]) -> io::Result<()> {
	let contents = format!(
"use crate::shmup_construction_kit::bullet_pattern_editor::*;

pub const DATA: [[Option<EmitterEntry>; 5]; {}] = {:#?};", pattern_data.len(), pattern_data
	);
	
	let path = "src/shmup_construction_kit/bullet_pattern_definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully");
	Ok(())
}