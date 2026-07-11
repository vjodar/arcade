use macroquad::{math::{Rect, Vec2}, prelude::{ get_frame_time, rand::gen_range }};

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

/// Returns a Rect of given size centered at given position.
pub const fn rect_at(center_pos: Vec2, size: Vec2) -> Rect {
	rect(size).offset(center_pos)
}

/// Return a Rect of given size whose center point is Vec2::ZERO
pub const fn rect(size: Vec2) -> Rect {
	let [w, h] = size.to_array();
	Rect::new(w * -0.5, h * -0.5, w, h)
}

/// Returns a Rectangle that covers given rect with given margin.
pub const fn rect_outline(rect: Rect, margin: f32) -> Rect {
	let Rect { x, y, w, h } = rect;
	let m2 = margin * 2.0;
	Rect::new(x - margin, y - margin, w + m2, h + m2)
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

	pub const fn default() -> Self {
		Self {
			current: 0.0,
			limit: 0.0,
			is_running: false,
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

pub enum BlinkTimerResult {
	ToggleOn,
	ToggleOff,
	Complete,
	Running,
}

pub struct BlinkTimer {
	toggle_timer: Timer,
	blink_count: u8,
	is_on: bool,
	is_complete: bool,
}

impl BlinkTimer {
	pub const fn new(toggle_timer: Timer, blink_count: u8) -> Self {
		assert!(blink_count > 0);

		Self {
			toggle_timer,
			blink_count,
			is_on: true,
			is_complete: false,
		}
	}

	pub const fn default() -> Self {
		Self {
			toggle_timer: Timer::default(),
			blink_count: 0,
			is_on: true,
			is_complete: true,
		}
	}

	pub fn update(&mut self) -> BlinkTimerResult {
		if self.is_complete { return BlinkTimerResult::Complete }

		match self.toggle_timer.update() {
			TimerResult::Elapsed => {
				self.is_on = !self.is_on;

				match self.is_on {
					true => {
						self.blink_count -= 1;
						if self.blink_count == 0 {
							self.is_complete = true;
						}
						
						BlinkTimerResult::ToggleOn
					}
					false => BlinkTimerResult::ToggleOff,
				}
			},
			_ => BlinkTimerResult::Running,
		}
	}

	pub fn is_complete(&self) -> bool {
		self.is_complete
	}
}