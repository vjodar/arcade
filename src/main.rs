mod utils;
mod collision;
mod grid;
mod generational_array;
// mod sprite_editor;
// mod sprite;
mod shmup_construction_kit;

mod flappy_bird;
mod breakout;
mod pong_ecs;
mod roguelike;
mod match3;
mod shmup;

use std::collections::HashMap;
use macroquad::prelude::*;
use crate::{
	utils::text,
	// sprite_editor::SpriteEditor,
	shmup_construction_kit::ShmupConstructionKit,
	
	flappy_bird::FlappyBird,
	pong_ecs::Pong,
	breakout::Breakout,
	roguelike::Roguelike,
	match3::Match3,
	shmup::Shmup,
};

const FRAMERATE: f32 = 60.0;
const WINDOW_WIDTH: f32 = 400.0;
const WINDOW_HEIGHT: f32 = 300.0;
const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: 400.0, h: 300.0 };

struct Assets {
	textures: HashMap<&'static str, Texture2D>,
}

impl Assets {
	fn new() -> Self {
		let paths = [
			"shmup_bullet",
			"shmup_player",
			"shmup_enemy_0",
		];
		
		let mut textures = HashMap::with_capacity(paths.len());
		for path in paths.into_iter() {
			// let t = load_texture(&format!("assets/{path}.png")).await.unwrap();
			let t = Texture2D::from_file_with_format(
				include_bytes!("../assets/shmup_bullet.png"),
				None,
			);
			t.set_filter(FilterMode::Nearest);
			textures.insert(path, t);
		}
		
		Self { textures }
	}
	
	pub fn get_texture(&self, name: &str) -> Texture2D {
		self.textures[name].weak_clone()
	}
}

struct MainMenu; 
impl MainMenu {	
	fn update(&mut self) -> Option<&str> {
		if !is_key_pressed(KeyCode::Key0) {
			return Some("ShmupConstructionKit");
		}
		
		if is_key_pressed(KeyCode::Key1) {
			return Some("FlappyBird");
		}
		
		if is_key_pressed(KeyCode::Key2) {
			return Some("Pong");
		}
		
		if is_key_pressed(KeyCode::Key3) {
			return Some("Breakout");
		}
		
		if is_key_pressed(KeyCode::Key4) {
			return Some("Match3");
		}
		
		if is_key_pressed(KeyCode::Key5) {
			return Some("Roguelike");
		}
		
		if is_key_pressed(KeyCode::Key6) {
			return Some("Shmup");
		} 
		
		text("Main Menu", 200.0, 150.0, 50);
		
		None
	}
}

enum App {
	MainMenuApp(MainMenu),
	FlappyBirdApp(FlappyBird),
	PongApp(Pong),
	BreakoutApp(Breakout),
	RoguelikeApp(Roguelike),
	Match3App(Match3),
	ShmupApp(Shmup),
	// SpriteEditorApp(SpriteEditor),
	ShmupConstructionKitApp(ShmupConstructionKit),
}

impl App {
	fn new(name: &str, assets: &Assets) -> Self {		
		use App::*;
		
		match name {
			"MainMenu" => MainMenuApp(MainMenu),
			"FlappyBird" => FlappyBirdApp(FlappyBird::new()),
			"Pong" => PongApp(Pong::new()),
			"Breakout" => BreakoutApp(Breakout::new()),
			"Roguelike" => RoguelikeApp(Roguelike::new()),
			"Match3" => Match3App(Match3::new()),
			"Shmup" => ShmupApp(Shmup::new(assets)),
			// "SpriteEditor" => SpriteEditorApp(SpriteEditor::new()),
			"ShmupConstructionKit" => ShmupConstructionKitApp(ShmupConstructionKit::new(assets)),
			
			&_ => panic!("\n'{name}' is not a valid app name!\n"),
		}
	}
	
	fn update(&mut self) -> Option<&str> {		
		use App::*;
		
		match self {
			MainMenuApp(app) => app.update(),
			FlappyBirdApp(app) => app.update(),
			PongApp(app) => app.update(),
			BreakoutApp(app) => app.update(),
			RoguelikeApp(app) => app.update(),
			Match3App(app) => app.update(),
			ShmupApp(app) => app.update(),
			// SpriteEditorApp(app) => app.update(),
			ShmupConstructionKitApp(app) => app.update(),
		}
	}
}

fn window_conf() -> Conf {
    Conf {
        window_width: WINDOW_WIDTH as i32,
		window_height: WINDOW_HEIGHT as i32,
        ..Default::default()
    }
}

// Return the scaling value of the virtual screen.
fn get_scale() -> f32 {
	return f32::min(
		screen_width() / WINDOW_WIDTH,
		screen_height() / WINDOW_HEIGHT,
	);
}

// Return the mouse position in virtual screen space.
fn get_virtual_mouse() -> (f32, f32) {
	let scale = get_scale();
	let (mouse_x, mouse_y) = mouse_position();
	let mouse_x = (mouse_x - (screen_width() - (WINDOW_WIDTH * scale)) * 0.5) / scale;
	let mouse_y = (mouse_y - (screen_height() - (WINDOW_HEIGHT * scale)) * 0.5) / scale;
	return (mouse_x, mouse_y);
}

#[macroquad::main(window_conf)]
async fn main() {
	// Seed RNG
	rand::srand(miniquad::date::now() as u64);
	
	// Setup 'render_target', used to hold the rendering result so we can resize it
    let render_target = render_target(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32);
    render_target.texture.set_filter(FilterMode::Nearest);

    // Setup camera for the virtual screen, that will render to 'render_target'
    let mut render_target_cam = Camera2D::from_display_rect(
		Rect::new(0., 0., WINDOW_WIDTH, WINDOW_HEIGHT)
	);
    render_target_cam.render_target = Some(render_target.clone());
	
	let assets = Assets::new();
	let mut app = App::new("MainMenu", &assets);
	
	loop {
		// Close program
		if is_key_pressed(KeyCode::Escape) { return }
		
		// Get required scaling value
        let scale = get_scale();

        // ------------------------------------------------------------------------
        // Begin drawing the virtual screen to 'render_target'
        // ------------------------------------------------------------------------
        set_camera(&render_target_cam);
		
		clear_background(BLACK);
		
		// Run app. If update returns Some(app_name), switch to that app 
		if let Some(app_name) = app.update() {
			app = App::new(app_name, &assets);
		}

        // ------------------------------------------------------------------------
        // Begin drawing the window screen
        // ------------------------------------------------------------------------
        set_default_camera();

        clear_background(DARKGRAY); // Will be the letterbox color

        // Draw 'render_target' to window screen, properly scaled and letterboxed
        draw_texture_ex(
            &render_target.texture,
            (screen_width() - (WINDOW_WIDTH * scale)) * 0.5,
            (screen_height() - (WINDOW_HEIGHT * scale)) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WINDOW_WIDTH * scale, WINDOW_HEIGHT * scale)),
                flip_y: true, // Must flip y otherwise 'render_target' will be upside down
                ..Default::default()
            },
        );
		
		next_frame().await
	}
}