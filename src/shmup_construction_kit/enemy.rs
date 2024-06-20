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
    pub hitboxes: [Option<Rect>; Self::HITBOX_LIMIT],
    pub ai_id: usize,
    pub health: i32,
}

impl EnemyData {
    pub const HITBOX_LIMIT: usize = 5;
    
    pub fn new() -> Self {
        let mut hitboxes: [Option<Rect>; Self::HITBOX_LIMIT] = Default::default();
        hitboxes[0] = Self::new_hitbox();
        
        Self {
            texture_id: SHMUP_ENEMY_TEXTURES[0],
            hitboxes,
            ai_id: 0,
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
    pub hitboxes: Vec<Rect>,
    pub ai: EnemyAi,
	pub health: i32,
}

impl Enemy {
	pub fn new(id: usize, position: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.enemy_data[id];
        let (texture, body) = create_texture_body(data.texture_id, position);
        let hitboxes = data.hitboxes
            .iter()
            .filter_map(|e| e.map(|r| r.offset(r.size() * -0.5)))
            .collect();
        let ai = EnemyAi::new(data.ai_id, position, definitions);
		
		Self {
			texture,
			body,
			velocity: vec2(0.0, 0.0),			
            hitboxes,
            ai,
			health: data.health,
		}
	}
    
    // Used to change texture in shmup_construction_kit
    pub fn set_texture(&mut self, texture_id: &'static str) {
        (self.texture, self.body) = create_texture_body(texture_id, self.body.center());
    }
}

#[derive(Debug, Clone)]
pub struct AiData {
    pub looping: bool,
    pub cycles: [Option<(usize, usize)>; Self::CYCLE_MAX],
}

impl AiData {
    const CYCLE_MAX: usize = 5;
    
    pub fn new() -> Self { 
        let mut ai = Self {
            looping: false,
            cycles: Default::default(),
        };
        
        ai.cycles[0] = Some((0, 0));
        
        ai
    }
}

pub struct EnemyAi {
    pub movement_pattern: MovementPattern,
    pub bullet_pattern: BulletPattern,
    looping: bool,
    open: Vec<(MovementPattern, BulletPattern)>,
	closed: Vec<(MovementPattern, BulletPattern)>,
}

impl EnemyAi {
    pub fn new(id: usize, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let data = &definitions.ai_data[id];
		let mut ai_pairs = data.cycles.iter().rev().filter_map(|o| o.map(|(m_id, b_id)| (
			MovementPattern::new(m_id, spawn, definitions),
			BulletPattern::new(b_id, definitions),	
		)));
        let looping = data.looping;
		let (movement_pattern, bullet_pattern) = ai_pairs.next().unwrap();
		let open: Vec<_> = ai_pairs.collect();
		let closed = Vec::with_capacity(open.len());
		
		Self {
            movement_pattern,
            bullet_pattern,
            looping,
			open,
			closed,
		}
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