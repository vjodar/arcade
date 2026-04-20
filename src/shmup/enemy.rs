use macroquad::math::{Rect, Vec2};
use crate::{
    assets::Assets, 
    draw::{ DrawOrder, Sprite }, 
    particles::emitters::EmitterName, 
    utils::{Timer, TimerBuilder},
};
use super::{
    definitions::ShmupDefinitions,
    DrawLayers, 
    ai::Ai, 
    components::{Position, Hitbox, Health, SpawnInvulnerability, DeathParticle, Boss}, 
}; 

#[derive(Debug, Clone)]
pub struct EnemyBaseData {
    pub sprite_id: &'static str,
    pub hitbox: Rect,
    pub health: f32,
    pub death_particle: EmitterName,
}

impl EnemyBaseData {
    pub fn new() -> Self {        
        Self {
            sprite_id: "shmup_enemy_00",
            hitbox: Rect::new(0.0, 0.0, 20.0, 20.0),
            health: 1.0,
            death_particle: EmitterName::ShmupExplosionSmall,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EnemyData {
    pub enemy_base_id: usize,
    pub ai_id: usize,
    pub is_boss: bool,
}

pub type EnemyBundle = (
    Sprite,
    Option<DrawOrder>,
    Position,
    Hitbox,
    Ai,
    Health,
    SpawnInvulnerability,
    DeathParticle,
    Boss,
);

pub struct Enemy;
impl Enemy {
    const SPAWN_INVULNERABILITY_TIMER: Timer = TimerBuilder::new(0.2).build();

	pub fn new(
        id: usize, 
        position: Vec2, 
        defs: &ShmupDefinitions, 
        assets: &Assets,
        sort_order: u32,
    ) -> EnemyBundle {
		let EnemyData { enemy_base_id, ai_id, is_boss } = defs.enemy_data[id];
        let base_data = &defs.enemy_base_data[enemy_base_id];
        let sprite = assets.get_sprite(base_data.sprite_id).flip_y(true);
		let ai = Ai::new(ai_id, position, defs);
        let spawn_position = position + ai.spawn_offset;
		
		(
            sprite,
            DrawLayers::Enemy.order(sort_order),
            Position(spawn_position),
            Hitbox(base_data.hitbox),
            ai,
            Health(base_data.health),
            SpawnInvulnerability(Self::SPAWN_INVULNERABILITY_TIMER),
            DeathParticle(base_data.death_particle),
            Boss(is_boss),
		)
	}

    // Create an enemy directly from base data with default AI.
    // Used for preview enemy when editing EnemyBaseData in Construction Kit.
    pub fn from_base_data(
        base_data_id: usize, 
        position: Vec2,
        defs: &ShmupDefinitions,
        assets: &Assets,        
    ) -> impl hecs::Bundle {
        let base_data = &defs.enemy_base_data[base_data_id];
        let sprite = assets.get_sprite(base_data.sprite_id).flip_y(true);
		
		(
            sprite,
            DrawLayers::Enemy.order(0),
            Position(position),
            Hitbox(base_data.hitbox),
            Health(base_data.health),
		)
    }
}