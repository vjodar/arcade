use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	breakout_ecs::{
		components::*,
	}
};

pub struct Brick {
	collider: Rect,
	health: i32,
	color: Color,
}

impl Brick {
	pub fn new() -> Self {
		let collider = Rect::new(0.0, 0.0, 1.0, 1.0);
		
		return Self {
			collider,
			health: 1,
			color: WHITE,
		}
	}
}