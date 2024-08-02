use macroquad::prelude::*;
use crate::{
    assets::Sprite,
    context::Context,
    utils::rect_centered,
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
    pub hitboxes: Vec<Rect>,
    pub ai: Ai,
	pub health: i32,
}

impl Enemy {
	pub fn new(id: usize, position: Vec2, ctx: &Context) -> Self {
        let data = &ctx.shmup_definitions.enemy_data[id];
        let sprite = ctx.assets.get_sprite(data.sprite_id);        
        let body = rect_centered(position, sprite.size(), None);
        let hitbox_mapping = |h: &Rect| rect_centered(position, h.size(), Some(h.point()));
		
		Self {
			sprite,
			body,
            hitboxes: data.hitboxes.iter().map(hitbox_mapping).collect(),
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
        self.body = rect_centered(self.body.center(), sprite.size(), None);
        self.sprite = sprite;
    }
}