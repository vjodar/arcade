use macroquad::prelude::*;

/// Returns true if passed rng check given a success rate as a percent (0-100)
pub fn rng_check(percent: u8) -> bool {	
	let success_threshold = (percent as f32).clamp(0., 100.);
	return rand::gen_range(0., 100.) <= success_threshold;
}

// Returns 1.0 or -1.0 randomly
pub fn rnd_sign() -> f32 {
	return if rng_check(50) { 1.0 } else { -1.0 };
}

#[derive(Debug)]
pub enum TimerResult {
	Running,
	Stopped,
	Elapsed,
}

#[derive(Copy, Clone, Debug)]
pub struct Timer {
	current: f32,
	limit: f32,
	is_running: bool,
}

impl Timer {
	pub fn new(time_limit: f32, start_immediately: bool) -> Self {        
		Self {
			current: 0.0,
			limit: time_limit,
			is_running: start_immediately,
		}
	}
	
	// Runs timer if running, resets timer and returns true when timer is elapsed
	pub fn update(&mut self) -> TimerResult {
		if !self.is_running { return TimerResult::Stopped }
		
		self.current += get_frame_time();
		match self.current > self.limit {
			true => {
                self.current = 0.0;
                TimerResult::Elapsed
            },
            false => TimerResult::Running,
		}
	} 
	
	pub fn start(&mut self) {
		self.is_running = true;
	}
	
	pub fn stop(&mut self) {
		self.is_running = false;
	}
	
	pub fn is_running(&self) -> bool {
		self.is_running
	}
	
	pub fn elapse(&mut self) {
		self.current = self.limit;
	}
	
	pub fn reset(&mut self) {
		self.current = 0.0;
	}
	
	pub fn restart(&mut self) {
		self.reset();
		self.start();
	}
    
    // pub fn ratio(&self) -> f32 {
        // match self.limit {
            // 0.0 => 0.0,
            // limit => self.current / limit,
        // }
    // }
}