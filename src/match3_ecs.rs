use macroquad::prelude::*;
use crate::{
    Context,
};

const GRID_W: i32 = 5;
const GRID_H: i32 = 5;
const GRID_SIZE: usize = (GRID_W * GRID_H) as usize;
const PIECE_SIZE: f32 = 10.0;

// Returns the index of the element in the flat array given its grid position 
fn to_array_index(x: i32, y: i32) -> usize {
	return (x + y * GRID_W) as usize;
}

// Returns the board position of a Piece given its index in the pieces array
fn to_grid_position(index: usize) -> (i32, i32) {
	let i = index as i32;
	return (i % GRID_W, i / GRID_W);
}

// Returns the screen position of a Piece given its index in pieces array 
fn to_screen_pos(index: usize) -> (f32, f32) {
	let (bx, by) = to_grid_position(index);
	let mut sx = bx as f32 * PIECE_SIZE * 2.0 + PIECE_SIZE;
	let sy = by as f32 * PIECE_SIZE * 1.5 + PIECE_SIZE;
    if by % 2 == 0 { sx += PIECE_SIZE }
	return (sx, sy);
} 

pub struct Match3 {
    
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {
        // let mut hex_grid = [None; GRID_SIZE];
        
        Self {
            // hex_grid,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        let Color { r, g, b, .. } = RED;
        let c = Color::new(r, g, b, 0.5);
        for i in 0..GRID_SIZE {
            let (x, y) = to_screen_pos(i);
            draw_poly_lines(x, y, 6, PIECE_SIZE, 90.0_f32.to_radians(), 1.0, c, None);
        }
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

// mod components {
    // pub use macroquad::color::colors;
    // pub use crate::{
        // common::{ Position, },
    // };
    
    // pub struct Grid(pub i32, pub i32);
// }

// mod entities {
    // use macroquad::prelude::{
        // vec2,
    // };
    // use crate::Context;
    // use super::components::*;
    
    // pub fn spawn_piece(ctx: &mut Context) {
        // let piece = (
            // Position(vec2(100.0, 100.0)),
            // colors::WHITE,
            // Grid(0, 0),
        // );
        
        // ctx.world.spawn(piece);
    // }
// }

// mod systems {
    
// }