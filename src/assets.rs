use std::collections::HashMap;
use macroquad::{
    prelude::*,
    experimental::animation::*
};

pub struct Sprite {
	texture: Texture2D,
	animation: Option<AnimatedSprite>,
	scale: Vec2,
	color: Color,
	flip_y: bool,
}

impl Sprite {
	const DEFAULT_SCALE: Vec2 = Vec2 { x: 1.0, y: 1.0 };
	
	pub fn update(&mut self) {
		if let Some(ref mut a) = self.animation {
			a.update();
		}
	}
	
    /// Provides all parameters to draw_texture_ex(). Useful for storing a call on a DrawBuffer
	pub fn get_draw_params<'a>(&'a self, position: Vec2) -> (&'a Texture2D, f32, f32, Color, DrawTextureParams) {
		let texture = &self.texture;
		let (source, size) = match self.animation {
			Some(ref a) => (Some(a.frame().source_rect), a.frame().dest_size),
			None => (None, texture.size()),
		};
        let size = size * self.scale;
        let dest_size = Some(size);
        let Vec2 { x, y } = position - size * 0.5;
		let flip_y = self.flip_y;
        (texture, x, y, self.color, DrawTextureParams { source, dest_size, flip_y, ..Default::default() })
	}
    
    pub fn draw(&self, position: Vec2) {
        let (t, x, y, c, p) = self.get_draw_params(position);
        draw_texture_ex(t, x, y, c, p);
    }
	
	pub fn size(&self) -> Vec2 {
		let size = match self.animation {
			Some(ref a) => a.frame().dest_size,
			None => self.texture.size(),
		};
		
		size * self.scale 
	}
	
	pub fn clone_sprite(&self) -> Self {
		Self {
			texture: self.texture.weak_clone(),
			animation: self.animation.clone(),
			..*self
		}
	}
	
	pub fn flip_y(mut self, b: bool) -> Self {
		self.set_flip_y(b);
		self
	}
	
	pub fn set_flip_y(&mut self, b: bool) {
		self.flip_y = b;
	}
    
    pub fn set_size(&mut self, size: Vec2) {
        self.scale = size / self.size();
    }
}

type SpriteNames = HashMap<&'static str, Vec<&'static str>>;
type SpriteMap = HashMap<&'static str, Sprite>;
type FontMap = HashMap<&'static str, (Font, u16)>;

// Sprite Definitions. Organized into categories so that, in addition to the HashMap of sprites,
// users can also get lists of names within categories. 
// EX: assets.sprite_names["shmup_bullet"] -> &["shmup_bullet_small", "shmup_bullet_medium", "shmup_bullet_large"]
async fn create_sprites() -> (SpriteMap, SpriteNames) { 
    let mut defs = HashMap::new();
    
    defs.insert("flappy_bird", vec![
        ("flappy_bird", None),
        ("flappy_pipe_end", None),
        ("flappy_pipe_base", None),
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
			let sprite = Sprite {
				texture,
				animation: opt_anim.take(),
				scale: Sprite::DEFAULT_SCALE,
				color: WHITE,
				flip_y: false,
			};
			
            sprites.insert(name, sprite);
        }
    }
    
    (sprites, names)
}

async fn create_fonts() -> FontMap {
    let defs = HashMap::from([
        ("small", ("assets/pico-8-mono.ttf", 4)),
    ]);
    
    let mut font_map = HashMap::new();
    
    for (key, (path, base_size)) in defs.into_iter() {
        let font = load_ttf_font(path).await.unwrap();
        font_map.insert(key, (font, base_size));
    }
    
    font_map 
}

pub struct Assets {
    sprite_names: SpriteNames,
    
    sprites: SpriteMap,    
    fonts: FontMap,    
	// sounds: HashMap<&'static str, Sound>,
}

impl Assets {    
    pub async fn new() -> Self {    
        set_default_filter_mode(FilterMode::Nearest);
        
        let (sprites, sprite_names) = create_sprites().await;
        let fonts = create_fonts().await;
        
        Self {
            sprites,
            sprite_names,
            fonts,
        }
    }
    
    pub fn get_sprite_names(&self, category: &str) -> &[&'static str] {
        &self.sprite_names[category]
    }
    
    pub fn get_sprite(&self, name: &str) -> Sprite {
        match self.sprites.get(name) {
            Some(ref spr) => spr.clone_sprite(),
            None => panic!("No entry found for key {name}"),
        }
    }
    
    pub fn get_font(&self, name: &str) -> (Font, u16) {
        match self.fonts.get(name) {
            Some((ref font, ref base_size)) => (font.clone(), *base_size),
            None => panic!("No font with name {name} found"),
        }
    }
}
