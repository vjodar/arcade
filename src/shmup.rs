pub mod definitions;
pub mod player;
pub mod bullet;
pub mod emitter;
pub mod bullet_pattern;
pub mod movement_pattern;
pub mod ai;
pub mod enemy;
pub mod scheduler;

use hecs::Entity;
use macroquad::input::{KeyCode, is_key_pressed};
use crate::{context::Context, draw::DrawOrder, shmup::{player::Player, scheduler::Scheduler}};

#[derive(Copy, Clone)]
pub enum DrawLayers {
    Enemy,
    PlayerBeam,
    Player,
    BulletPlayer,
    BulletLarge,
    BulletMedium,
    BulletSmall,    
}

impl DrawLayers {
    pub const fn order(self, sub_order: u32) -> Option<DrawOrder> {
        Some(DrawOrder(self as u32, sub_order))
    }
}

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
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
		systems::update(self, ctx);
        systems::draw(self, ctx);
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("ShmupConstructionKit"),
			false => None,
		}
	}
}

pub mod components {
    use macroquad::math::{Rect, Vec2};    

    pub struct Position(pub Vec2);
    pub struct Velocity(pub Vec2);
    pub struct Health(pub i32);
    pub struct Hitbox(pub Rect);
}

pub mod systems {
    use hecs::Entity;
    use macroquad::{color::{LIME, RED, WHITE}, input::{KeyCode, is_key_down}, math::{Rect, Vec2, vec2}, time::get_frame_time};
    use crate::{
        SCREEN_RECT, collision, context::Context, draw::{DrawOrder, Sprite}, shmup::DrawLayers, utils::TimerResult
    };
    use super::{
        GameState, 
        Shmup, 
        ai::Ai, 
        components::{Position, Velocity, Health, Hitbox},
        bullet::{BulletSize, EnemyBullet, PlayerBullet, TunnelingVelocity}, 
        bullet_pattern::BulletPattern, 
        player::{FireHoldTimer, Player, PlayerState}
    };


    pub fn update(game: &mut Shmup, ctx: &mut Context) {
        match game.state { 
			GameState::Play => {
                let player = game.player;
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
				
				game.scheduler.update(ctx);
			}
		}
    }
    
    pub fn draw(game: &Shmup, ctx: &mut Context) {
        match game.state {
            GameState::Play => {
                draw_sprites(ctx);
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

    fn apply_velocity(ctx: &mut Context) {
        let dt = get_frame_time();

        ctx.world 
            .query_mut::<(&mut Position, &Velocity)>()
            .into_iter()
            .for_each(|(_, (Position(pos), &Velocity(vel)))| *pos += vel * dt);
    }
    
    // Systems
    fn process_player_movement_input(ctx: &mut Context, player: Entity) {
        let query = ctx.world.query_one_mut::<(&PlayerState, &mut Velocity)>(player);
        let (player_state, Velocity(ref mut vel)) = query.unwrap();
        
        let speed = match player_state {
            PlayerState::Beam => Player::BEAM_MOVESPEED,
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
            (PlayerState::Idle, false, true) => Some(PlayerState::Beam),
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
            (PlayerState::Beam, _, true) => None,
            (PlayerState::Beam, _, false) => Some(PlayerState::Idle),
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
            bullet_pattern.update(pos, &target, &mut ctx.command_buffer);
        }
    }
    
    fn update_player_beam_attack(ctx: &mut Context, player: Entity, enemies: &[(Entity, Rect)]) {    
        let query = ctx.world.query_one_mut::<(&mut PlayerState, &Position)>(player);
        let (state, Position(ref pos)) = query.unwrap();
        
        if let PlayerState::Beam = state {
            let beam_w = Player::BEAM_WIDTH;
            let x = pos.x - beam_w * 0.5;
            let bottom = pos.y;
            let mut top = SCREEN_RECT.top();
            let beam = Rect::new(x, bottom, beam_w, 1.0);
            
            // Use collision::check() to get the first enemy contacting beam, if any 
            let enemy_hitboxes = enemies.iter().map(|(_, hitbox)| *hitbox);
            let damaged_enemy = collision::check(beam, vec2(x, top), enemy_hitboxes).map(|result| {
                let (beamed_enemy, beamed_hitbox) = enemies[result.index];
                top = beamed_hitbox.bottom();
                beamed_enemy
            });
            
            // Damage the beamed enemy 
            if let Some(enemy) = damaged_enemy {
                let query = ctx.world.query_one_mut::<&mut Health>(enemy);
                let Health(ref mut hp) = query.unwrap();   
                *hp -= Player::BEAM_DAMAGE;            
            }
            
            // Draw Beam
            ctx.draw.rect(Rect::new(x, top, beam_w, bottom - top), WHITE, DrawLayers::PlayerBeam.order(0));
        }
    }
    
    fn update_enemy_ai(ctx: &mut Context, player: Entity) {
        let Context { world, command_buffer, shmup_definitions, assets, .. } = ctx;
        
        let query = world.query_one_mut::<(&Hitbox, &Position)>(player);
        let (Hitbox(ref rect), Position(ref pos)) = query.unwrap();
        let player_position = rect.offset(*pos).center();
        
        let query = world.query_mut::<(&mut Ai, &mut Position)>();
        for (_, (ai, Position(ref mut pos))) in query {
            ai.update(pos, player_position, command_buffer, shmup_definitions, assets);
        }
    }
    
    fn clamp_player_to_screen(ctx: &mut Context, player: Entity) {
        let query = ctx.world.query_one_mut::<(&mut Position, &Sprite)>(player);
        let (Position(ref mut pos), spr) = query.unwrap();
        let [w, h] = spr.size().to_array();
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
            
            match collision::check(bullet, dest, enemy_hitboxes) {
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
                ctx.draw.rect(SCREEN_RECT, RED, None);
                ctx.command_buffer.despawn(id);
            }
        }
    }
    
    fn update_sprites(ctx: &mut Context) {
        for (_, spr) in ctx.world.query_mut::<&mut Sprite>() {
            spr.update();
        }
    }
    
    pub fn draw_sprites(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Sprite, &Option<DrawOrder>)>()
            .into_iter()
            .for_each(|(_, (&Position(pos), spr, &ord))| ctx.draw.sprite(spr, pos, ord));
    }
    
    fn _draw_hitboxes(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Hitbox, &Position)>();
        for (_, (Hitbox(ref rect), Position(ref pos))) in query {
            ctx.draw.rect_lines(rect.offset(*pos), 2.0, LIME, Some(DrawOrder(u32::MAX, 0)));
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
}