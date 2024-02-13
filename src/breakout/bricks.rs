mod brick;

use macroquad::prelude::*;
use brick::{BRICK_WIDTH, BRICK_HEIGHT, Brick};

const GRID_WIDTH: i32 = 8;
const GRID_HEIGHT: i32 = 4;
const GRID_BORDER: f32 = 14.;
const GRID_PADDING: f32 = 14.;

fn new_brick_grid() -> Vec<Brick> {
	let capacity = GRID_WIDTH * GRID_HEIGHT;
	let mut grid = Vec::with_capacity(capacity as usize);
	
	for i in 0 .. capacity {
		let gx = (i % GRID_WIDTH) as f32;
		let gy = (i / GRID_WIDTH) as f32;
		let x = GRID_BORDER + gx * BRICK_WIDTH + gx * GRID_PADDING;
		let y = GRID_BORDER + gy * BRICK_HEIGHT + gy * GRID_PADDING; 
		grid.push(Brick::new(x, y));
	}
	
	grid 
}

pub struct Bricks {
	pub grid: Vec<Brick>,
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
}