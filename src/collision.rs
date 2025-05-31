use std::iter::Iterator;
use macroquad::prelude::*;

const ERROR_MARGIN: f32 = 1e-5;

pub struct CheckResult {
	pub position: Vec2,	        // Point where the collision occured
	pub index: usize,	        // Index of the 'other' that collision occured in
    pub horizontal_entry: bool, // true when collision axis was x, false if y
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
    rect: &Rect, 
    dest: Vec2, 
    others: impl Iterator<Item=Rect>
) -> Option<CheckResult> {
    if rect.point() == dest { return None } // No movement
    
    let vel = dest - rect.point();    
	let broadphase_area = rect.combine_with(Rect::new(dest.x, dest.y, rect.w, rect.h));
    
    others
        .enumerate()
        .filter(|(_, r)| broadphase_area.overlaps(r))
        .filter_map(|(i, other)| {
            let Rect { x: ax, y: ay, w: aw, h: ah } = rect;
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

            match entry_time < exit_time && entry_time >= 0.0 && entry_time <= 1.0 {
                true => Some((i, entry_time, horizontal_entry)),
                false => None,
            }
        })
        .reduce(|acc, e| match e.1 < acc.1 {
            true => e,
            false => acc,
        })
        .map(|(index, t, horizontal_entry)| CheckResult { 
            position: rect.point() + vel * t, 
            index, 
            horizontal_entry,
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

pub const MAX_SUBSTEP_COUNT: usize = 3;

pub struct ResolveResult<'a, T> {
    // Resolved distance from starting position
    pos_delta: Vec2,
    // Signum of the velocity after resolution
    vel_signum: Vec2,
    // Reference to any items collided with
    collisions: [Option<&'a T>; MAX_SUBSTEP_COUNT],
}

impl<'a, T> ResolveResult<'a, T> {
    pub fn apply(&self, pos: Vec2, vel: Vec2) -> (Vec2, Vec2) {
        (pos + self.pos_delta, vel * self.vel_signum)
    }
    
    pub fn collisions(&'a self) -> impl Iterator<Item=&'a T> {
        self.collisions.iter().filter_map(|&r| r)
    }
}

// Attempts to move rect to given destination. If collision occured, bounce rect off of collided
// object and continue moving. Repeat this process until all movement time is expired or 
// MAX_SUBSTEP_COUNT is exceeded, at which point just stop at the final collision and discard
// remaining movement time. Return a ResolveResult which has the final resolved position, 
// velocity signum, and references to any collided with objects.
// params:
//      rect   - the Rect being moved
//      dest   - destination position Rect will attempt to be moved to 
//      others - tuple of slice of objects and a function which will create an iterator
//               over their correponding rects.
pub fn resolve<'a, T, F, I>(rect: Rect, dest: Vec2, others: (&'a [T], F)) -> ResolveResult<'a, T>
where 
    F: Fn(&'a [T]) -> I,
    I: Iterator<Item=Rect>,
{ 
    let (other_items, other_rects_fn) = others;
    let [aw, ah] = rect.size().to_array();
    let start_pos = rect.point();
    let mut p1 = start_pos;
    let mut p2 = dest;
    let mut vel_signum = Vec2::ONE;
    let mut collisions = [None; MAX_SUBSTEP_COUNT];
    
    for current_substep in 0..MAX_SUBSTEP_COUNT {
        if p1 == p2 { break }
        
        let vel = p2 - p1;        
        let broadphase_area = rect.combine_with(Rect::new(p2.x, p2.y, rect.w, rect.h));        
        
        let collision = other_rects_fn(&other_items)
            .enumerate()
            .filter(|(_, r)| broadphase_area.overlaps(r))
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

                match entry_time < exit_time && entry_time >= 0.0 && entry_time <= 1.0 {
                    true => Some((i, entry_time, horizontal_entry)),
                    false => None,
                }
            })
            .reduce(|acc, e| match e.1 < acc.1 {
                true => e,
                false => acc,
            });
            
        match collision {
            Some((index, time, horizontal_entry)) => {                
                let remaining_time = 1.0 - time;
                let bounce_vel_signum = match horizontal_entry {
                    true => vec2(-1.0, 1.0),
                    false => vec2(1.0, -1.0),
                };
                let bounce_vel = vel * bounce_vel_signum;
                
                collisions[current_substep] = other_items.get(index);
                p1 += vel * time;
                p2 = p1 + bounce_vel * remaining_time;
                vel_signum *= bounce_vel_signum;
            },
            None => {
                p1 = p2;
            },
        }
    }
    
    ResolveResult {
        pos_delta: p1 - start_pos,
        collisions,
        vel_signum,
    }
}

pub fn _test() {
    let a = Rect::new(100.0, 100.0, 10.0, 10.0);
    let others = [
        Rect::new(30.0, 30.0, 1.0, 140.0),
        Rect::new(30.0, 30.0, 140.0, 1.0),
        Rect::new(140.0, 30.0, 1.0, 140.0),
        Rect::new(30.0, 140.0, 140.0, 1.0),
    ];    
    
    others.into_iter().for_each(|r| draw_rectangle(r.x, r.y, r.w, r.h, WHITE, None));
    draw_rectangle_lines(a.x, a.y, a.w, a.h, 1.0, WHITE, None);
    let dest = crate::get_virtual_mouse();
    let vel = 10.0 * (dest - a.point()).normalize();
    let res = resolve(a, dest, (&others, |e| e.iter().map(|r| *r)));
    let (p, v) = res.apply(a.point(), vel);
    res.collisions().for_each(|&Rect { x, y, w, h }| draw_rectangle(x, y, w, h, GREEN, None));
    
    let [cx2, cy2] = (p + v).to_array();
    let a = Rect::new(p.x, p.y, a.w, a.h);
    draw_rectangle(p.x, p.y, a.w, a.h, WHITE, None);
    draw_line(p.x, p.y, cx2, cy2, 1.0, YELLOW, None);
}