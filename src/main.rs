mod flappy_bird;
mod pong;

use macroquad::prelude::*;
use flappy_bird::FlappyBird;
use pong::Pong;

const FRAMERATE: f32 = 60.0;
const WINDOW_WIDTH: f32 = 400.0;
const WINDOW_HEIGHT: f32 = 300.0;

enum App {
	FlappyBirdApp(FlappyBird),
	PongApp(Pong),
}

impl App {
	fn new(name: &str) -> Self {		
		use App::*;
		
		match name {
			"FlappyBird" => FlappyBirdApp(FlappyBird::new()),
			"Pong" => PongApp(Pong::new()),
			
			&_ => panic!("\n'{name}' is not a valid app name!\n"),
		}
	}
	
	fn update(&mut self) {		
		use App::*;
		
		match self {
			FlappyBirdApp(app) => app.update(),
			PongApp(app) => app.update(),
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

#[macroquad::main(window_conf)]
async fn main() {
	let mut app = App::new("Pong");
	
	loop {
		if is_key_pressed(KeyCode::Escape) { return }
		
		if is_key_pressed(KeyCode::Backspace) {
			app = App::new("FlappyBird");
		}
		
		app.update();
		
		next_frame().await
	}
}