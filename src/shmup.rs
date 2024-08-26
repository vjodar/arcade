pub mod bullet;
pub mod emitter;
pub mod bullet_pattern;
pub mod movement_pattern;
pub mod ai;
pub mod enemy;
pub mod scheduler;
pub mod definitions;

use macroquad::prelude::*;
use hecs::{ World };
use crate::{
    // SCREEN_RECT,
    context::Context,
    // assets::Sprite,
    // collision,
    // utils::*,
    // shmup::{
        // player::Player,
    // },
	shmup::{
        // bullet_pattern::BulletPattern,
        // enemy::*,
        scheduler::Scheduler,
	},
};

// const BEAM_BUTTON: KeyCode = KeyCode::X;
// const SPREADSHOT_BUTTON: KeyCode = KeyCode::Z;
// const FIRE_HOLD_DURATION: f32 = 0.5;

// Common Components
pub struct Position(pub Vec2);
pub struct Velocity(pub Vec2);
pub struct Hitbox(pub Rect);
pub struct IsEnemy(pub bool);
pub struct IsDead(pub bool);
pub struct Health(pub i32);

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
    world: World,
    // player: Entity,
    scheduler: Scheduler,
}

impl Shmup {	
	pub fn new(ctx: &Context) -> Self {
        let scheduler = Scheduler::new(ctx);
        
        let world = World::new();
        // let player = Player::spawn(&mut world, ctx);
        
		Self {
			state: GameState::Play,
            world,
            // player,      
            scheduler,
		}
	}
	
	pub fn update(&mut self, _ctx: &Context) -> Option<&str> {
		match self.state { 
			GameState::Play => {
                // // self.process_player_input();
                // // self.update_player_attack();
				// // self.enemies.append(&mut self.scheduler.update());
                // // self.update_enemy_ai(ctx);
                // // self.move_entities();
                // // self.clamp_player_to_screen();
                // // self.update_player_bullets();
                // // self.collide_bullets_with_player();
                // // self.bullets.retain(|e| SCREEN_RECT.overlaps(&e.body) && !e.is_dead);
                // // self.update_sprites();
                
                // // self.draw_sprites();                
                // // self._debug_draw();
                
                // self.update_positions();
                // self.update_sprites();
                // self.draw_sprites();
				
				self.scheduler.update(&mut self.world);
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
    
    // fn update_positions(&mut self) {
        // let query = self.world.query_mut::<(&mut Position, &Velocity)>();
        // for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
            // *pos += *vel * get_frame_time();
        // }
    // }
    
    // fn update_sprites(&mut self) {
        // for (_, spr) in self.world.query_mut::<&mut Sprite>() {
            // spr.update();
        // }
    // }
    
    // fn draw_sprites(&mut self) {
        // for (_, (spr, Position(ref pos))) in self.world.query_mut::<(&Sprite, &Position)>() {
            // spr.draw(*pos);
        // }
    // }
}