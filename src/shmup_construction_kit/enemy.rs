use macroquad::prelude::*;
use crate::{
    assets::SHMUP_ENEMY_TEXTURES,
    TEXTURE_SCALE,
    context::Context,
    shmup_construction_kit::{
        ai::{ Ai, AiState },
        bullet::Bullet,
    },
};

#[derive(Debug, Clone)]
pub struct EnemyData {
    pub texture_id: &'static str,
    pub hitboxes: Vec<Rect>,
    pub ai_id: usize,
    pub health: i32,
}

impl EnemyData {
    pub fn new() -> Self {        
        Self {
            texture_id: SHMUP_ENEMY_TEXTURES[0],
            hitboxes: vec![Self::new_hitbox()],
            ai_id: 0,
            health: 10,
        }
    }
    
    pub fn new_hitbox() -> Rect {
        let Vec2 { x: w, y: h } = 10.0 * TEXTURE_SCALE;
        Rect::new(0.0, 0.0, w, h)
    }
}

pub struct Enemy {
	pub texture: Texture2D,	
	pub body: Rect,
	pub velocity: Vec2,	
    pub hitboxes: Vec<Rect>,
    pub ai: Ai,
	pub health: i32,
}

impl Enemy {
	pub fn new(id: usize, position: Vec2, ctx: &Context) -> Self {
        let data = &ctx.shmup_definitions.enemy_data[id];
        let texture = ctx.assets.get_texture(data.texture_id);        
        let body = create_texture_body(&texture, position);
		
		Self {
			texture,
			body,
			velocity: vec2(0.0, 0.0),			
            hitboxes: data.hitboxes.iter().map(|r| r.offset(r.size() * -0.5)).collect(),
            ai: Ai::new(data.ai_id, position, ctx),
			health: data.health,
		}
	}
    
    pub fn update(
        &mut self, 
        player_position: Vec2,
        ctx: &Context,
        bullets_vec: &mut Vec<Bullet>
    ) -> bool {
        self.ai.update(&mut self.body, player_position, ctx, bullets_vec);
        match self.ai.state {
            AiState::Complete => false,
            _ => true,
        }
    }
    
    // Used to change texture in shmup_construction_kit
    pub fn set_texture(&mut self, texture: Texture2D) {
        self.body = create_texture_body(&texture, self.body.center());
        self.texture = texture;
    }
}

// Returns a texture and a scaled target rect centered on given position 
fn create_texture_body(texture: &Texture2D, position: Vec2) -> Rect {
    let Vec2 { x, y } = position;
    let Vec2 { x: w, y: h } = texture.size() * TEXTURE_SCALE;
    Rect::new(x - w * 0.5, y - h * 0.5, w, h)
}