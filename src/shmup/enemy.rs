use macroquad::math::{Rect, Vec2};

use crate::{
    assets::Assets,
    draw::{ DrawOrder, Sprite },
    shmup::{
        DrawLayers, ai::Ai, components::{Health, Hitbox, Position}, definitions::ShmupDefinitions
    },
};

#[derive(Debug, Clone)]
pub struct EnemyBaseData {
    pub sprite_id: &'static str,
    pub hitbox: Rect,
    pub ai_id: usize,
    pub health: i32,
}

impl EnemyBaseData {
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
    Sprite,
    Option<DrawOrder>,
    Position,
    Hitbox,
    Ai,
    Health,
);

pub struct Enemy;
impl Enemy {
	pub fn new(
        id: usize, 
        position: Vec2, 
        defs: &ShmupDefinitions, 
        assets: &Assets,
        sort_order: u32,
    ) -> EnemyBundle {
		let data = &defs.enemy_base_data[id];
        let sprite = assets.get_sprite(data.sprite_id).flip_y(true);
		let ai = Ai::new(data.ai_id, position, defs);
        let spawn_position = position + ai.spawn_offset;
		
		(
            sprite,
            DrawLayers::Enemy.order(sort_order),
            Position(spawn_position),
            Hitbox(data.hitbox),
            ai,
            Health(data.health),
		)
	}
}