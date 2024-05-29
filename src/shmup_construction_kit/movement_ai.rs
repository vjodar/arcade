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
    pub waypoints: [Option<WaypointData>; Self::MAX_WAYPOINT_COUNT],
}

impl MovementData {
    pub const MAX_WAYPOINT_COUNT: usize = 5;
    
    pub fn new() -> Self {
        Self { waypoints: Default::default() }
    }
}

// Waypoint
struct Waypoint {
    time: f32,               	// Current time in transition 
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
    pub fn new(data: &MovementData, spawn_position: Vec2) -> Self {     
        let mut start_position = spawn_position;
        
        let waypoints = data.waypoints.into_iter().filter_map(|w| w).map(|w| {
            let time = 0.0;
            let duration = w.duration;
            let start = start_position;
            let delta = w.position - start_position;
            let easing = w.easing;
            
            // Update the starting position for the next waypoint
            start_position = w.position;
            
            Waypoint { time, duration, start, delta, easing }
        });
        
        // Reverse so we can use .pop()
        let waypoints = waypoints.rev().collect();
        
        Self {
            waypoints,
            current: None,
        }
    }
    
    // Updates the MovementAi to move toward each waypoint in turn, returns position.
    pub fn update(&mut self) -> Option<Vec2> {		
        let waypoint = self.current.as_mut()?; // Will propagate None when movement complete
		
		let mut time = waypoint.time;
		let duration = waypoint.duration;
		let Vec2 { x: x_start, y: y_start } = waypoint.start;
		let Vec2 { x: x_delta, y: y_delta } = waypoint.delta;
		let (x_easing, y_easing) = waypoint.easing;
		
		// Transition complete. Set time to duration to end up exactly at waypoint, 
		// set current to next waypoint in stack,
		waypoint.time += get_frame_time();
		if waypoint.time > waypoint.duration {
			time = duration; 
			self.current = self.waypoints.pop();
		}
		
		Some(
			Vec2 {
				x: interpolate(time, duration, x_start, x_delta, x_easing),
				y: interpolate(time, duration, y_start, y_delta, y_easing),
			}
		)
    }
}

fn interpolate(time: f32, duration: f32, start: f32, delta: f32, easing: Easing) -> f32 {
	match easing {
		Easing::Linear => start + time / duration * delta,
	}
}