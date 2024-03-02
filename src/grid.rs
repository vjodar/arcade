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
		
		let item_id = self.allocate(item_data);
		// self.items[item_id] = Some(item_data);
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
		let (x1, y1, x2, y2) = self.get_item_bounds(item_data);
		
		for y in y1 ..= y2 {
			for x in x1 ..= x2 {
				let mut cell = self.get_cell_mut(x, y);
				
				match action {
					UpdateCellAction::Add => cell.add_item(id),
					UpdateCellAction::Remove => cell.remove_item(id),
				}
			}
		}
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
		println!("  Item Counts:");
		for y in 0 .. self.h {
			let mut row = String::new();
			for x in 0 .. self.w {
				let count = self.get_cell(x, y).item_count();
				let val = if count > 0 { count.to_string() } else { String::from(".") };
				row.push_str(&format!("{val} "));
			}
			println!("{row}");
		}
		println!("");
	}
	// Testing //
}
