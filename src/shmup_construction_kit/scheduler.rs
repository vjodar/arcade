use macroquad::prelude::*;
use crate::{
    utils::{ Timer },
};

#[derive(Debug, Clone)]
pub struct ScheduleData {
    pub enemy_id: usize,
    pub x: f32,
    pub y: f32,
}

// type EnemyId = usize;
// type X = f32;
// type SpawnTimer = Timer;

// pub struct Scheduler(Vec<(EnemyId, X, SpawnTimer)>);

// impl Scheduler {
    // pub fn new(schedule_data: &[&ScheduleData]) -> Self {
        
    // }
// }