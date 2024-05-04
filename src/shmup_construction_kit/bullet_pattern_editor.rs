use macroquad::prelude::*;
use crate::{
	SCREEN_RECT,
	get_virtual_mouse,
	utils::*,
	shmup_construction_kit::*,
};

enum BulletPatternEditorState {
	Idle,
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
		let pattern_data = test_data().to_vec();
		let patterns = pattern_data.iter().map(BulletPattern::new).collect();
		
		Self {
			state: BulletPatternEditorState::Idle,
			pattern_data,
			patterns,
			current_i: 0,
			bullets: Vec::new(),
			enemy_position: SCREEN_RECT.center(),
		}
	}
	
	pub fn update(&mut self) {		
		let (mx, my) = get_virtual_mouse();
		let enemy_position = self.enemy_position;
		let target = vec2(mx, my);
		
		// Update all emitters in current bullet pattern
		for (emitter, position, timer) in self.patterns[self.current_i].0.iter_mut() {
			match timer.update() {
				TimerResult::Elapsed => timer.stop(),
				TimerResult::Running => (),
				TimerResult::Stopped => {
					let position = *position + enemy_position;
					self.bullets.append(&mut emitter.update(&position, &target));
				},
			}
		}
		
		self.bullets.iter_mut().for_each(TestBullet::update);
		self.bullets.retain(|b| SCREEN_RECT.contains(b.position));		
		self.bullets.iter().for_each(TestBullet::draw);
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
}

#[derive(Debug, Clone)]
struct EmitterEntry {
	pub id: usize,
	pub x: f32,
	pub y: f32,
	pub start_time: f32,
}

fn test_data() -> [[Option<EmitterEntry>; 5]; 2] {
	[
		[
			Some(EmitterEntry { id: 0, x: 0.0, y: 0.0, start_time: 0.0 }),
			Some(EmitterEntry { id: 1, x: -100.0, y: -100.0, start_time: 1.0 }),
			Some(EmitterEntry { id: 2, x: 100.0, y: 100.0, start_time: 2.0 }),
			None,
			None,
		],
		[
			Some(EmitterEntry { id: 0, x: 0.0, y: 0.0, start_time: 0.0 }),
			Some(EmitterEntry { id: 3, x: -100.0, y: -100.0, start_time: 1.0 }),
			Some(EmitterEntry { id: 4, x: 100.0, y: 100.0, start_time: 2.0 }),
			None,
			None,
		],
	]
}