use macroquad::prelude::{ Vec2, vec2, get_frame_time };

#[derive(Debug, Copy, Clone)]
pub enum Easing {
    Linear,
    
    InQuad,
    OutQuad,
    InOutQuad,
    OutInQuad,
    
    InQuint,
    OutQuint,
    InOutQuint,
    OutInQuint,
    
    InCirc,
    OutCirc,
    InOutCirc,
    OutInCirc,
    
    InBack,
    OutBack,
    InOutBack,
    OutInBack,
}

// For ShmupConstructionKit
pub fn get_easings() -> [Easing; 17] {
    use Easing::*;
    [
        Linear,
        InQuad,
        OutQuad,
        InOutQuad,
        OutInQuad,
        InQuint,
        OutQuint,
        InOutQuint,
        OutInQuint,
        InCirc,
        OutCirc,
        InOutCirc,
        OutInCirc,
        InBack,
        OutBack,
        InOutBack,
        OutInBack,
    ]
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
                start + match t < 1.0 {
                    true => delta * 0.5 * t.powi(2),
                    false => -delta * 0.5 * ((t - 1.0) * (t - 3.0) - 1.0),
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
            InQuint => {
                let t = time / duration;
                delta * t.powi(5) + start   
            },
            OutQuint => {
                let t = time / duration - 1.0;
                delta * (t.powi(5) + 1.0) + start
            },
            InOutQuint => {
                let t = time / duration * 2.0;
                let delta = delta * 0.5;
                start + match t < 1.0 {
                    true => delta * t.powi(5),
                    false => delta * ((t - 2.0).powi(5) + 2.0),
                }
            },
            OutInQuint => {
                let t = time * 2.0;
                let delta = delta * 0.5;
                match t < duration {
                    true => OutQuint.interpolate(t, duration, start, delta),
                    false => InQuint.interpolate(t - duration, duration, start + delta, delta),
                }
            },
            InCirc => {
                let t = time / duration;
                start - delta * ((1.0 - t.powi(2)).sqrt() - 1.0)
            },
            OutCirc => {
                let t = time / duration - 1.0;
                start + delta * (1.0 - t.powi(2)).sqrt()
            },
            InOutCirc => {
                let t = time / duration * 2.0;
                let delta = delta * 0.5;
                start + match t < 1.0 {
                    true => -delta * ((1.0 - t * t).sqrt() - 1.0),
                    false => delta * ((1.0 - (t - 2.0) * (t - 2.0)).sqrt() + 1.0),
                }
            },
            OutInCirc => {
                let t = time * 2.0;
                let delta = delta * 0.5;
                match t < duration {
                    true => OutCirc.interpolate(t, duration, start, delta),
                    false => InCirc.interpolate(t - duration, duration, start + delta, delta),
                }
            },
            InBack => {
                let s = 1.70158;
                let t = time / duration;
                start + delta * t * t * ((s + 1.0) * t - s)
            },
            OutBack => {
                let s = 1.70158;
                let t = time / duration - 1.0;
                start + delta * (t * t * ((s + 1.0) * t + s) + 1.0)
            },
            InOutBack => {
                let s = 1.70158 * 1.525;
                let t = time / duration * 2.0;
                let t2 = t - 2.0;
                let delta = delta * 0.5;
                start + match t < 1.0 {
                    true => delta * (t * t * ((s + 1.0) * t - s)),
                    false => delta * (t2 * t2 * ((s + 1.0) * t2 + s) + 2.0),
                }
            },
            OutInBack => {
                let t = time * 2.0;
                let delta = delta * 0.5;
                match t < duration {
                    true => InBack.interpolate(t, duration, start, delta),
                    false => OutBack.interpolate(t - duration, duration, start + delta, delta),
                }
            },
        }
    }
}

#[derive(Debug, Copy, Clone)]
pub struct WaypointData {
    pub x: f32,                     // x position relative to spawn
    pub y: f32,                     // y position relative to spawn
    pub duration: f32,              // Duration in seconds of movement to waypoint 
    pub easing: (Easing, Easing),   // (x, y) easing functions 
}

impl WaypointData {
    pub fn new() -> Self {
        Self {
            x: 50.0,
            y: 50.0,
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
        let mut prev_position = spawn_position;
        let waypoints: Vec<_> = data.waypoints.into_iter().filter_map(|w| w.map(|w| {
            let time = 0.0;
            let duration = w.duration;
            let easing = w.easing;
            let start = prev_position;
            let end = spawn_position + vec2(w.x, w.y);
            let delta = end - start;
            prev_position = end;
            
            Waypoint { time, duration, start, delta, easing }
        })).collect();
        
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