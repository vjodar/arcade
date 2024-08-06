mod player;

use std::iter::once;
use macroquad::prelude::*;
use crate::{
    context::Context,
    collision,
    utils::{ Timer, TimerResult },
    shmup::player::*,
	shmup_construction_kit::{
		bullet::{ Bullet, BulletSize },
        enemy::*,
        scheduler::*,
	},
};

const SCREEN_RECT: Rect = Rect { x: 0.0, y: 0.0, w: 400.0, h: 300.0 };
const BEAM_BUTTON: KeyCode = KeyCode::X;
const SPREADSHOT_BUTTON: KeyCode = KeyCode::Z;
const FIRE_HOLD_DURATION: f32 = 0.5;

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
	player: Player,
	bullets: Vec<Bullet>,
	enemies: Vec<Enemy>,
    scheduler: Scheduler,
	fire_hold_timer: Timer,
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
			fire_hold_timer: Timer::new(FIRE_HOLD_DURATION, false),
		}
	}
	
	pub fn update(&mut self, ctx: &Context) -> Option<&str> {
		match self.state { 
			GameState::Play => {
                self.process_player_input();
                self.update_player_attack();
				self.enemies.append(&mut self.scheduler.update());
                self.update_enemy_ai(ctx);
                self.move_entities();
                self.clamp_player_to_screen();
                self.update_player_bullets();
                self.collide_bullets_with_player();
                self.bullets.retain(|e| SCREEN_RECT.overlaps(&e.body) && !e.is_dead);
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
        let player = once(self.player.hitbox);
        let bullets = self.bullets.iter().map(|e| e.hitbox);
        let enemies = self.enemies.iter().map(|e| e.hitbox);
        let query = player.chain(bullets).chain(enemies);
        
        for hitbox in query {
            let Rect { x, y, w, h } = hitbox;
            draw_rectangle_lines(x, y, w, h, 2.0, LIME);
        }
    }
    
    fn update_enemy_ai(&mut self, ctx: &Context) {
        self.enemies.retain_mut(|e| {
            let prev_pos = e.body.center();
            let retain = e.health > 0 && e.update(self.player.hitbox.center(), ctx, &mut self.bullets);
            let delta = e.body.center() - prev_pos;
            e.hitbox.move_to(e.hitbox.point() + delta);
            retain
        });
    }
    
    fn move_entities(&mut self) {
        let player = once((&mut self.player.body, &self.player.velocity, &mut self.player.hitbox));
        let enemy_bullets = self.bullets
            .iter_mut()
            .filter(|e| e.is_enemy)
            .map(|e| (&mut e.body, &e.velocity, &mut e.hitbox));
        let query = player.chain(enemy_bullets);
        
        for (body, velocity, hitbox) in query {
            let delta = *velocity * get_frame_time();
            body.move_to(body.point() + delta);
            hitbox.move_to(hitbox.point() + delta);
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
        
		if let PlayerState::Beam(ref beam_rect) = self.player.state {
			let Rect { x, y, w, h } = *beam_rect;
			draw_rectangle(x, y, w, h, WHITE);
		}
        
        for (sprite, body, flip_y) in query {
            sprite.draw(body.center(), flip_y);
        }
    }
	
	fn process_player_input(&mut self) {
		let (shot_btn, beam_btn) = (is_key_down(SPREADSHOT_BUTTON), is_key_down(BEAM_BUTTON));
		let next_state = match (&self.player.state, shot_btn, beam_btn) {
			(PlayerState::Idle, false, false) => None,
			(PlayerState::Idle, false, true) => Some(PlayerState::Beam(Default::default())),
			(PlayerState::Idle, true, _) => {
				self.fire_hold_timer.restart();
				Some(PlayerState::Spreadshot)
			},
			(PlayerState::Spreadshot, true, _) => {
				self.fire_hold_timer.reset();
				None 
			},
			(PlayerState::Spreadshot, false, _) => match self.fire_hold_timer.update() {
				TimerResult::Running => None,
				TimerResult::Elapsed => {
					self.fire_hold_timer.stop();
					Some(PlayerState::Idle)
				},
				TimerResult::Stopped => Some(PlayerState::Idle),
			},
			(PlayerState::Beam(..), _, true) => None,
			(PlayerState::Beam(..), _, false) => Some(PlayerState::Idle),
		};
		
		if let Some(state) = next_state {
			self.player.state = state;
		}
		
		let speed = match self.player.state {
			PlayerState::Beam(..) => Player::BEAM_MOVESPEED,
			_ => Player::FULL_MOVESPEED,
		};
		
		let (mut vx, mut vy) = (0.0, 0.0);
		if is_key_down(KeyCode::Left) { vx -= 1.0; }
		if is_key_down(KeyCode::Right) { vx += 1.0; }
		if is_key_down(KeyCode::Up) { vy -= 1.0; }
		if is_key_down(KeyCode::Down) { vy += 1.0; }
        self.player.velocity = vec2(vx, vy).normalize_or_zero() * speed;
	}
	
	fn update_player_attack(&mut self) {
		match self.player.state {	
			PlayerState::Idle => (),
			PlayerState::Spreadshot => {
                let pos = self.player.body.center();
                let target = Vec2::ZERO;
                self.player.bullet_pattern.update(&pos, &target, &mut self.bullets);
            },
			
			// Calculates the beam's rectangle by finding the enemy contacting it, if any.
			// Attacks the enemy on player's fire rate.
			PlayerState::Beam(ref mut beam_rect) => {
				let beam_w = Player::BEAM_WIDTH;
				let x = self.player.body.center().x - beam_w * 0.5;
				let bottom = self.player.body.top();
				let mut top = 0.0;
				
				// Use collision::check() to get the first enemy contacting beam, if any 
				let beam = Rect::new(x, bottom, beam_w, 1.0);
				let enemy_hitboxes = self.enemies.iter().map(|e| &e.hitbox);
				if let Some(result) = collision::check(&beam, vec2(x, 0.0), enemy_hitboxes) {
					let beamed_enemy = &mut self.enemies[result.index];
					top = beamed_enemy.hitbox.bottom();
					
					if let TimerResult::Elapsed = self.player.beam_damage_timer.update() {
						beamed_enemy.health -= Player::BEAM_DAMAGE;
					}
                }
				
				// Update beam_rect for drawing 
				*beam_rect = Rect::new(x, top, beam_w, bottom - top);
			},
		}
	}
	
	// Applies velocity to player bullets and handles collisions with any enemies.
	// Uses Collision module to prevent tunneling.
	fn update_player_bullets(&mut self) {
		let mut damaged_enemies = Vec::new();
		let query = self.bullets
			.iter_mut()
			.filter(|e| !e.is_enemy)
			.map(|e| (&mut e.body, &mut e.hitbox, &e.velocity, &mut e.is_dead));
        
		for (b_body, b_hitbox, b_velocity, b_is_dead) in query {
			let delta = *b_velocity * get_frame_time();
            let dest = b_hitbox.point() + delta;
            let enemy_hitboxes = self.enemies.iter().map(|e| &e.hitbox);
            
			match collision::check(b_hitbox, dest, enemy_hitboxes) {
				None => {
                    b_body.move_to(b_body.point() + delta);
                    b_hitbox.move_to(dest);
                },
				Some(result) => {
					*b_is_dead = true;
					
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
	
	fn collide_bullets_with_player(&mut self) {
		let player_hitbox = &self.player.hitbox;
		let query = self.bullets
			.iter_mut()
			.filter(|e| e.is_enemy)
			.map(|e| (&mut e.hitbox, &mut e.is_dead));
		
		for (bullet_hitbox, bullet_is_dead) in query {
			if player_hitbox.overlaps(bullet_hitbox) {
				println!("Hit player!"); // TODO: kill player
				*bullet_is_dead = true;
			}
		}
	}
	
	fn clamp_player_to_screen(&mut self) {
        let (body, hitbox) = (&mut self.player.body, &mut self.player.hitbox);
		let Rect { x, y, w, h } = *body;
        let min = SCREEN_RECT.point();
        let max = vec2(SCREEN_RECT.right() - w, SCREEN_RECT.bottom() - h);
        let old = vec2(x, y);
        let new = old.clamp(min, max);
        let delta = new - old;
        body.move_to(body.point() + delta);
        hitbox.move_to(hitbox.point() + delta);
	}
}