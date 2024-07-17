use macroquad::prelude::*;
use crate::TEXTURE_SCALE;

#[derive(Copy, Clone, PartialEq)]
pub enum BulletSize {
    Small,
    Medium,
    Large,
}

pub struct Bullet {
	pub texture: Texture2D,
    pub size: BulletSize,
	pub body: Rect,
	pub velocity: Vec2,	
	pub is_enemy: bool,
	pub is_dead: bool,
}

impl Bullet {
	pub fn new(
        texture: Texture2D,
        size: BulletSize,
        position: Vec2, 
        velocity: Vec2, 
        is_enemy: bool
    ) -> Self {
		let Vec2 { x, y } = position;
		let Vec2 { x: w, y: h } = texture.size() * TEXTURE_SCALE;
		let body = Rect::new(x - w * 0.5, y - h * 0.5, w, h);
		
		Self {
			texture,
            size,
			body,
			velocity,
			is_enemy,
			is_dead: false,
		}
	}
}