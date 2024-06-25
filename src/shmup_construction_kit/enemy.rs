use macroquad::prelude::*;
use crate::{
    assets::SHMUP_ENEMY_TEXTURES,
    TEXTURE_SCALE,
    get_texture,
    utils::{ Timer, TimerResult },
    shmup_construction_kit::{
        ShmupDefinitions,
        bullet::Bullet,
        bullet_pattern::BulletPattern,
		movement_pattern::MovementPattern,
    },
};

#[derive(Debug, Clone)]
pub enum MovementAiData {
    MovementPatternId(usize),
    MovementHold(f32),
}

#[derive(Debug, Clone)]
pub enum BulletAiData {
    BulletPatternId(usize),
    BulletHold,
}

#[derive(Debug, Clone, Default)]
pub struct AiData {
    pub looping: bool,
    pub cycles: [Option<(MovementAiData, BulletAiData)>; Self::AI_CYCLE_LIMIT],
}

impl AiData {
    const AI_CYCLE_LIMIT: usize = 5;
    
    pub fn new() -> Self {
        let mut ai: Self = Default::default();
        ai.cycles.first_mut().map(|o| *o = Self::new_cycle());
        ai
    }
    
    pub fn new_cycle() -> Option<(MovementAiData, BulletAiData)> {
        Some((MovementAiData::MovementHold(1.0), BulletAiData::BulletHold))
    }
}

#[derive(Debug, Clone)]
pub struct EnemyData {
    pub texture_id: &'static str,
    pub hitboxes: [Option<Rect>; Self::HITBOX_LIMIT],
    pub ai: AiData,
    pub health: i32,
}

impl EnemyData {
    pub const HITBOX_LIMIT: usize = 5;
    
    pub fn new() -> Self {
        let mut hitboxes: [Option<Rect>; Self::HITBOX_LIMIT] = Default::default();
        hitboxes.first_mut().map(|o| *o = Self::new_hitbox());
        
        Self {
            texture_id: SHMUP_ENEMY_TEXTURES[0],
            hitboxes,
            ai: AiData::new(),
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
        let ai = EnemyAi::new(&data.ai, position, definitions);
		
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

enum MovementAi {
    Move(MovementPattern),
    Hold(Timer),
}

enum BulletAi {
    Fire(BulletPattern),
    Hold,
}

pub struct EnemyAi {
    open: Vec<(MovementAi, BulletAi)>,
	closed: Vec<(MovementAi, BulletAi)>,
    looping: bool,
}

impl EnemyAi {
    pub fn new(data: &AiData, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let ai_pair = |(m_ai_data, b_ai_data): &(MovementAiData, BulletAiData)| (
			match m_ai_data {
                MovementAiData::MovementPatternId(id) => MovementAi::Move(
                    MovementPattern::new(*id, spawn, definitions)
                ),
                MovementAiData::MovementHold(duration) => MovementAi::Hold(
                    Timer::new(*duration, true)
                ),
            },
            match b_ai_data {
                BulletAiData::BulletPatternId(id) => BulletAi::Fire(
                    BulletPattern::new(*id, definitions)
                ),
                BulletAiData::BulletHold => BulletAi::Hold,
            }			
        );
		let open: Vec<_> = data.cycles.iter().rev().filter_map(|o| o.as_ref().map(ai_pair)).collect();
		let closed = Vec::with_capacity(open.len());
        let looping = data.looping;
		
		Self {
			open,
			closed,
            looping,
		}
	}
    
    pub fn update(
        &mut self, 
        position: &Vec2, 
        target: &Vec2, 
        bullets_vec: &mut Vec<Bullet>
    ) -> Option<Vec2> {
        // Completed all ai_cycles.
        if self.open.is_empty() {            
            if self.closed.is_empty() || !self.looping { return None }
            
            // Reset everything to loop AI 
            for _ in 0..self.closed.len() {
                let mut ai_pair = self.closed.pop().unwrap();
                let (m_ai, b_ai) = &mut ai_pair;
                match m_ai {
                    MovementAi::Move(m_pattern) => m_pattern.reset(),
                    MovementAi::Hold(timer) => timer.reset(),
                }
                match b_ai {
                    BulletAi::Fire(b_pattern) => b_pattern.reset(),
                    BulletAi::Hold => (),
                }
                self.open.push(ai_pair);
            }
        }
        
        // Update Bullet & Movement AI. Once movement pattern/timer is complete, move ai_cycle to closed list
        let (m_ai, b_ai) = self.open.last_mut().unwrap();
        
        match b_ai {
            BulletAi::Fire(b_pattern) => b_pattern.update(position, target, bullets_vec),
            BulletAi::Hold => (),
        } 
        
        let new_pos = match m_ai {
            MovementAi::Move(m_pattern) => m_pattern.update(),
            MovementAi::Hold(timer) => match timer.update() {
                TimerResult::Elapsed => None,
                _ => Some(Vec2::ZERO),
            }
        };
        
        if new_pos.is_none() {
            self.closed.push(self.open.pop().unwrap());
        }
        
        new_pos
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