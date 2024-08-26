use macroquad::prelude::*;
use crate::{
    assets::Sprite,
    context::Context,
    utils::rect_centered,
    shmup_construction_kit::{
		Position,
		Hitbox,
		Health,
        ai::Ai,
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
	Sprite,
	Position,
	Hitbox,
	Ai,
	Health,
);

pub struct Enemy;
impl Enemy {
	pub fn new(id: usize, position: Vec2, ctx: &Context) -> EnemyBundle {
		let data = &ctx.shmup_definitions.enemy_data[id];
        let sprite = ctx.assets.get_sprite(data.sprite_id).flip_y(true);
		let hitbox = rect_centered(position, data.hitbox.size(), Some(data.hitbox.point()));
		let ai = Ai::new(data.ai_id, position, ctx);
		
		(
			sprite,
			Position(position),
			Hitbox(hitbox),
			ai,
			Health(data.health),
		)
	}
}