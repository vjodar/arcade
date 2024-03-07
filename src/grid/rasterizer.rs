use std::collections::HashMap;
use std::iter::Map;
use core::slice::Iter;
pub type Point = (usize, usize);

#[derive (Default)]
pub struct Rasterizer {
	perimeter_cache: HashMap<(usize, usize), Perimeter>,
}

impl Rasterizer {	
	// Register a new Perimeter if it's not already in the cache, return it.
	pub fn perimeter(&mut self, w: usize, h: usize) -> &Perimeter {
		return self.perimeter_cache.entry((w, h)).or_insert(Perimeter::new(w, h));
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
	fn new(w: usize, h: usize) -> Self {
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
	fn new_line(w: usize, h: usize) -> Self {
		let mut offsets = Vec::with_capacity(w * h);
		
		for y in 0 .. h - 1 {
			for x in 0 .. w - 1 {
				offsets.push((x, y));
			}
		}
		
		return Self::Line(offsets);
	}
	
	fn get_side(&self, dx: isize, dy: isize) -> &Vec<Point> {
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
	
	fn get_all(&self) -> &Vec<Point> {
		return match self {
			Self::Rect{ all: ref offsets, .. } => offsets,
			Self::Line(ref offsets) => offsets,
		}
	}
	
	pub fn get_side_positions(&self, x: usize, y: usize, dx: isize, dy: isize) -> Vec<(usize, usize)> {
		return self.get_side(dx, dy).iter().map(|(ox, oy)| (x + ox, y + oy)).collect();
	}
	
	pub fn get_all_positions(&self, x: usize, y: usize, dx: isize, dy: isize) -> Vec<(usize, usize)> {
		return self.get_all().iter().map(|(ox, oy)| (x + ox, y + oy)).collect();
	}
}