use macroquad::prelude::*;
 
// Resolves collision between two rects a and b.
// Returns resolution delta (Vec2) used to resolve collision.
// Returns None when no collision occured
// Usage:
//  self.position.x += self.velocity.x * timestep;
//  self.position.y += self.velocity.y * timestep;
//  
//  let resolution_delta = resolve(&self.collider, &other.collider);
//  self.position.x += resolution_delta.x;
//  self.position.y += resolution_delta.y;
pub fn resolve(a: &Rect, b: &Rect) -> Option<Vec2> {
	if a.overlaps(b) != true {
		return None;
	}
	
	let dl = b.left() - a.right();
	let dr = b.right() - a.left();
	let dt = b.top() - a.bottom();
	let db = b.bottom() - a.top();
	
	let mut smallest = dl;
	for dir in [dr, dt, db] {
		if dir.abs() < smallest.abs() {
			smallest = dir;
		}
	}
	
	Some(Vec2 {
		x: if smallest == dl || smallest == dr { smallest } else { 0. },
		y: if smallest == dt || smallest == db { smallest } else { 0. },
	})
}