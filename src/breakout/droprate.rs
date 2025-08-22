use macroquad::prelude::{ get_frame_time, rand::gen_range };
use crate::utils::rng_check;
use super::components::{ PowerupType, HeldItem };

#[derive(Default)]
pub struct DropRate {
    powerup_chance: f32,
    enemy_chance: f32,
}

pub const POWERUP_CHANCE_INC: f32 = 60.0 * 1.0;
pub const ENEMY_CHANCE_INC: f32 = 60.0 * 1.0;

impl DropRate {        
    pub fn update(&mut self) {            
        let dt = get_frame_time();
        self.powerup_chance += POWERUP_CHANCE_INC * dt;
        self.enemy_chance += ENEMY_CHANCE_INC * dt;
    }
    
    pub fn roll_brick(&mut self) -> Option<PowerupType> {
        roll_spawn_chance(&mut self.powerup_chance).map(|roll| match roll {
            00..10 => PowerupType::Split,
            10..20 => PowerupType::Barrier,
            20..30 => PowerupType::Expand,
            30..40 => PowerupType::Life,
            40..   => PowerupType::Ball,
        })
    }
    
    pub fn roll_enemy(&mut self) -> Option<HeldItem> {
        roll_spawn_chance(&mut self.enemy_chance).map(|roll| match roll {
            00..01 => HeldItem::Balloon,
            01..02 => HeldItem::Powerup(PowerupType::Ball),
            02..03 => HeldItem::Powerup(PowerupType::Barrier),
            03..04 => HeldItem::Powerup(PowerupType::Death),
            04..05 => HeldItem::Powerup(PowerupType::Expand),
            05..06 => HeldItem::Powerup(PowerupType::Life),
            06..07 => HeldItem::Powerup(PowerupType::Speed),
            07..08 => HeldItem::Powerup(PowerupType::Slow),
            08..   => HeldItem::Powerup(PowerupType::Split),
        })
    }
}

fn roll_spawn_chance(chance: &mut f32) -> Option<u8> {
    match rng_check(*chance) {
        true => {
            *chance = f32::default();
            Some(gen_range(0, 101))
        },
        false => None,
    }
}