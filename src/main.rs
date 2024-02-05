mod flappy_bird;
mod pong;

use macroquad::prelude::*;
use flappy_bird::FlappyBird;
use pong::Pong;

fn window_conf() -> Conf {
    Conf {
        window_width: 400,
		window_height: 300,
        ..Default::default()
    }
}

enum AppName {
	FlappyBird,
	Pong,
}

enum App {
	FlappyBird(FlappyBird),
	Pong(Pong),
}

impl App {
	fn new(name: AppName) -> Self {
		match name {
			AppName::FlappyBird => Self::FlappyBird(FlappyBird::new()),
			AppName::Pong => Self::Pong(Pong::new()),
		}
	}
	
	fn update(&mut self) {
		match self {
			Self::FlappyBird(app) => app.update(),
			Self::Pong(app) => app.update(),
		}
	}
}

#[macroquad::main(window_conf)]
async fn main() {
	let mut app = App::new(AppName::FlappyBird);
	
	loop {
		if is_key_pressed(KeyCode::Escape) { return }
		
		if is_key_pressed(KeyCode::Backspace) {
			app = App::new(AppName::Pong);
		}
		
		app.update();
		
		next_frame().await
	}
}