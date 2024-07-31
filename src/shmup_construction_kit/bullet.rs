use macroquad::prelude::*;
use crate::assets::Sprite;

#[derive(Copy, Clone, PartialEq)]
pub enum BulletSize {
    Small,
    Medium,
    Large,
    Player,
}

pub struct Bullet {
	pub sprite: Sprite,
    pub size: BulletSize,
	pub body: Rect,
    pub hitbox: Rect,
	pub velocity: Vec2,	
	pub is_enemy: bool,
	pub is_dead: bool,
}

impl Bullet {
	pub fn new(
        sprite: Sprite,
        size: BulletSize,
        position: Vec2, 
        velocity: Vec2, 
        is_enemy: bool
    ) -> Self {
		let Vec2 { x, y } = position;
		let [w, h] = sprite.size().to_array();
		let body = Rect::new(x - w * 0.5, y - h * 0.5, w, h);
        let hitbox = match size {
            BulletSize::Small => Rect::new(0.0, 0.0, 3.0, 3.0),
            BulletSize::Medium => Rect::new(0.0, 0.0, 5.0, 5.0),
            BulletSize::Large => Rect::new(0.0, 0.0, 6.0, 6.0),
            BulletSize::Player => Rect::new(0.0, 0.0, 6.0, 6.0),
        };
		
		Self {
			sprite,
            size,
			body,
            hitbox,
			velocity,
			is_enemy,
			is_dead: false,
		}
	}
}