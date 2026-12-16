use std::collections::HashMap;
use macroquad::audio::{Sound, load_sound_from_bytes};
use macroquad::prelude::*;
use macroquad::experimental::animation::{ Animation, AnimatedSprite };
use crate::{
    draw::{FontSize, Sprite},
    audio::SOUND_BYTES,
};

const TEXTURE_DATA: &[(&[u8], &'static str, &'static str, Option<[u32; 4]>)] = &[
    (include_bytes!("../assets/texture/flappy_bird.png"), "flappy_bird", "flappy_bird", Some([17, 12, 4, 24])),
    (include_bytes!("../assets/texture/flappy_pipe_end.png"), "flappy_pipe_end", "flappy_bird", None),
    (include_bytes!("../assets/texture/flappy_pipe_base.png"), "flappy_pipe_base", "flappy_bird", None),
    (include_bytes!("../assets/texture/flappy_ground_piece.png"), "flappy_ground_piece", "flappy_bird", None),
    (include_bytes!("../assets/texture/match3_bubble_1.png"), "match3_bubble_1", "match_3", None),
    (include_bytes!("../assets/texture/match3_bubble_2.png"), "match3_bubble_2", "match_3", None),
    (include_bytes!("../assets/texture/match3_bubble_3.png"), "match3_bubble_3", "match_3", None),
    (include_bytes!("../assets/texture/match3_bubble_4.png"), "match3_bubble_4", "match_3", None),
    (include_bytes!("../assets/texture/match3_bubble_5.png"), "match3_bubble_5", "match_3", None),
    (include_bytes!("../assets/texture/match3_bubble_6.png"), "match3_bubble_6", "match_3", None),
    (include_bytes!("../assets/texture/bejeweled_piece_1.png"), "bejeweled_piece_1", "bejeweled_pieces", None),
    (include_bytes!("../assets/texture/bejeweled_piece_2.png"), "bejeweled_piece_2", "bejeweled_pieces", None),
    (include_bytes!("../assets/texture/bejeweled_piece_3.png"), "bejeweled_piece_3", "bejeweled_pieces", None),
    (include_bytes!("../assets/texture/bejeweled_piece_4.png"), "bejeweled_piece_4", "bejeweled_pieces", None),
    (include_bytes!("../assets/texture/bejeweled_piece_5.png"), "bejeweled_piece_5", "bejeweled_pieces", None),
    (include_bytes!("../assets/texture/bejeweled_piece_6.png"), "bejeweled_piece_6", "bejeweled_pieces", None),
    (include_bytes!("../assets/texture/bejeweled_adapt.png"), "bejeweled_adapt", "bejeweled_special_pieces", Some([22, 22, 18, 12])),
    (include_bytes!("../assets/texture/bejeweled_select.png"), "bejeweled_select", "shmup_bullet", None),
    (include_bytes!("../assets/texture/shmup_bullet_small.png"), "shmup_bullet_small", "shmup_bullet", Some([5, 5, 2, 12])),
    (include_bytes!("../assets/texture/shmup_bullet_medium.png"), "shmup_bullet_medium", "shmup_bullet", Some([7, 7, 2, 12])),
    (include_bytes!("../assets/texture/shmup_bullet_large.png"), "shmup_bullet_large", "shmup_bullet", Some([8, 8, 2, 12])),
    (include_bytes!("../assets/texture/shmup_bullet_player.png"), "shmup_bullet_player", "shmup_bullet", Some([9, 12, 2, 60])),
    (include_bytes!("../assets/texture/shmup_enemy_00.png"), "shmup_enemy_00", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_01.png"), "shmup_enemy_01", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_02.png"), "shmup_enemy_02", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_03.png"), "shmup_enemy_03", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_04.png"), "shmup_enemy_04", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_05.png"), "shmup_enemy_05", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_06.png"), "shmup_enemy_06", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_07.png"), "shmup_enemy_07", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_08.png"), "shmup_enemy_08", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_09.png"), "shmup_enemy_09", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_10.png"), "shmup_enemy_10", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_11.png"), "shmup_enemy_11", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_enemy_12.png"), "shmup_enemy_12", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_boss.png"), "shmup_boss", "shmup_enemy", None),
    (include_bytes!("../assets/texture/shmup_player.png"), "shmup_player", "shmup_player", None),
    (include_bytes!("../assets/texture/breakout_brick_00.png"), "breakout_brick_00", "breakout_break", None),
    (include_bytes!("../assets/texture/breakout_brick_01.png"), "breakout_brick_01", "breakout_break", None),
    (include_bytes!("../assets/texture/breakout_brick_02.png"), "breakout_brick_02", "breakout_break", None),
    (include_bytes!("../assets/texture/breakout_brick_03.png"), "breakout_brick_03", "breakout_break", None),
    (include_bytes!("../assets/texture/breakout_ball_main.png"), "breakout_ball_main", "breakout_ball", None),
    (include_bytes!("../assets/texture/breakout_ball_mini.png"), "breakout_ball_mini", "breakout_ball", None),
    (include_bytes!("../assets/texture/breakout_ball_balloon.png"), "breakout_ball_balloon", "breakout_ball", None),
    (include_bytes!("../assets/texture/breakout_powerup_barrier.png"), "breakout_powerup_barrier", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_ball.png"), "breakout_powerup_ball", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_death.png"), "breakout_powerup_death", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_expand.png"), "breakout_powerup_expand", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_life.png"), "breakout_powerup_life", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_speed.png"), "breakout_powerup_speed", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_slow.png"), "breakout_powerup_slow", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_split.png"), "breakout_powerup_split", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_powerup_brick.png"), "breakout_powerup_brick", "breakout_powerup", None),
    (include_bytes!("../assets/texture/breakout_enemy_base.png"), "breakout_enemy_base", "breakout_enemy", None),
    (include_bytes!("../assets/texture/breakout_enemy_balloon.png"), "breakout_enemy_balloon", "breakout_enemy", None),
    (include_bytes!("../assets/texture/flappy_thumbnail.png"), "flappy_thumbnail", "thumbnail", None),
    (include_bytes!("../assets/texture/pong_thumbnail.png"), "pong_thumbnail", "thumbnail", None),
    (include_bytes!("../assets/texture/asteroids_thumbnail.png"), "asteroids_thumbnail", "thumbnail", None),
    (include_bytes!("../assets/texture/bejeweled_thumbnail.png"), "bejeweled_thumbnail", "thumbnail", None),
    (include_bytes!("../assets/texture/breakout_thumbnail.png"), "breakout_thumbnail", "thumbnail", None),
    (include_bytes!("../assets/texture/shmup_thumbnail.png"), "shmup_thumbnail", "thumbnail", None),
    (include_bytes!("../assets/texture/instructions_flappy.png"), "instructions_flappy", "instructions", None),
    (include_bytes!("../assets/texture/instructions_pong.png"), "instructions_pong", "instructions", None),
    (include_bytes!("../assets/texture/instructions_asteroids.png"), "instructions_asteroids", "instructions", None),
    (include_bytes!("../assets/texture/instructions_bejeweled.png"), "instructions_bejeweled", "instructions", None),
    (include_bytes!("../assets/texture/instructions_breakout.png"), "instructions_breakout", "instructions", None),
    (include_bytes!("../assets/texture/instructions_shmup.png"), "instructions_shmup", "instructions", None),
    (include_bytes!("../assets/texture/instructions_scroll_indicator.png"), "instructions_scroll_indicator", "instructions", None),
];

type SpriteNames = HashMap<&'static str, Vec<&'static str>>;
type SpriteMap = HashMap<&'static str, Sprite>;

fn load_textures() -> (SpriteMap, SpriteNames) {
    let mut sprites = HashMap::with_capacity(TEXTURE_DATA.len());
    let mut sprite_names = HashMap::new();

    for &(bytes, name, group, anim) in TEXTURE_DATA {
        let texture = Texture2D::from_file_with_format(bytes, None);
        let animation = anim.map(|[w, h, frames, fps]| AnimatedSprite::new(w, h, &[Animation {name: String::new(), row: 0, frames, fps}], true));
        let sprite = Sprite::new(texture, animation);
        sprites.insert(name, sprite);
        sprite_names.entry(group).or_insert(Vec::new()).push(name);
    }

    (sprites, sprite_names)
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
        let (sprites, sprite_names) = load_textures();
        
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
