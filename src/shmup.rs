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
use hecs::{ World, Entity };
use crate::{
    SCREEN_RECT,
    context::Context,
    assets::Sprite,
    collision,
    utils::TimerResult,
	shmup::{
        player::{
            Player,
            PlayerState,
            FireHoldTimer,
        },
        bullet::{
            EnemyBulletBundle,
            PlayerBulletBundle,
            EnemyBullet,
            PlayerBullet,
            BulletSpawnParams, 
            BulletSize,
            TunnelingVelocity,
        },
        ai::Ai,
        bullet_pattern::BulletPattern,
        // enemy::*,
        scheduler::Scheduler,
	},
};

// Common Components
pub struct Position(pub Vec2);
pub struct Velocity(pub Vec2);
pub struct Hitbox(pub Rect);
pub struct Despawn(pub bool);
pub struct Health(pub i32);

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
    world: World,
    player: Entity,
    scheduler: Scheduler,
    new_enemy_bullets: Vec<BulletSpawnParams>,
    new_player_bullets: Vec<BulletSpawnParams>,
}

impl Shmup {	
	pub fn new(ctx: &Context) -> Self {
        let scheduler = Scheduler::new(ctx);
        
        let mut world = World::new();
        let player = world.spawn(Player::new(ctx));
        
		Self {
			state: GameState::Play,
            world,
            player,
            scheduler,
            new_enemy_bullets: Vec::new(),
            new_player_bullets: Vec::new(),
		}
	}
	
	pub fn update(&mut self, ctx: &Context) -> Option<&str> {
		match self.state { 
			GameState::Play => {                
                let world = &mut self.world;
                let player = self.player;
                let new_player_bullets = &mut self.new_player_bullets;
                let new_enemy_bullets = &mut self.new_enemy_bullets;
                let enemy_hitboxes = &get_enemy_hitboxes(world);
                
                update_positions(world);
                process_player_attack_input(world, player);
                process_player_movement_input(world, player);
                update_player_spreadshot_attack(world, player, new_player_bullets);
                update_player_beam_attack(world, player, enemy_hitboxes);
                update_enemy_ai(world, player, ctx,new_enemy_bullets);
                spawn_new_bullets(world, new_enemy_bullets, new_player_bullets);
                clamp_player_to_screen(world, player);
                move_and_collide_player_bullets(world, enemy_hitboxes);
                collide_enemy_bullets(world, player);
                update_sprites(world);
                
                despawn_offscreen_bullets(world);
                despawn_dead_enemies(world);
                despawn_entities(world);
                
                draw_enemy_sprites(world);
                draw_player_beam(world, player);
                draw_player_sprite(world, player);
                draw_bullet_sprites(world);
                // _draw_hitboxes(world);
				
				self.scheduler.update(world);
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
}

// Gets all enemy id, hitbox pairs this frame. Used for multiple systems, so just calculate once.
fn get_enemy_hitboxes(world: &mut World) -> Vec<(Entity, Rect)> {
    world
		.query_mut::<(&Position, &Hitbox)>()
		.with::<&Ai>()
		.into_iter()
		.map(|(id, (Position(p), Hitbox(r)))| (id, r.offset(*p)))
		.collect()
}

// Systems
fn update_positions(world: &mut World) {
    let query = world.query_mut::<(&mut Position, &Velocity)>();
    for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
        *pos += *vel * get_frame_time();
    }
}

fn process_player_movement_input(world: &mut World, player: Entity) {
    let query = world.query_one_mut::<(&PlayerState, &mut Velocity)>(player);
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

fn process_player_attack_input(world: &mut World, player: Entity) {
    let query = world.query_one_mut::<(&mut PlayerState, &mut FireHoldTimer)>(player);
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

fn update_player_spreadshot_attack(
    world: &mut World, 
    player: Entity, 
    new_player_bullets: &mut Vec<BulletSpawnParams>,
) {
    let query = world.query_one_mut::<(&PlayerState, &Position, &mut BulletPattern)>(player);
    let (state, Position(ref pos), bullet_pattern) = query.unwrap();
    if let PlayerState::Spreadshot = state {
        let target = Vec2::ZERO;
        bullet_pattern.update(pos, &target, new_player_bullets);        
    }
}

fn update_player_beam_attack(world: &mut World, player: Entity, enemies: &[(Entity, Rect)]) {    
    let query = world.query_one_mut::<(&mut PlayerState, &Position, &Sprite)>(player);
    let (state, Position(ref pos), sprite) = query.unwrap();
    
    if let PlayerState::Beam(ref mut beam_rect) = state {
        let beam_w = Player::BEAM_WIDTH;
        let x = pos.x - beam_w * 0.5;
        let bottom = pos.y - sprite.size().y * 0.5;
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
        
        // Damage the beamed enemy 
        if let Some(enemy) = damaged_enemy {
            let query = world.query_one_mut::<&mut Health>(enemy);
            let Health(ref mut hp) = query.unwrap();   
            *hp -= Player::BEAM_DAMAGE;            
        }
    }
}

fn update_enemy_ai(
    world: &mut World, 
    player: Entity, 
    ctx: &Context, 
    new_enemy_bullets: &mut Vec<BulletSpawnParams>
) {
    let query = world.query_one_mut::<(&Hitbox, &Position)>(player);
    let (Hitbox(ref rect), Position(ref pos)) = query.unwrap();
    let player_position = rect.offset(*pos).center();
    
    let query = world.query_mut::<(&mut Ai, &mut Position)>();
    for (_, (ai, Position(ref mut pos))) in query {
        ai.update(pos, player_position, ctx, new_enemy_bullets);
    }
}

fn spawn_new_bullets(
    world: &mut World, 
    new_enemy_bullets: &mut Vec<BulletSpawnParams>, 
    new_player_bullets: &mut Vec<BulletSpawnParams>, 
) {
    world.spawn_batch(new_enemy_bullets.drain(..).map(EnemyBulletBundle::from));
    world.spawn_batch(new_player_bullets.drain(..).map(PlayerBulletBundle::from));
}

fn clamp_player_to_screen(world: &mut World, player: Entity) {
    let query = world.query_one_mut::<(&mut Position, &Sprite)>(player);
    let (Position(ref mut pos), sprite) = query.unwrap();
    let [w, h] = sprite.size().to_array();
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
fn move_and_collide_player_bullets(world: &mut World, enemies: &[(Entity, Rect)]) {
	let mut damaged_enemies = Vec::new();
	
	type Q<'a> = (&'a mut Position, &'a Hitbox, &'a TunnelingVelocity, &'a mut Despawn);
	let query = world.query_mut::<Q>().with::<&PlayerBullet>();
	for (_, (position, hitbox, velocity, &mut Despawn(ref mut despawn))) in query {
		if *despawn { continue }
		
		let (Position(ref mut pos), Hitbox(rect), TunnelingVelocity(vel)) = (position, hitbox, velocity);
        let bullet = rect.offset(*pos);
		let delta = *vel * get_frame_time();
		let dest = bullet.point() + delta;
		let enemy_hitboxes = enemies.iter().map(|(_, r)| *r);
		
		match collision::check(&bullet, dest, enemy_hitboxes) {
			None => *pos += delta,
			Some(result) => {
				let (id, _) = enemies[result.index];
				damaged_enemies.push(id); 
                *pos = result.position; 
				*despawn = true;
			}
		}
	}
	
	for id in damaged_enemies {
		let query = world.query_one_mut::<&mut Health>(id);
		let Health(ref mut hp) = query.unwrap();
		*hp -= Player::SHOT_DAMAGE; println!("hp: {hp}");
	}
}

fn collide_enemy_bullets(world: &mut World, player: Entity) {
    let query = world.query_one_mut::<(&Hitbox, &Position)>(player);
    let (Hitbox(ref rect), Position(ref pos)) = query.unwrap();
    let player_hitbox = rect.offset(*pos);
    
    let query = world.query_mut::<(&Hitbox, &Position, &mut Despawn)>().with::<&EnemyBullet>();
    for (_, (hitbox, position, Despawn(ref mut despawn))) in query {
        if *despawn { continue }
        
        let (Hitbox(ref rect), Position(ref pos)) = (hitbox, position);
        let enemy_hitbox = rect.offset(*pos);
        
        if enemy_hitbox.overlaps(&player_hitbox) {
            println!("Hit Player!"); // TODO
            let Rect { x, y, w, h } = SCREEN_RECT;
            draw_rectangle(x, y, w, h, RED);
            *despawn = true;
        }
    }
}

fn update_sprites(world: &mut World) {
    for (_, spr) in world.query_mut::<&mut Sprite>() {
        spr.update();
    }
}

fn draw_enemy_sprites(world: &mut World) {
    let query = world.query_mut::<(&Sprite, &Position)>().with::<&Ai>();
    for (_, (spr, Position(ref pos))) in query {
        spr.draw(*pos);
    }
}

fn draw_player_beam(world: &mut World, player: Entity) {
    let query = world.query_one_mut::<&PlayerState>(player);
    let state = query.unwrap();
    if let PlayerState::Beam(ref beam_rect) = state {
        let Rect { x, y, w, h } = *beam_rect;
        draw_rectangle(x, y, w, h, WHITE);
    }
}

fn draw_player_sprite(world: &mut World, player: Entity) {
    let query = world.query_one_mut::<(&Sprite, &Position)>(player);
    let (spr, Position(ref pos)) = query.unwrap();
    spr.draw(*pos);
}

fn draw_bullet_sprites(world: &mut World) {
    use BulletSize as S;
    let f = |(_, (_, s, Position(p))): (Entity, (&BulletSize, &Sprite, &Position))| s.draw(*p);
    type Q<'a> = (&'a BulletSize, &'a Sprite, &'a Position);
    world.query_mut::<Q>().into_iter().filter(|(_, (s, ..))| **s == S::Player).for_each(f);
    world.query_mut::<Q>().into_iter().filter(|(_, (s, ..))| **s == S::Large).for_each(f);
    world.query_mut::<Q>().into_iter().filter(|(_, (s, ..))| **s == S::Medium).for_each(f);
    world.query_mut::<Q>().into_iter().filter(|(_, (s, ..))| **s == S::Small).for_each(f);
}

fn _draw_hitboxes(world: &mut World) {
    let query = world.query_mut::<(&Hitbox, &Position)>();
    for (_, (Hitbox(ref rect), Position(ref pos))) in query {
        let Rect { x, y, w, h } = rect.offset(*pos);
        draw_rectangle_lines(x, y, w, h, 2.0, LIME);
    }
}

fn despawn_offscreen_bullets(world: &mut World) {
    let query = world.query_mut::<(&Position, &mut Despawn)>().with::<&BulletSize>();
    for (_, (Position(ref pos), Despawn(ref mut despawn))) in query {
        if SCREEN_RECT.contains(*pos) == false {
            *despawn = true;
        }
    }
}

fn despawn_dead_enemies(world: &mut World) {
    let query = world.query_mut::<(&Health, &mut Despawn)>().with::<&Ai>();
    for (_, (Health(ref hp), Despawn(ref mut despawn))) in query {
        if *hp <= 0 { 
            *despawn = true;
        }
    }
}

fn despawn_entities(world: &mut World) {
    let entities: Vec<_> = world 
        .query_mut::<&Despawn>()
        .into_iter()
        .filter_map(|(id, Despawn(dead))| match dead {
            true => Some(id),
            false => None,
        })
        .collect();
        
    for id in entities {
        if let Err(e) = world.despawn(id) {
            panic!("{e}");
        }
    }
}