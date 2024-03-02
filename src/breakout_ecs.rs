mod components {
	pub enum BallState {
		Serve(Timer),
		Move,
		Dead,
	}
	
	pub struct Timer {
		pub current: f32, 
		pub limit: f32,
	}
}

mod ball;
// mod brick;

use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH,
	WINDOW_HEIGHT,
	utils::{
		text,
	},
	breakout_ecs::{
		components::*,
		ball::Ball,
		// brick::Brick,
	}
};

enum State {
	Title,
	Play,
	Gameover(String),
}

pub struct Breakout {
	state: State,
	balls: Vec<Ball>,
}

impl Breakout {
	pub fn new() -> Self {
		Self { 
			state: State::Title,  
			balls: Vec::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover(_) => self.update_gameover(),
		}
		
		if is_key_pressed(KeyCode::Backspace) { Some("MainMenu") } else { None }
	}
	
	fn update_title(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.balls.push(Ball::new());
			self.state = State::Play;
			return;
		} 
		
		if is_key_pressed(KeyCode::Z) {
			self.state = State::Gameover(String::from("Hi!"));
			return;
		}
		
		text("Breakout", 200., 100., 50);
		text("Move paddle with ARROW KEYS", 200., 160., 25);
		text("Start: SPACEBAR", 200., 220., 25);
		
	}
	
	fn update_play(&mut self) {
		ball_state_machine(self);
		resolve_ball_wall_collision(self);
		remove_dead_balls(self);
		
		draw_balls(self);
	}
	
	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			*self = Breakout::new();
			self.state = State::Play;
			return;
		}		
		
		if let State::Gameover(t) = &self.state {
			text(&t, 200., 100., 50);			
		}
		text("Play Again: SPACEBAR", 200.0, 200.0, 25);
		text("Main Menu: BACKSPACE", 200.0, 230.0, 25);
	}
}

fn ball_state_machine(game: &mut Breakout) {
	let query = game.balls 
		.iter_mut()
		.map(|e| (
			&mut e.state,
			&mut e.collider, 
			&e.velocity
		));
	
	let dt = get_frame_time();
	for (state, collider, velocity) in query {
		match state {
			BallState::Serve(ref mut timer) => {
				timer.current += get_frame_time();	
				if timer.current > timer.limit {
					*state = BallState::Move;
				}
			}			
			
			BallState::Move => {
				collider.x += velocity.x * dt;
				collider.y += velocity.y * dt;
				
				if collider.top() > WINDOW_HEIGHT {
					*state = BallState::Dead;
				}				
			}
			
			BallState::Dead => (),
		};
	}
}

fn resolve_ball_wall_collision(game: &mut Breakout) {
	let query = game.balls 
		.iter_mut()
		.map(|e| (&mut e.collider, &mut e.velocity));
		
	for (collider, velocity) in query {
		if collider.left() < 0.0 {
			collider.x = 0.0;
			velocity.x *= -1.0;
			
		} else if collider.right() > WINDOW_WIDTH {
			collider.x = WINDOW_WIDTH - collider.w;
			velocity.x *= -1.0;
		}
		
		if collider.top() < 0.0 {
			collider.y = 0.0;
			velocity.y *= -1.0;
		} 
	}
}

fn remove_dead_balls(game: &mut Breakout) {
	game.balls.retain(|e| if let BallState::Dead = e.state {false} else {true});
}

fn draw_balls(game: &Breakout) {
	let query = game.balls
		.iter()
		.map(|e| e.collider);
	
	for collider in query {
		let Rect { x, y, w, h } = collider;
		draw_rectangle(x, y, w, h, WHITE);
	}
}