use macroquad::prelude::*;
use crate::{
    draw::{
        Sprite,
        Drawable,
        DrawType,
        DrawOrder,
    },
    common::{
        Position,
        Velocity,
    },
	shmup::{
        PLAYER_BULLET_LAYER,
        LARGE_BULLET_LAYER,
        MEDIUM_BULLET_LAYER,
        SMALL_BULLET_LAYER,
		Hitbox,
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
    Drawable,
    Position,
    Velocity,
    BulletSize,
    Hitbox,
);
pub type PlayerBulletBundle = (
    PlayerBullet,
    Drawable,
    Position,
    TunnelingVelocity,
    BulletSize,
    Hitbox,
);

impl From<BulletSpawnParams> for EnemyBulletBundle {
    fn from(params: BulletSpawnParams) -> Self {
        let hitbox = new_bullet_hitbox(&params);
        (
            EnemyBullet,
            Drawable::new(
                DrawType::Sprite(params.sprite),
                DrawOrder(
                    match params.size {
                        BulletSize::Small => SMALL_BULLET_LAYER,
                        BulletSize::Medium => MEDIUM_BULLET_LAYER,
                        BulletSize::Large => LARGE_BULLET_LAYER,
                        BulletSize::Player => unreachable!(),
                    },
                    0, // TODO
                ),
                Vec2::ZERO,
            ),
            Position(params.position),
            Velocity(params.velocity),
            params.size,
            Hitbox(hitbox),
        )
    }
}

impl From<BulletSpawnParams> for PlayerBulletBundle {
    fn from(params: BulletSpawnParams) -> Self {
        let hitbox = new_bullet_hitbox(&params);
        (
            PlayerBullet,
            Drawable::new(
                DrawType::Sprite(params.sprite),
                DrawOrder(PLAYER_BULLET_LAYER, 0), // TODO
                Vec2::ZERO,
            ),
            Position(params.position),
            TunnelingVelocity(params.velocity),
            params.size,
            Hitbox(hitbox),
        )
    }
}

fn new_bullet_hitbox(params: &BulletSpawnParams) -> Rect {
    let size = params.sprite.size() - match params.size {
        BulletSize::Small => vec2(2.0, 2.0),
        BulletSize::Medium => vec2(4.0, 4.0),
        BulletSize::Large => vec2(4.0, 4.0),
        BulletSize::Player => Vec2::ZERO,
    };
    Rect::new(0.0, 0.0, size.x, size.y).offset(size * -0.5) 
}