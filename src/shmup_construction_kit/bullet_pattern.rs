use macroquad::prelude::*;
use crate::{
    context::Context,
	utils::{ Timer, TimerResult },
	shmup_construction_kit::{
		bullet::BulletSpawnParams,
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
	pub emitter_entries: Vec<EmitterEntry>,
}

impl PatternData {    
	pub fn new() -> Self {
        Self {
            emitter_entries: vec![EmitterEntry::default()],
        }
	}
}

pub struct BulletPattern(pub Vec<(Emitter, Vec2, Timer)>);
impl BulletPattern {	
	pub fn new(id:usize, ctx: &Context) -> Self { 
        let f = |EmitterEntry { id, x, y, start_time }: &EmitterEntry| (
            Emitter::new(*id, ctx),
            vec2(*x, *y),
            Timer::new(*start_time, true),
        );
        
        Self(ctx.shmup_definitions.pattern_data[id].emitter_entries.iter().map(f).collect())
	}
	
	pub fn update(&mut self, enemy_position: &Vec2, target: &Vec2, receiver: &mut Vec<BulletSpawnParams>) {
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