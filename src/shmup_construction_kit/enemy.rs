use macroquad::prelude::*;
use crate::{
    assets::SHMUP_ENEMY_TEXTURES,
    TEXTURE_SCALE,
    get_texture,
    shmup_construction_kit::{
        ShmupDefinitions,
        bullet_pattern::BulletPattern,
		movement_pattern::MovementPattern,
    },
};

#[derive(Debug, Clone)]
pub struct EnemyData {
    pub texture_id: &'static str,
    pub bullet_pattern_id: usize,
    pub hitboxes: [Option<Rect>; Self::HITBOX_LIMIT],
	pub movement_pattern_id: usize,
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
			movement_pattern_id: 0,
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
	pub movement_pattern: MovementPattern,
	pub health: i32,
}

impl Enemy {
	pub fn new(id: usize, position: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.enemy_data[id];
        let (texture, body) = create_texture_body(data.texture_id, position);
        let bullet_pattern = BulletPattern::new(data.bullet_pattern_id, definitions);
        let hitboxes = data.hitboxes
            .iter()
            .filter_map(|e| e.as_ref())
            .map(|r| r.offset(r.size() * -0.5))
            .collect();
		let movement_pattern = MovementPattern::new(data.movement_pattern_id, position, definitions);
		
		Self {
			texture,
			body,
			velocity: vec2(0.0, 0.0),			
            bullet_pattern,
            hitboxes,
			movement_pattern,
			health: data.health,
		}
	}
    
    // Used to change texture in shmup_construction_kit
    pub fn set_texture(&mut self, texture_id: &'static str) {
        (self.texture, self.body) = create_texture_body(texture_id, self.body.center());
    }
}

// Returns a texture and a scaled target rect centered on given position 
fn create_texture_body(texture_id: &'static str, position: Vec2) -> (Texture2D, Rect) {
    let texture = get_texture(texture_id);
    let Vec2 { x, y } = position;
    let Vec2 { x: w, y: h } = texture.size() * TEXTURE_SCALE;
    let body = Rect::new(x - w * 0.5, y - h * 0.5, w, h);
    (texture, body)
}