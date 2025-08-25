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
            00..22 /* 22% */ => PowerupType::Ball,
            22..42 /* 20% */ => PowerupType::Split,
            42..58 /* 16% */ => PowerupType::Expand,
            58..74 /* 16% */ => PowerupType::Barrier,
            74..90 /* 16% */ => PowerupType::Brick,
            90..   /* 10% */ => PowerupType::Life,
        })
    }
    
    pub fn roll_enemy(&mut self) -> Option<HeldItem> {
        roll_spawn_chance(&mut self.enemy_chance).map(|roll| match roll {
            00..16 /* 16% */ => HeldItem::Balloon,
            16..32 /* 16% */ => HeldItem::Powerup(PowerupType::Ball),
            32..43 /* 11% */ => HeldItem::Powerup(PowerupType::Split),
            43..54 /* 11% */ => HeldItem::Powerup(PowerupType::Expand),
            54..65 /* 11% */ => HeldItem::Powerup(PowerupType::Barrier),
            65..74 /*  9% */ => HeldItem::Powerup(PowerupType::Speed),
            74..83 /*  9% */ => HeldItem::Powerup(PowerupType::Slow),
            83..92 /*  9% */ => HeldItem::Powerup(PowerupType::Brick),
            92..96 /*  4% */ => HeldItem::Powerup(PowerupType::Life),
            96..   /*  4% */ => HeldItem::Powerup(PowerupType::Death),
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