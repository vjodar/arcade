use macroquad::prelude::*;
use hecs::CommandBuffer;
use crate::{
    assets::Assets,
    draw::DrawableGenerator,
	utils::{ Timer, TimerResult },
	shmup::{
        definitions::ShmupDefinitions,
        emitter::Emitter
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
	pub fn new(id:usize, defs: &ShmupDefinitions, assets: &Assets) -> Self { 
        let f = |EmitterEntry { id, x, y, start_time }: &EmitterEntry| (
            Emitter::new(*id, defs, assets),
            vec2(*x, *y),
            Timer::new(*start_time, true),
        );
        
        Self(defs.pattern_data[id].emitter_entries.iter().map(f).collect())
	}
	
	pub fn update(
        &mut self, 
        position: &Vec2, 
        target: &Vec2, 
        cmd: &mut CommandBuffer,
        drawable: &mut DrawableGenerator,
    ) {
		let BulletPattern(ref mut pattern) = self;
		
		for (emitter, pos, timer) in pattern.iter_mut() {
			match timer.update() {
				TimerResult::Elapsed => timer.stop(),
				TimerResult::Running => (),
				TimerResult::Stopped => {
					let position = *pos + *position;
					emitter.update(&position, &target, cmd, drawable);
				},
			}
		}
	}
}