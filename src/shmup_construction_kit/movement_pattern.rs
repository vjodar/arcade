use macroquad::prelude::{ Vec2, get_frame_time };

pub struct MovementPattern {
    pub points: Vec<Vec2>,  // All points along path
    curr_i: usize,          // Current index into points vec 
    target: Option<Vec2>,	// Current target position 
    movespeed: f32,         // Movespeed 
}

impl MovementPattern {
    const STEP_DISTANCE: f32 = 35.0; // Used to find amount of subdivisions per waypoint
    
    pub fn new(start: Vec2, end: Vec2, handle: Option<Vec2>, movespeed: f32) -> Self {
        let points = match handle {
            None => vec![end],
            Some(h) => {
                let dist = (start.distance_squared(h) + h.distance_squared(end)).sqrt();
                let steps = (dist / Self::STEP_DISTANCE) as usize;
				let h = compute_handle(start, h, end);
                
                // Quadratic Bezier curve interpolation taken from bezier-rs
                (1..steps).map(|i| {
                    let t = i as f32 / steps as f32;
                    let t_sq = t * t;
                    let one_sub_t = 1.0 - t;
                    let one_sub_t_sq = one_sub_t * one_sub_t;
                    one_sub_t_sq * start + 2.0 * one_sub_t * t * h + t_sq * end
                }).chain([end].into_iter()).collect()
            }
        };        
        let curr_i = 0;
        let target = points.get(curr_i).map(|p| *p);
        
        Self {
            points,
            curr_i,
            target,
            movespeed,
        }
    }
    
    // Move toward each point given a current position. Returns the next position along path
    // until movement is complete, at which point will return None.
    pub fn update(&mut self, current_position: Vec2) -> Option<Vec2> {
        let target = self.target?;
        
        // Move toward target at given movespeed, clamping to prevent overshooting target 
		let next_pos = {
			let dist = target - current_position;
			let delta = dist.normalize() * self.movespeed * get_frame_time();
			let len = delta.length_squared();
			let max = dist.length_squared();
			if len > max { target } else { current_position + delta }
		};
        
        // Reached target position, setup next target or None when movement complete 
        if next_pos == target {
            self.curr_i += 1;
            self.target = self.points.get(self.curr_i).map(|pos| *pos);
        }
        
        Some(next_pos)
    }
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