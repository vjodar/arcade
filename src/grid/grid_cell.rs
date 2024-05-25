use std::{
    collections::HashSet,
    iter::Iterator,
};
use crate::generational_array::GenerationalId;

pub struct GridCell {
	// Set of currently occupying GridItem Ids
	item_ids: HashSet<GenerationalId>,
	
	// Current maximum supported GridItem size
	clearance: i32,
	
	// Is cell traversable by Pather type items (actually used for clearance annotation)
	walkable: bool,
}

impl GridCell {
	pub fn new() -> Self {
		return Self {
			item_ids: HashSet::new(),
			clearance: 0,
			walkable: true,
		}
	}
	
	// Adds a GenerationalId to the cell
	pub fn add_item(&mut self, id: GenerationalId) {
		self.item_ids.insert(id);
	}
	
	// Removes a GenerationalId from the cell 
	pub fn remove_item(&mut self, id: GenerationalId) {
		self.item_ids.remove(&id);
	}
	
	pub fn item_count(&self) -> usize {
		return self.item_ids.len();
	}
	
	pub fn get_clearance(&self) -> i32 {
		return self.clearance;
	}
	
	pub fn set_clearance(&mut self, clearance: i32) {
		self.clearance = clearance;
	}
	
	pub fn is_walkable(&self) -> bool {
		return self.walkable;
	}
	
	pub fn set_walkable(&mut self, walkable: bool) {
		self.walkable = walkable;
	}
	
	pub fn get_item_ids<'a>(&'a self) -> impl Iterator<Item=&'a GenerationalId> {
		return self.item_ids.iter();
	}
}