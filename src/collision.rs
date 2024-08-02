use std::iter::Iterator;
use macroquad::prelude::*;

const ERROR_MARGIN: f32 = 1e-4;

pub enum Direction {
	Left,
	Right,
	Up,
	Down,
}

pub struct ResolutionResult {
	pub position: Vec2,			// Point where the collision resolved to 
	pub direction: Direction,	// Direction of resolution from point of collision
	pub index: usize,			// Index of the 'other' that collision resolved from 
}

pub fn resolve<'a>(
    rect: &Rect, 
    dest: Vec2, 
    others: impl Iterator<Item=&'a Rect>
) -> Option<ResolutionResult> {	
    if let Some(CheckResult { position, minkowsky, index }) = check(rect, dest, others) {
		let Vec2 { x, y } = position;
		let dl = minkowsky.left() - x;
		let dr = minkowsky.right() - x;
		let dt = minkowsky.top() - y;
		let db = minkowsky.bottom() - y;
		let smallest = [dr, dt, db].iter().fold(dl, |s, &e| if e.abs() < s.abs() {e} else {s});
		
		let (position, direction) = if smallest == dl {
			(vec2(x + smallest - ERROR_MARGIN, y), Direction::Left)
		} else if smallest == dr {
			(vec2(x + smallest + ERROR_MARGIN, y), Direction::Right)			
		} else if smallest == dt {
			(vec2(x, y + smallest - ERROR_MARGIN), Direction::Up)			
		} else {
			(vec2(x, y + smallest + ERROR_MARGIN), Direction::Down)			
		};
		
		return Some(ResolutionResult { position, direction, index });
	} 
	
	None
}

pub struct CheckResult {
	pub position: Vec2,	// Point where the collision occured
	pub index: usize,	// Index of the 'other' that collision occured in 
	minkowsky: Rect,	// Minkowsky sum of 'rect' and the 'other' that collision occured in
}

pub fn check<'a>(
    rect: &Rect, 
    dest: Vec2, 
    others: impl Iterator<Item=&'a Rect>
) -> Option<CheckResult> {
	let Vec2 { x, y } = dest;
	let broadphase_area = rect.combine_with(Rect::new(x, y, rect.w, rect.h));
	let f = |(_, r): &(usize, &Rect)| broadphase_area.overlaps(r);
	let broadphase: Vec<_> = others.enumerate().filter(f).collect();
	
	if broadphase.is_empty() { return None; }
	
	for position in bresenham(rect.x, rect.y, x, y) {
		for (i, other) in broadphase.iter() {
			let minkowsky = Rect {
				x: other.x - rect.w, 
				y: other.y - rect.h, 
				w: other.w + rect.w, 
				h: other.h + rect.h 
			};
			
			if minkowsky.contains(position) {
				return Some(CheckResult { position, minkowsky, index: *i });
			}
		}
	}
	
	None
}

pub struct CheckMultiResult {
    pub position: Vec2,         // Point of collision 
    pub entity_index: usize,    // Index of entity whose hitbox produce the collision 
    pub rect_index: usize,      // Index of exact hitbox that produced the collision 
}

pub fn check_multi<'a>(
    rect: &Rect,
    dest: Vec2,
    others: impl Iterator<Item=&'a [Rect]>
) -> Option<CheckMultiResult> {
    let Vec2 { x, y } = dest;
	let broadphase_area = rect.combine_with(Rect::new(x, y, rect.w, rect.h));    
    let mut broadphase = Vec::new();
    
    for (entity_i, hitboxes) in others.enumerate() {
        for (rect_i, r) in hitboxes.iter().enumerate() {
            if broadphase_area.overlaps(r) {
                broadphase.push((entity_i, rect_i, r));
            }
        }
    }
    
    if broadphase.is_empty() { return None; }
	
	for position in bresenham(rect.x, rect.y, x, y) {
		for (e_i, r_i, other) in broadphase.iter() {
			let minkowsky = Rect {
				x: other.x - rect.w, 
				y: other.y - rect.h, 
				w: other.w + rect.w, 
				h: other.h + rect.h 
			};
			
			if minkowsky.contains(position) {
                let (entity_index, rect_index) = (*e_i, *r_i);
				return Some(CheckMultiResult { position, entity_index, rect_index });
			}
		}
	}
    
    None
}

// Bresenham's line rasterization algorithm. Returns an iterator of points that make up the
// line segment from (x1, y1) to (x2, y2), inclusive.
fn bresenham(x1: f32, y1: f32, x2: f32, y2: f32) -> impl Iterator<Item=Vec2> {	
	let ((sx, dx), (sy, dy)) = match ((x1 < x2), (y1 < y2)) {
		(true, true) => ((1.0, x2 - x1), (1.0, y2 - y1)),
		(true, false) => ((1.0, x2 - x1), (-1.0, y1 - y2)),
		(false, true) => ((-1.0, x1 - x2), (1.0, y2 - y1)),
		(false, false) => ((-1.0, x1 - x2), (-1.0, y1 - y2)),
	};	
	
	let count = match dx > dy {
		true => (dx / sx).abs() as usize,
		false => (dy / sy).abs() as usize,
	};
	
	let mut err = dx - dy;
	let (mut x, mut y) = (x1, y1);    
	let b = move |_| {
		let e2 = err + err;		
		if e2 > -dy {
			err -= dy;
			x += sx;
		}			
		if e2 < dx {
			err += dx;
			y += sy;
		}
		vec2(x, y)
	};
	
	std::iter::once(vec2(x1, y1)).chain((0..count).map(b))
}