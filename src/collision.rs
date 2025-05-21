use std::iter::Iterator;
use macroquad::prelude::*;

const ERROR_MARGIN: f32 = 1e-5;

pub struct CheckResult {
	pub position: Vec2,	// Point where the collision occured
	pub index: usize,	// Index of the 'other' that collision occured in 
	overlap: Rect,	    // Overlap of the two rectangles
    // minkowsky: Rect,
}

pub struct CheckResultCircle {
    pub position: Vec2,
    pub index: usize,
    minkowsky: Circle,
}

pub struct ResolutionResult {
	pub position: Vec2,			// Point where the collision resolved to 
	pub direction: Vec2,		// Direction of resolution from point of collision
	pub index: usize,			// Index of the 'other' that collision resolved from 
}

pub fn check(
    rect: &Rect, 
    dest: Vec2, 
    others: impl Iterator<Item=Rect>
) -> Option<CheckResult> {
	let Vec2 { x, y } = dest;
	let broadphase_area = rect.combine_with(Rect::new(x, y, rect.w, rect.h));
	let f = |(_, r): &(usize, Rect)| broadphase_area.overlaps(r);
	let broadphase: Vec<_> = others.enumerate().filter(f).collect();
	
	if broadphase.is_empty() { return None }
	
	for position in bresenham(rect.x, rect.y, x, y) {
        let mut largest: Option<(usize, Rect)> = None;
        
		for (i, other) in broadphase.iter() {            
            let projection = Rect::new(position.x, position.y, rect.w, rect.h);
            if let Some(a) = other.intersect(projection) {
                largest = match largest {
                    Some((_, b)) => match a.size().element_sum() > b.size().element_sum() {
                        true => Some((*i, a)),
                        false => largest,
                    },
                    None => Some((*i, a)),
                };
            }
		}
        
        if let Some((i, overlap)) = largest {
            return Some(CheckResult { position, overlap, index: i });
        }
	}
	
	None
}

pub fn resolve(
    rect: &Rect, 
    dest: Vec2, 
    others: impl Iterator<Item=Rect>
) -> Option<ResolutionResult> {	
    check(rect, dest, others).map(|CheckResult { position, overlap, index }| {
        let dir_x = if position.x < overlap.x { -1.0 } else { 1.0 };
        let dir_y = if position.y < overlap.y { -1.0 } else { 1.0 };
        let Vec2 { x, y } = position;
        let [ow, oh] = overlap.size().to_array();
        let (position, direction) = match overlap.w < overlap.h {
            true => (vec2(x + (ow + ERROR_MARGIN) * dir_x, y), vec2(dir_x, 0.0)),
            false => (vec2(x, y + (oh + ERROR_MARGIN) * dir_y), vec2(0.0, dir_y)),
        };
        
        ResolutionResult { position, direction, index }      
    })
}

pub fn check_circle(
    circ: &Circle, 
    dest: Vec2, 
    others: impl Iterator<Item=Circle>
) -> Option<CheckResultCircle> {
    let Vec2 { x, y } = dest;
    let bounds = circle_bounds(*circ);
    let broadphase_area = bounds.combine_with(circle_bounds(Circle::new(x, y, circ.r)));
	let f = |(_, c): &(usize, Circle)| broadphase_area.overlaps(&circle_bounds(*c));
    let broadphase: Vec<_> = others.enumerate().filter(f).collect();
    
    if broadphase.is_empty() { return None }
    
    for position in bresenham(circ.x, circ.y, x, y) {
		for (i, other) in broadphase.iter() {
			let minkowsky = Circle::new(other.x, other.y, other.r + circ.r);
			
			if minkowsky.contains(&position) {
				return Some(CheckResultCircle { position, minkowsky, index: *i });
			}
		}
	}
    
    None
}

pub fn resolve_circle(
    circ: &Circle,
    dest: Vec2,
    others: impl Iterator<Item=Circle>,
) -> Option<ResolutionResult> {
    check_circle(circ, dest, others).map(|CheckResultCircle { position, minkowsky, index }| {
        let direction = (position - minkowsky.point()).normalize();
        let position = minkowsky.point() + direction * (minkowsky.r + ERROR_MARGIN);
        ResolutionResult { position, direction, index }
    })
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

fn circle_bounds(c: Circle) -> Rect {
    Rect::new(c.x, c.y, c.r * 2.0, c.r * 2.0).offset(-vec2(c.r, c.r))
}