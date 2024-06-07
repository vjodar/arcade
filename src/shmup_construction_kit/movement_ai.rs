use macroquad::prelude::{ Vec2, vec2, get_frame_time };
use crate::shmup_construction_kit::ShmupDefinitions;

#[derive(Debug, Copy, Clone)]
pub struct WaypointData {
    pub x: f32,                     // x position relative to spawn
    pub y: f32,                     // y position relative to spawn
    pub handle: Option<(f32, f32)>, // Handle position for Bezier quadratic curve. None for Linear 
}

impl WaypointData {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            handle: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct MovementData {
    pub waypoints: [Option<WaypointData>; Self::MAX_WAYPOINT_COUNT],
}

impl MovementData {
    pub const MAX_WAYPOINT_COUNT: usize = 5;
    
    pub fn new() -> Self {
        Self { waypoints: Default::default() }
    }
}

// Bezier curve evaluation at t 
fn interpolate(waypoint: &Waypoint, t: f32) -> Vec2 {
    let (start, end) = (waypoint.start, waypoint.end);
    
    match waypoint.handle {
        None => start.lerp(end, t),
        Some(h) => {
            let t_sq = t * t;
            let one_minus_t = 1.0 - t;
            let one_minus_t_sq = one_minus_t * one_minus_t;
            
            one_minus_t_sq * start + 2.0 * one_minus_t * t * h + t_sq * end
        },
    }
}

struct Waypoint {    
    start: Vec2, 
    end: Vec2, 
    handle: Option<Vec2>, 
}

pub struct MovementAi {
    waypoints: Vec<Waypoint>,
}

impl MovementAi {
    pub fn new(id: usize, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.movement_data[id];
        let mut prev_pos = spawn;
        let waypoint_iter = data.waypoints.into_iter().filter_map(|w| w.map(|w| {
            let start = prev_pos;
            let end = spawn + vec2(w.x, w.y);
            prev_pos = end;
            
            Waypoint {
                start,
                end,
                handle: w.handle.map(|(x, y)| spawn + vec2(x, y)),
            }
        }));
        
        Self {
            waypoints: waypoint_iter.collect(),
        }
    }
    
    // Steps through each waypoint to generate a list of line vertices in the movement pattern.
    pub fn approximate(&self) -> Vec<(Vec2, Vec2)> {
        let mut points = Vec::new();
        
        for w in self.waypoints.iter() {
            match w.handle {
                None => points.push((w.start, w.end)),
                Some(_) => {
                    let steps = 20;
                    let mut v1 = w.start;                    
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        let v2 = interpolate(w, t);
                        points.push((v1, v2));
                        v1 = v2;
                    }
                }
            }
        }
        
        points
    }    
}