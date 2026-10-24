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
#[derive(Default)]
pub struct Scheduler {
    enemies: Vec<Option<(EnemyBundle, Timer)>>,
    remaining_enemy_count: usize,
}

impl Scheduler {
    pub const SCROLL_SPEED: f32 = 15.0; // Speed (px/sec) at which the screen scrolls
    pub const START_DELAY: f32 = 0.0; 
    
    /// Creates the schedule of Enemy spawns. Can jump ahead in the schedule using start_y.
    pub fn new(ctx: &mut Context, start_y: f32) -> Self {
        let enemies: Vec<_> = ctx
            .shmup_definitions 
            .schedule_data
            .iter()
            .enumerate()
            .filter_map(|(i, d)| {
                let timer_duration = ((d.y + start_y) / -Self::SCROLL_SPEED) + Self::START_DELAY;
                match timer_duration > 0.0 {
                    true => Some((i, d, Timer::new(timer_duration, true))),
                    false => None,
                }
            })
            .map(|(i, d, t)| {
                // Create Spawn Timer using the SpawnData.y and SCROLL_SPEED
                let enemy = Enemy::new(
                    d.enemy_id, 
                    vec2(d.x, 0.0), 
                    &ctx.shmup_definitions, 
                    &ctx.assets,
                    i as u32,
                );
                Some((enemy, t))
            })
            .collect();
        let remaining_enemy_count = enemies.len();
        
        Self { enemies, remaining_enemy_count }
    }
    
    pub fn update(&mut self, ctx: &mut Context) {		
		let iter = self.enemies.iter_mut().filter_map(|entry| match entry.take() {
			Some((enemy, ref mut timer)) => match timer.update() {
				TimerResult::Elapsed => {
                    self.remaining_enemy_count -= 1;
                    Some(enemy)
                },
				_ => {
					*entry = Some((enemy, *timer));
					None
				},
			},
			None => None,
		});
        
		ctx.world.spawn_batch(iter);
    }

    pub fn has_remining_enemies(&self) -> bool {
        self.remaining_enemy_count > 0
    }
}