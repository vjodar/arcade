use macroquad::prelude::*;
use crate::{
	utils::{ Timer, TimerResult },
	shmup_construction_kit::{
		ShmupDefinitions,
		bullet::Bullet,
		emitter::Emitter,
	},
};

#[derive(Debug, Clone, Default)]
pub struct EmitterEntry {
	pub id: usize,
	pub x: f32,
	pub y: f32,
	pub start_time: f32,
}

#[derive(Debug, Clone)]
pub struct PatternData {
	pub emitter_entries: [Option<EmitterEntry>; Self::MAX_EMITTER_COUNT],
}

impl PatternData {
    pub const MAX_EMITTER_COUNT: usize = 5;
    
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
	pub fn new(id:usize, definitions: &ShmupDefinitions) -> Self {        
		Self(definitions.pattern_data[id].emitter_entries
			.iter()
			.filter_map(|e| e.as_ref())
			.map(|EmitterEntry { id, x, y, start_time }| (
				Emitter::new(*id, definitions),
				vec2(*x, *y),
				Timer::new(*start_time, true),
			))
			.collect()
		)
	}
	
	pub fn update(&mut self, enemy_position: &Vec2, target: &Vec2, receiver: &mut Vec<Bullet>) {
		let BulletPattern(ref mut pattern) = self;
		
		for (emitter, position, timer) in pattern.iter_mut() {
			match timer.update() {
				TimerResult::Elapsed => timer.stop(),
				TimerResult::Running => (),
				TimerResult::Stopped => {
					let position = *position + *enemy_position;
					emitter.update(&position, &target, receiver);
				},
			}
		}
	}
    
    // pub fn reset(&mut self) {        
        // for (emitter, _, timer) in self.0.iter_mut() {
            // emitter.reset();
            // timer.reset();
            // timer.start();
        // }
    // }
}