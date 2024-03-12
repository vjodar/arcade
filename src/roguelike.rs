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
		query_point();
		query_rect();
		query_line();
		query_cells();
		get_open_cells();
		get_open_adjacent_cells();
		resolve_nearest_open_cell();
		has_los();
		item_distance();
		rasterize_quad();
		
		// pathfinding_benchmark();
		
		return Self;
	}
	
	pub fn update(&mut self) -> Option<&str> {
		return None;
	}
}

fn rasterize_quad() {
	println!("rasterize_quad()");
	
	let mut world = Grid::new(9, 9);
	
	for y in 0 .. 9 {
		for x in 0 .. 9 {
			world.add_item(0, ItemType::Sensor, x as i32, y as i32, 1, 1);
		}
	}
	
	world.print_item_count();	
	let quad = world.rasterizer.quad(4,0, 8,4, 4,8, 0,4);
	for id in world.query_cells(quad.get_positions(4, 0)) {
		world.remove_item(id);
	}
	world.print_item_count();
}

fn item_distance() {
	println!("item_distance()");
	
	let mut world = Grid::new(9, 9);
	let p1 = world.add_item(0, ItemType::Pather, 0, 0, 1, 1);
	let p2 = world.add_item(0, ItemType::Pather, 3, 3, 3, 3);
	
	for i in 0 .. 9 {
		world.move_item(p1, i, i);
		let distance = world.item_distance(p1, p2);
		println!("p1 is {distance} cells away from p2");
		if world.is_adjacent(p1, p2) { println!("p1 is adjacent to p2"); }
		world.print_item_count();
	}
}

fn has_los() {
	println!("has_los()");
	
	let mut world = Grid::new(9, 9);
	world.add_item(0, ItemType::Obstacle, 3, 3, 2, 2);
	let p1 = world.add_item(0, ItemType::Pather, 5, 0, 2, 2);
	let p2 = world.add_item(0, ItemType::Pather, 8, 8, 1, 1);
	world.print_item_count();
	
	match world.has_los(p1, p2) {
		None => println!("p1 does not have LOS to p2"),
		Some((x, y)) => {
			println!("p1 has LOS to p2");
			world.move_item(p1, x, y);
		}
	}
	
	world.print_item_count();
}

fn resolve_nearest_open_cell() {
	println!("resolve_nearest_open_cell()");
	
	let mut world = Grid::new(9, 9);
	let _ = world.add_item(0, ItemType::Obstacle, 3, 3, 3, 3);
	let p = world.add_item(1, ItemType::Pather, 0, 0, 3, 3);
	
	let res = world.find_path(p, 5, 1);
	match res {
		None => println!("Couldn't resolve!"),
		Some(path) => {
			let (x, y) = path.get(0).unwrap();
			world.move_item(p, *x, *y);
			world.print_item_count();
		}
	}
}

fn get_open_adjacent_cells() {
	println!("get_open_adjacent_cells()");
	
	let mut world = Grid::new(9, 9);
	
	let target = world.add_item("target", ItemType::Obstacle, 3, 3, 3, 3);
	let source = world.add_item("source", ItemType::Pather, 0, 0, 3, 3);
	
	let res = world.get_open_adjacent_cells(source, target);
	for (x, y) in res {
		world.move_item(source, x, y);
		world.print_item_count();
	}
}

fn get_open_cells() {
	let mut world = Grid::new(9, 9);
	
	world.add_item(0, ItemType::Obstacle, 3, 3, 3, 3);
	let res = world.get_open_cells(0, 0, 8, 8, 3);
	
	for (x, y) in res {		
		let id = world.add_item(0, ItemType::Pather, x, y, 3, 3);
		world.print_item_count();
		world.remove_item(id);
	}
}

fn query_point() {
	let mut world = Grid::new(9, 9);
	for i in 0 .. 9 {
		world.add_item(1, ItemType::Sensor, 0, 0, i+1, i+1);		
	}
	world.print_item_count();
	for i in 0 .. 9 {
		let res = world.query_point(i, i);
		println!("{i}, {i} contains {} items", res.len());		
	}
}

fn query_rect() {	
	let mut world = Grid::new(9, 9);
	
	for y in 0 .. 9 {
		for x in 0 .. 9 {
			world.add_item(1, ItemType::Sensor, x, y, 1, 1);
		}
	}
	
	world.print_item_count();
	
	for id in world.query_rect(2, 2, 6, 6) {
		world.remove_item(id);
	}
	
	world.print_item_count();
}

fn query_line() {
	let mut world = Grid::new(9, 9);
	for y in 0 .. 9 {
		for x in 0 .. 9 {
			world.add_item(1, ItemType::Sensor, x, y, 1, 1);
		}
	}
	
	world.add_item(1, ItemType::Pather, 0, 0, 9, 9);
	world.print_item_count();
	
	for id in world.query_line(0, 8, 8, 0) {
		world.remove_item(id);
	}
	
	world.print_item_count();
}

fn query_cells() {
	let mut world = Grid::new(9, 9);
	for y in 0 .. 9 {
		for x in 0 .. 9 {
			world.add_item(1, ItemType::Sensor, x, y, 1, 1);
		}
	}
	
	world.add_item(1, ItemType::Pather, 0, 0, 9, 9);
	world.print_item_count();
	
	let cells = vec![
		(0, 0), (4, 0), (8, 0), 
		(0, 4), (4, 4), (8, 4),
		(0, 8), (4, 8), (8, 8),
	];
	
	for id in world.query_cells(cells) {
		world.remove_item(id);
	}
	
	world.print_item_count();	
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
	let _ = world.add_item(String::from("Rock"), ItemType::Obstacle, 3, 3, 2, 4);
	
	world.print_item_count();
	world.print_clearance();
	
	let res = world.find_path(player_id, 10, 10);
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

fn _pathfinding_benchmark() {
	use std::time::Instant;
	
	let mut world = Grid::new(100, 100);
	
	for i in 1..10 {
		let mut y = 2;
		if i % 2 == 0 { y += 6; }
		world.add_item(0, ItemType::Obstacle, i * 10, y, 5, 90);
		world.add_item(0, ItemType::Obstacle, i * 10, y, 5, 90);
		world.add_item(0, ItemType::Obstacle, i * 10, y, 5, 90);
	}
	
	let id = world.add_item(1, ItemType::Pather, 0, 0, 3, 3);
	
	let now = Instant::now();
	let res = world.find_path(id, 99, 0);
	if let Some(path) = res {
		path.iter().for_each(|(x, y)| { world.add_item(2, ItemType::Sensor, *x, *y, 1, 1); });
		world.print_item_count();
	} else {
		println!("No path found!");
	}
	println!("Pathfinding took: {:?}", now.elapsed());
}