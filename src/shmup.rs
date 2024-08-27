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
    // utils::*,
	shmup::{
        player::{
            Player,
            PlayerState,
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

// const BEAM_BUTTON: KeyCode = KeyCode::X;
// const SPREADSHOT_BUTTON: KeyCode = KeyCode::Z;
// const FIRE_HOLD_DURATION: f32 = 0.5;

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
                // // self.process_player_input();
                // // self.update_player_attack();
                // // self.clamp_player_to_screen();
                // // self.update_player_bullets();
                
                let world = &mut self.world;	
                update_player_spreadshot_attack(world, self.player, &mut self.new_player_bullets);
                update_enemy_ai(world, self.player, ctx, &mut self.new_enemy_bullets);
                spawn_new_bullets(world, &mut self.new_enemy_bullets, &mut self.new_player_bullets);
                update_positions(world);
                move_and_collide_player_bullets(world);
                collide_enemy_bullets(world, self.player);
                update_sprites(world);
                
                draw_enemy_sprites(world);
                draw_player_sprite(world, self.player);
                draw_bullet_sprites(world);
                // _draw_hitboxes(world);
                
                despawn_offscreen_bullets(world);
                despawn_dead_enemies(world);
                despawn_entities(world);
				
				self.scheduler.update(world);
			}
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
}

fn update_player_spreadshot_attack(
    world: &mut World, 
    player: Entity, 
    new_player_bullets: &mut Vec<BulletSpawnParams>,
) {
    let query = world.query_one_mut::<(&PlayerState, &Position, &mut BulletPattern)>(player);
    let (state, Position(ref pos), bullet_pattern) = query.unwrap();
    let target = Vec2::ZERO;
    bullet_pattern.update(pos, &target, new_player_bullets);
}

// Systems    
fn update_positions(world: &mut World) {
    let query = world.query_mut::<(&mut Position, &Velocity)>();
    for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
        *pos += *vel * get_frame_time();
    }
}

fn update_sprites(world: &mut World) {
    for (_, spr) in world.query_mut::<&mut Sprite>() {
        spr.update();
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

// Moves player bullets and damages enemies along their paths. Uses collision module to prevent
// tunneling due to very high velocities of player bullets.
fn move_and_collide_player_bullets(world: &mut World) {
	let enemies: Vec<_> = world
		.query_mut::<(&Position, &Hitbox)>()
		.with::<&Ai>()
		.into_iter()
		.map(|(id, (Position(p), Hitbox(r)))| (id, r.offset(*p)))
		.collect();
		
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
		*hp -= 1;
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
            *despawn = true;
        }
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

fn draw_enemy_sprites(world: &mut World) {
    let query = world.query_mut::<(&Sprite, &Position)>().with::<&Ai>();
    for (_, (spr, Position(ref pos))) in query {
        spr.draw(*pos);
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