use macroquad::prelude::*;	
	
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