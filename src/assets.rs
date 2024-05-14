use std::collections::HashMap;
use macroquad::prelude::*;

static mut ASSETS: Option<Assets> = None;

struct Assets {
	textures: HashMap<&'static str, Texture2D>,
	// sounds: HashMap<&'static str, Sound>,
}

pub async fn init_assets() {
	let names = [
		"shmup_bullet",
		"shmup_player",
		"shmup_enemy_0",
	];
	
	let mut textures = HashMap::with_capacity(names.len());
	for name in names.into_iter() {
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