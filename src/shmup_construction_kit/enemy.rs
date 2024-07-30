use macroquad::prelude::*;
use crate::{
    assets::Sprite,
    context::Context,
    shmup_construction_kit::{
        ai::{ Ai, AiState },
        bullet::Bullet,
    },
};

#[derive(Debug, Clone)]
pub struct EnemyData {
    pub sprite_id: &'static str,
    pub hitboxes: Vec<Rect>,
    pub ai_id: usize,
    pub health: i32,
}

impl EnemyData {
    pub fn new() -> Self {        
        Self {
            sprite_id: "shmup_enemy_00",
            hitboxes: vec![Self::new_hitbox()],
            ai_id: 0,
            health: 10,
        }
    }
    
    pub fn new_hitbox() -> Rect {
        Rect::new(0.0, 0.0, 20.0, 20.0)
    }
}

pub struct Enemy {
	pub sprite: Sprite,	
	pub body: Rect,
	pub velocity: Vec2,	
    pub hitboxes: Vec<Rect>,
    pub ai: Ai,
	pub health: i32,
}

impl Enemy {
	pub fn new(id: usize, position: Vec2, ctx: &Context) -> Self {
        let data = &ctx.shmup_definitions.enemy_data[id];
        let sprite = ctx.assets.get_sprite(data.sprite_id);        
        let body = create_sprite_body(&sprite, position);
		
		Self {
			sprite,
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
    
    // Used to change sprites in shmup_construction_kit
    pub fn set_sprite(&mut self, sprite: Sprite) {
        self.body = create_sprite_body(&sprite, self.body.center());
        self.sprite = sprite;
    }
}

fn create_sprite_body(sprite: &Sprite, position: Vec2) -> Rect {
    let Vec2 { x, y } = position;
    let [w, h] = sprite.size().to_array();
    Rect::new(x - w * 0.5, y - h * 0.5, w, h)
}