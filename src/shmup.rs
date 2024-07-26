mod player;

use std::iter::once;
use macroquad::prelude::*;
use crate::{
    // collision,
    shmup::player::*,
	shmup_construction_kit::{
        ShmupDefinitions,
        definitions::get_definitions,
		bullet::{ Bullet, BulletSize },
        enemy::*,
        scheduler::*,
	},
};

const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: 400.0, h: 300.0 };
const FOCUS_FIRE_BUTTON: KeyCode = KeyCode::X;

enum GameState {
	Play,
}

pub struct Shmup {
    definitions: ShmupDefinitions,
	state: GameState,
	player: Player,
	bullets: Vec<Bullet>,
	enemies: Vec<Enemy>,
    scheduler: Scheduler,
}

impl Shmup {	
	pub fn new() -> Self {
        let definitions = get_definitions();
        let scheduler = Scheduler::new(&definitions);
        
		Self {
            definitions,
			state: GameState::Play,
			player: Player::new(),
			enemies: Vec::new(),
			bullets: Vec::new(),
            scheduler,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state { 
			GameState::Play => {
				self.enemies.append(&mut self.scheduler.update());
                self.enemies.retain_mut(|e| {
                    e.update(self.player.body.center(), &self.definitions, &mut self.bullets)
                });
                self.bullets.retain(|e| SCREEN_RECT.overlaps(&e.body));                
                self.control_player();
                self.move_entities();
                self.draw_entities();
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
    
    fn move_entities(&mut self) {
        let player = once((&mut self.player.body, &self.player.velocity));
        let bullets = self.bullets.iter_mut().map(|e| (&mut e.body, &e.velocity));
        let query = player.chain(bullets);
        
        for (body, velocity) in query {
            let pos = body.point() + *velocity * get_frame_time();
            body.move_to(pos);
        }
    }
    
    fn draw_entities(&self) {        
        let enemies = self.enemies.iter().map(|e| (&e.texture, &e.body, true));
        let player = once((&self.player.texture, &self.player.body, false));
        let l = self.bullets.iter().filter(|e| e.size == BulletSize::Large);
        let m = self.bullets.iter().filter(|e| e.size == BulletSize::Medium);
        let s = self.bullets.iter().filter(|e| e.size == BulletSize::Small);
        let bullets = l.chain(m).chain(s).map(|e| (&e.texture, &e.body, false));
        let query = enemies.chain(player).chain(bullets);
        
        for (texture, body, flip_y) in query {
            let Vec2 { x, y } = body.point();
            let params = DrawTextureParams { 
                dest_size: Some(body.size()), 
                flip_y,
                ..Default::default() 
            };
            draw_texture_ex(texture, x, y, WHITE, params);
        }
    }
	
	// // Applies velocity player bullets and handles collisions with any enemies.
	// // Uses Collision module to prevent tunneling.
	// fn update_player_bullets(&mut self) {
		// let dt = Vec2::splat(get_frame_time());
		// let enemy_bodies: Vec<_> = self.enemies.iter().map(|e| &e.body).collect();
		// let query = self.bullets
			// .iter_mut()
			// .filter(|e| e.class == Class::Player)
			// .map(|e| (&mut e.body, &e.velocity, &mut e.is_dead));
		
		// let mut damaged_enemies = Vec::new();
		// for (p_body, p_vel, p_is_dead) in query {
			// let dest = p_body.point() + *p_vel * dt;
			// match collision::check(p_body, dest, &enemy_bodies) {
				// None => p_body.move_to(dest),
				// Some(result) => {
					// *p_is_dead = true;
					
					// println!("Hit enemy #{}", result.index); // TODO
					// damaged_enemies.push(result.index);
				// },
			// }
		// }
		
		// for enemy_i in damaged_enemies {
			// let enemy_hp = &mut self.enemies[enemy_i].health;
			// *enemy_hp -= Player::SHOT_DAMAGE;
		// }
	// }
	
	// fn bullet_player_collisions(&mut self) {
		// let player_body = &self.player.body;
		// let query = self.bullets
			// .iter_mut()
			// .filter(|e| e.class == Class::Enemy)
			// .map(|e| (&mut e.body, &mut e.is_dead));
		
		// for (proj_body, proj_is_dead) in query {
			// if player_body.overlaps(proj_body) {
				// println!("Hit player!"); // TODO: kill player
				// *proj_is_dead = true;
			// }
		// }
	// }
	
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
        self.player.velocity = vec2(vx, vy).normalize_or_zero() * speed;
	}
	
	// fn update_player_attack(&mut self) {
		// match self.player.firing_mode {	
			// // Fires a volley of bullets on player's fire rate.
			// FiringMode::Spreadshot => {
				// if let TimerResult::Elapsed = self.player.shot_timer.update() {
					// let pos = self.player.body.center();
					// for (angle, speed) in Player::SHOT_DATA {
						// let sprite = self.bullet_texture.weak_clone();
						// let vel = Vec2::from_angle(angle) * speed;
						// self.bullets.push(
							// Bullet::new(sprite, pos, vel, Class::Player)
						// );
					// }
				// }
			// },
			
			// // Calculates the beam's rectangle by finding the enemy contacting it, if any.
			// // Attacks the enemy on player's fire rate.
			// FiringMode::Beam(ref mut beam_rect) => {
				// let beam_w = Player::BEAM_WIDTH;
				// let x = self.player.body.center().x - beam_w * 0.5;
				// let bottom = self.player.body.y;
				// let mut top = 0.0;
				
				// // Use collision::check() to get the first enemy contacting beam, if any 
				// let enemy_bodies: Vec<_> = self.enemies.iter().map(|e| &e.body).collect();
				// let beam = Rect::new(x, bottom, beam_w, 1.0);
				// if let Some(result) = collision::check(&beam, vec2(x, 0.0), &enemy_bodies) {
					// let beamed_enemy = &mut self.enemies[result.index];
					// top = beamed_enemy.body.bottom();
					
					// if let TimerResult::Elapsed = self.player.shot_timer.update() {
						// beamed_enemy.health -= Player::BEAM_DAMAGE;
					// }					
				// }
				
				// // Update beam_rect for drawing 
				// *beam_rect = Rect::new(x, top, beam_w, bottom - top);
			// },
		// }
	// }
	
	// fn clamp_player_to_screen(&mut self) {
		// let body = &mut self.player.body;
		// body.x = body.x.clamp(0.0, 400.0 - body.w);
		// body.y = body.y.clamp(0.0, 300.0 - body.h);
	// }
	
	// // Apply entity's velocity to it's body. Filters out player bullets as they
	// // are moved by a seperate system to handle tunneling with Collision module.
	// fn update_positions(&mut self) {
		// let player = once((&mut self.player.body, &self.player.velocity));
		// let enemies = self.enemies.iter_mut().map(|e| (&mut e.body, &e.velocity));
		// let stars = self.stars.iter_mut().map(|e| (&mut e.body, &e.velocity));
		// let enemy_bullets = self.bullets
			// .iter_mut()
			// .filter(|e| e.class == Class::Enemy)
			// .map(|e| (&mut e.body, &e.velocity));
		// let query = player.chain(enemies).chain(stars).chain(enemy_bullets);
		
		// for (body, velocity) in query {
			// let dt = Vec2::splat(get_frame_time());
			// body.move_to(body.point() + *velocity * dt);
		// }
	// }
	
	// fn draw_player_beam(&mut self) {
		// if let FiringMode::Beam(ref beam_rect) = self.player.firing_mode {
			// let Rect { x, y, w, h } = *beam_rect;
			// draw_rectangle(x, y, w, h, WHITE);
		// }
	// }
}