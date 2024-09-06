use macroquad::prelude::*;
use crate::{
    assets::Sprite,
    physics::{
        Position,
        Velocity,
    },
	shmup::{
		Hitbox,
		Despawn,
	},
};

pub struct BulletSpawnParams {
    pub sprite: Sprite,
    pub size: BulletSize,
    pub position: Vec2,
    pub velocity: Vec2,
}

// Components
#[derive(Copy, Clone, PartialEq)]
pub enum BulletSize {
    Small,
    Medium,
    Large,
    Player,
}
pub struct EnemyBullet;
pub struct PlayerBullet;
pub struct TunnelingVelocity(pub Vec2);

// Entities
pub type EnemyBulletBundle = (
    EnemyBullet,
    Sprite,
    Position,
    Velocity,
    BulletSize,
    Hitbox,
    Despawn,
);
pub type PlayerBulletBundle = (
    PlayerBullet,
    Sprite,
    Position,
    TunnelingVelocity,
    BulletSize,
    Hitbox,
    Despawn,
);

impl From<BulletSpawnParams> for EnemyBulletBundle {
    fn from(params: BulletSpawnParams) -> Self {
        let hitbox = new_hitbox(&params);
        (
            EnemyBullet,
            params.sprite,
            Position(params.position),
            Velocity(params.velocity),
            params.size,
            Hitbox(hitbox),
            Despawn(false),
        )
    }
}

impl From<BulletSpawnParams> for PlayerBulletBundle {
    fn from(params: BulletSpawnParams) -> Self {
        let hitbox = new_hitbox(&params);
        (
            PlayerBullet,
            params.sprite,
            Position(params.position),
            TunnelingVelocity(params.velocity),
            params.size,
            Hitbox(hitbox),
            Despawn(false),
        )
    }
}

fn new_hitbox(params: &BulletSpawnParams) -> Rect {
    let size = params.sprite.size() - match params.size {
        BulletSize::Small => vec2(2.0, 2.0),
        BulletSize::Medium => vec2(4.0, 4.0),
        BulletSize::Large => vec2(4.0, 4.0),
        BulletSize::Player => Vec2::ZERO,
    };
    Rect::new(0.0, 0.0, size.x, size.y).offset(size * -0.5) 
}