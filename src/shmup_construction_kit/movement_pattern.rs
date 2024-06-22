use macroquad::prelude::{ Vec2, vec2, get_frame_time };
use crate::shmup_construction_kit::ShmupDefinitions;

#[derive(Debug, Copy, Clone)]
pub struct WaypointData {
    pub x: f32,                     // x position relative to spawn
    pub y: f32,                     // y position relative to spawn
    pub handle: Option<(f32, f32)>, // Handle position for Bezier quadratic curve. None for Linear
	pub movespeed: f32,				// Movespeed of enemy toward waypoint 	
}

impl WaypointData {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            handle: None,
			movespeed: 60.0,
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
    pub points: Vec<(Vec2, f32)>,  	// All points along path starting from spawn 
    curr_i: usize, 					// Current index into points vec 
    target: Option<(Vec2, f32)>,	// Current target position and movespeed 
    current: Vec2,					// Enemy's current position 
}

// Computes the position of the curve handle given a throughpoint
// Throughpoint is assumed to be at the vertex of curve (t = 0.5)
// Algorithm taken from bezier-rs
fn compute_handle(start: Vec2, throughpoint: Vec2, end: Vec2) -> Vec2 {
    let t = 0.5;
    let t_sq = t * t;
    let one_sub_t = 1.0 - t;
    let one_sub_t_sq = one_sub_t * one_sub_t;
    let c_ratio = one_sub_t_sq / (t_sq + one_sub_t_sq);
    let c = c_ratio * start + (1.0 - c_ratio) * end;
    let ab_bc_ratio = (t_sq + one_sub_t_sq - 1.0).abs() / (t_sq + one_sub_t_sq);
    throughpoint + (throughpoint - c) / ab_bc_ratio 
}

impl MovementPattern {
    const STEP_DISTANCE: f32 = 35.0; // Used to find amount of subdivisions per waypoint 
    
    pub fn new(id: usize, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.movement_data[id];
        let mut prev_pos = spawn;
        let waypoint_iter = data.waypoints.into_iter().filter_map(|w| w.map(|w| {
            let start = prev_pos;
            let end = spawn + vec2(w.x, w.y);
            let handle = w.handle.map(|(x, y)| compute_handle(start, spawn + vec2(x, y), end));
            prev_pos = end;
            (start, handle, end, w.movespeed)
        }));
        
        let mut points = vec![(spawn, 0.0)];
        
        for (s, handle, e, movespeed) in waypoint_iter {
            match handle {
                None => points.push((e, movespeed)),
                Some(h) => {
                    let dist = (s.distance_squared(h) + h.distance_squared(e)).sqrt();
                    let steps = (dist / Self::STEP_DISTANCE) as usize;
                    
                    // Quadratic Bezier curve interpolation taken from bezier-rs
                    for i in 1..=steps {
                        let t = i as f32 / steps as f32;
                        let t_sq = t * t;
                        let one_sub_t = 1.0 - t;
                        let one_sub_t_sq = one_sub_t * one_sub_t;
                        let p = one_sub_t_sq * s + 2.0 * one_sub_t * t * h + t_sq * e;
                        points.push((p, movespeed));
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
    
    // Move toward each waypoint in turn given a velocity. Returns the next position delta
    // to move by until movement is complete, at which point will return None.
    pub fn update(&mut self) -> Option<Vec2> {
        let (target, movespeed) = self.target?;
        
        // Move toward target at given movespeed, clamping to prevent overshooting target 
		let delta = {
			let diff = target - self.current;
			let delta = diff.normalize() * movespeed * get_frame_time();
			let len = delta.length_squared();
			let max = diff.length_squared();
			if len > max { diff } else { delta }
		};
        
        // Reached target position, setup next target or None when movement complete 
        self.current += delta;
        if self.current == target {
            self.curr_i += 1;
            self.target = self.points.get(self.curr_i).map(|pos| *pos);
        }
        
        Some(delta)
    }
    
    // Reset movement pattern
    pub fn reset(&mut self) {
        self.curr_i = 1;
        self.target = self.points.get(self.curr_i).map(|p| *p);
    }
}