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

pub struct MovementPattern {
    pub points: Vec<Vec2>,  // All points along path starting from spawn 
    curr_i: usize, 
    target: Option<Vec2>,
    current: Vec2,
}

impl MovementPattern {
    const STEP_DISTANCE: f32 = 35.0; // Used to find how many subdivisions per waypoint 
    
    pub fn new(id: usize, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.movement_data[id];
        let mut prev_pos = spawn;
        let waypoint_iter = data.waypoints.into_iter().filter_map(|w| w.map(|w| {
            let start = prev_pos;
            let end = spawn + vec2(w.x, w.y);
            let handle = w.handle.map(|(x, y)| spawn + vec2(x, y));
            prev_pos = end;
            (start, handle, end)
        }));
        
        let mut points = vec![spawn];
        
        for (s, handle, e) in waypoint_iter {
            match handle {
                None => points.push(e),
                Some(h) => {
                    let dist = (s.distance_squared(h) + h.distance_squared(e)).sqrt();
                    let steps = (dist / Self::STEP_DISTANCE) as usize;
                    
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        let t_sq = t * t;
                        let one_sub_t = 1.0 - t;
                        let one_sub_t_sq = one_sub_t * one_sub_t;
                        let p = one_sub_t_sq * s + 2.0 * one_sub_t * t * h + t_sq * e;
                        points.push(p);
                    }
                }
            }
        }
        
        let curr_i = 1;
        let target = points.get(curr_i).map(|p| *p);
        let current = spawn;
        
        Self {
            points,
            curr_i,
            target,
            current,
        }
    }
    
    // Move toward each waypoint in turn given a velocity. Returns the next position to move to 
    // until movement is complete, at which point will return None.
    pub fn update(&mut self, movespeed: f32) -> Option<Vec2> {
        let target = self.target?;
        
        // Move toward target at given movespeed, clamping to prevent overshooting target 
        let dt = get_frame_time();
        let diff = target - self.current;
        let angle = diff.to_angle();
        let dx = angle.cos() * movespeed * dt;
        let dy = angle.sin() * movespeed * dt;
        let delta = vec2(dx, dy).clamp_length_max(diff.length());
        self.current += delta;
        
        // Reached target position, setup next target or None when movement complete 
        if self.current == target {
            self.curr_i += 1;
            self.target = self.points.get(self.curr_i).map(|pos| *pos);
        }
        
        Some(self.current)
    }
}