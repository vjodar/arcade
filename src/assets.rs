use std::collections::HashMap;
use macroquad::audio::{Sound, load_sound_from_bytes};
use macroquad::prelude::*;
use macroquad::experimental::animation::{ Animation, AnimatedSprite };
use crate::{
    draw::{FontSize, Sprite},
    audio::SOUND_BYTES,
};

const TEXTURE_BYTES: &[&[u8]] = &[
    include_bytes!("../assets/texture/flappy_bird.png"),
    include_bytes!("../assets/texture/flappy_pipe_end.png"),
    include_bytes!("../assets/texture/flappy_pipe_base.png"),
    include_bytes!("../assets/texture/flappy_ground_piece.png"),
    include_bytes!("../assets/texture/match3_bubble_1.png"),
    include_bytes!("../assets/texture/match3_bubble_2.png"),
    include_bytes!("../assets/texture/match3_bubble_3.png"),
    include_bytes!("../assets/texture/match3_bubble_4.png"),
    include_bytes!("../assets/texture/match3_bubble_5.png"),
    include_bytes!("../assets/texture/match3_bubble_6.png"),
    include_bytes!("../assets/texture/bejeweled_piece_1.png"),
    include_bytes!("../assets/texture/bejeweled_piece_2.png"),
    include_bytes!("../assets/texture/bejeweled_piece_3.png"),
    include_bytes!("../assets/texture/bejeweled_piece_4.png"),
    include_bytes!("../assets/texture/bejeweled_piece_5.png"),
    include_bytes!("../assets/texture/bejeweled_piece_6.png"),
    include_bytes!("../assets/texture/bejeweled_adapt.png"),
    include_bytes!("../assets/texture/bejeweled_select.png"),
    include_bytes!("../assets/texture/shmup_bullet_small.png"),
    include_bytes!("../assets/texture/shmup_bullet_medium.png"),
    include_bytes!("../assets/texture/shmup_bullet_large.png"),
    include_bytes!("../assets/texture/shmup_bullet_player.png"),
    include_bytes!("../assets/texture/shmup_enemy_00.png"),
    include_bytes!("../assets/texture/shmup_enemy_01.png"),
    include_bytes!("../assets/texture/shmup_enemy_02.png"),
    include_bytes!("../assets/texture/shmup_enemy_03.png"),
    include_bytes!("../assets/texture/shmup_enemy_04.png"),
    include_bytes!("../assets/texture/shmup_enemy_05.png"),
    include_bytes!("../assets/texture/shmup_enemy_06.png"),
    include_bytes!("../assets/texture/shmup_enemy_07.png"),
    include_bytes!("../assets/texture/shmup_enemy_08.png"),
    include_bytes!("../assets/texture/shmup_enemy_09.png"),
    include_bytes!("../assets/texture/shmup_enemy_10.png"),
    include_bytes!("../assets/texture/shmup_enemy_11.png"),
    include_bytes!("../assets/texture/shmup_enemy_12.png"),
    include_bytes!("../assets/texture/shmup_boss.png"),
    include_bytes!("../assets/texture/shmup_player.png"),
    include_bytes!("../assets/texture/breakout_brick_00.png"),
    include_bytes!("../assets/texture/breakout_brick_01.png"),
    include_bytes!("../assets/texture/breakout_brick_02.png"),
    include_bytes!("../assets/texture/breakout_brick_03.png"),
    include_bytes!("../assets/texture/breakout_ball_main.png"),
    include_bytes!("../assets/texture/breakout_ball_mini.png"),
    include_bytes!("../assets/texture/breakout_ball_balloon.png"),
    include_bytes!("../assets/texture/breakout_powerup_barrier.png"),
    include_bytes!("../assets/texture/breakout_powerup_ball.png"),
    include_bytes!("../assets/texture/breakout_powerup_death.png"),
    include_bytes!("../assets/texture/breakout_powerup_expand.png"),
    include_bytes!("../assets/texture/breakout_powerup_life.png"),
    include_bytes!("../assets/texture/breakout_powerup_speed.png"),
    include_bytes!("../assets/texture/breakout_powerup_slow.png"),
    include_bytes!("../assets/texture/breakout_powerup_split.png"),
    include_bytes!("../assets/texture/breakout_powerup_brick.png"),
    include_bytes!("../assets/texture/breakout_enemy_base.png"),
    include_bytes!("../assets/texture/breakout_enemy_balloon.png"),
    include_bytes!("../assets/texture/flappy_thumbnail.png"),
    include_bytes!("../assets/texture/pong_thumbnail.png"),
    include_bytes!("../assets/texture/asteroids_thumbnail.png"),
    include_bytes!("../assets/texture/bejeweled_thumbnail.png"),
    include_bytes!("../assets/texture/breakout_thumbnail.png"),
    include_bytes!("../assets/texture/shmup_thumbnail.png"),
    include_bytes!("../assets/texture/instructions_flappy.png"),
    include_bytes!("../assets/texture/instructions_pong.png"),
    include_bytes!("../assets/texture/instructions_asteroids.png"),
    include_bytes!("../assets/texture/instructions_bejeweled.png"),
    include_bytes!("../assets/texture/instructions_breakout.png"),
    include_bytes!("../assets/texture/instructions_shmup.png"),
    include_bytes!("../assets/texture/instructions_scroll_indicator.png"),
];

type SpriteNames = HashMap<&'static str, Vec<&'static str>>;
type SpriteMap = HashMap<&'static str, Sprite>;

// Sprite Definitions. Organized into categories so that, in addition to the HashMap of sprites,
// users can also get lists of names within categories. 
// EX: assets.sprite_names["shmup_bullet"] -> &["shmup_bullet_small", "shmup_bullet_medium", "shmup_bullet_large"]
async fn create_sprites() -> (SpriteMap, SpriteNames) { 
    let mut defs = HashMap::new();
    
    {
        defs.insert("flappy_bird", vec![
            ("flappy_bird", 0, Some(
                AnimatedSprite::new(
                    17, 12, 
                    &[Animation { name: String::new(), row: 0, frames: 4, fps: 24 }],
                    true
                )
            )),
            ("flappy_pipe_end", 1, None),
            ("flappy_pipe_base", 2, None),
            ("flappy_ground_piece", 3, None),
        ]);         
    }
    
    {
        defs.insert("match3", vec![
            ("match3_bubble_1", 4, None),
            ("match3_bubble_2", 5, None),
            ("match3_bubble_3", 6, None),
            ("match3_bubble_4", 7, None),
            ("match3_bubble_5", 8, None),
            ("match3_bubble_6", 9, None),
        ]);
    }
    
    {
        defs.insert("bejeweled_pieces", vec![
            ("bejeweled_piece_1", 10, None),
            ("bejeweled_piece_2", 11, None),
            ("bejeweled_piece_3", 12, None),
            ("bejeweled_piece_4", 13, None),
            ("bejeweled_piece_5", 14, None),
            ("bejeweled_piece_6", 15, None),
        ]);
        
        defs.insert("bejeweled_special_pieces", vec![
            ("bejeweled_adapt", 16, Some(
                AnimatedSprite::new(
                    22, 22, 
                    &[Animation { name: String::new(), row: 0, frames: 18, fps: 12 }],
                    true
                )
            )),
        ]);
        
        defs.insert("bejeweled_icons", vec![
            ("bejeweled_select", 17, None),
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
            ("shmup_bullet_small", 18, Some(shmup_bullet_animation_def(5, 5, 12))),
            ("shmup_bullet_medium", 19, Some(shmup_bullet_animation_def(7, 7, 12))),
            ("shmup_bullet_large", 20, Some(shmup_bullet_animation_def(8, 8, 12))),
            ("shmup_bullet_player", 21, Some(shmup_bullet_animation_def(9, 12, 60))),
        ]);
        
        defs.insert("shmup_enemy", vec![
            ("shmup_enemy_00", 22, None),
            ("shmup_enemy_01", 23, None),
            ("shmup_enemy_02", 24, None),
            ("shmup_enemy_03", 25, None),
            ("shmup_enemy_04", 26, None),
            ("shmup_enemy_05", 27, None),
            ("shmup_enemy_06", 28, None),
            ("shmup_enemy_07", 29, None),
            ("shmup_enemy_08", 30, None),
            ("shmup_enemy_09", 31, None),
            ("shmup_enemy_10", 32, None),
            ("shmup_enemy_11", 33, None),
            ("shmup_enemy_12", 34, None),
            ("shmup_boss", 35, None),
        ]);
        
        defs.insert("shmup_player", vec![
            ("shmup_player", 36, None),
        ]); 
    }
    
    {
        defs.insert("breakout_brick", vec![
            ("breakout_brick_00", 37, None),
            ("breakout_brick_01", 38, None),
            ("breakout_brick_02", 39, None),
            ("breakout_brick_03", 40, None),
        ]);
        
        defs.insert("breakout_ball", vec![
            ("breakout_ball_main", 41, None),
            ("breakout_ball_mini", 42, None),
            ("breakout_ball_balloon", 43, None),
        ]);
        
        defs.insert("breakout_powerup", vec![
            ("breakout_powerup_barrier", 44, None),
            ("breakout_powerup_ball", 45, None),
            ("breakout_powerup_death", 46, None),
            ("breakout_powerup_expand", 47, None),
            ("breakout_powerup_life", 48, None),
            ("breakout_powerup_speed", 49, None),
            ("breakout_powerup_slow", 50, None),
            ("breakout_powerup_split", 51, None),
            ("breakout_powerup_brick", 52, None),
        ]);
        
        defs.insert("breakout_enemy", vec![
            ("breakout_enemy_base", 53, None),
            ("breakout_enemy_balloon", 54, None),
        ]);

        defs.insert("thumbnail", vec![
            ("flappy_thumbnail", 55, None),
            ("pong_thumbnail", 56, None),
            ("asteroids_thumbnail", 57, None),
            ("bejeweled_thumbnail", 58, None),
            ("breakout_thumbnail", 59, None),
            ("shmup_thumbnail", 60, None),
        ]);

        defs.insert("instructions", vec![
            ("instructions_flappy", 61, None),
            ("instructions_pong", 62, None),
            ("instructions_asteroids", 63, None),
            ("instructions_bejeweled", 64, None),
            ("instructions_breakout", 65, None),
            ("instructions_shmup", 66, None),
            ("instructions_scroll_indicator", 67, None),
        ]);
    }
    
    let mut sprites: SpriteMap = HashMap::new();
    let mut names: SpriteNames = HashMap::new();
    
    for (category, def) in defs.into_iter() {
        names.insert(category, def.iter().map(|(name, ..)| *name).collect());
		
        for (name, texture_index, mut opt_anim) in def.into_iter() {
            // let texture = load_texture(&format!("assets/texture/{name}.png")).await.unwrap();
            let texture = Texture2D::from_file_with_format(TEXTURE_BYTES[texture_index], None);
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
    sounds: [Sound; SOUND_BYTES.len()],
}

impl Assets {    
    pub async fn new() -> Self {
        let fonts = Fonts {
            small: (load_ttf_font_from_bytes(include_bytes!("../assets/font/pico-8-mono.ttf")).unwrap(), 4),
            big: (load_ttf_font_from_bytes(include_bytes!("../assets/font/MinecraftStandard.otf")).unwrap(), 6),
        };
        let (sprites, sprite_names) = create_sprites().await;
        
        let sounds = {
            let mut sound_vec = Vec::with_capacity(SOUND_BYTES.len());

            for bytes in SOUND_BYTES {
                sound_vec.push(load_sound_from_bytes(bytes).await.unwrap());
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

    pub fn get_sounds(&self) -> [Sound; SOUND_BYTES.len()] {
        self.sounds.clone()
    }
}
