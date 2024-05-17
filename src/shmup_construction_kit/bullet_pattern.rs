use macroquad::prelude::*;
use crate::{
	utils::{ Timer, TimerResult },
	shmup_construction_kit::{
		definitions,
		bullet::Bullet,
		emitter::Emitter,
	},
};

// Max amount of emitters per bullet pattern 
pub const MAX_EMITTER_COUNT: usize = 5;

#[derive(Debug, Clone, Default)]
pub struct EmitterEntry {
	pub id: usize,
	pub x: f32,
	pub y: f32,
	pub start_time: f32,
}

#[derive(Debug, Clone)]
pub struct PatternData {
	pub emitter_entries: [Option<EmitterEntry>; MAX_EMITTER_COUNT],
}

impl PatternData {
	pub fn new() -> Self {		
		let mut data = Self {
			emitter_entries: Default::default(),
		};		
		data.emitter_entries[0] = Some(EmitterEntry::default());
		data 
	}
}

pub struct BulletPattern(pub Vec<(Emitter, Vec2, Timer)>);
impl BulletPattern {	
	pub fn new(data: &PatternData) -> Self {
		Self(data.emitter_entries
			.iter()
			.filter_map(|e| e.as_ref())
			.map(|EmitterEntry { id, x, y, start_time }| (
				Emitter::new(&definitions::EMITTERS[*id]),
				vec2(*x, *y),
				Timer::new(*start_time, true),
			))
			.collect()
		)
	}
	
	pub fn update(&mut self, enemy_position: &Vec2, target: &Vec2) -> Vec<Bullet> {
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