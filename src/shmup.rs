mod player;
mod enemy;
mod bullet;
mod star;
pub mod emitter_definitions;

use macroquad::prelude::*;
use std::{
	iter::once,
};
use crate::{
	utils::*,
	collision,
	shmup::{
		player::*,
		enemy::*,
		bullet::*,
		star::*,
	},
};

const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: 400.0, h: 300.0 };
const STAR_COUNT: usize = 200;
const FOCUS_FIRE_BUTTON: KeyCode = KeyCode::X;

#[derive(Copy, Clone)]
pub enum TextureName {
	Player = 0,
	Enemy = 1,
	Bullet = 2,
	Star1 = 3,
	Star2 = 4,
}

struct Assets {
	textures: Vec<Texture2D>,
}

impl Assets {
	async fn new() -> Self {
		let texture_paths = [
			"assets/shmup/player.png",
			"assets/shmup/enemy.png",
			"assets/shmup/bullet.png",
			"assets/shmup/star_1.png",
			"assets/shmup/star_2.png",
		];
		
		let mut textures = Vec::with_capacity(texture_paths.len());
		for path in texture_paths.into_iter() {
			let texture = load_texture(path).await.unwrap();
			texture.set_filter(FilterMode::Nearest);
			textures.push(texture);
		}
		
		Self { textures }
	}
	
	fn get_texture(&self, name: TextureName) -> Texture2D {
		self.textures[name as usize].weak_clone()
	}
	
	fn get_rnd_star(&self) -> Texture2D {
		use TextureName as T;
		let star_texture_names = [T::Star1, T::Star2];
		let selected = star_texture_names[rand::gen_range(0, star_texture_names.len())];
		self.get_texture(selected)
	}
}

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
	assets: Assets,
	player: Player,
	bullets: Vec<Bullet>,
	enemies: Vec<Enemy>,
	stars: Vec<Star>,
}

/*
	External tools to build for designing game:
	1. Enemy Spawn Schedule
		- Scheduler have a clock which it will use to spawn enemies 
		- Enemies can spawn in 1 of 5 positions (lanes) right above the screen 
		- Implement safe zone at the top of the screen 
			- Enemies cannot shoot or take damage while in this zone
		- Sample schedule: [
			SpawnData { id: 1, time: 1.5, lane: 0 },
			SpawnData { id: 2, time: 2.0, lane: 3 },
		]
	2. Enemy Movement Patterns
	3. Bullet Patterns 
*/
impl Shmup {	
	pub async fn new() -> Self {
		let assets = Assets::new().await;
		let player_texture = assets.get_texture(TextureName::Player);
		let et1 = assets.get_texture(TextureName::Enemy);
		let et2 = et1.weak_clone();
		let stars = (0..STAR_COUNT).map(|_| Star::new(assets.get_rnd_star(), None)).collect();
		
		Self {
			state: GameState::Play,
			assets,
			player: Player::new(player_texture),
			enemies: vec![Enemy::new(et1, vec2(50.0, 50.0)), Enemy::new(et2, vec2(250.0, 100.0))],
			bullets: Vec::new(),
			stars,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state { 
			GameState::Play => {
				// Updates			
				self.control_player();
				self.update_player_attack();
				self.update_positions();
				self.clamp_player_to_screen();
				self.bullet_player_collisions();
				self.update_player_bullets();
				self.remove_dead_entities();
				self.reset_offscreen_stars();
				
				// Draws
				self.draw_sprites();
				self.draw_player_beam();
				// self._draw_debug_bodies();
				
				// Testing 
				if is_key_down(KeyCode::Z) {
					let x = rand::gen_range(0.0, 400.0);
					let speed = rand::gen_range(60.0, 120.0);
					let angle = rand::gen_range(0.0, std::f32::consts::PI);
					let sprite = self.assets.get_texture(TextureName::Bullet);
					self.bullets.push(
						Bullet::new(sprite, vec2(x, 0.0), speed, angle, Class::Enemy)
					);
				}
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
	
	// Applies velocity player bullets and handles collisions with any enemies.
	// Uses Collision module to prevent tunneling.
	fn update_player_bullets(&mut self) {
		let dt = Vec2::splat(get_frame_time());
		let enemy_bodies: Vec<_> = self.enemies.iter().map(|e| &e.body).collect();
		let query = self.bullets
			.iter_mut()
			.filter(|e| e.class == Class::Player)
			.map(|e| (&mut e.body, &e.velocity, &mut e.is_dead));
		
		let mut damaged_enemies = Vec::new();
		for (p_body, p_vel, p_is_dead) in query {
			let dest = p_body.point() + *p_vel * dt;
			match collision::check(p_body, dest, &enemy_bodies) {
				None => p_body.move_to(dest),
				Some(result) => {
					*p_is_dead = true;
					
					println!("Hit enemy #{}", result.index); // TODO
					damaged_enemies.push(result.index);
				},
			}
		}
		
		for enemy_i in damaged_enemies {
			let enemy_hp = &mut self.enemies[enemy_i].health;
			*enemy_hp -= Player::SHOT_DAMAGE;
		}
	}
	
	fn remove_dead_entities(&mut self) {
		// Remove any bullets marked as dead or offscreen 
		self.bullets.retain(|e| !e.is_dead && e.body.overlaps(&SCREEN_RECT));
		
		// Remove any enemies with no remaining health
		self.enemies.iter().filter(|e| e.health <= 0).for_each(|_| println!("explosion here!"));
		self.enemies.retain(|e| e.health > 0);
	}
	
	fn bullet_player_collisions(&mut self) {
		let player_body = &self.player.body;
		let query = self.bullets
			.iter_mut()
			.filter(|e| e.class == Class::Enemy)
			.map(|e| (&mut e.body, &mut e.is_dead));
		
		for (proj_body, proj_is_dead) in query {
			if player_body.overlaps(proj_body) {
				println!("Hit player!"); // TODO: kill player
				*proj_is_dead = true;
			}
		}
	}
	
	fn control_player(&mut self) {
		let speed = match (&self.player.firing_mode, is_key_down(FOCUS_FIRE_BUTTON)) {
			(FiringMode::Spreadshot, false) => Player::FULL_MOVESPEED,
			(FiringMode::Spreadshot, true) => {
				self.player.firing_mode = FiringMode::Beam(Default::default());
				Player::FOCUS_MOVESPEED
			},
			(FiringMode::Beam(..), true) => Player::FOCUS_MOVESPEED,
			(FiringMode::Beam(..), false) => {
				self.player.firing_mode = FiringMode::Spreadshot;
				Player::FULL_MOVESPEED
			},
		};
		
		let (mut vx, mut vy) = (0.0, 0.0);
		if is_key_down(KeyCode::Left) { vx -= 1.0; }
		if is_key_down(KeyCode::Right) { vx += 1.0; }
		if is_key_down(KeyCode::Up) { vy -= 1.0; }
		if is_key_down(KeyCode::Down) { vy += 1.0; }
		self.player.velocity = vec2(vx, vy).normalize_or_zero() * vec2(speed, speed);	
	}
	
	fn update_player_attack(&mut self) {
		match self.player.firing_mode {	
			// Fires a volley of bullets on player's fire rate.
			FiringMode::Spreadshot => {
				if let TimerResult::Elapsed = self.player.shot_timer.update() {
					let pos = self.player.body.center();
					let sprite = self.assets.get_texture(TextureName::Bullet);
					for (angle, speed) in Player::SHOT_DATA {
						let sprite = sprite.weak_clone();
						self.bullets.push(
							Bullet::new(sprite, pos, speed, angle, Class::Player)
						);
					}
				}
			},
			
			// Calculates the beam's rectangle by finding the enemy contacting it, if any.
			// Attacks the enemy on player's fire rate.
			FiringMode::Beam(ref mut beam_rect) => {
				let beam_w = Player::BEAM_WIDTH;
				let x = self.player.body.center().x - beam_w * 0.5;
				let bottom = self.player.body.y;
				let mut top = 0.0;
				
				// Use collision::check() to get the first enemy contacting beam, if any 
				let enemy_bodies: Vec<_> = self.enemies.iter().map(|e| &e.body).collect();
				let beam = Rect::new(x, bottom, beam_w, 1.0);
				if let Some(result) = collision::check(&beam, vec2(x, 0.0), &enemy_bodies) {
					let beamed_enemy = &mut self.enemies[result.index];
					top = beamed_enemy.body.bottom();
					
					if let TimerResult::Elapsed = self.player.shot_timer.update() {
						beamed_enemy.health -= Player::BEAM_DAMAGE;
					}					
				}
				
				// Update beam_rect for drawing 
				*beam_rect = Rect::new(x, top, beam_w, bottom - top);
			},
		}
	}
	
	fn clamp_player_to_screen(&mut self) {
		let body = &mut self.player.body;
		body.x = body.x.clamp(0.0, 400.0 - body.w);
		body.y = body.y.clamp(0.0, 300.0 - body.h);
	}
	
	// Apply entity's velocity to it's body. Filters out player bullets as they
	// are moved by a seperate system to handle tunneling with Collision module.
	fn update_positions(&mut self) {
		let player = once((&mut self.player.body, &self.player.velocity));
		let enemies = self.enemies.iter_mut().map(|e| (&mut e.body, &e.velocity));
		let stars = self.stars.iter_mut().map(|e| (&mut e.body, &e.velocity));
		let enemy_bullets = self.bullets
			.iter_mut()
			.filter(|e| e.class == Class::Enemy)
			.map(|e| (&mut e.body, &e.velocity));
		let query = player.chain(enemies).chain(stars).chain(enemy_bullets);
		
		for (body, velocity) in query {
			let dt = Vec2::splat(get_frame_time());
			body.move_to(body.point() + *velocity * dt);
		}
	}
	
	fn reset_offscreen_stars(&mut self) {
		let query = self.stars
			.iter_mut()
			.filter(|e| !e.body.overlaps(&SCREEN_RECT));
			
		for offscreen_star in query {
			*offscreen_star = Star::new(self.assets.get_rnd_star(), Some(0.0));
		}
	}
	
	fn draw_sprites(&self) {
		let player = once((self.player.body.center(), &self.player.sprite));
		let enemies = self.enemies.iter().map(|e| (e.body.center(), &e.sprite));
		let bullets = self.bullets.iter().map(|e| (e.body.center(), &e.sprite));
		let stars = self.stars.iter().map(|e| (e.body.center(), &e.sprite));
		let query = stars.chain(player).chain(enemies).chain(bullets);
		
		for (center, sprite) in query {
			let offset = center - sprite.size() * vec2(0.5, 0.5);
			draw_texture(&sprite, offset.x, offset.y, WHITE);
		}
	}
	
	fn draw_player_beam(&mut self) {
		if let FiringMode::Beam(ref beam_rect) = self.player.firing_mode {
			let Rect { x, y, w, h } = *beam_rect;
			draw_rectangle(x, y, w, h, WHITE);
		}
	}
	
	fn _draw_debug_bodies(&self) {
		let player = once(&self.player.body);
		let enemies = self.enemies.iter().map(|e| &e.body);
		let bullets = self.bullets.iter().map(|e| &e.body);
		let query = player.chain(enemies).chain(bullets);
		
		for body in query {
			let Rect { x, y, w, h } = *body;
			draw_rectangle_lines(x, y, w, h, 2.0, GREEN);
		}
	}
}