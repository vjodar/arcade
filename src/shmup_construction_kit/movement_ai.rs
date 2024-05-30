use macroquad::prelude::{ Vec2, vec2, get_frame_time };

#[derive(Debug, Copy, Clone)]
pub enum Easing {
    Linear,
    InQuad,
    OutQuad,
    InOutQuad,
    OutInQuad,    
}

impl Easing {    
    pub fn interpolate(&self, time: f32, duration: f32, start: f32, delta: f32) -> f32 {
        use Easing::*;
        match self {
            Linear => start + (time / duration) * delta,
            InQuad => {
                let t = time / duration;
                start + t.powi(2) * delta
            },
            OutQuad => {
                let t = time / duration;
                -delta * t * (t - 2.0) + start 
            },
            InOutQuad => {
                let t = time / duration * 2.0;
                match t < 1.0 {
                    true => delta * 0.5 * t.powi(2) + start,
                    false => -delta * 0.5 * ((t - 1.0) * (t - 3.0) - 1.0) + start,
                }
            },
            OutInQuad => {
                let time = time * 2.0;
                let delta = delta * 0.5;
                match time < duration {
                    true => OutQuad.interpolate(time, duration, start, delta),
                    false => InQuad.interpolate(time - duration, duration, start + delta, delta),
                }
            },
        }
    }
    
    // Just for use in ShmupConstuctionKit's Ui
    pub fn to_array() -> [Self; 5] {
        use Easing::*,
        [
            Linear,
            InQuad,
            OutQuad,
            InOutQuad,
            OutInQuad,
        ]
    }
}

#[derive(Debug, Copy, Clone)]
pub struct WaypointData {
    pub dx: f32,                    // x Delta from previous waypoint or spawn
    pub dy: f32,                    // y Delta from previous waypoint or spawn
    pub duration: f32,              // Duration in seconds of movement to waypoint 
    pub easing: (Easing, Easing),   // (x, y) easing functions 
}

impl WaypointData {
    pub fn new() -> Self {
        Self {
            dx: 50.0,
            dy: 50.0,
            duration: 1.0,
            easing: (Easing::Linear, Easing::Linear),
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
        
        let waypoints: Vec<_> = data.waypoints.into_iter().filter_map(|w| w).map(|w| {
            let time = 0.0;
            let duration = w.duration;
            let start = start_position;
            let delta = vec2(w.dx, w.dy);
            let easing = w.easing;
            
            // Update the starting position for the next waypoint
            start_position += delta;
            
            Waypoint { time, duration, start, delta, easing }
        }).collect();
        
        // Reverse so we can use .pop()
        let mut waypoints: Vec<_> = waypoints.into_iter().rev().collect();
        let current = waypoints.pop();
        
        Self {
            waypoints,
            current,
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
			vec2(
				x_easing.interpolate(time, duration, x_start, x_delta),
                y_easing.interpolate(time, duration, y_start, y_delta),
			)
		)
    }
}