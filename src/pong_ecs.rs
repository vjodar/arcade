mod systems;
mod ball;
mod paddle;
mod scoreboard;
mod spawner;

use macroquad::prelude::*;
use crate::{
	utils::{
		text,
	},
	pong_ecs::{
		components::*,
		systems::*,
		ball::new_ball,
		spawner::new_spawner,
		paddle::{
			new_player,
			new_enemy,
		},
		scoreboard::{
			new_player_scoreboard,
			new_enemy_scoreboard,
		},
	}
};

mod components {	
	pub struct Ball;
	pub struct Player;
	pub struct Enemy;
	pub struct Paddle;
	pub struct Scoreboard;
	pub struct Reset;
	pub struct Spawner;
	pub enum BallState {
		Idle,
		Move,
	}
	pub enum EnemyState {
		Idle,
		Move { y_target: f32 },		
	}
	pub struct Timer {
		pub current: f32,
		pub limit: f32,
	}
}

#[derive(Default)]
pub struct Entity {
	ball: Option<Ball>,
	ball_state: Option<BallState>,
	collider: Option<Rect>,
	speed: Option<f32>,
	velocity: Option<Vec2>,
	color: Option<Color>,
	player: Option<Player>,
	enemy: Option<Enemy>,
	paddle: Option<Paddle>,
	scoreboard: Option<Scoreboard>,
	score: Option<u32>,
	text: Option<String>,
	position: Option<Vec2>,
	size: Option<f32>,
	reset: Option<Reset>,
	enemy_state: Option<EnemyState>,
	timer: Option<Timer>,
	spawner: Option<Spawner>,
}

pub enum State {
	Title,
	Play,
	Gameover,
}

pub struct Pong {
	state: State,
    entities: Vec<Entity>,
	gameover_text: String,
	game_point: u32,
}

impl Pong {
    pub fn new() -> Self {	
		let state = State::Title;
		let entities = new_entities();
	
		return Self {
			state,
			entities,
			gameover_text: String::new(),
			game_point: 10,
		}
    }
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::Title => self.update_title(),
			State::Play => self.update_play(),
			State::Gameover => self.update_gameover(),
		};
		
		if is_key_pressed(KeyCode::Backspace) {
			return Some("MainMenu");
		}
		
		return None;
	}

	fn update_title(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
		}
		
		text("Pong", 200.0, 100.0, 50);
		text("Move paddle with ARROW KEYS", 200.0, 160.0, 25);
		text("A new ball spawns every 10sec!", 200.0, 190.0, 25);
		text("Start: SPACEBAR", 200.0, 230.0, 25);
	}

	fn update_play(&mut self) {	
		handle_input(&mut self.entities);
		ball_state_machine(&mut self.entities);
		run_enemy_target_timer(&mut self.entities);
		enemy_state_machine(&mut self.entities);
		clamp_paddles(&mut self.entities);
		resolve_collisions(&mut self.entities);
		bounce_off_walls(&mut self.entities);
		score_goal(&mut self.entities);
		spawn_new_ball(&mut self.entities);
		
		draw_scoreboard(&self.entities);
		draw_collider(&self.entities); 
		
		reset_balls(&mut self.entities);
		check_gameover(self);
	}

	fn update_gameover(&mut self) {
		if is_key_pressed(KeyCode::Space) {
			self.state = State::Play;
			self.entities = new_entities();
		}
		
		text(&self.gameover_text, 200.0, 100.0, 50);
		text("Play Again: SPACEBAR", 200.0, 200.0, 25);
		text("Main Menu: BACKSPACE", 200.0, 230.0, 25);
	}
}

fn new_entities() -> Vec<Entity> {
	return vec![
		new_ball(),
		new_player(),
		new_player_scoreboard(),
		new_enemy(),
		new_enemy_scoreboard(),
		new_spawner(),
	];
}