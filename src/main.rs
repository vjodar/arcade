mod flappy_bird;

use macroquad::prelude::*;
use flappy_bird::FlappyBird;

fn window_conf() -> Conf {
    Conf {
        window_width: 400,
		window_height: 300,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
	let mut game = FlappyBird::new();
	
	loop {
		if is_key_pressed(KeyCode::Escape) { break }
		
		game.update();
		
		next_frame().await
	}
}