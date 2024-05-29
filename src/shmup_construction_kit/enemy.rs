use macroquad::prelude::*;
use crate::{
    assets::SHMUP_ENEMY_TEXTURES,
    TEXTURE_SCALE,
    get_texture,
    shmup_construction_kit::{
        definitions,
        bullet_pattern::BulletPattern,
		movement_ai::MovementAi,
    },
};

#[derive(Debug, Clone)]
pub struct EnemyData {
    pub texture_id: &'static str,
    pub bullet_pattern_id: usize,
    pub hitboxes: [Option<Rect>; Self::HITBOX_LIMIT],
	pub movement_ai_id: usize,
    pub health: i32,
}

impl EnemyData {
    pub const HITBOX_LIMIT: usize = 5;
    
    pub fn new() -> Self {
        let mut hitboxes: [Option<Rect>; Self::HITBOX_LIMIT] = Default::default();
        hitboxes[0] = Self::new_hitbox();
        
        Self {
            texture_id: SHMUP_ENEMY_TEXTURES[0],
            bullet_pattern_id: 0,
			movement_ai_id: 0,
            hitboxes,
            health: 10,
        }
    }
    
    pub fn new_hitbox() -> Option<Rect> {
        let Vec2 { x: w, y: h } = 10.0 * TEXTURE_SCALE;
        Some(Rect::new(0.0, 0.0, w, h))
    }
}

pub struct Enemy {
	pub texture: Texture2D,	
	pub body: Rect,
	pub velocity: Vec2,	
    pub bullet_pattern: BulletPattern,
    pub hitboxes: Vec<Rect>,
	pub movement_ai: MovementAi,
	pub health: i32,
}

impl Enemy {
	pub fn new(data: &EnemyData, position: Vec2) -> Self {
        let texture = get_texture(data.texture_id);
		let Vec2 { x, y } = position;
		let Vec2 { x: w, y: h } = texture.size() * TEXTURE_SCALE;
		let body = Rect::new(x - w * 0.5, y - h * 0.5, w, h);
        let pattern_data = &definitions::BULLET_PATTERNS[data.bullet_pattern_id];
        let bullet_pattern = BulletPattern::new(pattern_data);
        let hitboxes = data.hitboxes
            .iter()
            .filter_map(|e| e.as_ref())
            .map(|r| r.offset(r.size() * -0.5))
            .collect();
		let movement_ai = MovementAi::new(&definitions::MOVEMENT[data.movement_ai_id], position);
		
		Self {
			texture,
			body,
			velocity: vec2(0.0, 0.0),			
            bullet_pattern,
            hitboxes,
			movement_ai,
			health: data.health,
		}
	}
}