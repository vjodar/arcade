mod draw;
mod assets;
mod utils;
mod text;
mod common;

mod context {
    use std::iter::Iterator;
    use hecs::{ World, EntityBuilder, CommandBuffer };
    use crate::{
        draw::{ DrawCall, Drawable, DrawType, DrawableGenerator },
        common::Position,
        shmup::definitions::{
            ShmupDefinitions,
            shmup_definitions,
        },
        assets::Assets,
    };
    
    pub struct Context {
        pub shmup_definitions: ShmupDefinitions,        
        pub assets: Assets,
        pub world: World,
        pub entity_builder: EntityBuilder,
        pub command_buffer: CommandBuffer,
        pub drawable: DrawableGenerator,
    }
    
    impl Context {
        pub async fn new() -> Self {
            Self {
                shmup_definitions: shmup_definitions(),
                assets: Assets::new().await,
                world: World::new(),
                entity_builder: EntityBuilder::new(),
                command_buffer: CommandBuffer::new(),
                drawable: DrawableGenerator::new(),
            }
        }
        
        pub fn reset(&mut self) {
            self.world = World::new();
            self.entity_builder = EntityBuilder::new();
            self.command_buffer = CommandBuffer::new();
        }
        
        pub fn draw_calls<'a>(&'a mut self) -> impl Iterator<Item = DrawCall<'a>> {
            self.world
                .query_mut::<(&Drawable, &Position)>()
                .into_iter()
                .map(|(_, (drawable, Position(ref pos)))| DrawCall {
                    position: drawable.position_offset + *pos,
                    draw_type: &drawable.draw_type,
                    font: match drawable.draw_type {
                        DrawType::Text(_, font, _) => font.map(|f| self.assets.get_font(f)),
                        _ => None,
                    },
                    draw_order: drawable.draw_order,
                })
        }
    }
}
mod collision;
mod grid;
mod generational_array;
// mod shmup_construction_kit;
mod particle_editor;

mod flappy_bird;
mod breakout;
mod pong;
mod roguelike;
mod match3;
mod shmup;

mod ui;

use macroquad::prelude::*;
use crate::{
	context::Context,
    draw::DrawCall,
	text::TextParams,
	// shmup_construction_kit::ShmupConstructionKit,
    particle_editor::ParticleEditor,
	
	flappy_bird::FlappyBird,
    pong::Pong,
	breakout::Breakout,
	roguelike::Roguelike,
	match3::Match3,
	shmup::Shmup,
};

const FRAMERATE: f32 = 60.0;
const WINDOW_WIDTH: f32 = 200.0;
const WINDOW_HEIGHT: f32 = 200.0;
const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: WINDOW_WIDTH, h: WINDOW_HEIGHT };

struct MainMenu; 
impl MainMenu {	
	fn update(&mut self) -> Option<&str> {
		if is_key_pressed(KeyCode::Key0) {
			return Some("ShmupConstructionKit");
		}
        
        if is_key_pressed(KeyCode::Q) {
            return Some("ParticleEditor");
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
		
        let Vec2 { x, y } = SCREEN_RECT.center();
        TextParams::new(x, y).font_size(32).draw("MainMenu", None);
		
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
	// ShmupConstructionKitApp(ShmupConstructionKit),
    ParticleEditorApp(ParticleEditor),
}

impl App {
	fn new(name: &str, ctx: &mut Context) -> Self {		
		use App::*;
		
		match name {
			"MainMenu" => MainMenuApp(MainMenu),
			"FlappyBird" => FlappyBirdApp(FlappyBird::new(ctx)),
			"Pong" => PongApp(Pong::new(ctx)),
			"Breakout" => BreakoutApp(Breakout::new()),
			"Roguelike" => RoguelikeApp(Roguelike::new()),
			"Match3" => Match3App(Match3::new()),
			"Shmup" => ShmupApp(Shmup::new(ctx)),
			// "ShmupConstructionKit" => ShmupConstructionKitApp(ShmupConstructionKit::new(ctx)),
            "ParticleEditor" => ParticleEditorApp(ParticleEditor::new()),
			
			&_ => panic!("\n'{name}' is not a valid app name!\n"),
		}
	}
	
	fn update(&mut self, ctx: &mut Context) -> Option<&str> {		
		use App::*;
		
		match self {
			MainMenuApp(app) => app.update(),
			FlappyBirdApp(app) => app.update(ctx),
			PongApp(app) => app.update(ctx),
			BreakoutApp(app) => app.update(),
			RoguelikeApp(app) => app.update(),
			Match3App(app) => app.update(),
			ShmupApp(app) => app.update(ctx),
			// ShmupConstructionKitApp(app) => app.update(ctx),
            ParticleEditorApp(app) => app.update(ctx),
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
    render_target_cam.render_target = Some(render_target);
    
    let mut ctx = Context::new().await;
	let mut app = App::new("MainMenu", &mut ctx);
    let mut draw_buffer = Vec::new();
    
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
        let next_app = app.update(&mut ctx);
        
        // Sort and draw all Drawable Components
        draw_buffer.extend(ctx.draw_calls());
        // draw_buffer.sort_unstable_by(DrawCall::sort);
        draw_buffer.sort_unstable_by(|a, b| a.draw_order.cmp(&b.draw_order));
        draw_buffer.drain(..).for_each(DrawCall::draw);
        // This tells the compiler that the Vec is safe to reuse and won't invalidate any borrows.
        draw_buffer = draw_buffer.into_iter().map(|_| unreachable!()).collect();
        
        {
            let _t = Texture2D::empty();
            let arr = [
                (DrawOrder(0, 3), WHITE), 
                (DrawOrder(0, 2), RED), 
                (DrawOrder(0, 1), GREEN),
                (DrawOrder(0, 0), BLUE),
            ];
            for (i, (order, color)) in arr.iter().enumerate() {
                let i = i as f32;
                // {
                    // let p = 20. + 10. * i;
                    // draw_texture_ex_sorted(*order, &_t, p, p, *color, DrawTextureParams {
                        // dest_size: Some(vec2(20., 20.)),
                        // ..Default::default()
                    // });
                // }
                // {
                    // let v1 = vec2(20., 20.) + 10.0 * i;
                    // let v2 = v1 + vec2(20., 20.);
                    // let v3 = v1 + vec2(-20., 20.);
                    // // draw_triangle_sorted(*order, v1, v2, v3, *color);
                    // draw_triangle_lines_sorted(*order, v1, v2, v3, 1.0, *color);
                // }
                // {
                    // let x1 = 20.0 + 10.0 * i;
                    // draw_line_sorted(*order, x1, x1, x1 + 20., x1 + 20., 3., *color);                    
                // }
                // {
                    // let p = 20.0 + 10.0 * i;
                    // draw_rectangle_sorted(*order, p, p, 30.0, 20.0, *color);                    
                    // draw_rectangle_lines_sorted(*order, p, p, 30.0, 20.0, 1.0, *color);
                    // draw_rectangle_ex_sorted(*order, p, p, 30.0, 20.0, DrawRectangleParams {
                        // offset: Vec2::ZERO,
                        // rotation: 45.0_f32.to_radians(),
                        // color: *color,
                    // });
                    // draw_rectangle_lines_ex_sorted(*order, p, p, 30.0, 20.0, 1.0, DrawRectangleParams {
                        // offset: Vec2::ZERO,
                        // rotation: 45.0_f32.to_radians(),
                        // color: *color,
                    // });
                // }
                {
                    let p = 20.0 + 10.0 * i;
                    // draw_circle_sorted(*order, p, p, 30.0, *color);
                    // draw_poly_sorted(*order, p, p, 3, 20., f32::to_radians(90.0), *color);
                    draw_circle_lines_sorted(*order, p, p, 20.0, 1.0, *color);
                    // draw_arc_sorted(*order, p, p, 10.0, 10.0, 3.0, *color);
                }
            }
        }
        
		if let Some(app_name) = next_app {
            ctx.reset();
			app = App::new(app_name, &mut ctx);
		}

        // ------------------------------------------------------------------------
        // Begin drawing the window screen
        // ------------------------------------------------------------------------
        set_default_camera();

        clear_background(DARKGRAY); // Will be the letterbox color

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
        );
		
		next_frame().await
	}
}