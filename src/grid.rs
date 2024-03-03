pub mod grid_item;
pub mod grid_cell;

use crate::grid::{
	grid_item::*,
	grid_cell::*,
};

enum UpdateCellAction {
	Add,
	Remove,
}

pub struct Grid<T> {
	w: usize,
	h: usize,
	items: Vec<Option<ItemData<T>>>,
	free_ids: Vec<ItemId>,
	cells: Vec<GridCell>,
}

impl<T> Grid<T> {
	pub fn new(width: usize, height: usize) -> Self {
		let capacity = (width * height) as usize;
		let mut cells = Vec::with_capacity(capacity);		
		
		for _ in 0 .. capacity {
			cells.push(GridCell::new());
		}
		
		let mut grid = Self {
			w: width, h: height,
			items: Vec::new(),
			free_ids: Vec::new(),	
			cells,
		};
		
		Self::annotate_clearance(&mut grid, width - 1, height - 1);
		
		return grid;
	}
	
	// Adds an item to the grid, returns ItemId (index in self.items the item was placed).
	pub fn add_item(&mut self, item: T, item_type: ItemType, 
		x: usize, y: usize, w: usize, h: usize) -> ItemId {
		let item_data = ItemData {
			item,
			item_type,
			x, y, w, h,
		};
		
		// Pather type items must pass a clearance check and must be square
		if let ItemType::Pather = item_data.item_type {
			assert!(self.get_cell(x, y).get_clearance() > w);
			asserteq!(w, h);
		}
		
		// Allocate item on the items vec, update occupied cells with id
		let item_id = self.allocate(item_data);
		self.update_occupied_cells(item_id, UpdateCellAction::Add);
		
		return item_id;
	}
	
	// Remove item at given ItemId from grid  
	pub fn remove_item(&mut self, id: ItemId) {
		self.update_occupied_cells(id, UpdateCellAction::Remove);
		self.deallocate(id);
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
	fn update_occupied_cells(&mut self, id: ItemId, action: UpdateCellAction) {
		let item_data = self.items[id].as_ref().unwrap();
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
	
	// Annotates the tiles of the grid with their clearance metric. Starts at given coordinates and
	// traverses to the top left until all tiles are updated. Stops after an iteration with no changes.
	// The function is meant to be called right after the grid is created to annotate the entire grid,
	// then each time after an obstacle is placed in order to update the affected portion of the grid.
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
	
	// Returns true if given cell coordinate is within grid bounds
	fn contains(&self, x: usize, y: usize) -> bool {
		return x < self.w && y < self.h;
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
	
	// Places given ItemData in an available open slot if one exists, or a newly created 
	// one otherwise. Returns the slot that the ItemData was placed in.
	fn allocate(&mut self, item_data: ItemData<T>) -> ItemId {
		// If there is a free slot, take it, otherwise push new slot onto list
		let item_id = if self.free_ids.len() > 0 {
			self.free_ids.pop().unwrap()
		} else {
			self.items.push(None);
			self.items.len() - 1
		};
		
		self.items[item_id] = Some(item_data);
		
		return item_id;
	}
	
	// Frees a given slot in items list, add it to free_ids stack.
	fn deallocate(&mut self, id: ItemId) {
		*self.items.get_mut(id).unwrap() = None;
		self.free_ids.push(id);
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
