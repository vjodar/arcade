use std::collections::HashMap;
use macroquad::{
    prelude::*,
    experimental::animation::*
};

pub enum Sprite {
    Static(Texture2D),
    Animated(Texture2D, AnimatedSprite),
}

impl Sprite {    
    const TEXTURE_SCALE: Vec2 = Vec2 { x: 2.0, y: 2.0 };
    
    pub fn clone_sprite(&self) -> Self {
        match self {
            Self::Static(t) => Self::Static(t.weak_clone()),
            Self::Animated(t, a) => Self::Animated(t.weak_clone(), a.clone()),
        }
    }
    
    pub fn update(&mut self) {
        match self {
            Self::Static(_) => (),
            Self::Animated(_, anim) => anim.update(),
        }
    }
    
    pub fn draw(&self, position: Vec2, flip_y: bool) {
        let (texture, source, size) = match self {
            Self::Static(ref t) => (t, None, t.size()),
            Self::Animated(ref t, ref a) => (t, Some(a.frame().source_rect), a.frame().dest_size),
        };        
        let size = size * Self::TEXTURE_SCALE;
        let dest_size = Some(size);
        let Vec2 { x, y } = position - size * 0.5;
        let params = DrawTextureParams { source, dest_size, flip_y, ..Default::default() };        
        draw_texture_ex(texture, x, y, WHITE, params);
    }
    
    pub fn size(&self) -> Vec2 {
        let size = match self {
            Self::Static(ref t) => t.size(),
            Self::Animated(_, ref a) => a.frame().dest_size,
        };
        
        size * Self::TEXTURE_SCALE 
    }
}

type SpriteMap = HashMap<&'static str, Sprite>;
type SpriteNames = HashMap<&'static str, Vec<&'static str>>;

// Sprite Definitions. Organized into categories so that, in addition to the HashMap of sprites,
// users can also get lists of names within categories. 
// EX: assets.sprite_names["shmup_bullet"] -> &["shmup_bullet_small", "shmup_bullet_medium", "shmup_bullet_large"]
async fn create_sprites() -> (SpriteMap, SpriteNames) { 
    let mut defs = HashMap::new();
    
    defs.insert("flappy_bird", vec![
        ("flappy_bird", None),
        ("flappy_pipe_top", None),
        ("flappy_pipe_bottom", None),
    ]); 
    
    defs.insert("shmup_bullet", vec![
        ("shmup_bullet_small", Some(
            AnimatedSprite::new(
                5, 5, &[
                    Animation {
                        name: String::new(),
                        row: 0,
                        frames: 2,
                        fps: 12,
                    }
                ], true
            )
        )),
        ("shmup_bullet_medium", Some(
            AnimatedSprite::new(
                7, 7, &[
                    Animation {
                        name: String::new(),
                        row: 0,
                        frames: 2,
                        fps: 12,
                    }
                ], true
            )
        )),
        ("shmup_bullet_large", Some(
            AnimatedSprite::new(
                8, 8, &[
                    Animation {
                        name: String::new(),
                        row: 0,
                        frames: 2,
                        fps: 12,
                    }
                ], true
            )
        )),
        ("shmup_bullet_player", Some(
            AnimatedSprite::new(
                9, 17, &[
                    Animation {
                        name: String::new(),
                        row: 0,
                        frames: 2,
                        fps: 60,
                    }
                ], true
            )
        )),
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
        ("shmup_boss", None),
    ]);
    
    defs.insert("shmup_player", vec![
        ("shmup_player", None),
    ]); 
    
    let mut sprites: SpriteMap = HashMap::new();
    let mut names: SpriteNames = HashMap::new();
    
    for (category, def) in defs.into_iter() {
        names.insert(category, def.iter().map(|(name, _)| *name).collect());
        
        for (name, mut opt_anim) in def.into_iter() {
            let texture = load_texture(&format!("assets/{name}.png")).await.unwrap();
            texture.set_filter(FilterMode::Nearest);
            
            sprites.insert(name, match opt_anim.take() {
                None => Sprite::Static(texture),
                Some(anim) => Sprite::Animated(texture, anim),
            });
        }
    }
    
    (sprites, names)
}

pub struct Assets {
    sprites: SpriteMap,
    sprite_names: SpriteNames,
    
	// sounds: HashMap<&'static str, Sound>,
}

impl Assets {    
    pub async fn new() -> Self {        
        let (sprites, sprite_names) = create_sprites().await;
        
        Self {
            sprites,
            sprite_names,
        }
    }
    
    pub fn get_sprite(&self, name: &str) -> Sprite {
        match self.sprites.get(name) {
            Some(ref spr) => spr.clone_sprite(),
            None => panic!("No entry found for key {name}"),
        }
    }
    
    pub fn get_sprite_names(&self, category: &str) -> &[&'static str] {
        &self.sprite_names[category]
    }
}
