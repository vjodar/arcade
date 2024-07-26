use macroquad::prelude::*;
use crate::{
    utils::{ Timer, TimerResult },
    shmup_construction_kit::{
        ShmupDefinitions,
        enemy::Enemy,
    }
};

#[derive(Debug, Clone)]
pub struct ScheduleData {
    pub enemy_id: usize,
    pub x: f32,
    pub y: f32, // Distance from origin y = 0.0 (top of screen at start of game)
}

// Scheduler will create all Enemies and pair them with spawn timers.
// Spawn timers are calculated using the ScheduleData.y and Schedulers' scroll speed.
// Once an enemy's spawn timer elapses, it will simply be moved from the Scheduler into 
// the enemies vec from where it will be updated and drawn to the screen.
pub struct Scheduler(pub Vec<Option<(Enemy, Timer)>>);
impl Scheduler {
    pub const SCROLL_SPEED: f32 = 30.0; // Speed (px/sec) at which the screen scrolls
    pub const START_DELAY: f32 = 0.0; 
    
    pub fn new(definitions: &ShmupDefinitions) -> Self {
        let to_schedule_entry = |d: &ScheduleData| {
            // Create Enemy, position it just above screen
            let mut enemy = Enemy::new(d.enemy_id, vec2(d.x, 0.0), definitions);
            enemy.body.y -= enemy.body.y - enemy.body.h * 0.5;
            
            // Create Spawn Timer using the SpawnData.y and SCROLL_SPEED
            let spawn_timer = Timer::new((d.y / -Self::SCROLL_SPEED) + Self::START_DELAY, true);
            
            Some((enemy, spawn_timer))
        };
        
        Self(definitions.schedule_data.iter().map(to_schedule_entry).collect())
    }
    
    pub fn update(&mut self) -> Vec<Enemy> {
        let mut spawned_enemies = Vec::new();
        
        for entry in self.0.iter_mut() {
            if let Some((enemy, ref mut timer)) = entry.take() {
                match timer.update() {
                    TimerResult::Elapsed => spawned_enemies.push(enemy),
                    _ => *entry = Some((enemy, *timer)),
                }
            }
        }
        
        spawned_enemies
    }
}