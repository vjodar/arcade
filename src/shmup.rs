mod player;
mod bullet;

use macroquad::prelude::*;
use hecs::{ World, Entity };
use crate::{
    SCREEN_RECT,
    context::Context,
    assets::Sprite,
    // collision,
    utils::*,
    shmup::{
        player::Player,
    },
	shmup_construction_kit::{
        bullet_pattern::BulletPattern,
        // enemy::*,
        scheduler::*,
	},
};

// const BEAM_BUTTON: KeyCode = KeyCode::X;
// const SPREADSHOT_BUTTON: KeyCode = KeyCode::Z;
// const FIRE_HOLD_DURATION: f32 = 0.5;

// Components -----------------------------------------------------------------
pub struct Position(Vec2);
pub struct Velocity(Vec2);
pub struct Hitbox(Rect);
pub struct BeamDamageTimer(Timer);
pub struct IsEnemy(bool);
pub struct IsDead(bool);

pub enum PlayerState {
	Idle,
	Spreadshot,	
	Beam(Rect),
}

#[derive(Copy, Clone, PartialEq)]
pub enum BulletSize {
    Small,
    Medium,
    Large,
    Player,
}
// ----------------------------------------------------------------------------

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
    world: World,
    player: Entity,
    scheduler: Scheduler,
	// player: Player,
	// bullets: Vec<Bullet>,
	// enemies: Vec<Enemy>,
	// fire_hold_timer: Timer,
}

impl Shmup {	
	pub fn new(ctx: &Context) -> Self {
        let scheduler = Scheduler::new(ctx);
        
        let mut world = World::new();
        let player = Player::spawn(&mut world, ctx);
        
		Self {
			state: GameState::Play,
            world,
            player,      
            scheduler,
		}
	}
	
	pub fn update(&mut self, ctx: &Context) -> Option<&str> {
		match self.state { 
			GameState::Play => {
                // self.process_player_input();
                // self.update_player_attack();
				// self.enemies.append(&mut self.scheduler.update());
                // self.update_enemy_ai(ctx);
                // self.move_entities();
                // self.clamp_player_to_screen();
                // self.update_player_bullets();
                // self.collide_bullets_with_player();
                // self.bullets.retain(|e| SCREEN_RECT.overlaps(&e.body) && !e.is_dead);
                // self.update_sprites();
                
                // self.draw_sprites();                
                // self._debug_draw();
                
                self.update_positions();
                self.update_sprites();
                self.draw_sprites();
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
    
    fn update_positions(&mut self) {
        let query = self.world.query_mut::<(&mut Position, &Velocity)>();
        for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
            *pos += *vel * get_frame_time();
        }
    }
    
    fn update_sprites(&mut self) {
        for (_, spr) in self.world.query_mut::<&mut Sprite>() {
            spr.update();
        }
    }
    
    fn draw_sprites(&mut self) {
        for (_, (spr, Position(ref pos))) in self.world.query_mut::<(&Sprite, &Position)>() {
            spr.draw(*pos);
        }
    }
}