use macroquad::prelude::{
    is_key_pressed,
    KeyCode::{ Backspace },
    Vec2,
};
use crate::{
    Context,
};

pub struct Breakout {}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        new_brick_grid(ctx, 0);
        
		Self {}
	}
	
	pub fn update(&mut self) -> Option<&'static str> {
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}

const GRID_W: usize = 11;
const GRID_H: usize = 13;
const GRID_SIZE: usize = GRID_W * GRID_H;

const BRICK_W: f32 = 12.0;
const BRICK_H: f32 = 6.0;
const WALL_TO_BRICK_SPACE: f32 = 4.0;
const BRICK_TO_BRICK_SPACE: f32 = 1.0;

const BRICK_GRIDS: &[&'static str] = &[
    "
        ...........
        0123.......
        ...........
    ",
    "goodbye",
];

fn new_brick_grid(_ctx: &mut Context, level: usize) {
    BRICK_GRIDS[level]
        .chars()
        .filter_map(|c| match c {
            '.' => Some(None),
            _ => c.to_digit(10).map(|i| Some(i as usize)),
        })
        .take(GRID_SIZE)
        .enumerate()
        .map(|(i, b)| (to_pos(i), b))
        .for_each(|(pos, b)| println!("{pos:?}, {b:?}"));
        // .map(|(i, b)| match b {
            // Some(i) => {}, // create the brick
            // None => {}, // empty space
        // });
}

fn to_pos(i: usize) -> Vec2 {
    let gx = (i % GRID_W) as f32;
    let gy = (i / GRID_W) as f32;
    let x = gx * (BRICK_W + BRICK_TO_BRICK_SPACE);
    let y = gy * (BRICK_H + BRICK_TO_BRICK_SPACE);
    WALL_TO_BRICK_SPACE + Vec2 { x, y }
}