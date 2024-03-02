pub type ItemId = usize;

pub enum ItemType {
	Pather,
	Obstacle,
	Sensor,
}

pub struct ItemData<T> {
	pub item: T,
	pub item_type: ItemType,
	pub x: usize, 
	pub y: usize,
	pub w: usize, 
	pub h: usize,
}