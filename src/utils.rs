use macroquad::prelude::*;	
	
pub fn text(text: &str, center_x: f32, center_y: f32, font_size: i32) {
	let offset = get_text_center(text, None, font_size as u16, 1.0, 0.0);
	draw_text(text, center_x - offset.x, center_y - offset.y, font_size as f32, WHITE);
}

/// Resolves collision between two rects a and b.
/// Returns resolution delta (Vec2) used to resolve collision,
/// or None when no collision occured
/// 
/// # Examples
/// ```
/// let mut a = Rect::new(0.0, 0.0, 10.0, 10.0);
/// let b = Rect::new(5.0, 5.0, 10.0, 10.0);
/// 
/// if let Some(resolution_delta) = resolve(&a, &b) {
///		a.x += resolution_delta.x;
///		a.y += resolution_delta.y;
///	}
/// ```
pub fn resolve_rect_collision(a: &Rect, b: &Rect) -> Option<Vec2> {
	if a.overlaps(b) == false { return None; }
	
	let dl = b.left() - a.right();
	let dr = b.right() - a.left();
	let dt = b.top() - a.bottom();
	let db = b.bottom() - a.top();
	
	let smallest = [dr, dt, db].iter().fold(dl, |s, &e| if e.abs() < s.abs() {e} else {s});
	
	Some(Vec2 {
		x: if smallest == dl || smallest == dr { smallest } else { 0. },
		y: if smallest == dt || smallest == db { smallest } else { 0. },
	})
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