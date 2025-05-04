use macroquad::prelude::{
    is_key_pressed,
    KeyCode::{ Backspace },
};
use crate::{
    Context,
};

pub struct Breakout {}

impl Breakout {
	pub fn new(_ctx: &mut Context) -> Self {
		Self {}
	}
	
	pub fn update(&mut self) -> Option<&'static str> {
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}