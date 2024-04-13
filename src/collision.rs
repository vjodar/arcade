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

/// Given check() detects a collision between 'rect' and any of the other rects in 'others' while
/// moving toward given destination point, this function will provide a ResolutionResult which 
/// has the final resolved position of rect, the direction of resolution (good for bouncing away),
/// and an index to the game object whose colliding rect caused a collision.
///
/// # Examples
/// ```
/// let (w, h) = (2., 2.);
/// let mut player = Entity { collider: Rect::new(0., 0., w, h) };
/// let mut entities = vec![ 
///		Entity { collider: Rect::new(4., 4., w, h) },
///		Entity { collider: Rect::new(6., 4., w, h) },
///		Entity { collider: Rect::new(4., 6., w, h) },
/// ]
/// let dest = (8., 8.);
/// let others: Vec<&Rect> = entities.iter().map(|e| &e.collider).collect();
/// if let Some(result) = resolve(dest, &player.collider, &others) {
///		player.collider.move_to(result.position); // Move to resolved position 
///		match result.direction {
///			Direction::Left => println!("Collision was resolved toward the left");
///			Direction::Right => println!("Collision was resolved toward the right");
///			Direction::Up => println!("Collision was resolved upward");
///			Direction::Down => println!("Collision was resolved downward");
///		}
///		let collided_entity = entities.get_mut(result.index).unwrap();
///		collided_entity.take_damage(); // Example method that mutates collided rect's parent
///	
/// } else { // No collision, can be moved directly to dest
///		player.collider.move_to(dest.into());
/// }
/// ```
pub fn resolve(rect: &Rect, dest: Vec2, others: &[&Rect]) -> Option<ResolutionResult> {	
	if let Some(result) = check(rect, dest, others) {
		let CheckResult { position, minkowsky, index } = result;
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
	
	return None;
}

pub struct CheckResult {
	pub position: Vec2,	// Point where the collision occured
	pub index: usize,	// Index of the 'other' that collision occured in 
	minkowsky: Rect,	// Minkowsky sum of 'rect' and the 'other' that collision occured in
}

/// Projects a 'rect' toward a destination point. Checks if it collides with any other rect in 
/// a given 'others' Vec. Uses minkowsky sums and ray casting to handle tunneling.
/// Will stop and return immediately after colliding with a single other rect.
///
/// The CheckResult return value is mainly for use with resolve(). When using this function simply
/// to check if a collision occured, CheckResult.index can be used to get the game object whose
/// collider rect produced the collision.
/// # Examples
/// ```
/// let (w, h) = (2., 2.);
/// let mut player = Entity { collider: Rect::new(0., 0., w, h) };
/// let mut entities = vec![ 
///		Entity { collider: Rect::new(4., 4., w, h) },
///		Entity { collider: Rect::new(6., 4., w, h) },
///		Entity { collider: Rect::new(4., 6., w, h) },
/// ]
/// let dest = (8., 8.);
/// let others: Vec<&Rect> = entities.iter().map(|e| &e.collider).collect();
/// if let Some(result) = check(dest, &player.collider, &others) {
///		println!("Collision occured at: ({}, {})", result.position.x, result.position.y);
///		let collided_entity = entities.get_mut(result.index).unwrap();
///		collided_entity.take_damage(); // Example mutating method 
/// } 
/// ```
pub fn check(rect: &Rect, dest: Vec2, others: &[&Rect]) -> Option<CheckResult> {
	let Vec2 { x, y } = dest;
	let broadphase_area = rect.combine_with(Rect::new(x, y, rect.w, rect.h));
	let broadphase: Vec<(usize, &&Rect)> = {
		others.iter()
		.enumerate()
		.filter(|(_, o)| broadphase_area.overlaps(o))
		.collect()
	};
	
	if broadphase.is_empty() { return None; }
	
	for point in bresenham(rect.x, rect.y, x, y).iter() {
		for (i, other) in broadphase.iter() {
			let minkowsky = Rect {
				x: other.x - rect.w, 
				y: other.y - rect.h, 
				w: other.w + rect.w, 
				h: other.h + rect.h 
			};
			
			if minkowsky.contains(*point) {
				let position = vec2(point.x, point.y);
				return Some(CheckResult { position, minkowsky, index: *i });
			}
		}
	}
	
	return None;
}

// Bresenham's line rasterization algorithm. Returns a Vec of points that make up the line
// segment from (x1, y1) to (x2, y2), inclusive.
fn bresenham(x1: f32, y1: f32, x2: f32, y2: f32) -> Vec<Vec2> {	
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
	let b = |_| {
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
	
	return (0..count).map(b).collect();
}