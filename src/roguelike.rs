use crate::grid::{
	Grid,
	grid_item::ItemType,
};

pub struct Roguelike;
impl Roguelike {
	pub fn new() -> Self {
		let mut world = Grid::new(9, 9);
	
		struct Player(String);
		struct Enemy(String);
		struct Rock(String);
		
		enum Entity {
			Player(Player),
			Enemy(Enemy),
			Rock(Rock),
		}
	
		let player = Entity::Player(Player(String::from("Vic")));		
		let enemy = Entity::Enemy(Enemy(String::from("Monster")));
		let rock = Entity::Rock(Rock(String::from("Rock")));
		
		let player_id = world.add_item(player, ItemType::Pather, 2, 2, 3, 3);
		let enemy_id = world.add_item(enemy, ItemType::Pather, 0, 0, 4, 4);
		let rock_id = world.add_item(rock, ItemType::Obstacle, 5, 5, 4, 4);
		// let rock_id = world.add_item(rock, ItemType::Obstacle, 4, 0, 4, 1);
		world.print_item_count();
		world.remove_item(player_id);
		world.print_item_count();
		world.remove_item(enemy_id);
		world.print_item_count();
		world.print_clearance();
		world.remove_item(rock_id);
		world.print_clearance();
		
		return Self;
	}
	
	pub fn update(&mut self) -> Option<&str> {
		return None;
	}
}