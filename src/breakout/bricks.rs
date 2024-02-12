mod brick;

use macroquad::prelude::*;
use brick::{BRICK_WIDTH, BRICK_HEIGHT, Brick};

const GRID_WIDTH: i32 = 8;
const GRID_HEIGHT: i32 = 4;

fn new_brick_grid() -> Vec<Brick> {
	let capacity = GRID_WIDTH * GRID_HEIGHT;
	let mut grid = Vec::with_capacity(capacity as usize);
	
	let padding = 40.; // testing
	for i in 0 .. capacity {
		let x = (i % GRID_WIDTH) as f32 * BRICK_WIDTH + padding;
		let y = (i / GRID_WIDTH) as f32 * BRICK_HEIGHT + padding; 
		grid.push(Brick::new(x, y));
	}
	
	grid 
}

pub struct Bricks {
	grid: Vec<Brick>,
}

impl Bricks {
	pub fn new() -> Self {
		let grid = new_brick_grid();
		
		Self { grid }
	}
	
	pub fn update(&mut self) {
		self.grid.iter_mut().for_each(|brick| brick.update());
	}
	
	pub fn draw(&self) {
		self.grid.iter().for_each(|brick| brick.draw());
	}
	
	// Returns an iterator over all active bricks
	pub fn iter_mut(&mut self) -> std::slice::IterMut<Brick> {
		self.grid.iter_mut()
	}
}