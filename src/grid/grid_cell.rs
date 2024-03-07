use std::collections::HashSet;

// Only the Index of a GenerationalId
type IdIndex = usize;

pub struct GridCell {
	item_ids: HashSet<IdIndex>,	// Set of currently occupying GridItems 
	clearance: usize,			// Current maximum supported GridItem size
	walkable: bool,				// Is cell walkable by Pather items
}

impl GridCell {
	pub fn new() -> Self {
		return Self {
			item_ids: HashSet::new(),
			clearance: 0,
			walkable: true,
		}
	}
	
	// Adds an IdIndex to the cell
	pub fn add_item(&mut self, id: IdIndex) {
		self.item_ids.insert(id);
	}
	
	// Removes an IdIndex from the cell 
	pub fn remove_item(&mut self, id: IdIndex) {
		self.item_ids.remove(&id);
	}
	
	pub fn item_count(&self) -> usize {
		return self.item_ids.len();
	}
	
	pub fn get_clearance(&self) -> usize {
		return self.clearance;
	}
	
	pub fn set_clearance(&mut self, clearance: usize) {
		self.clearance = clearance;
	}
	
	pub fn is_walkable(&self) -> bool {
		return self.walkable;
	}
	
	pub fn set_walkable(&mut self, walkable: bool) {
		self.walkable = walkable;
	}
}