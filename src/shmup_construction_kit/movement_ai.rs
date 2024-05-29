use macroquad::prelude::{ Vec2, get_frame_time };

#[derive(Debug, Copy, Clone)]
pub enum Easing {
    Linear,
}

#[derive(Debug, Copy, Clone)]
pub struct WaypointData {
    position: Vec2,             // Position relative to enemy's spawn 
    duration: f32,              // Duration in seconds of movement to waypoint 
    easing: (Easing, Easing),   // (x, y) easing functions 
}

#[derive(Debug, Clone)]
pub struct MovementData {
    waypoints: [Option<WaypointData>; Self::MAX_WAYPOINT_COUNT],
}

impl MovementData {
    pub const MAX_WAYPOINT_COUNT: usize = 5;
    
    pub fn new() -> Self {
        Self { waypoints: Default::default() }
    }
}

// Waypoint
struct Waypoint {
    current: f32,               // Current time in transition 
    duration: f32,              // Total time of transition
    start: Vec2,                // (x, y) starting values
    delta: Vec2,                // (x, y) deltas (final - initial values)
    easing: (Easing, Easing),   // (x, y) easing functions 
}

pub struct MovementAi {
    waypoints: Vec<Waypoint>, 
    current: Option<Waypoint>,
}

impl MovementAi {
    pub fn new(data: &MovementData) -> Self {     
        let mut start_position = Vec2::ZERO; // Start at Enemy Spawn (0.0, 0.0)
        
        let waypoints = data.waypoints.into_iter().filter_map(|w| w).map(|w| {
            let current = 0.0;
            let duration = w.duration;
            let start = start_position;
            let delta = w.position - start_position;
            let easing = w.easing;
            
            // Update the starting position for the next waypoint
            start_position = w.position;
            
            Waypoint { current, duration, start, delta, easing }
        });
        
        // Reverse so we can use .pop()
        let waypoints = waypoints.rev().collect();
        
        Self {
            waypoints,
            current: None,
        }
    }
    
    // Updates the MovementAi to move toward each waypoint in turn, returns position.
    // pub fn update(&mut self, enemy_position: Vec2) -> Vec2 {
        // if let Some(Waypoint { current, duration, }) = self.current {
            
        // }
    // }
}