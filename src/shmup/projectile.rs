use macroquad::prelude::*;

#[derive(PartialEq, Eq)]
pub enum Class {
	Player,
	Enemy,
}

pub struct Projectile {
	pub sprite: Texture2D,
	pub body: Rect,
	pub velocity: Vec2,	
	pub class: Class,
	pub is_dead: bool,
}

impl Projectile {		
	pub fn new(sprite: Texture2D, position: Vec2, speed: f32, angle: f32, class: Class) -> Self {
		let velocity = Vec2::from_angle(angle) * vec2(speed, speed);
		let Vec2 { x, y } = position;
		let size = 10.0;
		let body = Rect::new(x - size * 0.5, y - size * 0.5, size, size);
		
		Self {
			sprite,
			body,
			velocity,
			class,
			is_dead: false,
		}
	}
}