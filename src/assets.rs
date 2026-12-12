use std::collections::HashMap;
use macroquad::audio::{Sound, load_sound};
use macroquad::prelude::*;
use macroquad::experimental::animation::{ Animation, AnimatedSprite };
use crate::{
    draw::{FontSize, Sprite},
    audio::SOUND_FILENAMES,
};

type SpriteNames = HashMap<&'static str, Vec<&'static str>>;
type SpriteMap = HashMap<&'static str, Sprite>;

// Sprite Definitions. Organized into categories so that, in addition to the HashMap of sprites,
// users can also get lists of names within categories. 
// EX: assets.sprite_names["shmup_bullet"] -> &["shmup_bullet_small", "shmup_bullet_medium", "shmup_bullet_large"]
async fn create_sprites() -> (SpriteMap, SpriteNames) { 
    let mut defs = HashMap::new();
    
    {
        defs.insert("flappy_bird", vec![
            ("flappy_bird", Some(
                AnimatedSprite::new(
                    17, 12, 
                    &[Animation { name: String::new(), row: 0, frames: 4, fps: 24 }],
                    true
                )
            )),
            ("flappy_pipe_end", None),
            ("flappy_pipe_base", None),
            ("flappy_ground_piece", None),
        ]);         
    }
    
    {
        defs.insert("match3", vec![
            ("match3_bubble_1", None),
            ("match3_bubble_2", None),
            ("match3_bubble_3", None),
            ("match3_bubble_4", None),
            ("match3_bubble_5", None),
            ("match3_bubble_6", None),
        ]);
    }
    
    {
        defs.insert("bejeweled_pieces", vec![
            ("bejeweled_piece_1", None),
            ("bejeweled_piece_2", None),
            ("bejeweled_piece_3", None),
            ("bejeweled_piece_4", None),
            ("bejeweled_piece_5", None),
            ("bejeweled_piece_6", None),
        ]);
        
        defs.insert("bejeweled_special_pieces", vec![
            ("bejeweled_adapt", Some(
                AnimatedSprite::new(
                    22, 22, 
                    &[Animation { name: String::new(), row: 0, frames: 18, fps: 12 }],
                    true
                )
            )),
        ]);
        
        defs.insert("bejeweled_icons", vec![
            ("bejeweled_select", None),
        ]);
    }

    {
        let shmup_bullet_animation_def = |w, h, fps| AnimatedSprite::new(
            w, h, &[
                Animation {
                    name: String::new(),
                    row: 0,
                    frames: 2,
                    fps,
                }
            ], true
        );
        
        defs.insert("shmup_bullet", vec![
            ("shmup_bullet_small", Some(shmup_bullet_animation_def(5, 5, 12))),
            ("shmup_bullet_medium", Some(shmup_bullet_animation_def(7, 7, 12))),
            ("shmup_bullet_large", Some(shmup_bullet_animation_def(8, 8, 12))),
            ("shmup_bullet_player", Some(shmup_bullet_animation_def(9, 12, 60))),
        ]);
        
        defs.insert("shmup_enemy", vec![
            ("shmup_enemy_00", None),
            ("shmup_enemy_01", None),
            ("shmup_enemy_02", None),
            ("shmup_enemy_03", None),
            ("shmup_enemy_04", None),
            ("shmup_enemy_05", None),
            ("shmup_enemy_06", None),
            ("shmup_enemy_07", None),
            ("shmup_enemy_08", None),
            ("shmup_enemy_09", None),
            ("shmup_enemy_10", None),
            ("shmup_enemy_11", None),
            ("shmup_enemy_12", None),
            ("shmup_boss", None),
        ]);
        
        defs.insert("shmup_player", vec![
            ("shmup_player", None),
        ]); 
    }
    
    {
        defs.insert("breakout_brick", vec![
            ("breakout_brick_00", None),
            ("breakout_brick_01", None),
            ("breakout_brick_02", None),
            ("breakout_brick_03", None),
        ]);
        
        defs.insert("breakout_ball", vec![
            ("breakout_ball_main", None),
            ("breakout_ball_mini", None),
            ("breakout_ball_balloon", None),
        ]);
        
        defs.insert("breakout_powerup", vec![
            ("breakout_powerup_barrier", None),
            ("breakout_powerup_ball", None),
            ("breakout_powerup_death", None),
            ("breakout_powerup_expand", None),
            ("breakout_powerup_life", None),
            ("breakout_powerup_speed", None),
            ("breakout_powerup_slow", None),
            ("breakout_powerup_split", None),
            ("breakout_powerup_brick", None),
        ]);
        
        defs.insert("breakout_enemy", vec![
            ("breakout_enemy_base", None),
            ("breakout_enemy_balloon", None),
        ]);

        defs.insert("thumbnail", vec![
            ("flappy_thumbnail", None),
            ("pong_thumbnail", None),
            ("asteroids_thumbnail", None),
            ("bejeweled_thumbnail", None),
            ("breakout_thumbnail", None),
            ("shmup_thumbnail", None),
        ]);

        defs.insert("instructions", vec![
            ("instructions_flappy", None),
            ("instructions_pong", None),
            ("instructions_asteroids", None),
            ("instructions_bejeweled", None),
            ("instructions_breakout", None),
            ("instructions_shmup", None),
            ("instructions_scroll_indicator", None),
        ]);
    }
    
    let mut sprites: SpriteMap = HashMap::new();
    let mut names: SpriteNames = HashMap::new();
    
    for (category, def) in defs.into_iter() {
        names.insert(category, def.iter().map(|(name, _)| *name).collect());
		
        for (name, mut opt_anim) in def.into_iter() {
            let texture = load_texture(&format!("assets/texture/{name}.png")).await.unwrap();
            let sprite = Sprite::new(texture, opt_anim.take());
			
            sprites.insert(name, sprite);
        }
    }
    
    (sprites, names)
}

#[derive(Clone)]
pub struct Fonts {
    small: (Font, u16),
    big: (Font, u16),
}

impl Fonts {
    pub fn get_font(&self, font_size: FontSize) -> (Option<&Font>, u16) {
        let f = match font_size {
            FontSize::Default => None,
            FontSize::Small => Some(&self.small),
            FontSize::Big => Some(&self.big),
        };
        
        f.map(|(f, s)| (Some(f), *s)).unwrap_or((None, 16))
    } 
}

pub struct Assets {
    fonts: Fonts,
    sprite_names: SpriteNames,
    sprites: SpriteMap,
    sounds: [Sound; SOUND_FILENAMES.len()],
}

impl Assets {    
    pub async fn new() -> Self {
        let fonts = Fonts {
            small: (load_ttf_font("assets/font/pico-8-mono.ttf").await.unwrap(), 4),
            big: (load_ttf_font("assets/font/MinecraftStandard.otf").await.unwrap(), 6),
        };
        let (sprites, sprite_names) = create_sprites().await;
        
        let sounds = {
            let mut sound_vec = Vec::with_capacity(SOUND_FILENAMES.len());

            for name in SOUND_FILENAMES {
                sound_vec.push(load_sound(&format!("assets/sound/{name}.wav")).await.unwrap());
            }

            sound_vec.try_into().unwrap()
        };
        
        Self {
            fonts,
            sprites,
            sprite_names,
            sounds,
        }
    }
    
    pub fn get_sprite_names(&self, category: &'static str) -> &[&'static str] {
        &self.sprite_names[category]
    }
    
    pub fn get_sprite(&self, name: &'static str) -> Sprite {
        match self.sprites.get(name) {
            Some(ref spr) => spr.clone_sprite(),
            None => panic!("No entry found for key {name}"),
        }
    }

    pub fn get_font(&self, font_size: FontSize) -> (Option<&Font>, u16) {
        self.fonts.get_font(font_size)
    }

    pub fn get_font_storage(&self) -> Fonts {
        self.fonts.clone()
    }

    pub fn get_sounds(&self) -> [Sound; SOUND_FILENAMES.len()] {
        self.sounds.clone()
    }
}
