use std::collections::HashMap;
use macroquad::prelude::*;

pub const SHMUP_BULLET_TEXTURES: [&'static str; 3] = [
	"shmup_bullet_small",
	"shmup_bullet_medium",
	"shmup_bullet_large",
];

pub const SHMUP_ENEMY_TEXTURES: [&'static str; 13] = [
	"shmup_enemy_0",
	"shmup_enemy_1",
	"shmup_enemy_2",
	"shmup_enemy_3",
	"shmup_enemy_4",
	"shmup_enemy_5",
	"shmup_enemy_6",
	"shmup_enemy_7",
	"shmup_enemy_8",
	"shmup_enemy_9",
	"shmup_enemy_10",
	"shmup_enemy_11",
	"shmup_boss",
];

static mut ASSETS: Option<Assets> = None;

struct Assets {
	textures: HashMap<&'static str, Texture2D>,
	// sounds: HashMap<&'static str, Sound>,
}

pub async fn init_assets() {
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
	
	unsafe {
		ASSETS = Some(Assets { textures	});
	}
}

fn get_assets() -> &'static Assets {
	unsafe {
		ASSETS.as_ref().unwrap()
	}
}

pub fn get_texture(name: &str) -> Texture2D {
	get_assets().textures[name].weak_clone()
}