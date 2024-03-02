use std::collections::HashSet;
use crate::grid::{
	grid_item::*,
};

pub struct GridCell {
	item_ids: HashSet<ItemId>,	// Set of currently occupying GridItems 
	clearance: usize,			// Current maximum supported GridItem size
}

impl GridCell {
	pub fn new() -> Self {
		return Self {
			item_ids: HashSet::new(),
			clearance: 0,
		}
	}
	
	// Adds an ItemId to the cell
	pub fn add_item(&mut self, id: ItemId) {
		self.item_ids.insert(id);
	}
	
	// Removes an ItemId from the cell 
	pub fn remove_item(&mut self, id: ItemId) {
		self.item_ids.remove(&id);
	}
	
	pub fn item_count(&self) -> usize {
		return self.item_ids.len();
	}
}