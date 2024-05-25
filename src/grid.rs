use std::{
    iter::Iterator,
    collections::HashSet,
};

pub mod grid_cell;
mod rasterizer;
mod pathfinder;

use crate::{
	generational_array::*,
	grid::{
		grid_cell::*,
		rasterizer::Rasterizer,
		pathfinder::Pathfinder,
	},
};

type Point = (i32, i32);

#[derive(PartialEq)]
pub enum ItemType {
	// Pathers can't occupy tiles with Obstacles and so must use pathfinding to navigate around.
	// Pathers must also be square (w = h) to make use of clearance metrics for fast pathfinding.
	Pather,
	
	// Obstacles can't move and affect the walkability of the Pathers.
	Obstacle,
	
	// Sensors have no collision and so can move anywhere on the grid freely.
	// Good for things like projectiles.
	Sensor,
}

struct ItemData<T> {
	item: T,
	item_type: ItemType,
	x: i32, 
	y: i32,
	w: i32, 
	h: i32,
}

enum UpdateCellAction {
	Add,
	Remove,
}

pub struct Grid<T> {
	w: i32,
	h: i32,
	items: GenerationalArray<ItemData<T>>,
	cells: Vec<GridCell>,
	pathfinder: Pathfinder,
	pub rasterizer: Rasterizer,
}

impl<T> Grid<T> {
	pub fn new(width: i32, height: i32) -> Self {
		assert!(width > 0 && height > 0);
		
		let capacity = (width * height) as usize;
		let mut cells = Vec::with_capacity(capacity);		
		
		for _ in 0 .. capacity {
			cells.push(GridCell::new());
		}
		
		let mut grid = Self {
			w: width, h: height,
			items: GenerationalArray::new(),	
			cells,
			pathfinder: Pathfinder::new(width, height, None),
			rasterizer: Default::default(),
		};
		
		Self::annotate_clearance(&mut grid, width - 1, height - 1);
		
		return grid;
	}
	
	// Adds an item to the grid, returns GenerationalId (index in Generational Array).
	pub fn add_item(&mut self, item: T, item_type: ItemType, 
		x: i32, y: i32, w: i32, h: i32
	) -> GenerationalId {
		assert!(self.contains(x, y) && w > 0 && h > 0);
		
		let item_data = ItemData {
			item,
			item_type,
			x, y, w, h,
		};
		
		// Pather type items must pass a clearance check and must be square
		if let ItemType::Pather = item_data.item_type {
			assert!(self.get_cell(x, y).get_clearance() >= w);
			assert_eq!(w, h);
		}
		
		// Allocate item on the items vec, update occupied cells with id
		let id = self.items.allocate(item_data);
		self.update_occupied_cells(id, UpdateCellAction::Add);
		
		return id;
	}
	
	// Attempts to Move an item to given position. Returns success status
	pub fn move_item(&mut self, id: GenerationalId, x: i32, y: i32) -> bool {
		if self.contains(x, y) == false { return false }
		
		let item_data = self.get_item_data(id);
		let (dx, dy) = (x - item_data.x, y - item_data.y);
		
		// Successfully moved no distance
		if dx == 0 && dy == 0 { return true }
		
		let (w, h) = (item_data.w, item_data.h);
		
		match &item_data.item_type {
			
			// Goal tile must have enough clearance for pather items 
			ItemType::Pather => if !self.cell_has_clearance(x, y, w) { return false },
			
			// Ensure sensor items aren't moved outisde of world bounds
			ItemType::Sensor => if w + h > 2 {
				let (_, _, x2, y2) = self.get_item_bounds(item_data);
				if self.contains(x2, y2) == false { return false }
			},
			
			// Obstacle items can't be moved!
			ItemType::Obstacle => panic!("Can't move obstacles!"),
		}
		
		// If item is larger than 1 tile and only moving 1 tile, step efficiently
		if (w + h) > 2 && dx * dx <= 1 && dy * dy <= 1 {			
			self.step_item(id, dx, dy);
			
		// Otherwise relocate item completely
		} else {
			self.relocate_item(id, x, y);
		}
		
		// Movement successfull
		return true;
	}
	
	// Remove item from grid given its GenerationalId 
	pub fn remove_item(&mut self, id: GenerationalId) {
		self.update_occupied_cells(id, UpdateCellAction::Remove);
		self.items.deallocate(id);
	}
	
	// Returns an option of an immmutable reference to the item, given a GenerationalId
	pub fn get_item(&self, id: GenerationalId) -> Option<&T> {
		let item_data = self.items.get_entry(id)?;
		return Some(&item_data.item);
	}
	
	// Returns an option of a mutable reference to the item, given a GenerationalId
	pub fn get_item_mut(&mut self, id: GenerationalId) -> Option<&mut T> {
		let item_data = self.items.get_entry_mut(id)?;
		return Some(&mut item_data.item);
	}
	
	// Returns a path from the item's current position to given goal position, if any.
	// If goal position is outside of grid bounds or within an obstacle, goal will be resolved 
	// to the nearest open cell, if possible.
	pub fn find_path(&mut self, id: GenerationalId, goal_x: i32, goal_y: i32) -> Option<Vec<Point>> {
		let item_data = self.get_item_data(id);		
		assert!(item_data.item_type == ItemType::Pather);
		
		// Clamp goal to grid bounds, respecting item's dimensions
		let (w, h) = (item_data.w, item_data.h);
		let (x, y) = (item_data.x, item_data.y);
		let (mut goal_x, mut goal_y) = self.clamp_to_grid(goal_x, goal_y);
		if w > 1 && goal_x + w > self.w { goal_x = self.w - w; }
		if h > 1 && goal_y + h > self.h { goal_y = self.h - h; }
		let clearance = w;
		
		// Goal cell doesn't have enough clearance, attempt to resolve to nearest open cell.
		if self.cell_has_clearance(goal_x, goal_y, clearance) == false {
			(goal_x, goal_y) = self.resolve_nearest_open_cell(goal_x, goal_y, id)?;
		}
		
		let predicate = |(x, y)| self.cell_has_clearance(x, y, clearance);
		return self.pathfinder.find(x, y, goal_x, goal_y, predicate);
	}
	
	// Attempts to resolve cell position that doesn't have adequate clearance for a Pather 
	// to the nearest open cell surrounding the blocking Obstacle.
	fn resolve_nearest_open_cell(&mut self, x: i32, y: i32, id: GenerationalId) -> Option<Point> {
		// Find the obstacle 
		let dist_to_obstacle = self.get_cell(x, y).get_clearance();
		let obstacle_id = self.query_rect(x, y, x + dist_to_obstacle, y + dist_to_obstacle)
			.into_iter()
			.find(|id| self.get_item_data(*id).item_type == ItemType::Obstacle)?;
		
		return self.get_open_adjacent_cells(id, obstacle_id)
			.into_iter()
			.min_by_key(|(open_x, open_y)| distance(x, y, *open_x, *open_y));
	}
    
	// Return a list of all ItemIds occupying a single GridCell 
	pub fn query_point(&self, x: i32, y: i32) -> Vec<GenerationalId> {
		return self.get_cell(x, y).get_item_ids().map(|id| *id).collect();
	}
	
	// Return a list of all ItemIds within a region of cells defined by two bounding points
	pub fn query_rect(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> Vec<GenerationalId> {
		let (x1, y1) = self.clamp_to_grid(x1, y1);
		let (x2, y2) = self.clamp_to_grid(x2, y2);
		
		if x1 == x2 && y1 == y2 {
			return self.query_point(x1, y1);
		}
		
		let mut res = Vec::new();
		let mut visited = HashSet::new();
		
		for y in y1 ..= y2 {
			for x in x1 ..= x2 {
				for id in self.get_cell(x, y).get_item_ids() {
					if visited.insert(id) {
						res.push(*id);
					}
				}
			}
		}
		
		return res;
	}
	
	// Returns a list of all ItemIds occupying the cells within a line segment
	pub fn query_line(&self, x1: i32, y1: i32, x2: i32, y2: i32) -> Vec<GenerationalId> {
		if x1 == x2 && y1 == y2 {
			return self.query_point(x1, y1);
		}
		
		let mut res = Vec::new();
		let mut visited = HashSet::new();	
		
		for (x, y) in self.rasterizer.line(x1, y1, x2, y2) {
			if self.contains(x, y) == false { continue }
			
			for id in self.get_cell(x, y).get_item_ids() {
				if visited.insert(id) {
					res.push(*id);
				}
			}
		}
		
		return res;
	}
	
	// Returns a list of all ItemIds within a given an iterator over cell coordinates
	pub fn query_cells(&self, cells: impl Iterator<Item=Point>) -> Vec<GenerationalId> {
		let mut res = Vec::new();
		let mut visited = HashSet::new();
		
		for (x, y) in cells {
			if self.contains(x, y) == false { continue }
			
			for id in self.get_cell(x, y).get_item_ids() {
				if visited.insert(id) {
					res.push(*id);
				}
			}
		}
		
		return res;
	}
	
	// Returns a list of all cells that can accomodate a square item (w == h) of given size.
	pub fn get_open_cells(&self, x1: i32, y1: i32, x2: i32, y2: i32, size: i32) -> Vec<Point> {
		assert!(size > 0);
		
		let (x1, y1) = self.clamp_to_grid(x1, y1);
		let (x2, y2) = self.clamp_to_grid(x2, y2);
		let mut res = Vec::new();
		
		for y in y1 ..= y2 - size + 1 {
			for x in x1 ..= x2 - size + 1 {
				if self.cell_has_clearance(x, y, size) {
					res.push((x, y));
				}
			}
		}
		
		return res;
	}
	
	// Returns a list of cells adjacent to item B that can accomodate item A.
	pub fn get_open_adjacent_cells(&mut self, a: GenerationalId, b: GenerationalId) -> Vec<Point> {
		let a = self.get_item_data(a);
		let b = self.get_item_data(b);
		let (aw, ah) = (a.w, a.h);
		let (bw, bh) = (b.w, b.h);
		let origin_x = b.x - aw;
		let origin_y = b.y - ah;
		let minkowsky_w = aw + bw + 1;
		let minkowsky_h = ah + bh + 1;
		let within_bounds = |x: i32, y: i32| x >= 0 && y >= 0 && x < self.w && y < self.h;
		let to_i = |x: i32, y: i32| (y * self.w + x) as usize;
		let has_clearance = |x: i32, y: i32| self.cells[to_i(x, y)].get_clearance() >= aw;
		
		return self.rasterizer.perimeter(minkowsky_w, minkowsky_h)
			.get_all_positions(origin_x, origin_y)
			.filter(|(x, y)| within_bounds(*x, *y) && has_clearance(*x, *y))
			.collect();
	}
	
	// Checks if item A has line of sight to item B.
	// A has LOS to B if it can freely move to nearest adjacent position 
	// around B in a straight line without encountering any Obstacles.
	// Returns an Option containing that nearest adjacent position, if LOS is clear.
	pub fn has_los(&mut self, a: GenerationalId, b: GenerationalId) -> Option<Point> {
		let a = self.get_item_data(a);
		let b = self.get_item_data(b);
		let (ax, ay, aw, ah) = (a.x, a.y, a.w, a.h);
		let (bx, by, bw, bh) = (b.x, b.y, b.w, b.h);
		let minkowsky_w = aw + bw + 1;
		let minkowsky_h = ah + bh + 1;
		let origin_x = bx - aw;
		let origin_y = by - ah;
		let dx = (ax - bx).clamp(-1, 1);
		let dy = (ay - by).clamp(-1, 1);		
		let within_bounds = |x: i32, y: i32| x >= 0 && y >= 0 && x < self.w && y < self.h;
		let to_i = |x: i32, y: i32| (y * self.w + x) as usize;
		let has_clearance = |x: i32, y: i32| self.cells[to_i(x, y)].get_clearance() >= aw;
		
		let (x, y) = self.rasterizer.perimeter(minkowsky_w, minkowsky_h)
			.get_side_positions(origin_x, origin_y, dx, dy)
			.filter(|(x, y)| within_bounds(*x, *y) && has_clearance(*x, *y))
			.min_by_key(|(x, y)| distance(ax, ay, *x, *y))?;
			
		let has_los = self.rasterizer.line(ax, ay, x, y)
			.all(|(x, y)| within_bounds(x, y) && has_clearance(x, y));
		
		return match has_los {
			true => Some((x, y)),
			false => None,
		}
	}
	
	// Returns the Chebychev distance between two items 
	pub fn item_distance(&self, a: GenerationalId, b: GenerationalId) -> i32 {
		let (a, b) = (self.get_item_data(a), self.get_item_data(b));
		
		let (left_x2, right_x1) = match a.x < b.x {
			true => (a.x + a.w - 1, b.x),
			false => (b.x + b.w - 1, a.x)
		};
		
		let (top_y2, bottom_y1) = match a.y < b.y {
			true => (a.y + a.h - 1, b.y),
			false => (b.y + b.h - 1, a.y),
		};
		
		// Larger delta is Chebychev distance
		let dx = right_x1 - left_x2;
		let dy = bottom_y1 - top_y2;
		return i32::max(dx, dy);
	}
	
	// Returns true if item a and b are adjacent (but not overlapping)
	pub fn is_adjacent(&self, a: GenerationalId, b: GenerationalId) -> bool {
		return self.item_distance(a, b) == 1;
	}
	
	// Returns true if given cell coordinate is within grid bounds
	fn contains(&self, x: i32, y: i32) -> bool {
		return x >= 0 && y >= 0 && x < self.w && y < self.h;
	}
	
	// Returns an immutable reference to the cell at (x, y)
	fn get_cell(&self, x: i32, y: i32) -> &GridCell {
		let i = (y * self.w + x) as usize;
		return self.cells.get(i).unwrap();
	}
	
	// Returns a mutable reference to the cell at (x, y)
	fn get_cell_mut(&mut self, x: i32, y: i32) -> &mut GridCell {
		let i = (y * self.w + x) as usize;
		return self.cells.get_mut(i).unwrap();
	}
	
	// Returns an immutable reference to an ItemData given it's id.
	fn get_item_data(&self, id: GenerationalId) -> &ItemData<T> {
		return self.items.get_entry(id).unwrap();
	}
	
	// Returns an immutable reference to an ItemData given it's id.
	fn get_item_data_mut(&mut self, id: GenerationalId) -> &mut ItemData<T> {
		return self.items.get_entry_mut(id).unwrap();
	}
	
	// Returns true if cell has a certain clearance.
	// Does not do bounds checking, will simply panic if cell is outside grid bounds.
	fn cell_has_clearance(&self, x: i32, y: i32, clearance: i32) -> bool {
		return self.get_cell(x, y).get_clearance() >= clearance;
	}
	
	// Returns the top left and bottom right grid positions of an item 
	fn get_item_bounds(&self, data: &ItemData<T>) -> (i32, i32, i32, i32) {
		let x2 = data.x + data.w - 1;
		let y2 = data.y + data.h - 1;
		return (data.x, data.y, x2, y2);
	}
	
	// Returns given position clamped to grid bounds 
	fn clamp_to_grid(&self, x: i32, y: i32) -> (i32, i32) {
		if self.contains(x, y) { return (x, y) }
		return (x.clamp(0, self.w), y.clamp(0, self.h));
	}
	
	// Either adds or removes the ItemIds from cells occupied by an item 
	fn update_occupied_cells(&mut self, id: GenerationalId, action: UpdateCellAction) {
		let item_data = self.get_item_data(id);
		let is_obstacle = if let ItemType::Obstacle = item_data.item_type {true} else {false};
		let (x1, y1, x2, y2) = self.get_item_bounds(item_data);
		
		for y in y1 ..= y2 {
			for x in x1 ..= x2 {
				let cell = self.get_cell_mut(x, y); 
					
				match action {
					UpdateCellAction::Add => {
						cell.add_item(id);
						if is_obstacle { cell.set_walkable(false) }
					},
					
					UpdateCellAction::Remove => {
						cell.remove_item(id);
						if is_obstacle { cell.set_walkable(true) }
					},
				}
			}
		}
		
		// Obstacles affect clearance, re-annotate grid
		if is_obstacle {
			self.annotate_clearance(x2, y2);
		}
	}
	
	// Annotates the tiles of the grid with their clearance metric. Starts at given coordinates,
	// traverses to the top left until all tiles are updated. Stops after an iteration with no 
	// changes. This function is meant to be called right after the grid is created to annotate the
	// entire grid, and each time an obstacle is placed to update the affected portion of the grid.
	fn annotate_clearance(&mut self, right: i32, bottom: i32) {		
		let mut updated = true;
		let mut r = 0;
		
		while updated {
			updated = false;
			
			let y = bottom - r;
			let left = right - r + 1;
			for x in (left ..= right).rev() { 
				if self.contains(x, y) && self.update_cell_clearance(x, y) {
					updated = true;
				}
			}

			let x = right - r;
			let top = bottom - r;
			for y in (top ..= bottom).rev() { 
				if self.contains(x, y) && self.update_cell_clearance(x, y) {
					updated = true;
				}
			}	
			
			r += 1;
		}
	}
	
	// Updates the clearance metric of a tile based on the minimum clearance of the tiles to it's
	// right, below, and bottom right. Returns true if tile's clearance was changed 
	fn update_cell_clearance(&mut self, x: i32, y: i32) -> bool {
		let cell = self.get_cell(x, y);
		let prev_clearance = cell.get_clearance();		
		let mut new_clearance = 0;
		
		if cell.is_walkable() {
			let (rx, ry) = (x + 1, y);
			let (dx, dy) = (x, y + 1);
			let (rdx, rdy) = (rx, dy);
			
			if self.contains(rdx, rdy) {
				let r_clearance = self.get_cell(rx, ry).get_clearance();
				let d_clearance = self.get_cell(dx, dy).get_clearance();
				let rd_clearance = self.get_cell(rdx, rdy).get_clearance();
				let min_clearance = r_clearance.min(d_clearance).min(rd_clearance);
				new_clearance = min_clearance + 1;
			} else {
				new_clearance = 1;
			}
		}
		
		if new_clearance == prev_clearance { return false }
		
		let cell = self.get_cell_mut(x, y);
		cell.set_clearance(new_clearance);
		return true;
	}
	
	// Moves an item by one tile in given direction. Only removes and adds items from 
	// those grid tiles outside of the inital and final position intersection.
	fn step_item(&mut self, id: GenerationalId, dx: i32, dy: i32) {
		let item_data = self.get_item_data(id);
		let (prev_x, prev_y) = (item_data.x, item_data.y);
		let next_x = prev_x + dx;
		let next_y = prev_y + dy;
		let perimeter = self.rasterizer.perimeter(item_data.w, item_data.h);
		let side_positions = perimeter.get_side_positions(next_x, next_y, dx, dy);
		let opp_positions = perimeter.get_side_positions(prev_x, prev_y, -dx, -dy);
		
		// Clear cells being moved from, occupy cells being moved to
		let to_index = |x: i32, y: i32| (y * self.w + x) as usize;
		opp_positions.for_each(|(x, y)| self.cells[to_index(x, y)].remove_item(id));
		side_positions.for_each(|(x, y)| self.cells[to_index(x, y)].add_item(id));
		
		// Finally, update position of item_data
		let item_data = self.get_item_data_mut(id);
		(item_data.x, item_data.y) = (next_x, next_y);
	}
	
	// Completely removes an item from grid, then re-adds it at a new position given a delta.
	fn relocate_item(&mut self, id: GenerationalId, x: i32, y: i32) {
		self.update_occupied_cells(id, UpdateCellAction::Remove);
		let item_data = self.get_item_data_mut(id);
		item_data.x = x;
		item_data.y = y;
		self.update_occupied_cells(id, UpdateCellAction::Add);		
	}
	
	// Testing //
	pub fn print_item_count(&self) {
		println!("  Item Count:");
		self.debug("item_count");
	}
	
	pub fn print_clearance(&self) {
		println!("  Clearance:");
		self.debug("clearance");
	}
	
	fn debug(&self, cell_field: &str) {
		for y in 0 .. self.h {
			let mut row = String::new();
			for x in 0 .. self.w {
				let count = match cell_field {
					"item_count" => self.get_cell(x, y).item_count(),
					"clearance" => self.get_cell(x, y).get_clearance() as usize,
					_ => panic!(),
				} ;
				let val = if count > 0 { count.to_string() } else { String::from(".") };
				row.push_str(&format!("{val} "));
			}
			println!("{row}");
		}
		println!("");	
	}
	// Testing //
}

// Return an approximate Euclidean distance between two points.
// Only an approximation; to be used for comparison only.
fn distance(x1: i32, y1: i32, x2: i32, y2: i32) -> i32 {
	let dx = x2 - x1;
	let dy = y2 - y1;
	return (dx * dx) + (dy * dy);
}