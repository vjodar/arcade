mod draw;
mod assets;
mod utils;
mod common;

mod context {
    use hecs::{ World, CommandBuffer };
    use crate::{
        draw::draw_buffer::DrawBuffer,
        shmup::definitions::{
            ShmupDefinitions,
            shmup_definitions,
        },
        assets::Assets,
        particles::ParticleEmitter,
    };
    
    // Used to get unique, incrementing values (for DrawOrder by spawn order)
    pub struct Counter(i32);
    impl Counter {
        fn new() -> Self {
            Self(i32::MIN)
        }
        
        pub fn next(&mut self) -> i32 {
            let Self(ref mut i) = self;
            *i += 1;
            *i
        }
    }
    
    pub struct Context {
        pub shmup_definitions: ShmupDefinitions,        
        pub assets: Assets,
        pub world: World,
        pub command_buffer: CommandBuffer,
        pub counter: Counter,
        pub particle_emitter: ParticleEmitter,
        pub draw: DrawBuffer,
    }
    
    impl Context {
        pub async fn new() -> Self {
            let assets = Assets::new().await;
            let draw = DrawBuffer::new(&assets);

            Self {
                shmup_definitions: shmup_definitions(),
                assets,
                world: World::new(),
                command_buffer: CommandBuffer::new(),
                counter: Counter::new(),
                particle_emitter: ParticleEmitter::new(),
                draw,
            }
        }
        
        pub fn reset(self) -> Self {
            Self {
                world: World::new(),
                command_buffer: CommandBuffer::new(),
                counter: Counter::new(),
                draw: self.draw,
                shmup_definitions: self.shmup_definitions,
                assets: self.assets,
                particle_emitter: self.particle_emitter,
            }
        }
    }
}
mod collision;
mod physics;
mod grid;
mod generational_array;
mod shmup_construction_kit;
mod particles;

mod flappy_bird;
mod breakout;
mod pong;
mod roguelike;
mod match3_ecs;
mod shmup;
mod asteroids;
mod bejeweled;

mod ui;

use macroquad::prelude::*;
use crate::{
	context::Context,
	draw::TextBox,
	shmup_construction_kit::ShmupConstructionKit,
    particles::editor::ParticleEditor,
	
	flappy_bird::FlappyBird,
    pong::Pong,
	breakout::Breakout,
	roguelike::Roguelike,
	match3_ecs::Match3,
	shmup::Shmup,
    asteroids::Asteroids,
    bejeweled::Bejeweled,    
};

const FRAMERATE: f32 = 60.0;
const WINDOW_WIDTH: f32 = 200.0;
const WINDOW_HEIGHT: f32 = 200.0;
const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: WINDOW_WIDTH, h: WINDOW_HEIGHT };

struct MainMenu; 
impl MainMenu {	
	fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let t_box = TextBox::new().font_scale(2);
        let text = crate::draw::draw_buffer::Text::Str("Main Menu");
        ctx.draw.text(&t_box, &text, SCREEN_RECT.center());
        menu_select()
	}
}

pub fn menu_select() -> Option<&'static str> {        
    get_last_key_pressed().and_then(|k| match k {
        KeyCode::Key1 => Some("FlappyBird"),
        KeyCode::Key2 => Some("Pong"),
        KeyCode::Key3 => Some("Asteroids"),
        KeyCode::Key4 => Some("Match3"),
        KeyCode::Key5 => Some("Roguelike"),        
        KeyCode::Q => Some("Bejeweled"),
        KeyCode::W => Some("Breakout"),
        KeyCode::E => Some("Shmup"),
        KeyCode::A => Some("ParticleEditor"),
        KeyCode::S => Some("ShmupConstructionKit"),
        _ => None,
    })
}

enum App {
	MainMenuApp(MainMenu),
	FlappyBirdApp(FlappyBird),
	PongApp(Pong),
	BreakoutApp(Breakout),
	RoguelikeApp(Roguelike),
	Match3App(Match3),
	ShmupApp(Shmup),
	ShmupConstructionKitApp(ShmupConstructionKit),
    ParticleEditorApp(ParticleEditor),
    AsteroidsApp(Asteroids),
    BejeweledApp(Bejeweled),
}

impl App {
	fn new(name: &str, ctx: &mut Context) -> Self {		
		use App::*;
        
		match name {
			"MainMenu" => MainMenuApp(MainMenu),
			"FlappyBird" => FlappyBirdApp(FlappyBird::new(ctx)),
			"Pong" => PongApp(Pong::new(ctx)),
			"Breakout" => BreakoutApp(Breakout::new(ctx)),
			"Roguelike" => RoguelikeApp(Roguelike::new()),
			"Match3" => Match3App(Match3::new(ctx)),
			"Shmup" => ShmupApp(Shmup::new(ctx)),
			"ShmupConstructionKit" => ShmupConstructionKitApp(ShmupConstructionKit::new(ctx)),
            "ParticleEditor" => ParticleEditorApp(ParticleEditor::new(ctx)),
            "Asteroids" => AsteroidsApp(Asteroids::new(ctx)),
            "Bejeweled" => BejeweledApp(Bejeweled::new(ctx)),
			
			&_ => panic!("\n'{name}' is not a valid app name!\n"),
		}
	}
	
	fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {    
		use App::*;
        
        // {
            // physics::test::_test();
            // if true { return None }
        // }
        
		match self {
			MainMenuApp(app) => app.update(ctx),
			FlappyBirdApp(app) => app.update(ctx),
			PongApp(app) => app.update(ctx),
			BreakoutApp(app) => app.update(ctx),
			RoguelikeApp(app) => app.update(),
			Match3App(app) => app.update(ctx),
			ShmupApp(app) => app.update(ctx),
			ShmupConstructionKitApp(app) => app.update(ctx),
            ParticleEditorApp(app) => app.update(ctx),
            AsteroidsApp(app) => app.update(ctx),
            BejeweledApp(app) => app.update(ctx),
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
fn get_virtual_mouse() -> Vec2 {
	let scale = get_scale();
	let (mouse_x, mouse_y) = mouse_position();
	let mouse_x = (mouse_x - (screen_width() - (WINDOW_WIDTH * scale)) * 0.5) / scale;
	let mouse_y = (mouse_y - (screen_height() - (WINDOW_HEIGHT * scale)) * 0.5) / scale;
	return vec2(mouse_x, mouse_y);
}

mod pause_menu {
    use crate::{
        context::Context, 
        draw::{TextBox, FontSize, draw_buffer::Text},
    };
    use super::SCREEN_RECT;
    
    pub struct PauseMenu {
        is_active: bool,
    }

    impl PauseMenu {
        pub fn new() -> Self {
            Self { is_active: false }
        }
        
        pub fn is_active(&self) -> bool {
            self.is_active
        }
        
        pub fn toggle(&mut self) {
            self.is_active = !self.is_active;
        }
        
        pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
            self.draw(ctx);
            crate::menu_select().map(|app| {
                self.toggle();
                app
            })
        }
        
        pub fn draw(&self, ctx: &mut Context) {
            use macroquad::prelude::vec2;
            let t_box = TextBox::new().font_size(FontSize::Big).font_scale(2);
            let t = Text::Str("Pause");
            [
                (vec2(0.5, 0.5), SCREEN_RECT.center()),
                (vec2(0.0, 0.0), vec2(SCREEN_RECT.left(), 0.0)),
                (vec2(1.0, 0.0), vec2(SCREEN_RECT.right(), 0.0)),
                (vec2(0.0, 1.0), vec2(0.0, SCREEN_RECT.bottom())),
                (vec2(1.0, 1.0), SCREEN_RECT.point() + SCREEN_RECT.size()),
            ].into_iter().for_each(|(align, pos)| ctx.draw.text(&t_box.align(align), &t, pos));
        }
    }    
}

#[macroquad::main(window_conf)]
async fn main() {
	// Seed RNG
	rand::srand(miniquad::date::now() as u64);
    set_default_filter_mode(FilterMode::Nearest);
	
	// Setup 'render_target', used to hold the rendering result so we can resize it
    let render_target = render_target(WINDOW_WIDTH as u32, WINDOW_HEIGHT as u32);
    render_target.texture.set_filter(FilterMode::Nearest);

    // Setup camera for the virtual screen, that will render to 'render_target'
    let mut render_target_cam = Camera2D::from_display_rect(SCREEN_RECT);
    render_target_cam.render_target = Some(render_target);

    request_new_screen_size(400.0, 400.0);
    
    assets::init_fonts().await;
    let mut ctx = Context::new().await;
	let mut app = App::new("MainMenu", &mut ctx);
    let mut pause_menu = pause_menu::PauseMenu::new();
    
	loop {
		// Close program
		if is_key_pressed(KeyCode::Escape) { return }

        // ------------------------------------------------------------------------
        // Begin drawing the virtual screen to 'render_target'
        // ------------------------------------------------------------------------
        set_camera(&render_target_cam);
		
		clear_background(BLACK);
		
        if is_key_pressed(KeyCode::GraveAccent) || is_key_pressed(KeyCode::Backslash) { pause_menu.toggle() }
        // get_last_key_pressed().map(|k| TextBox::new().draw(&format!("{k:?}"), SCREEN_RECT.center()));
        
        let update_result = match pause_menu.is_active() {
            true => pause_menu.update(&mut ctx),
            false => app.update(&mut ctx),
        };

        ctx.draw.flush();
        
        if let Some(app_name) = update_result {
            ctx = ctx.reset();
            app = App::new(app_name, &mut ctx);            
        }

        // ------------------------------------------------------------------------
        // Begin drawing the window screen
        // ------------------------------------------------------------------------
        set_default_camera();

        clear_background(DARKGRAY); // Will be the letterbox color
		
		// Get required scaling value
        let scale = get_scale();

        // Draw 'render_target' to window screen, properly scaled and letterboxed
        draw_texture_ex(
            &render_target_cam.render_target.as_ref().unwrap().texture,
            (screen_width() - (WINDOW_WIDTH * scale)) * 0.5,
            (screen_height() - (WINDOW_HEIGHT * scale)) * 0.5,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(WINDOW_WIDTH * scale, WINDOW_HEIGHT * scale)),
                flip_y: true, // Must flip y otherwise 'render_target' will be upside down
                ..Default::default()
            },
            None,
        );
		
		next_frame().await
	}
}