mod consts;
mod components;
mod entities;
mod systems;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::{ Backspace },
};
use crate::{
    Context,
};

pub struct Breakout {}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_brick_grid(ctx, 0);        
        entities::spawn_ball_main(ctx);
        entities::spawn_paddle(ctx);
        entities::spawn_walls(ctx);
        
		Self {}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
        systems::update(ctx);        
        systems::draw(ctx);
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}