use crate::grid::{
	Grid,
	ItemType,
};

pub struct Roguelike;
impl Roguelike {
	pub fn new() -> Self {
		clearance();
		add_remove_items();
		move_items();
		find_path();
		
		return Self;
	}
	
	pub fn update(&mut self) -> Option<&str> {
		return None;
	}
}

fn clearance() {
	let mut world = Grid::new(9, 9);	
	world.print_clearance();
	
	let id = world.add_item(1, ItemType::Obstacle, 3, 3, 3, 3);
	world.print_clearance();
	world.remove_item(id);
	
	let id = world.add_item(1, ItemType::Obstacle, 3, 0, 3, 1);
	world.print_clearance();
	world.remove_item(id);
	
	let id = world.add_item(1, ItemType::Obstacle, 0, 3, 1, 3);
	world.print_clearance();
	world.remove_item(id);
}

fn add_remove_items() {
	struct Player(String);
	struct Enemy(String);
	struct Rock(String);
	struct Projectile(String);
	
	enum Entity {
		Player(Player),
		Enemy(Enemy),
		Rock(Rock),
		Projectile(Projectile),
	}
	
	let mut world = Grid::new(9, 9);	
	let player = Entity::Player(Player(String::from("Vic")));		
	let enemy = Entity::Enemy(Enemy(String::from("Monster")));
	let rock = Entity::Rock(Rock(String::from("Rock")));
	let bullet = Entity::Projectile(Projectile(String::from("Bullet")));
	
	let player_id = world.add_item(player, ItemType::Pather, 2, 2, 3, 3);
	let enemy_id = world.add_item(enemy, ItemType::Pather, 0, 0, 4, 4);
	let rock_id = world.add_item(rock, ItemType::Obstacle, 5, 5, 4, 4);
	let bullet_id = world.add_item(bullet, ItemType::Sensor, 6, 6, 2, 2);
	
	if let Some(Entity::Player(Player(name))) = world.get_item_mut(player_id) {
		*name = String::from("Bob");
	}
	
	if let Some(Entity::Player(Player(name))) = world.get_item(player_id) {
		println!("Player's name is {name}");
	}
	
	world.print_item_count();
	world.remove_item(player_id);
	world.print_item_count();
	world.remove_item(enemy_id);
	world.print_item_count();
	world.remove_item(bullet_id);
	world.print_item_count();
	world.print_clearance();
	world.remove_item(rock_id);
	world.print_clearance();
	
	match world.get_item(player_id) {
		Some(_) => println!("Player found!"),
		None => println!("Player has been removed!"),
	}
}

fn move_items() {
	let mut world = Grid::new(9, 9);
	let player = String::from("Vic");
	// let bullet = String::from("Bullet");
	// let rock = String::from("Rock");
	
	let player_id = world.add_item(player, ItemType::Pather, 0, 0, 5, 5);
	// let bullet_id = world.add_item(bullet, ItemType::Sensor, 1, 1, 2, 2);
	// let _rock_id = world.add_item(rock, ItemType::Obstacle, 5, 5, 4, 4);
	
	world.print_item_count();
	// world.print_clearance();
	
	println!("Right");
	match world.move_item(player_id, 1, 0) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Left");
	match world.move_item(player_id, 0, 0) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Down");
	match world.move_item(player_id, 0, 1) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Up");
	match world.move_item(player_id, 0, 0) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Down Right");
	match world.move_item(player_id, 1, 1) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Down Left");
	match world.move_item(player_id, 0, 2) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Up Right");
	match world.move_item(player_id, 1, 1) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	println!("Up Left");
	match world.move_item(player_id, 0, 0) {
		true => println!("movement successfull!"),
		false => println!("movement failed!"),
	}
	world.print_item_count();
	
	// match world.move_item(&bullet_id, 0, 0) {
		// true => println!("movement successfull!"),
		// false => println!("movement failed!"),
	// }
	// world.print_item_count();
}

fn find_path() {
	let mut world = Grid::new(9, 9);
	let player_id = world.add_item(String::from("Vic"), ItemType::Pather, 0, 0, 2, 2);
	world.add_item(String::from("Rock"), ItemType::Obstacle, 3, 3, 2, 4);
	
	world.print_item_count();
	world.print_clearance();
	
	let res = world.find_path(player_id, 6, 6);
	match res {
		None => println!("No path found!"),
		Some(mut points) => {
			for _ in 0 .. points.len() {
				let (x, y) = points.pop().unwrap();
				world.move_item(player_id, x, y);
				world.print_item_count();
			}
		}
	}
}