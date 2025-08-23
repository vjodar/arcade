use macroquad::prelude::{ get_frame_time, rand::gen_range };
use crate::utils::rng_check;
use super::components::{ PowerupType, HeldItem };

#[derive(Default)]
pub struct DropRate {
    powerup_chance: f32,
    enemy_chance: f32,
}

pub const POWERUP_CHANCE_INC: f32 = 1.0 / 60.0;
pub const ENEMY_CHANCE_INC: f32 = 1.0 / 30.0;

impl DropRate {        
    pub fn update(&mut self) {            
        let dt = get_frame_time();
        self.powerup_chance += POWERUP_CHANCE_INC * dt;
        self.enemy_chance += ENEMY_CHANCE_INC * dt;
    }
    
    pub fn roll_brick(&mut self) -> Option<PowerupType> {
        roll_spawn_chance(&mut self.powerup_chance).map(|roll| match roll {
            00..25 /* 25% */ => PowerupType::Ball,
            25..50 /* 25% */ => PowerupType::Split,
            50..70 /* 20% */ => PowerupType::Expand,
            70..90 /* 20% */ => PowerupType::Barrier,
            90..   /* 10% */ => PowerupType::Life,
        })
    }
    
    pub fn roll_enemy(&mut self) -> Option<HeldItem> {
        roll_spawn_chance(&mut self.enemy_chance).map(|roll| match roll {
            00..20 /* 20% */ => HeldItem::Balloon,
            20..40 /* 20% */ => HeldItem::Powerup(PowerupType::Ball),
            40..50 /* 10% */ => HeldItem::Powerup(PowerupType::Split),
            50..60 /* 10% */ => HeldItem::Powerup(PowerupType::Speed),
            60..70 /* 10% */ => HeldItem::Powerup(PowerupType::Slow),
            70..80 /* 10% */ => HeldItem::Powerup(PowerupType::Expand),
            80..90 /* 10% */ => HeldItem::Powerup(PowerupType::Barrier),
            90..95 /*  5% */ => HeldItem::Powerup(PowerupType::Death),
            95..   /*  5% */ => HeldItem::Powerup(PowerupType::Life),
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