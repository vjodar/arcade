use macroquad::prelude::*;
use crate::{
    context::Context,
    utils::{ Timer, TimerResult },
    shmup::enemy::{ Enemy, EnemyBundle },
};

#[derive(Debug, Clone)]
pub struct ScheduleData {
    pub enemy_id: usize,
    pub x: f32,
    pub y: f32, // Distance from origin y = 0.0 (top of screen at start of game)
}

// Scheduler will create all Enemies and pair them with spawn timers.
// Spawn timers are calculated using the ScheduleData.y and Schedulers' scroll speed.
// Once an enemy's spawn timer elapses, it will simply be moved from the Scheduler into the World.
pub struct Scheduler(pub Vec<Option<(EnemyBundle, Timer)>>);
impl Scheduler {
    pub const SCROLL_SPEED: f32 = 15.0; // Speed (px/sec) at which the screen scrolls
    pub const START_DELAY: f32 = 0.0; 
    
    pub fn new(ctx: &mut Context) -> Self {        
        let enemies: Vec<_> = ctx
            .shmup_definitions 
            .schedule_data
            .iter()
            .enumerate()
            .map(|(i, d)| {
                // Create Spawn Timer using the SpawnData.y and SCROLL_SPEED
                let spawn_timer = Timer::new((d.y / -Self::SCROLL_SPEED) + Self::START_DELAY, true);
                let enemy = Enemy::new(
                    d.enemy_id, 
                    vec2(d.x, 0.0), 
                    &ctx.shmup_definitions, 
                    &ctx.assets,
                    i as i32,
                );
                Some((enemy, spawn_timer))
            })
            .collect();
        
        Self(enemies)
    }
    
    pub fn update(&mut self, ctx: &mut Context) {		
		let iter = self.0.iter_mut().filter_map(|entry| match entry.take() {
			Some((enemy, ref mut timer)) => match timer.update() {
				TimerResult::Elapsed => Some(enemy),
				_ => {
					*entry = Some((enemy, *timer));
					None
				},
			},
			None => None,
		});
        
		ctx.world.spawn_batch(iter);
    }
}