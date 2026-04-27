use macroquad::prelude::*;

const ERROR_MARGIN_RECT: f32 = 1e-1;
const ERROR_MARGIN_CIRCLE: f32 = 1e-5;

pub const MAX_SUBSTEP_COUNT: usize = 3;

pub struct CheckResult {
	pub position: Vec2,	        // Point where the collision occured
	pub index: usize,	        // Index of the 'other' that collision occured in
}

pub struct CheckResultCircle {
    pub position: Vec2,
    pub index: usize,
    minkowsky: Circle,
}

pub struct ResolutionResult {
    pub position: Vec2,
    pub index: usize,
}

pub fn check(
    rect: Rect, 
    dest: Vec2, 
    others: impl Iterator<Item=Rect>
) -> Option<CheckResult> {
    let vel = dest - rect.point();
    
    match vel == Vec2::ZERO {
        true => None,
        false => check_collision(rect.point(), dest, rect.size(), others) 
            .map(|(index, t, _)| CheckResult { 
                position: rect.point() + vel * t, 
                index, 
            })
    }
}

fn check_collision(
    p1: Vec2, 
    p2: Vec2, 
    size: Vec2, 
    other_rects: impl Iterator<Item=Rect>,
) -> Option<(usize, f32, bool)> {
    let vel = p2 - p1;
    let [aw, ah] = size.to_array();
    let broadphase = Rect::new(p1.x, p1.y, aw, ah).combine_with(Rect::new(p2.x, p2.y, aw, ah));
    
    other_rects
        .enumerate()
        .filter(|(_, r)| broadphase.overlaps(r))
        .filter_map(|(i, other)| {
            let Vec2 { x: ax, y: ay } = p1;
            let Rect { x: bx, y: by, w: bw, h: bh } = other;
            
            let (entry_time_x, exit_time_x) = match vel.x != 0.0 {
                true => {
                    let tx_entry = (bx - (ax + aw)) / vel.x;
                    let tx_exit = (bx + bw - ax) / vel.x;
                    (f32::min(tx_entry, tx_exit), f32::max(tx_entry, tx_exit))
                },
                false => (f32::NEG_INFINITY, f32::INFINITY),
            };

            let (entry_time_y, exit_time_y) = match vel.y != 0.0 {
                true => {
                    let ty_entry = (by - (ay + ah)) / vel.y;
                    let ty_exit = (by + bh - ay) / vel.y;
                    (f32::min(ty_entry, ty_exit), f32::max(ty_entry, ty_exit))                 
                },
                false => (f32::NEG_INFINITY, f32::INFINITY),
            };

            let exit_time = f32::min(exit_time_x, exit_time_y);
            let entry_time = f32::max(entry_time_x, entry_time_y);
            let horizontal_entry = entry_time == entry_time_x;

            match entry_time < exit_time && entry_time > -ERROR_MARGIN_RECT && entry_time <= 1.0 {
                true => Some((i, entry_time, horizontal_entry)),
                false => None,
            }
        })
        .reduce(|acc, e| match e.1 < acc.1 {
            true => e,
            false => acc,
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
        let position = minkowsky.point() + direction * (minkowsky.r + ERROR_MARGIN_CIRCLE);
        ResolutionResult { position, index }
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