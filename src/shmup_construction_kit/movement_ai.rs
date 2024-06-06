use macroquad::prelude::{ Vec2, vec2, get_frame_time };
use crate::shmup_construction_kit::ShmupDefinitions;

// For use in ShmupConstructionKit
pub fn cycle_easing(easing: &'static str, reverse: bool) -> &'static str {
    let easings = [
        "Linear",
        "InQuad",
        "OutQuad",
        "InOutQuad",
        "OutInQuad",
        "InQuint",
        "OutQuint",
        "InOutQuint",
        "OutInQuint",
        "InCirc",
        "OutCirc",
        "InOutCirc",
        "OutInCirc",
        "InBack",
        "OutBack",
        "InOutBack",
        "OutInBack",
    ];
    
    match reverse {
        true => {
            let mut cycle = easings.iter().rev().cycle();
            cycle.find(|&e| e == &easing);
            cycle.next().unwrap()
        },
        false => {
            let mut cycle = easings.iter().cycle();
            cycle.find(|&e| e == &easing);
            cycle.next().unwrap()
        },
    }
}

fn interpolate(easing: &'static str, time: f32, duration: f32, start: f32, delta: f32) -> f32 {
    match easing {
        "InQuad" => {
            let t = time / duration;
            start + t.powi(2) * delta
        },
        "OutQuad" => {
            let t = time / duration;
            -delta * t * (t - 2.0) + start 
        },
        "InOutQuad" => {
            let t = time / duration * 2.0;
            start + match t < 1.0 {
                true => delta * 0.5 * t.powi(2),
                false => -delta * 0.5 * ((t - 1.0) * (t - 3.0) - 1.0),
            }
        },
        "OutInQuad" => out_in_easing("OutQuad", "InQuad", time, duration, start, delta),
        "InQuint" => {
            let t = time / duration;
            delta * t.powi(5) + start   
        },
        "OutQuint" => {
            let t = time / duration - 1.0;
            delta * (t.powi(5) + 1.0) + start
        },
        "InOutQuint" => {
            let t = time / duration * 2.0;
            let delta = delta * 0.5;
            start + match t < 1.0 {
                true => delta * t.powi(5),
                false => delta * ((t - 2.0).powi(5) + 2.0),
            }
        },
        "OutInQuint" => out_in_easing("OutQuint", "InQuint", time, duration, start, delta),
        "InCirc" => {
            let t = time / duration;
            start - delta * ((1.0 - t.powi(2)).sqrt() - 1.0)
        },
        "OutCirc" => {
            let t = time / duration - 1.0;
            start + delta * (1.0 - t.powi(2)).sqrt()
        },
        "InOutCirc" => {
            let t = time / duration * 2.0;
            let delta = delta * 0.5;
            start + match t < 1.0 {
                true => -delta * ((1.0 - t * t).sqrt() - 1.0),
                false => delta * ((1.0 - (t - 2.0) * (t - 2.0)).sqrt() + 1.0),
            }
        },
        "OutInCirc" => out_in_easing("OutCirc", "InCirc", time, duration, start, delta),
        "InBack" => {
            let s = 1.70158;
            let t = time / duration;
            start + delta * t * t * ((s + 1.0) * t - s)
        },
        "OutBack" => {
            let s = 1.70158;
            let t = time / duration - 1.0;
            start + delta * (t * t * ((s + 1.0) * t + s) + 1.0)
        },
        "InOutBack" => {
            let s = 1.70158 * 1.525;
            let t = time / duration * 2.0;
            let t2 = t - 2.0;
            let delta = delta * 0.5;
            start + match t < 1.0 {
                true => delta * (t * t * ((s + 1.0) * t - s)),
                false => delta * (t2 * t2 * ((s + 1.0) * t2 + s) + 2.0),
            }
        },
        "OutInBack" => out_in_easing("OutBack", "InBack", time, duration, start, delta),
        _ => start + (time / duration) * delta, // Linear
    }
}

fn out_in_easing(
    in_easing: &'static str, out_easing: &'static str, 
    time: f32, duration: f32, start: f32, delta: f32
) -> f32 {
    let t = time * 2.0;
    let delta = delta * 0.5;
    match t < duration {
        true => interpolate(out_easing, t, duration, start, delta),
        false => interpolate(in_easing, t - duration, duration, start + delta, delta),
    }
}

#[derive(Debug, Copy, Clone)]
pub struct WaypointData {
    pub x: f32, // x position relative to spawn
    pub y: f32, // y position relative to spawn
    pub duration: f32, // Duration in seconds of movement to waypoint 
    pub easing: (&'static str, &'static str), // (x, y) easing functions 
}

impl WaypointData {
    pub fn new() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            duration: 1.0,
            easing: ("Linear", "Linear"),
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
    time: f32,      // Current time in transition 
    duration: f32,  // Total time of transition
    start: Vec2,    // (x, y) starting values
    delta: Vec2,    // (x, y) deltas (final - initial values)
    easing: (&'static str, &'static str),   // (x, y) easing functions 
}

pub struct MovementAi {
    waypoints: Vec<Waypoint>, 
    current: Option<Waypoint>,
}

impl MovementAi {
    pub fn new(id: usize, spawn_position: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.movement_data[id];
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
				interpolate(x_easing, time, duration, x_start, x_delta),
                interpolate(y_easing, time, duration, y_start, y_delta),
			)
		)
    }
}