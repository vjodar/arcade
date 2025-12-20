use macroquad::math::{Rect, Vec2, vec2};

use crate::{
    draw::{ DrawOrder, Sprite },
	shmup::{
        DrawLayers, components::{Hitbox, Position, Velocity}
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

impl BulletSize {
    fn draw_order(self) -> Option<DrawOrder> {
        let layer = match self {
            BulletSize::Small => DrawLayers::BulletSmall,
            BulletSize::Medium => DrawLayers::BulletMedium,
            BulletSize::Large => DrawLayers::BulletLarge,
            BulletSize::Player => DrawLayers::BulletPlayer,
        };

        layer.order(0)
    }
}

impl EnemyBullet {
    pub const DAMAGE: i32 = 1;
}

// Entities
pub type EnemyBulletBundle = (
    EnemyBullet,
    Sprite,
    Option<DrawOrder>,
    Position,
    Velocity,
    BulletSize,
    Hitbox,
);
pub type PlayerBulletBundle = (
    PlayerBullet,
    Sprite,
    Option<DrawOrder>,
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
            params.sprite,
            params.size.draw_order(),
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
            params.sprite,
            params.size.draw_order(),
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