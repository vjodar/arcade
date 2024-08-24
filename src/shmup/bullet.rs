use macroquad::prelude::*;
use crate::shmup::*;

pub struct BulletSpawnParams {
    sprite: Sprite,
    size: BulletSize,
    position: Vec2,
    velocity: Vec2,
    is_enemy: bool,
}

pub struct Bullet;
impl Bullet {
    pub fn spawn_batch(world: &mut World, params: Vec<BulletSpawnParams>) {
        let bullets_iter = params.into_iter().map(|p| {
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