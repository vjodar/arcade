pub mod definitions;
pub mod player;
pub mod bullet;
pub mod emitter;
pub mod bullet_pattern;
pub mod movement_pattern;
pub mod ai;
pub mod enemy;
pub mod scheduler;

use macroquad::prelude::*;
use hecs::Entity;
use crate::{
    SCREEN_RECT,
    context::Context,
    collision,
    utils::TimerResult,
    draw::{
        Drawable,
        DrawType,
    },
    common::{
        Position,
        Velocity,
        Hitbox,
        apply_velocity,
    },
	shmup::{
        player::{
            Player,
            PlayerState,
            FireHoldTimer,
        },
        bullet::{
            EnemyBullet,
            PlayerBullet,
            BulletSize,
            TunnelingVelocity,
        },
        ai::Ai,
        bullet_pattern::BulletPattern,
        scheduler::Scheduler,
	},
};

pub const ENEMY_LAYER: u32 = 0;
pub const BEAM_LAYER: u32 = 1;
pub const PLAYER_LAYER: u32 = 2;
pub const PLAYER_BULLET_LAYER: u32 = 3;
pub const LARGE_BULLET_LAYER: u32 = 4;
pub const MEDIUM_BULLET_LAYER: u32 = 5;
pub const SMALL_BULLET_LAYER: u32 = 6;

// Common Components
pub struct Health(pub i32);

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
    player: Entity,
    scheduler: Scheduler,
}

impl Shmup {	
	pub fn new(ctx: &mut Context) -> Self {
		Self {
			state: GameState::Play,
            player: Player::new(ctx),
            scheduler: Scheduler::new(ctx),
		}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
		match self.state { 
			GameState::Play => {
                let player = self.player;
                let enemy_hitboxes = &get_enemy_hitboxes(ctx);
                
                apply_velocity(ctx);
                process_player_attack_input(ctx, player);
                process_player_movement_input(ctx, player);
                update_player_spreadshot_attack(ctx, player);
                update_player_beam_attack(ctx, player, enemy_hitboxes);
                update_enemy_ai(ctx, player);
                clamp_player_to_screen(ctx, player);
                move_and_collide_player_bullets(ctx, enemy_hitboxes);
                collide_enemy_bullets(ctx, player);
                update_sprites(ctx);
                
                despawn_offscreen_bullets(ctx);
                despawn_dead_enemies(ctx);
                
                ctx.command_buffer.run_on(&mut ctx.world);
				
				self.scheduler.update(ctx);
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
}

// Gets all enemy id, hitbox pairs this frame. Used for multiple systems, so just calculate once.
fn get_enemy_hitboxes(ctx: &mut Context) -> Vec<(Entity, Rect)> {
    ctx.world
		.query_mut::<(&Position, &Hitbox)>()
		.with::<&Ai>()
		.into_iter()
		.map(|(id, (Position(p), Hitbox(r)))| (id, r.offset(*p)))
		.collect()
}

// Systems
fn process_player_movement_input(ctx: &mut Context, player: Entity) {
    let query = ctx.world.query_one_mut::<(&PlayerState, &mut Velocity)>(player);
    let (player_state, Velocity(ref mut vel)) = query.unwrap();
    
    let speed = match player_state {
        PlayerState::Beam(..) => Player::BEAM_MOVESPEED,
        _ => Player::FULL_MOVESPEED,
    };
    
    let (mut vx, mut vy) = (0.0, 0.0);
    if is_key_down(KeyCode::Left) { vx -= 1.0; }
    if is_key_down(KeyCode::Right) { vx += 1.0; }
    if is_key_down(KeyCode::Up) { vy -= 1.0; }
    if is_key_down(KeyCode::Down) { vy += 1.0; }
    *vel = vec2(vx, vy).normalize_or_zero() * speed;
}

fn process_player_attack_input(ctx: &mut Context, player: Entity) {
    let query = ctx.world.query_one_mut::<(&mut PlayerState, &mut FireHoldTimer)>(player);
    let (player_state, FireHoldTimer(ref mut fire_hold_timer)) = query.unwrap();
    
    let (shot_btn, beam_btn) = (is_key_down(KeyCode::Z), is_key_down(KeyCode::X));
    let next_state = match (&player_state, shot_btn, beam_btn) {
        (PlayerState::Idle, false, false) => None,
        (PlayerState::Idle, false, true) => Some(PlayerState::Beam(Default::default())),
        (PlayerState::Idle, true, _) => {
            fire_hold_timer.restart();
            Some(PlayerState::Spreadshot)
        },
        (PlayerState::Spreadshot, true, _) => {
            fire_hold_timer.reset();
            None 
        },
        (PlayerState::Spreadshot, false, _) => match fire_hold_timer.update() {
            TimerResult::Running => None,
            TimerResult::Elapsed => {
                fire_hold_timer.stop();
                Some(PlayerState::Idle)
            },
            TimerResult::Stopped => Some(PlayerState::Idle),
        },
        (PlayerState::Beam(..), _, true) => None,
        (PlayerState::Beam(..), _, false) => Some(PlayerState::Idle),
    };
    
    if let Some(state) = next_state {
        *player_state = state;
    }
}

fn update_player_spreadshot_attack(ctx: &mut Context, player: Entity) {
    let query = ctx.world.query_one_mut::<(&PlayerState, &Position, &mut BulletPattern)>(player);
    let (state, Position(ref pos), bullet_pattern) = query.unwrap();
    if let PlayerState::Spreadshot = state {
        let target = Vec2::ZERO;
        bullet_pattern.update(pos, &target, &mut ctx.command_buffer, &mut ctx.drawable);
    }
}

fn update_player_beam_attack(ctx: &mut Context, player: Entity, enemies: &[(Entity, Rect)]) {    
    let query = ctx.world.query_one_mut::<(&mut PlayerState, &Position, &Drawable)>(player);
    let (state, Position(ref pos), drawable) = query.unwrap();
    
    if let PlayerState::Beam(ref mut beam_rect) = state {
        let beam_w = Player::BEAM_WIDTH;
        let x = pos.x - beam_w * 0.5;
        let bottom = pos.y - 0.5 * match drawable.draw_type {
            DrawType::Sprite(ref spr) => spr.size().y,
            _ => unreachable!(),
        };
        let mut top = SCREEN_RECT.top();
        let beam = Rect::new(x, bottom, beam_w, 1.0);
        
        // Use collision::check() to get the first enemy contacting beam, if any 
        let enemy_hitboxes = enemies.iter().map(|(_, hitbox)| *hitbox);
        let damaged_enemy = collision::check(&beam, vec2(x, top), enemy_hitboxes).map(|result| {
            let (beamed_enemy, beamed_hitbox) = enemies[result.index];
            top = beamed_hitbox.bottom();
            beamed_enemy
        });
        
        // Update beam_rect for drawing 
        *beam_rect = Rect::new(x, top, beam_w, bottom - top);
        {
            // TESTING
            let Rect { x, y, w, h } = *beam_rect;
            draw_rectangle(x, y, w, h, WHITE);
        }
        
        // Damage the beamed enemy 
        if let Some(enemy) = damaged_enemy {
            let query = ctx.world.query_one_mut::<&mut Health>(enemy);
            let Health(ref mut hp) = query.unwrap();   
            *hp -= Player::BEAM_DAMAGE;            
        }
    }
}

fn update_enemy_ai(ctx: &mut Context, player: Entity) {
    let Context { world, command_buffer, shmup_definitions, assets, drawable, .. } = ctx;
    
    let query = world.query_one_mut::<(&Hitbox, &Position)>(player);
    let (Hitbox(ref rect), Position(ref pos)) = query.unwrap();
    let player_position = rect.offset(*pos).center();
    
    let query = world.query_mut::<(&mut Ai, &mut Position)>();
    for (_, (ai, Position(ref mut pos))) in query {
        ai.update(pos, player_position, command_buffer, shmup_definitions, assets, drawable);
    }
}

fn clamp_player_to_screen(ctx: &mut Context, player: Entity) {
    let query = ctx.world.query_one_mut::<(&mut Position, &Drawable)>(player);
    let (Position(ref mut pos), drawable) = query.unwrap();
    let [w, h] = match drawable.draw_type {
        DrawType::Sprite(ref spr) => spr.size().to_array(),
        _ => unreachable!(),
    };    
    let Rect { x, y, w, h } = Rect::new(pos.x - w * 0.5, pos.y - h * 0.5, w, h);
    let min = SCREEN_RECT.point();
    let max = vec2(SCREEN_RECT.right() - w, SCREEN_RECT.bottom() - h);
    let old = vec2(x, y);
    let new = old.clamp(min, max);
    let delta = new - old;
    *pos += delta;
}

// Moves player bullets and damages enemies along their paths. Uses collision module to prevent
// tunneling due to very high velocities of player bullets.
fn move_and_collide_player_bullets(ctx: &mut Context, enemies: &[(Entity, Rect)]) {
	let mut damaged_enemies = Vec::new();
	
	type Q<'a> = (&'a mut Position, &'a Hitbox, &'a TunnelingVelocity);
	let query = ctx.world.query_mut::<Q>().with::<&PlayerBullet>();
	for (bullet_id, (Position(ref mut pos), Hitbox(rect), TunnelingVelocity(vel))) in query {
        let bullet = rect.offset(*pos);
		let delta = *vel * get_frame_time();
		let dest = bullet.point() + delta;
		let enemy_hitboxes = enemies.iter().map(|(_, r)| *r);
		
		match collision::check(&bullet, dest, enemy_hitboxes) {
			None => *pos += delta,
			Some(result) => {
				let (enemy_id, _) = enemies[result.index];
				damaged_enemies.push(enemy_id); 
                *pos = result.position; 
				ctx.command_buffer.despawn(bullet_id);
			}
		}
	}
	
	for id in damaged_enemies {
		let query = ctx.world.query_one_mut::<&mut Health>(id);
		let Health(ref mut hp) = query.unwrap();
		*hp -= Player::SHOT_DAMAGE; println!("hp: {hp}");
	}
}

fn collide_enemy_bullets(ctx: &mut Context, player: Entity) {
    let query = ctx.world.query_one_mut::<(&Hitbox, &Position)>(player);
    let (Hitbox(ref rect), Position(ref pos)) = query.unwrap();
    let player_hitbox = rect.offset(*pos);
    
    let query = ctx.world.query_mut::<(&Hitbox, &Position)>().with::<&EnemyBullet>();
    for (id, (Hitbox(ref rect), Position(ref pos))) in query {
        let enemy_hitbox = rect.offset(*pos);
        
        if enemy_hitbox.overlaps(&player_hitbox) {
            println!("Hit Player!"); // TODO
            let Rect { x, y, w, h } = SCREEN_RECT;
            draw_rectangle(x, y, w, h, RED);
            ctx.command_buffer.despawn(id);
        }
    }
}

fn update_sprites(ctx: &mut Context) {
    for (_, drawable) in ctx.world.query_mut::<&mut Drawable>() {
        if let DrawType::Sprite(ref mut spr) = drawable.draw_type {
            spr.update();            
        }
    }
}

fn _draw_hitboxes(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Hitbox, &Position)>();
    for (_, (Hitbox(ref rect), Position(ref pos))) in query {
        let Rect { x, y, w, h } = rect.offset(*pos);
        draw_rectangle_lines(x, y, w, h, 2.0, LIME);
    }
}

fn despawn_offscreen_bullets(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&Position>().with::<&BulletSize>();
    for (id, Position(ref pos)) in query {
        if SCREEN_RECT.contains(*pos) == false {
            ctx.command_buffer.despawn(id);
        }
    }
}

fn despawn_dead_enemies(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&Health>().with::<&Ai>();
    for (id, Health(ref hp)) in query {
        if *hp <= 0 { 
            ctx.command_buffer.despawn(id);
        }
    }
}