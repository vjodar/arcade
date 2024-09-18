use macroquad::prelude::*;
use crate::{
    assets::Assets,
    draw::{
        Drawable,
        DrawType,
        DrawOrder,
    },
    common::Position,
    shmup::{
        ENEMY_LAYER,
        definitions::ShmupDefinitions,
        ai::Ai,
        Hitbox,
        Health,
    },
};

#[derive(Debug, Clone)]
pub struct EnemyData {
    pub sprite_id: &'static str,
    pub hitbox: Rect,
    pub ai_id: usize,
    pub health: i32,
}

impl EnemyData {
    pub fn new() -> Self {        
        Self {
            sprite_id: "shmup_enemy_00",
            hitbox: Rect::new(0.0, 0.0, 20.0, 20.0),
            ai_id: 0,
            health: 10,
        }
    }
}

pub type EnemyBundle = (
    Drawable,
    Position,
    Hitbox,
    Ai,
    Health,
);

pub struct Enemy;
impl Enemy {
	pub fn new(id: usize, position: Vec2, defs: &ShmupDefinitions, assets: &Assets) -> EnemyBundle {
		let data = &defs.enemy_data[id];
        let sprite = assets.get_sprite(data.sprite_id).flip_y(true);
		let ai = Ai::new(data.ai_id, position, defs);
		
		(
            Drawable::new(
                DrawType::Sprite(sprite),
                DrawOrder(ENEMY_LAYER, 0), // TODO
                Vec2::ZERO,
            ),
            Position(position),
            Hitbox(data.hitbox),
            ai,
            Health(data.health),
		)
	}
}