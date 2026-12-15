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
    components::{Position, Hitbox, Health, SpawnInvulnerability, Death, DyingExplosions}, 
}; 

#[derive(Debug, Clone, Copy)]
pub struct DyingExplosionsData {
    pub emitter: EmitterName,
    pub interval: f32,
    pub duration: f32,
}

impl DyingExplosionsData {
    pub fn new() -> Self {
        Self {
            emitter: EmitterName::ShmupExplosionSmall,
            interval: 0.1,
            duration: 1.0,
        }
    }
}

impl Into<DyingExplosions> for DyingExplosionsData {
    fn into(self) -> DyingExplosions {
        DyingExplosions {
            emitter: self.emitter,
            interval: TimerBuilder::new(self.interval).build(),
            duration: TimerBuilder::new(self.duration).build(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EnemyBaseData {
    pub sprite_id: &'static str,
    pub hitbox: Rect,
    pub health: f32,
    pub final_explosion: EmitterName,
    pub dying_explosions: Option<DyingExplosionsData>,
    pub death_score: u16,
}

impl EnemyBaseData {
    pub fn new() -> Self {        
        Self {
            sprite_id: "shmup_enemy_00",
            hitbox: Rect::new(0.0, 0.0, 20.0, 20.0),
            health: 1.0,
            final_explosion: EmitterName::ShmupExplosionSmall,
            dying_explosions: None,
            death_score: 10,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EnemyData {
    pub enemy_base_id: usize,
    pub ai_id: usize,
}

pub type EnemyBundle = (
    Sprite,
    Option<DrawOrder>,
    Position,
    Hitbox,
    Ai,
    Health,
    SpawnInvulnerability,
    Death,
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
		let EnemyData { enemy_base_id, ai_id } = defs.enemy_data[id];
        let base_data = &defs.enemy_base_data[enemy_base_id];
        let sprite = assets.get_sprite(base_data.sprite_id).with_flip_y(true);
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
            Death {
                is_dead: false,
                final_explosion: base_data.final_explosion,
                dying_explosions: base_data.dying_explosions.map(Into::into),
                score: base_data.death_score,
            },
        )
	}

    // Create an enemy directly from base data with default AI.
    // Used for preview enemy when editing EnemyBaseData in Construction Kit.
    pub fn from_base_data(
        base_data_id: usize, 
        position: Vec2,
        defs: &ShmupDefinitions,
        assets: &Assets,        
    ) -> impl hecs::Bundle + use<> {
        let base_data = &defs.enemy_base_data[base_data_id];
        let sprite = assets.get_sprite(base_data.sprite_id).with_flip_y(true);
		
		(
            sprite,
            DrawLayers::Enemy.order(0),
            Position(position),
            Hitbox(base_data.hitbox),
            Health(base_data.health),
		)
    }
}