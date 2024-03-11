use std::collections::HashMap;
type Point = (i32, i32);

#[derive (Default)]
pub struct Rasterizer {
	perimeter_cache: HashMap<(i32, i32), Perimeter>,
}

impl Rasterizer {	
	// Register a new Perimeter if it's not already in the cache, return it.
	pub fn perimeter(&mut self, w: i32, h: i32) -> &Perimeter {
		return self.perimeter_cache.entry((w, h)).or_insert(Perimeter::new(w, h));
	}
	
	// Bresenham's line rasterization algorithm. Returns a vec of all point within a line.
	pub fn line(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> Vec<Point> {
		let (sx, dx) = if x1 < x2 { 
			(1, x2 - x1) 
		} else { 
			(-1, x1 - x2) 
		};
		
		let (sy, dy) = if y1 < y2 { 
			(1, y2 - y1) 
		} else { 
			(-1, y1 - y2) 
		};
		
		let mut err = dx - dy;
		let (mut x, mut y) = (x1, y1);	
		let count = if dx > dy {
			(dx / sx).abs()
		} else {
			(dy / sy).abs()
		} as usize;
		
		let mut res = Vec::with_capacity(count);
		res.push((x1, y1));
		for _ in 0 .. count {
			let e2 = err + err;
			
			if e2 > -dy {
				err -= dy;
				x += sx;
			}
			
			if e2 < dx {
				err += dx;
				y += sy;
			}
			
			res.push((x, y));
		}
		
		return res;
	}
}

// A Perimeter represents all eight sides of a grid item. Each side is a list of offsets that,
// when applied to an origin, will result in the coordinates of all cells of an item's side.
// The cells of all sides combined define the item's perimeter.
// Perimeters are used for clearance checking, pathfinding, ray casting, etc.
pub enum Perimeter {
	Rect {
		// Left, Right, Top, Bottom
		l: Vec<Point>,
		r: Vec<Point>,
		t: Vec<Point>,
		b: Vec<Point>,
		
		// TopLeft, BottomLeft, TopRight, BottomRight
		tl: Vec<Point>,
		bl: Vec<Point>,
		tr: Vec<Point>,
		br: Vec<Point>,	

		// All (Perimeter itself)
		all: Vec<Point>,
	},
	
	Line(Vec<Point>),
}

impl Perimeter {
	fn new(w: i32, h: i32) -> Self {
		if w == 1 || h == 1 { return Self::new_line(w, h) }
		
		let mut l = Vec::new();
		let mut r = Vec::new();
		let mut t = Vec::new();
		let mut b = Vec::new();
		let mut tl = Vec::new();
		let mut bl = Vec::new();
		let mut tr = Vec::new();
		let mut br = Vec::new();
		let mut all = Vec::new();
		
		// Adjust dimensions to be offets starting at 0
		let (w, h) = (w - 1, h - 1);		
		
		// Corner cells 
		vec![&mut l, &mut t, &mut tl, &mut bl, &mut tr, &mut all].iter_mut().for_each(|v| v.push((0, 0)));			
		vec![&mut r, &mut t, &mut tr, &mut br, &mut tl, &mut all].iter_mut().for_each(|v| v.push((w, 0)));			
		vec![&mut l, &mut b, &mut bl, &mut tl, &mut br, &mut all].iter_mut().for_each(|v| v.push((0, h)));			
		vec![&mut r, &mut b, &mut br, &mut tr, &mut bl, &mut all].iter_mut().for_each(|v| v.push((w, h)));
		
		// Vetical sides cells 
		for y in 1 .. h {
			vec![&mut l, &mut tl, &mut bl, &mut all].iter_mut().for_each(|v| v.push((0, y)));
			vec![&mut r, &mut tr, &mut br, &mut all].iter_mut().for_each(|v| v.push((w, y)));
		}
		
		// Horizontal side cells 
		for x in 1 .. w {
			vec![&mut t, &mut tl, &mut tr, &mut all].iter_mut().for_each(|v| v.push((x, 0)));
			vec![&mut b, &mut bl, &mut br, &mut all].iter_mut().for_each(|v| v.push((x, h)));
		}
		
		return Self::Rect { l, r, t, b, tl, bl, tr, br, all }
	}
	
	// Special Perimeter where width and/or height is 1.
	// In this case, perimeter is simply the offsets to all of its cells
	fn new_line(w: i32, h: i32) -> Self {
		let mut offsets = Vec::with_capacity((w * h) as usize);
		
		for y in 0 .. h - 1 {
			for x in 0 .. w - 1 {
				offsets.push((x, y));
			}
		}
		
		return Self::Line(offsets);
	}
	
	// Returns the list of offsets for a given side 
	fn get_side(&self, dx: i32, dy: i32) -> &Vec<Point> {
		return match self {			
			Self::Rect { l, r, t, b, tl, bl, tr, br, .. } => match (dx, dy) {
				(-1, 0) => l,
				(1, 0) => r,
				(0, -1) => t,
				(0, 1) => b,
				(-1, -1) => tl,
				(-1, 1) => bl,
				(1, -1) => tr,
				(1, 1) => br,
				_ => panic!("Delta must be in range [-1:1]")
			},
			Self::Line(ref offsets) => offsets,
		}		
	}
	
	// Returns the list of all offsets
	fn get_all(&self) -> &Vec<Point> {
		return match self {
			Self::Rect { all, .. } => all,
			Self::Line(ref offsets) => offsets,
		}
	}
	
	// Returns a new vec of all positions a perimeter's side is occupying given an origin.
	pub fn get_side_positions(&self, x: i32, y: i32, dx: i32, dy: i32) -> Vec<(i32, i32)> {
		return self.get_side(dx, dy).iter().map(|(ox, oy)| (x + ox, y + oy)).collect();
	}
	
	// Returns a new vec of all positions a perimeter if occupying given an origin.
	pub fn get_all_positions(&self, x: i32, y: i32) -> Vec<Point> {
		return self.get_all().iter().map(|(ox, oy)| (x + ox, y + oy)).collect();
	}
}