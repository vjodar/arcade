mod player;

mod enemy {
	use macroquad::prelude::*;
	
	pub struct Enemy {
		pub hitbox: Rect,
		velocity: Vec2,
	}
	
	impl Enemy {
		pub fn new(x: f32, y: f32) -> Self {
			Self {
				hitbox: Rect::new(x, y, 20.0, 20.0),
				velocity: vec2(0.0, 0.0),
			}
		}
		
		pub fn update_position(&mut self) {
			let dt = Vec2::splat(get_frame_time());
			self.hitbox.move_to(self.hitbox.point() + self.velocity * dt);
		}
		
		pub fn draw(&self) {
			let Rect { x, y, w, h } = self.hitbox;
			draw_rectangle_lines(x, y, w, h, 2.0, GREEN);
		}
	}
}

mod projectile {
	use macroquad::prelude::*;
	use crate::{
		collision,
		shmup::{
			player::*,
			enemy::*,
		},
	};
	
	pub enum ProjectileTarget {
		Player,
		Enemy,
	}
	
	pub struct Projectile {
		pub hitbox: Rect,
		velocity: Vec2,	
		target: ProjectileTarget,
		is_dead: bool,
	}
	
	impl Projectile {
		pub fn new(position: Vec2, speed: f32, angle: f32, size: f32, target: ProjectileTarget) -> Self {
			let velocity = Vec2::from_angle(angle) * vec2(speed, speed);
			let Vec2 { x, y } = position - vec2(size, size);
			
			Self {
				hitbox: Rect::new(x, y, size, size),
				velocity,
				target,
				is_dead: false,
			}
		}
		
		pub fn update_position(&mut self, player: &Player, enemies: &[Enemy]) {
			let dt = Vec2::splat(get_frame_time());
			let dest = self.hitbox.point() + self.velocity * dt;
			
			match self.target {
				ProjectileTarget::Player => {
					self.hitbox.move_to(dest);
					if self.hitbox.overlaps(&player.hitbox) {
						self.is_dead = true;
					}
				},
				
				ProjectileTarget::Enemy => {
					let enemy_hitboxes: Vec<&Rect> = enemies.iter().map(|e| &e.hitbox).collect();
					match collision::check(&self.hitbox, dest, &enemy_hitboxes) {
						Some(result) => {
							self.is_dead = true;
							println!("hit enemy #{}", result.index);
						},
						None => self.hitbox.move_to(dest),
					}
				},
			}
		}
		
		pub fn draw(&self) {
			if self.is_dead { return }
			
			let (Vec2 { x, y }, size) = (self.hitbox.center(), self.hitbox.w * 0.5);
			draw_circle(x, y, size, RED);
			
			// Testing 
			let Rect { x, y, w, h } = self.hitbox;
			draw_rectangle_lines(x, y, w, h, 2.0, PINK);
		}
		
		pub fn is_alive(&self) -> bool {
			self.is_dead == false 
		}
	}
}

use macroquad::prelude::*;
use crate::{
	// utils::*,
	shmup::{
		player::*,
		enemy::*,
		projectile::*,
	},
};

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
			enemies: vec![Enemy::new(50.0, 50.0), Enemy::new(250.0, 100.0)],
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
				// Update 
				self.stars.iter_mut().for_each(Star::update);
				self.player.update_position();
				self.enemies.iter_mut().for_each(Enemy::update_position);
				
				for p in self.projectiles.iter_mut() {
					p.update_position(&self.player, &self.enemies);
				}
				
				self.projectiles.retain(Projectile::is_alive);
				
				// Draw
				self.stars.iter().for_each(Star::draw);
				self.player.draw();
				self.enemies.iter().for_each(Enemy::draw);
				self.projectiles.iter().for_each(Projectile::draw);
				
				// Testing 
				if is_key_down(KeyCode::Z) {
					let x = rand::gen_range(0.0, 400.0);
					let speed = rand::gen_range(60.0, 120.0);
					let angle = rand::gen_range(0.0, std::f32::consts::PI);
					self.projectiles.push(
						Projectile::new(vec2(x, 0.0), speed, angle, 10.0, ProjectileTarget::Player)
					);
				}
				
				if is_key_pressed(KeyCode::X) {
					let pos = self.player.hitbox.point();
					let speed = 5000.0;
					let angle = -0.5 * std::f32::consts::PI;
					let target = ProjectileTarget::Enemy;
					self.projectiles.push(Projectile::new(pos, speed, angle, 10.0, target));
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
}

struct Star {
	sprite: Rect,
	speed: f32,
	color: Color,
}

impl Star {
	const COLORS: [Color; 3] = [WHITE, GRAY, DARKGRAY];
	
	fn new(start_y: Option<f32>) -> Self {
		let x = rand::gen_range(0.0, 400.0);
		let y = start_y.unwrap_or_else(|| rand::gen_range(0.0, 300.0));
		let size = rand::gen_range(1, 3) as f32;
		let sprite = Rect::new(x, y, size, size);
		let speed = rand::gen_range(50.0, 150.0);
		let color = Self::COLORS[rand::gen_range(0, Self::COLORS.len())];
		Self { sprite, speed, color }
	}

	fn update(&mut self) {
		self.sprite.y += self.speed * get_frame_time();
		if self.sprite.y < 300.0 { return }
		*self = Self::new(Some(0.0));
	}

	fn draw(&self) {
		let Rect { x, y, w, h } = self.sprite;
		draw_rectangle(x, y, w, h, self.color);
	}	
}
