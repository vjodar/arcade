use macroquad::prelude::*;
use crate::TEXTURE_SCALE;

#[derive(PartialEq, Eq, Copy, Clone, Debug)]
pub enum Class {
	Player,
	Enemy,
}

pub struct Bullet {
	pub sprite: Texture2D,
	pub body: Rect,
	pub velocity: Vec2,	
	pub class: Class,
	pub is_dead: bool,
}

impl Bullet {
	pub fn new(sprite: Texture2D, position: Vec2, velocity: Vec2, class: Class) -> Self {
		let Vec2 { x, y } = position;
		let Vec2 { x: w, y: h } = sprite.size() * TEXTURE_SCALE;
		let body = Rect::new(x - w * 0.5, y - h * 0.5, w, h);
		
		Self {
			sprite,
			body,
			velocity,
			class,
			is_dead: false,
		}
	}
}