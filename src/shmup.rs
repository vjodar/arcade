mod player;
mod enemy;
mod projectile;
mod star;

use std::iter::once;
use macroquad::prelude::*;
use crate::{
	// utils::*,
	collision,
	shmup::{
		player::*,
		enemy::*,
		projectile::*,
		star::*,
	},
};

const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: 400.0, h: 300.0 };
const STAR_COUNT: usize = 300;

enum GameState {
	// Title,
	Play,
	// Gameover,
}

pub struct Shmup {
	state: GameState,
	player: Player,
	projectiles: Vec<Projectile>,
	enemies: Vec<Enemy>,
	stars: Vec<Star>,
}

impl Shmup {
	pub fn new() -> Self {		
		Self {
			state: GameState::Play,
			player: Player::new(),
			enemies: vec![Enemy::new(vec2(50.0, 50.0)), Enemy::new(vec2(250.0, 100.0))],
			projectiles: Vec::new(),
			stars: (0..STAR_COUNT).map(|_| Star::new(None)).collect(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			// GameState::Title => {
				// draw_text_aligned("Shoot 'Em Up!", 200.0, 100.0, 50, TextAlign::Center);
				// draw_text_aligned("Start: SPACEBAR", 200.0, 230.0, 25, TextAlign::Center);	
			// }
			
			GameState::Play => {
				// Updates			
				self.control_player();
				self.update_positions();
				self.clamp_player_to_screen();
				self.projectile_player_collisions();
				self.update_player_projectiles();
				self.remove_dead_and_offscreen_projectiles();
				self.reset_offscreen_stars();
				
				// Draws
				self.draw_stars();
				self.player.sprite.draw(self.player.body.center());
				self.draw_debug_bodies();
				
				// Testing 
				if is_key_down(KeyCode::Z) {
					let x = rand::gen_range(0.0, 400.0);
					let speed = rand::gen_range(60.0, 120.0);
					let angle = rand::gen_range(0.0, std::f32::consts::PI);
					self.projectiles.push(
						Projectile::new(vec2(x, 0.0), speed, angle, Class::Enemy)
					);
				}
				
				if is_key_pressed(KeyCode::X) {
					let pos = self.player.body.center();
					let speed = 5000.0;
					let angle = -0.5 * std::f32::consts::PI;
					self.projectiles.push(Projectile::new(pos, speed, angle, Class::Player));
				}
			}
			
			// GameState::Gameover => {
				
			// }
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
	
	// Applies velocity player projectiles and handles collisions with any enemies.
	// Uses Collision module to prevent tunneling.
	fn update_player_projectiles(&mut self) {
		let dt = Vec2::splat(get_frame_time());
		let enemy_bodies: Vec<_> = self.enemies.iter().map(|e| &e.body).collect();
		let query = self.projectiles
			.iter_mut()
			.filter(|e| e.class == Class::Player)
			.map(|e| (&mut e.body, &e.velocity, &mut e.is_dead));
			
		for (p_body, p_vel, p_is_dead) in query {
			let dest = p_body.point() + *p_vel * dt;
			match collision::check(p_body, dest, &enemy_bodies) {
				None => p_body.move_to(dest),
				Some(result) => {
					println!("Hit enemy #{}", result.index); // TODO
					*p_is_dead = true;
				},
			}
		}
	}
	
	fn remove_dead_and_offscreen_projectiles(&mut self) {
		self.projectiles.retain(|e| !e.is_dead && e.body.overlaps(&SCREEN_RECT));
	}
	
	fn projectile_player_collisions(&mut self) {
		let player_body = &self.player.body;
		let query = self.projectiles
			.iter_mut()
			.filter(|e| e.class == Class::Enemy)
			.map(|e| (&mut e.body, &mut e.is_dead));
		
		for (proj_body, proj_is_dead) in query {
			if player_body.overlaps(proj_body) {
				println!("Hit player!"); // TODO 
				*proj_is_dead = true;
			}
		}
	}
	
	fn control_player(&mut self) {
		let (mut vx, mut vy) = (0.0, 0.0);
		let speed = self.player.speed;
		if is_key_down(KeyCode::Left) { vx -= 1.0; }
		if is_key_down(KeyCode::Right) { vx += 1.0; }
		if is_key_down(KeyCode::Up) { vy -= 1.0; }
		if is_key_down(KeyCode::Down) { vy += 1.0; }
		self.player.velocity = vec2(vx, vy).normalize_or_zero() * vec2(speed, speed);
	}
	
	fn clamp_player_to_screen(&mut self) {
		let body = &mut self.player.body;
		body.x = body.x.clamp(0.0, 400.0 - body.w);
		body.y = body.y.clamp(0.0, 300.0 - body.h);
	}
	
	// Apply entity's velocity to it's body. Filters out player projectiles as they
	// are moved by a seperate system to handle tunneling with Collision module.
	fn update_positions(&mut self) {
		let player = once((&mut self.player.body, &self.player.velocity));
		let enemies = self.enemies.iter_mut().map(|e| (&mut e.body, &e.velocity));
		let stars = self.stars.iter_mut().map(|e| (&mut e.body, &e.velocity));
		let enemy_projectiles = self.projectiles
			.iter_mut()
			.filter(|e| e.class == Class::Enemy)
			.map(|e| (&mut e.body, &e.velocity));
		let query = player.chain(enemies).chain(stars).chain(enemy_projectiles);
		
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
			*offscreen_star = Star::new(Some(0.0));
		}
	}
	
	fn draw_stars(&self) {
		let query = self.stars.iter().map(|e| (&e.body, &e.color));
		
		for (body, color) in query {
			let (Rect { x, y, w, h }, c) = (*body, *color);
			draw_rectangle(x, y, w, h, c);
		}
	}
	
	fn draw_debug_bodies(&self) {
		let player = once(&self.player.body);
		let enemies = self.enemies.iter().map(|e| &e.body);
		let projectiles = self.projectiles.iter().map(|e| &e.body);
		let query = player.chain(enemies).chain(projectiles);
		
		for body in query {
			let Rect { x, y, w, h } = *body;
			draw_rectangle_lines(x, y, w, h, 2.0, GREEN);
		}
	}
}