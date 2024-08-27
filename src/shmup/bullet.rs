use macroquad::prelude::*;
use hecs::World;
use crate::{
    assets::Sprite,
	shmup::{
		Position,
		Velocity,
		Hitbox,
		Despawn,
	},
};

pub struct BulletSpawnParams {
    pub sprite: Sprite,
    pub size: BulletSize,
    pub position: Vec2,
    pub velocity: Vec2,
    pub is_enemy: bool,
}

// Components
#[derive(Copy, Clone, PartialEq)]
pub enum BulletSize {
    Small,
    Medium,
    Large,
    Player,
}
pub struct IsEnemyBullet(pub bool);

// Entity
pub type BulletBundle = (
    Sprite,
    Position,
    Velocity,
    BulletSize,
    Hitbox,
    IsEnemyBullet,
    Despawn,
);

pub struct Bullet;
impl Bullet {
    pub fn new(params: BulletSpawnParams) -> BulletBundle {
        let pos = params.position;
        let hitbox = {
            let size = params.sprite.size() - match params.size {
                BulletSize::Small => vec2(2.0, 2.0),
                BulletSize::Medium => vec2(4.0, 4.0),
                BulletSize::Large => vec2(4.0, 4.0),
                BulletSize::Player => Vec2::ZERO,
            };
            Rect::new(0.0, 0.0, size.x, size.y).offset(size * -0.5)            
        };
        
        (
            params.sprite,
            Position(pos),
            Velocity(params.velocity),
            params.size,			
            Hitbox(hitbox),
            IsEnemyBullet(params.is_enemy),
            Despawn(false),
        )
    }
    
    pub fn spawn_batch(world: &mut World, params: &mut Vec<BulletSpawnParams>) {
        world.spawn_batch(params.drain(..).map(Self::new));
    }
}