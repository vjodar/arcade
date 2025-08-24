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
            00..18 /* 18% */ => PowerupType::Ball,
            18..36 /* 18% */ => PowerupType::Split,
            36..50 /* 14% */ => PowerupType::Expand,
            50..64 /* 14% */ => PowerupType::Barrier,
            64..78 /* 14% */ => PowerupType::Brick,
            78..92 /* 14% */ => PowerupType::Up,
            92..   /*  8% */ => PowerupType::Life,
        })
    }
    
    pub fn roll_enemy(&mut self) -> Option<HeldItem> {
        roll_spawn_chance(&mut self.enemy_chance).map(|roll| match roll {
            00..20 /* 15% */ => HeldItem::Balloon,
            15..30 /* 15% */ => HeldItem::Powerup(PowerupType::Ball),
            30..40 /* 10% */ => HeldItem::Powerup(PowerupType::Split),
            40..50 /* 10% */ => HeldItem::Powerup(PowerupType::Expand),
            50..60 /* 10% */ => HeldItem::Powerup(PowerupType::Barrier),
            60..68 /*  8% */ => HeldItem::Powerup(PowerupType::Speed),
            68..76 /*  8% */ => HeldItem::Powerup(PowerupType::Slow),
            76..84 /*  8% */ => HeldItem::Powerup(PowerupType::Brick),
            84..92 /*  8% */ => HeldItem::Powerup(PowerupType::Up),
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