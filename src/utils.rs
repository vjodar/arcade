use macroquad::prelude::{ rand::gen_range, get_frame_time };

/// Returns true if passed rng check given a success rate as a percent [0.0, 1.0]
pub fn rng_check(percent: f32) -> bool {
	gen_range(0.0, 1.0) <= percent.clamp(0.0, 1.0)
}

#[allow(unused)]
pub fn rnd_element<T, const S: usize>(list: [T; S]) -> Option<T> {
    let len = list.len();
    list.into_iter().nth(gen_range(0, len))
}

pub fn shuffle<T>(list: &mut [T]) {
    let len = list.len();
    (0..len).for_each(|i| list.swap(i, gen_range(0, len)))
}

// Returns 1.0 or -1.0 randomly
pub fn rnd_sign() -> f32 {
    match rng_check(0.5) {
        true => 1.0,
        false => -1.0,
    }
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
	pub const fn new(time_limit: f32, start_immediately: bool) -> Self {        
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

	pub fn elapsed(&mut self) -> bool {
		match self.update() {
			TimerResult::Elapsed => true,
			_ => false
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
    
    pub fn ratio(&self) -> f32 {
        match self.limit {
            0.0 => 0.0,
            limit => self.current / limit,
        }
    }
}

pub struct TimerBuilder {
	time_limit: f32,	// Time limit
	elapse: bool,		// Timer will start off elapsed
	stopped: bool,		// Timer will be turned off
}

impl TimerBuilder {
	pub const fn new(time_limit: f32) -> Self {
		Self { 
			time_limit,
			elapse: false,
			stopped: false,
		}
	}

	pub const fn elapse(self) -> Self {
		Self { elapse: true, ..self }
	}

	pub const fn stopped(self) -> Self {
		Self { stopped: true, ..self }
	}

	pub const fn build(&self) -> Timer {
		let limit = self.time_limit;
		let current = match self.elapse {
			true => limit,
			false => 0.0,
		};
		let is_running = !self.stopped;

		Timer { limit, current, is_running }
	}
}