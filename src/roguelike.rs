use crate::grid::{
	Grid,
	grid_item::ItemType,
};

pub struct Roguelike;
impl Roguelike {
	pub fn new() -> Self {
		let mut world = Grid::new(9, 9);
	
		struct Player {
			name: String,
			age: usize,
		}
	
		let player = Player {
			name: String::from("Vic"),
			age: 100,
		};
		
		let player_id = world.add_item(player, ItemType::Pather, 2, 2, 3, 3);
		world.print_item_count();
		world.remove_item(player_id);
		world.print_item_count();
		
		return Self;
	}
	
	pub fn update(&mut self) -> Option<&str> {
		return None;
	}
}