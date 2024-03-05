type Index = usize;
type Generation = u32;

// Generational Ids are used to index into Generational Arrays to extract their values.
// They store the actual index as well as their generation which will be used to ensure  
// id's can't extract values from entries with differing generations.
pub struct GenerationalId {
	index: Index,
	generation: Generation,
}

impl GenerationalId {
	fn new(index: Index, generation: Generation) -> Self {
		return Self {
			index,
			generation,
		}
	}
	
	pub fn clone(&self) -> Self {
		return Self {
			index: self.index,
			generation: self.generation,
		}
	}
	
	pub fn index(&self) -> Index {
		return self.index;
	}
}

// Generational Entries are the 'elements' of a Generational Array. They store their index 
// into the array, their current generation, and an Option to a generic value.
struct GenerationalEntry<T> {
	index: Index,
	generation: Generation,
	value: Option<T>,
}

impl<T> GenerationalEntry<T> {
	fn new(index: Index) -> Self {
		return Self {
			index,
			generation: 0,
			value: None,
		}
	}
	
	// Set the value of an Entry, increment it's generation to invalidate all older ids.
	fn set(&mut self, value: Option<T>) -> GenerationalId { 
		self.value = value;
		self.generation += 1;
		
		return self.create_id();
	}
	
	// Create a new Id to extract the value from this Entry.
	fn create_id(&self) -> GenerationalId {
		return GenerationalId::new(self.index, self.generation);
	}
}

// The Generational Array stores generic values and returns ids to them. Solves the 'use
// after free' problem by tracking the generation of an entry to ensure that an old id
// can't be used to extract a newer entry.
pub struct GenerationalArray<T> {
	array: Vec<GenerationalEntry<T>>,
	free_indexes: Vec<Index>,
}

impl<T> GenerationalArray<T> {
	pub fn new() -> Self {
		return Self {
			array: Vec::new(),
			free_indexes: Vec::new(),
		}
	}
	
	// Places given element in an available open GenerationalEntry if one exists, or a newly
	// created one otherwise. Returns a GenerationalId to the index that element was placed in.
	pub fn allocate(&mut self, element: T) -> GenerationalId {
		let index = if self.free_indexes.is_empty() {
			let index = self.array.len();
			self.array.push(GenerationalEntry::new(index));
			index
		} else {
			self.free_indexes.pop().unwrap()
		}; 
		
		let id = self.array.get_mut(index).unwrap().set(Some(element));
		
		return id;
	}
	
	// Frees the GenerationalEntry corresponding to the given (valid) GenerationalId
	pub fn deallocate(&mut self, id: GenerationalId) {
		let (index, gen) = (id.index, id.generation);
		let entry = self.array.get_mut(index).unwrap();		
		assert_eq!(entry.generation, gen);
		
		entry.set(None);
		self.free_indexes.push(index);
	}
	
	// Returns an option to an immutable reference to an entry given a GenerationalId.
	// Returns None if the id is invalid or the index has not been allocated to.
	pub fn get_entry(&self, id: &GenerationalId) -> Option<&T> {
		let (index, gen) = (id.index, id.generation);
		let entry = self.array.get(index).unwrap(); 	
		
		if entry.generation != gen { return None }
		
		return entry.value.as_ref();
	}
	
	// Returns an option to a mutable reference to an entry given a GenerationalId.
	// Returns None if the id is invalid or the index has not been allocated to.
	pub fn get_entry_mut(&mut self, id: &GenerationalId) -> Option<&mut T> {
		let (index, gen) = (id.index, id.generation);
		let entry = self.array.get_mut(index).unwrap(); 	
		
		if entry.generation != gen { return None }
		
		return entry.value.as_mut();
	}
}