use macroquad::prelude::*;	
use crate::TEXTURE_SCALE;

#[derive(Copy, Clone)]
pub enum TextAlign {
	Center,
	TopLeft,
	TopRight,
	// BottomLeft,
	// BottomRight,
}

#[derive(Copy, Clone)]
pub struct TextParams {
	pub x: f32, 
	pub y: f32, 
	pub size: u16,
	pub align: TextAlign,
	pub text_color: Color,
	pub bg_color: Option<Color>,
}

impl Default for TextParams {
	fn default() -> Self {
		Self {
			x: 0.0, 
			y: 0.0, 
			size: 16,
			align: TextAlign::Center,
			text_color: WHITE,
			bg_color: None,
		}
	}
}

pub fn draw_text_aligned(text: &str, x: f32, y: f32, size: u16, align: TextAlign) {
	let TextDimensions { width, height, offset_y } = measure_text(text, None, size, 1.0);
	let (x, y) = match align {
		TextAlign::TopLeft => (x, y + offset_y),
		TextAlign::TopRight => (x - width, y + offset_y),
		// TextAlign::BottomLeft => (x, y + offset_y - height),
		// TextAlign::BottomRight => (x - width, y + offset_y - height),
		TextAlign::Center => (x - width * 0.5, y + offset_y - height * 0.5),
	};	
	draw_text(text, x, y, size.into(), WHITE);
}

pub fn text_ex(text: &str, params: TextParams) {
	let TextParams { x, y, size, align, text_color, bg_color } = params;
	let TextDimensions { width, height, offset_y } = measure_text(text, None, size, 1.0);
	let (x, y) = match align {
		TextAlign::TopLeft => (x, y + offset_y),
		TextAlign::TopRight => (x - width, y + offset_y),
		TextAlign::Center => (x - width * 0.5, y + offset_y - height * 0.5),
	};	
	if let Some(c) = bg_color {
		draw_rectangle(x, y - offset_y, width, height, c);
	}
	draw_text(text, x, y.floor(), size.into(), text_color);
}
	
pub fn text(text: &str, center_x: f32, center_y: f32, font_size: i32) {
	let offset = get_text_center(text, None, font_size as u16, 1.0, 0.0);
	draw_text(text, center_x - offset.x, center_y - offset.y, font_size as f32, WHITE);
}

/// Returns true if passed rng check given a success rate as a percent (0-100)
pub fn rng_check(percent: u8) -> bool {	
	let success_threshold = (percent as f32).clamp(0., 100.);
	return rand::gen_range(0., 100.) <= success_threshold;
}

// Returns 1.0 or -1.0 randomly
pub fn rnd_sign() -> f32 {
	return if rng_check(50) { 1.0 } else { -1.0 };
}

// Draws a texture centered at given position
pub fn texture(texture: &Texture2D, position: Vec2, source: Option<Rect>) {
	let size = texture.size() * TEXTURE_SCALE;
	let Vec2 { x, y } = position - size * vec2(0.5, 0.5);
	let dest_size = Some(size);
	let params = DrawTextureParams { source, dest_size, ..Default::default() };
	draw_texture_ex(texture, x, y, WHITE, params);
}

pub enum TimerResult {
	Running,
	Stopped,
	Elapsed,
}

#[derive(Copy, Clone)]
pub struct Timer {
	is_running: bool,
	current: f32,
	limit: f32,
}

impl Timer {
	pub fn new(time_limit: f32, start_immediately: bool) -> Self {
		return Self {
			is_running: start_immediately,
			current: 0.0,
			limit: time_limit,
		}
	}
	
	// Runs timer if running, resets timer and returns true when timer is elapsed
	pub fn update(&mut self) -> TimerResult {
		if !self.is_running { return TimerResult::Stopped }
		
		self.current += get_frame_time();
		if self.current > self.limit {
			self.current = 0.0;
			return TimerResult::Elapsed;
		}
		
		return TimerResult::Running;
	} 
	
	pub fn start(&mut self) {
		self.is_running = true;
	}
	
	pub fn stop(&mut self) {
		self.is_running = false;
	}
	
	pub fn is_running(&self) -> bool {
		return self.is_running;
	}
	
	pub fn current(&self) -> f32 {
		return self.current;
	}
	
	pub fn elapse(&mut self) {
		self.current = self.limit;
	}
	
	pub fn reset(&mut self) {
		self.current = 0.0;
	}
}