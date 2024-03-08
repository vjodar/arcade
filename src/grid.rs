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
	x: usize, 
	y: usize,
	w: usize, 
	h: usize,
}

enum UpdateCellAction {
	Add,
	Remove,
}

pub struct Grid<T> {
	w: usize,
	h: usize,
	items: GenerationalArray<ItemData<T>>,
	cells: Vec<GridCell>,
	rasterizer: Rasterizer,
	pathfinder: Pathfinder,
}

impl<T> Grid<T> {
	pub fn new(width: usize, height: usize) -> Self {
		let capacity = width * height;
		let mut cells = Vec::with_capacity(capacity);		
		
		for _ in 0 .. capacity {
			cells.push(GridCell::new());
		}
		
		let mut grid = Self {
			w: width, h: height,
			items: GenerationalArray::new(),	
			cells,
			rasterizer: Default::default(),
			pathfinder: Pathfinder::new(width, height, None),
		};
		
		Self::annotate_clearance(&mut grid, width - 1, height - 1);
		
		return grid;
	}
	
	// Adds an item to the grid, returns GenerationalId (index in Generational Array).
	pub fn add_item(&mut self, item: T, item_type: ItemType, 
		x: usize, y: usize, w: usize, h: usize
	) -> GenerationalId {
		assert!(self.contains(x, y));
		
		let item_data = ItemData {
			item,
			item_type,
			x, y, w, h,
		};
		
		// Pather type items must pass a clearance check and must be square
		if let ItemType::Pather = item_data.item_type {
			assert!(self.get_cell(x, y).get_clearance() > w);
			assert_eq!(w, h);
		}
		
		// Allocate item on the items vec, update occupied cells with id
		let id = self.items.allocate(item_data);
		self.update_occupied_cells(id, UpdateCellAction::Add);
		
		return id;
	}
	
	// Attempts to Move an item to given position. Returns success status
	pub fn move_item(&mut self, id: GenerationalId, x: usize, y: usize) -> bool {
		if self.contains(x, y) == false { return false }
		
		let item_data = self.items.get_entry(id).unwrap();
		let (item_x, item_y) = (item_data.x, item_data.y);
		let dx = x as isize - item_x as isize;
		let dy = y as isize - item_y as isize;
		
		// Successfully moved no distance
		if dx == 0 && dy == 0 { return true }
		
		let (w, h) = (item_data.w, item_data.h);
		
		match &item_data.item_type {
			
			// Goal tile must have enough clearance for pather items 
			ItemType::Pather => if self.get_cell(x, y).get_clearance() < w { return false },
			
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
	
	// Moves an item by one tile in given direction. Only removes and adds items from 
	// those grid tiles outside of the inital and final position intersection.
	fn step_item(&mut self, id: GenerationalId, dx: isize, dy: isize) {
		let item_data = self.items.get_entry(id).unwrap();
		let (prev_x, prev_y) = (item_data.x, item_data.y);
		let next_x = (prev_x as isize + dx) as usize;
		let next_y = (prev_y as isize + dy) as usize;
		let perimeter = self.rasterizer.perimeter(item_data.w, item_data.h);
		let side_positions = perimeter.get_side_positions(next_x, next_y, dx, dy);
		let opp_positions = perimeter.get_side_positions(prev_x, prev_y, -dx, -dy);
		
		// Clear cells being moved from, occupy cells being moved to
		opp_positions.iter().for_each(|(x, y)| self.get_cell_mut(*x, *y).remove_item(id));
		side_positions.iter().for_each(|(x, y)| self.get_cell_mut(*x, *y).add_item(id));
		
		// Finally, update position of item_data
		let item_data = self.items.get_entry_mut(id).unwrap();
		(item_data.x, item_data.y) = (next_x, next_y);
	}
	
	// Completely removes an item from grid, then re-adds it at a new position given a delta.
	fn relocate_item(&mut self, id: GenerationalId, x: usize, y: usize) {
		self.update_occupied_cells(id, UpdateCellAction::Remove);
		let item_data = self.items.get_entry_mut(id).unwrap();
		item_data.x = x;
		item_data.y = y;
		self.update_occupied_cells(id, UpdateCellAction::Add);		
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
	
	pub fn find_path(&self, id: GenerationalId, goal_x: usize, goal_y: usize) -> Option<Vec<(usize, usize)>> {
		let item_data = self.items.get_entry(id).unwrap();
		let clearance = item_data.w;
		let predicate = |(x, y)| self.get_cell(x, y).get_clearance() >= clearance;
		return self.pathfinder.find(item_data.x, item_data.y, goal_x, goal_y, predicate);
	}
	
	// Returns true if given cell coordinate is within grid bounds
	fn contains(&self, x: usize, y: usize) -> bool {
		return x < self.w && y < self.h;
	}
	
	// Returns an immutable reference to the cell at (x, y)
	fn get_cell(&self, x: usize, y: usize) -> &GridCell {
		return self.cells.get(y * self.w + x).unwrap();
	}
	
	// Returns a mutable reference to the cell at (x, y)
	fn get_cell_mut(&mut self, x: usize, y: usize) -> &mut GridCell {
		return self.cells.get_mut(y * self.w + x).unwrap();
	}
	
	// Returns the top left and bottom right grid positions of an item 
	fn get_item_bounds(&self, data: &ItemData<T>) -> (usize, usize, usize, usize) {
		let x2 = data.x + data.w - 1;
		let y2 = data.y + data.h - 1;
		return (data.x, data.y, x2, y2);
	}
	
	// Either adds or removes the ItemIds from cells occupied by an item 
	fn update_occupied_cells(&mut self, id: GenerationalId, action: UpdateCellAction) {
		let item_data = self.items.get_entry(id).unwrap();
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
	fn annotate_clearance(&mut self, right: usize, bottom: usize) {		
		let mut updated = true;
		let mut r = 0;
		
		while updated {
			updated = false;
			
			if r <= bottom {
				let y = bottom - r;
				let left = if r > right { 0 } else { right - r }; 
				for x in (left ..= right).rev() { 
					if self.contains(x, y) && self.update_cell_clearance(x, y) {
						updated = true;
					}
				}				
			}

			if r <= right {
				let x = right - r;
				let top = if r > bottom { 0 } else { bottom - r };
				for y in (top ..= bottom).rev() { 
					if self.contains(x, y) && self.update_cell_clearance(x, y) {
						updated = true;
					}
				}				
			}
			
			r += 1;
		}
	}
	
	// Updates the clearance metric of a tile based on the minimum clearance of the tiles to it's
	// right, below, and bottom right. Returns true if tile's clearance was changed 
	fn update_cell_clearance(&mut self, x: usize, y: usize) -> bool {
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
					"clearance" => self.get_cell(x, y).get_clearance(),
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
