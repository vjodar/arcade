use macroquad::prelude::*;
use crate::{
    utils::rect_centered,
    assets::Sprite,
};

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
		let body = rect_centered(position, vec2(3.0, 3.0), None);
        let hitbox = match size {
            BulletSize::Small => rect_centered(position, vec2(3.0, 3.0), None),
            BulletSize::Medium => rect_centered(position, vec2(5.0, 5.0), None),
            BulletSize::Large => rect_centered(position, vec2(6.0, 6.0), None),
            BulletSize::Player => rect_centered(position, vec2(6.0, 6.0), None),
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