use std::collections::HashMap;
use macroquad::prelude::*;

pub const SHMUP_BULLET_TEXTURES: [&'static str; 3] = [
	"shmup_bullet_small",
	"shmup_bullet_medium",
	"shmup_bullet_large",
];

pub const SHMUP_ENEMY_TEXTURES: [&'static str; 12] = [
	"shmup_enemy_00",
	"shmup_enemy_01",
	"shmup_enemy_02",
	"shmup_enemy_03",
	"shmup_enemy_04",
	"shmup_enemy_05",
	"shmup_enemy_06",
	"shmup_enemy_07",
	"shmup_enemy_08",
	"shmup_enemy_09",
	"shmup_enemy_10",
	"shmup_boss",
];

pub struct Assets {
	textures: HashMap<&'static str, Texture2D>,
	// sounds: HashMap<&'static str, Sound>,
}

impl Assets {
    pub async fn new() -> Self {
        let names = [
            "shmup_player",
        ];
        
        let texture_iter = {
            names
                .into_iter()
                .chain(SHMUP_BULLET_TEXTURES)
                .chain(SHMUP_ENEMY_TEXTURES)
        };
        
        let mut textures = HashMap::new();
        for name in texture_iter {
            let t = load_texture(&format!("assets/{name}.png")).await.unwrap();
            t.set_filter(FilterMode::Nearest);
            textures.insert(name, t);
        }
        
        Self {
            textures,
        }
    }
    
    pub fn get_texture(&self, name: &str) -> Texture2D {
        self.textures[name].weak_clone()
    }
}
