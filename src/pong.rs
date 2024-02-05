mod player {
	use macroquad::prelude::*;
	
	const PLAYER_WIDTH: f32 = 10.0;
	const PLAYER_HEIGHT: f32 = 50.0;
	const PLAYER_SPAWN_X: f32 = 20.0;
	const PLAYER_SPAWN_Y: f32 = (300.0 - PLAYER_HEIGHT) * 0.5;
	const PLAYER_COLOR: Color = LIGHTGRAY;
	
	pub struct Player {
		collider: Rect,
		velocity: Vec2,
	}
	
	impl Player {
		pub fn new() -> Self {
			let x = PLAYER_SPAWN_X;
			let y = PLAYER_SPAWN_Y;
			let w = PLAYER_WIDTH;
			let h = PLAYER_HEIGHT;
			
			Self {
				collider: Rect::new(x, y, w, h),
				velocity: Vec2::new(0.0, 0.0),
			}
		}
		
		pub fn update(&mut self) {
			let dt = get_frame_time();
			
			self.collider.x += self.velocity.x * dt;
			self.collider.y += self.velocity.y * dt;
		}
		
		pub fn draw(&self) {			
			let Rect { x, y, w, h } = self.collider;
			draw_rectangle(x, y, w, h, PLAYER_COLOR);
		}
	}
}

mod ball {
	use macroquad::prelude::*;
	
	const BALL_SIZE: f32 = 15.0;
	const BALL_SPAWN_X: f32 = (400.0 - BALL_SIZE) * 0.5;
	const BALL_SPAWN_Y: f32 = (300.0 - BALL_SIZE) * 0.5;
	const BALL_COLOR: Color = WHITE;
	
	pub struct Ball {
		collider: Rect,
		velocity: Vec2,
	}
	
	impl Ball {
		pub fn new() -> Self {
			let x = BALL_SPAWN_X;
			let y = BALL_SPAWN_Y;
			let w = BALL_SIZE;
			let h = BALL_SIZE;
			let vx = 10.0;
			let vy = 10.0;
			
			Self {
				collider: Rect::new(x, y, w, h),
				velocity: Vec2::new(vx, vy),
			}
		}
		
		pub fn update(&mut self) {
			let dt = get_frame_time();
			
			self.collider.x += self.velocity.x * dt;
			self.collider.y += self.velocity.y * dt;
		}
		
		pub fn draw(&self) {
			let Rect { x, y, w, h } = self.collider;
			draw_rectangle(x, y, w, h, BALL_COLOR);
		}
	}
}

use macroquad::prelude::*;
use player::Player;
use ball::Ball;

enum State {
	Title,
	Play,
	GameOver,
}

pub struct Pong {
	state: State,
	player: Player,
    ball: Ball,
}

fn update_title(game: &mut Pong) {
	if is_key_pressed(KeyCode::Space) {
		game.state = State::Play;
	}
	
	draw_text("Start!", 50.0, 50.0, 50.0, WHITE);
}

fn update_play(game: &mut Pong) {
	game.player.update();
	game.ball.update();
		
	game.player.draw();
	game.ball.draw();
}

fn update_gameover(game: &mut Pong) {
	if is_key_pressed(KeyCode::Space) {
		game.state = State::Play
	}
	
	draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
}

impl Pong {
    pub fn new() -> Self {
        Self {
			state: State::Title,
			player: Player::new(),
			ball: Ball::new(),
		}
    }
	
	pub fn update(&mut self) {
		match self.state {
			State::Title => update_title(self),
			State::Play => update_play(self),
			State::GameOver => update_gameover(self),
		}
	}
}