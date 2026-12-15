use std::{
	iter::Iterator,
	collections::HashMap,
};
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
	
	// Bresenham's line rasterization algorithm. Returns an iterator of all point within a line.
	pub fn line(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> impl Iterator<Item=Point> + use<> {
		let ((sx, dx), (sy, dy)) = match ((x1 < x2), (y1 < y2)) {
			(true, true) => ((1, x2 - x1), (1, y2 - y1)),
			(true, false) => ((1, x2 - x1), (-1, y1 - y2)),
			(false, true) => ((-1, x1 - x2), (1, y2 - y1)),
			(false, false) => ((-1, x1 - x2), (-1, y1 - y2)),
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
			(x, y)
		};
		
		std::iter::once((x1, y1)).chain((0..count).map(b))
	}
	
	// Given a set of points, rasterize an arbitrary Quad. 
	pub fn quad(
		&self,
		x1: i32, y1: i32, x2: i32, y2: i32, 
		x3: i32, y3: i32, x4: i32, y4: i32
	) -> Quad {
		// Find bounds 
		let x_min = [x1, x2, x3, x4].into_iter().min().unwrap();
		let x_max = [x1, x2, x3, x4].into_iter().max().unwrap();
		let y_min = [y1, y2, y3, y4].into_iter().min().unwrap();
		let y_max = [y1, y2, y3, y4].into_iter().max().unwrap();
		
		// Adjust all points such that quad's top left bounds = (0, 0)
		let (x1, y1) = (x1 - x_min, y1 - y_min);
		let (x2, y2) = (x2 - x_min, y2 - y_min);
		let (x3, y3) = (x3 - x_min, y3 - y_min);
		let (x4, y4) = (x4 - x_min, y4 - y_min);
		
		// Iterate through cells of each side to build span map
		let capacity = (y_max - y_min + 1) as usize;
		let mut spans: Vec<(i32, i32)> = (0 .. capacity).map(|_| (x_max, x_min)).collect();
	
		self.line(x1, y1, x2, y2)
			.chain(self.line(x2, y2, x3, y3))
			.chain(self.line(x3, y3, x4, y4))
			.chain(self.line(x4, y4, x1, y1))
			.for_each(|(x, y)| {
				let (current_min, current_max) = spans.get_mut(y as usize).unwrap();
				if x < *current_min { *current_min = x; }
				if x > *current_max { *current_max = x; }
			});
		
		// Build offsets list by adding all points from span map, adjusted to (x1, y1)
		let mut offsets = Vec::new();
		for (y, (x_min, x_max)) in spans.into_iter().enumerate() {
			for x in x_min ..= x_max {
				let y = y as i32;
				offsets.push((x - x1, y - y1));
			}
		}
		
		return Quad(offsets);
	}
}

pub struct Quad(Vec<Point>);
impl Quad {
	// Applies offsets of the Quad to the given center position to produce an iterator 
	// over positions within the Quad. 
	// * Does not do bounds checking, Caller is responsible *.
	pub fn get_positions<'a>(&'a self, center_x: i32, center_y: i32) -> impl Iterator<Item=Point> + 'a {
		let Self(offsets) = self;
		return offsets.iter().map(move |(ox, oy)| (center_x + ox, center_y + oy));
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
		[&mut l, &mut t, &mut tl, &mut bl, &mut tr, &mut all].iter_mut().for_each(|v| v.push((0, 0)));
		[&mut r, &mut t, &mut tr, &mut br, &mut tl, &mut all].iter_mut().for_each(|v| v.push((w, 0)));
		[&mut l, &mut b, &mut bl, &mut tl, &mut br, &mut all].iter_mut().for_each(|v| v.push((0, h)));
		[&mut r, &mut b, &mut br, &mut tr, &mut bl, &mut all].iter_mut().for_each(|v| v.push((w, h)));
		
		// Vetical sides cells 
		for y in 1 .. h {
			[&mut l, &mut tl, &mut bl, &mut all].iter_mut().for_each(|v| v.push((0, y)));
			[&mut r, &mut tr, &mut br, &mut all].iter_mut().for_each(|v| v.push((w, y)));
		}
		
		// Horizontal side cells 
		for x in 1 .. w {
			[&mut t, &mut tl, &mut tr, &mut all].iter_mut().for_each(|v| v.push((x, 0)));
			[&mut b, &mut bl, &mut br, &mut all].iter_mut().for_each(|v| v.push((x, h)));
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
			Self::Line(offsets) => offsets,
		}
	}
	
	// Returns the list of all offsets
	fn get_all(&self) -> &Vec<Point> {
		return match self {
			Self::Rect { all, .. } => all,
			Self::Line(offsets) => offsets,
		}
	}
	
	// Returns an iterator of all positions a perimeter's side is occupying given an origin.
	pub fn get_side_positions<'a>(&'a self, x: i32, y: i32, dx: i32, dy: i32) -> impl Iterator<Item=Point> + 'a {
		return self.get_side(dx, dy).iter().map(move |(ox, oy)| (x + ox, y + oy));
	}
	
	// Returns an iterator of all positions of a perimeter occupying given an origin.
	pub fn get_all_positions<'a>(&'a self, x: i32, y: i32) -> impl Iterator<Item=Point> + 'a {
		return self.get_all().iter().map(move |(ox, oy)| (x + ox, y + oy));
	}
}