mod player;

use std::iter::once;
use macroquad::prelude::*;
use crate::{
    context::Context,
    // collision,
    utils::TimerResult,
    shmup::player::*,
	shmup_construction_kit::{
		bullet::{ Bullet, BulletSize },
        enemy::*,
        scheduler::*,
	},
};

const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: 400.0, h: 300.0 };
const FOCUS_FIRE_BUTTON: KeyCode = KeyCode::X;
const SPREADSHOT_BUTTON: KeyCode = KeyCode::Z;

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
	player: Player,
	bullets: Vec<Bullet>,
	enemies: Vec<Enemy>,
    scheduler: Scheduler,
}

impl Shmup {	
	pub fn new(ctx: &Context) -> Self {
        let scheduler = Scheduler::new(ctx);
        
		Self {
			state: GameState::Play,
			player: Player::new(ctx),
			enemies: Vec::new(),
			bullets: Vec::new(),
            scheduler,
		}
	}
	
	pub fn update(&mut self, ctx: &Context) -> Option<&str> {
		match self.state { 
			GameState::Play => {
				self.enemies.append(&mut self.scheduler.update());
                self.enemies.retain_mut(|e| {
                    e.health > 0 && e.update(self.player.body.center(), ctx, &mut self.bullets)
                });
                self.bullets.retain(|e| SCREEN_RECT.overlaps(&e.body) && !e.is_dead);
                self.control_player();
                self.update_player_attack();
                self.move_entities();
                self.clamp_player_to_screen();
                self.update_sprites();
                
                self.draw_sprites();                
                self._debug_draw();
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
    
    fn _debug_draw(&self) {
        let player = once((self.player.body.center(), self.player.hitbox));
        let bullets = self.bullets.iter().map(|e| (e.body.center(), e.hitbox));
        let enemies = self.enemies.iter().flat_map(|e| e.hitboxes.iter().map(|h| (e.body.center(), *h)));
        let query = player.chain(bullets).chain(enemies);
        
        for (pos, hitbox) in query {
            let Rect { x, y, w, h } = hitbox.offset(pos + hitbox.point() - hitbox.size() * 0.5);
            draw_rectangle_lines(x, y, w, h, 1.5, LIME);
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
    
    fn update_sprites(&mut self) {
        let player = once(&mut self.player.sprite);
        let bullets = self.bullets.iter_mut().map(|e| &mut e.sprite);
        let enemies = self.enemies.iter_mut().map(|e| &mut e.sprite);
        let query = player.chain(bullets).chain(enemies);
        
        for sprite in query {
            sprite.update();
        }
    }
    
    fn draw_sprites(&mut self) { 
        let enemies = self.enemies.iter().map(|e| (&e.sprite, &e.body, true));
        let player = once((&self.player.sprite, &self.player.body, false));
        let p = self.bullets.iter().filter(|e| e.size == BulletSize::Player);
        let l = self.bullets.iter().filter(|e| e.size == BulletSize::Large);
        let m = self.bullets.iter().filter(|e| e.size == BulletSize::Medium);
        let s = self.bullets.iter().filter(|e| e.size == BulletSize::Small);
        let bullets = p.chain(l).chain(m).chain(s).map(|e| (&e.sprite, &e.body, false));
        let query = enemies.chain(player).chain(bullets);
        
		if let FiringMode::Beam(ref beam_rect) = self.player.firing_mode {
			let Rect { x, y, w, h } = *beam_rect;
			draw_rectangle(x, y, w, h, WHITE);
		}
        
        for (sprite, body, flip_y) in query {
            sprite.draw(body.center(), flip_y);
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
	
	fn update_player_attack(&mut self) {
		match self.player.firing_mode {	
			FiringMode::Spreadshot => if is_key_down(SPREADSHOT_BUTTON) {
                let pos = self.player.body.center();
                let target = Vec2::ZERO;
                self.player.bullet_pattern.update(&pos, &target, &mut self.bullets);
            },
			
			// Calculates the beam's rectangle by finding the enemy contacting it, if any.
			// Attacks the enemy on player's fire rate.
			FiringMode::Beam(ref mut beam_rect) => {
				let beam_w = Player::BEAM_WIDTH;
				let x = self.player.body.center().x - beam_w * 0.5;
				let bottom = self.player.body.y;
				let mut top = 0.0;
				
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
				
				// Update beam_rect for drawing 
				*beam_rect = Rect::new(x, top, beam_w, bottom - top);
			},
		}
	}
	
	fn clamp_player_to_screen(&mut self) {
		let body = &mut self.player.body;
		body.x = body.x.clamp(SCREEN_RECT.left(), SCREEN_RECT.right() - body.w);
		body.y = body.y.clamp(SCREEN_RECT.top(), SCREEN_RECT.bottom() - body.h);
	}
}