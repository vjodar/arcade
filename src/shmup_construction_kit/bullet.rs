use macroquad::prelude::*;
use hecs::World;
use crate::{
    utils::rect_centered,
    assets::Sprite,
	shmup_construction_kit::{
		Position,
		Velocity,
		Hitbox,
		IsEnemy,
		IsDead,
	},
};

#[derive(Copy, Clone, PartialEq)]
pub enum BulletSize {
    Small,
    Medium,
    Large,
    Player,
}

pub struct BulletSpawnParams {
    pub sprite: Sprite,
    pub size: BulletSize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub is_enemy: bool,
}

pub struct Bullet;
impl Bullet {
    pub fn spawn_batch(world: &mut World, params: &mut Vec<BulletSpawnParams>) {
        let bullets_iter = params.drain(..).map(|p| {
            let pos = p.position;
            let hitbox = match p.size {
                BulletSize::Small => rect_centered(pos, vec2(3.0, 3.0), None),
                BulletSize::Medium => rect_centered(pos, vec2(5.0, 5.0), None),
                BulletSize::Large => rect_centered(pos, vec2(6.0, 6.0), None),
                BulletSize::Player => rect_centered(pos, p.sprite.size(), None),
            };
            
            (
                p.sprite,
                Position(pos),
                Velocity(p.velocity),
                p.size,
                Hitbox(hitbox),
                IsEnemy(p.is_enemy),
                IsDead(false),
            )
        });
        
        world.spawn_batch(bullets_iter);
    }
}

// pub struct Bullet {
	// pub sprite: Sprite,
    // pub size: BulletSize,
	// pub body: Rect,
    // pub hitbox: Rect,
	// pub velocity: Vec2,	
	// pub is_enemy: bool,
	// pub is_dead: bool,
// }

// impl Bullet {
	// pub fn new(
        // sprite: Sprite,
        // size: BulletSize,
        // position: Vec2, 
        // velocity: Vec2, 
        // is_enemy: bool
    // ) -> Self {
		// let body = rect_centered(position, vec2(3.0, 3.0), None);
        // let hitbox = match size {
            // BulletSize::Small => rect_centered(position, vec2(3.0, 3.0), None),
            // BulletSize::Medium => rect_centered(position, vec2(5.0, 5.0), None),
            // BulletSize::Large => rect_centered(position, vec2(6.0, 6.0), None),
            // BulletSize::Player => rect_centered(position, sprite.size(), None),
        // };
		
		// Self {
			// sprite,
            // size,
			// body,
            // hitbox,
			// velocity,
			// is_enemy,
			// is_dead: false,
		// }
	// }
// }