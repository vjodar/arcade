pub mod definitions;
pub mod player;
pub mod bullet;
pub mod emitter;
pub mod bullet_pattern;
pub mod movement_pattern;
pub mod ai;
pub mod enemy;
pub mod scheduler;

use std::collections::{HashSet, HashMap};
use hecs::Entity;
use macroquad::input::{KeyCode, is_key_pressed};
use crate::{context::Context, draw::DrawOrder, shmup::{ai::Ai, components::{Health, SpawnInvulnerability}, player::Player, scheduler::Scheduler}};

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

#[derive(Default)]
struct Events {
    damage_enemy: HashMap<Entity, f32>,
    is_player_killed: bool,
    despawn: HashSet<Entity>,
}

impl Events {
    fn kill_player(&mut self) {
        self.is_player_killed = true;
    }

    fn damage_enemy(&mut self, id: Entity, dmg: f32) {
        let current_damage = self.damage_enemy.entry(id).or_insert(f32::default());
        *current_damage += dmg;
    }

    fn despawn(&mut self, id: Entity) {
        self.despawn.insert(id);
    }

    fn flush(&mut self, ctx: &mut Context, player_id: Entity) {
        if self.is_player_killed {
            println!("Player {player_id:?} Killed!");
            ctx.draw.rect(crate::SCREEN_RECT, macroquad::color::RED, None);
            self.is_player_killed = false;
        }

        self.damage_enemy
            .drain()
            .for_each(|(id, dmg)| {
                let query = ctx.world.query_one_mut::<(&Ai, &SpawnInvulnerability, &mut Health)>(id);
                if let Ok((_, SpawnInvulnerability(timer), Health(hp))) = query {
                    if timer.is_running() == false {
                        *hp -= dmg;
                        if *hp <= 0.0 {
                            // TODO: dealth explosion particles or something.
                            self.despawn.insert(id);
                        }
                    }

                    return;
                };
            });

        self.despawn.drain().for_each(|id| ctx.world.despawn(id).unwrap());
    }
}

enum GameState {
	Play,
}

pub struct Shmup {
	state: GameState,
    player: Entity,
    scheduler: Scheduler,
    events: Events,
}

impl Shmup {	
	pub fn new(ctx: &mut Context) -> Self {
        // Testing
        let schedule_start_y = match false {
            true => 1900.0,
            false => 0.0,
        };

		Self {
			state: GameState::Play,
            player: Player::new(ctx),
            scheduler: Scheduler::new(ctx, schedule_start_y),
            events: Events::default(),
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
    use crate::utils::Timer;    

    pub struct Position(pub Vec2);
    pub struct Velocity(pub Vec2);
    pub struct Health(pub f32);
    pub struct Hitbox(pub Rect);
    pub struct SpawnInvulnerability(pub Timer);
}

pub mod systems {
    use hecs::Entity;
    use macroquad::{color::{LIME, WHITE}, input::{KeyCode, is_key_down}, math::{Rect, Vec2, vec2}, time::get_frame_time};
    use crate::{
        SCREEN_RECT, collision, context::Context, draw::{DrawOrder, Sprite}, shmup::{DrawLayers, Events, components::SpawnInvulnerability}, utils::TimerResult
    };
    use super::{
        GameState, 
        Shmup, 
        ai::Ai, 
        components::{Position, Velocity, Hitbox},
        bullet::{BulletSize, EnemyBullet, PlayerBullet, TunnelingVelocity}, 
        bullet_pattern::BulletPattern, 
        player::{FireHoldTimer, Player, PlayerState, Beam}
    };

    pub fn update(game: &mut Shmup, ctx: &mut Context) {
        match game.state { 
			GameState::Play => {
                let player = game.player;
                let events = &mut game.events;
                
                apply_velocity(ctx);
                update_enemy_ai(ctx, player);
                clamp_player_to_screen(ctx, player);
                let enemy_hitboxes = &get_enemy_hitboxes(ctx);
                let player_hitbox = get_player_hitbox(ctx, player);
                update_sprites(ctx);
                process_player_attack_input(ctx, player);
                process_player_movement_input(ctx, player);
                update_player_spreadshot_attack(ctx, player);
                update_player_beam_attack(ctx, player, enemy_hitboxes, events);
                move_and_collide_player_bullets(ctx, enemy_hitboxes, events);
                collide_enemy_bullets(ctx, player_hitbox, events);
                update_spawn_inveulnerability_timers(ctx);
                handle_player_to_enemy_collisions(enemy_hitboxes, player_hitbox, events);
                despawn_offscreen_bullets(ctx, events);
                despawn_completed_ai_enemies(ctx, events);
                
                ctx.command_buffer.run_on(&mut ctx.world);
				
				game.scheduler.update(ctx);
                events.flush(ctx, player);
			}
		}
    }
    
    pub fn draw(game: &Shmup, ctx: &mut Context) {
        match game.state {
            GameState::Play => {
                draw_sprites(ctx);
                draw_beam(ctx);
                // _draw_hitboxes(ctx);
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

    // Returns the player hitbox rect. Used in muliple systems, so just calculate once.
    fn get_player_hitbox(ctx: &mut Context, player: Entity) -> Rect {
        ctx.world 
            .query_one_mut::<(&Hitbox, &Position)>(player)
            .map(|(&Hitbox(rect), &Position(pos))| rect.offset(pos))
            .unwrap()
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
        let (player_state, FireHoldTimer(fire_hold_timer)) = query.unwrap();
        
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
        let (state, &Position(pos), bullet_pattern) = query.unwrap();
        if let PlayerState::Spreadshot = state {
            let target = Vec2::ZERO;
            bullet_pattern.update(pos, target, &mut ctx.command_buffer);
        }
    }
    
    fn update_player_beam_attack(
        ctx: &mut Context, 
        player: Entity, 
        enemies: &[(Entity, Rect)],
        events: &mut Events,
    ) {
        let query = ctx.world.query_one_mut::<(&mut Beam, &PlayerState, &Position, &Sprite)>(player);
        let (Beam(beam_rect), state, Position(pos), spr) = query.unwrap();
        
        if let PlayerState::Beam = state {
            let beam_w = Player::BEAM_WIDTH;
            let x = pos.x - beam_w * 0.5;
            let bottom = pos.y - spr.size().y * 0.3;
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
                events.damage_enemy(enemy, Player::BEAM_DAMAGE * get_frame_time());
            }
            
            // Update Beam rect
            *beam_rect = Rect::new(x, top, beam_w, bottom - top);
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
    fn move_and_collide_player_bullets(
        ctx: &mut Context, 
        enemies: &[(Entity, Rect)],
        events: &mut Events,
    ) {
        ctx.world
            .query_mut::<(&mut Position, &Hitbox, &TunnelingVelocity)>()
            .with::<&PlayerBullet>()
            .into_iter()
            .for_each(|(bullet_id, (Position(pos), Hitbox(rect), &TunnelingVelocity(vel)))| {
                let bullet = rect.offset(*pos);
                let delta = vel * get_frame_time();
                let dest = bullet.point() + delta;
                let enemy_hitboxes = enemies.iter().map(|(_, r)| *r);
                
                match collision::check(bullet, dest, enemy_hitboxes) {
                    None => *pos += delta,
                    Some(result) => {
                        let (enemy_id, _) = enemies[result.index];
                        *pos = result.position;  
                        events.damage_enemy(enemy_id, Player::SHOT_DAMAGE);
                        events.despawn(bullet_id);
                    }
                }
            })
    }
    
    fn collide_enemy_bullets(ctx: &mut Context, player_hitbox: Rect, events: &mut Events) {
        ctx.world 
            .query_mut::<(&Hitbox, &Position)>()
            .with::<&EnemyBullet>()
            .into_iter()
            .filter_map(|(id, (&Hitbox(rect), &Position(pos)))| {
                match rect.offset(pos).overlaps(&player_hitbox) {
                    true => Some(id),
                    false => None,
                }
            })
            .for_each(|bullet| {
                events.kill_player();
                events.despawn(bullet);
            });
    }

    fn handle_player_to_enemy_collisions(
        enemies: &[(Entity, Rect)],
        player_hitbox: Rect, 
        events: &mut Events,
    ) {
        if enemies.iter().any(|(_, r)| player_hitbox.overlaps(r)) {
            events.kill_player();
        }
    }

    fn update_spawn_inveulnerability_timers(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&mut SpawnInvulnerability>()
            .into_iter()
            .for_each(|(_, SpawnInvulnerability(timer))| match timer.update() {
                TimerResult::Elapsed => timer.stop(),
                _ => (),
            });
    }
    
    fn update_sprites(ctx: &mut Context) {
        ctx.world
            .query_mut::<&mut Sprite>()
            .into_iter()
            .for_each(|(_, spr)| spr.update());
    }
    
    pub fn draw_sprites(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Sprite, &Option<DrawOrder>)>()
            .into_iter()
            .for_each(|(_, (&Position(pos), spr, &ord))| ctx.draw.sprite(spr, pos, ord));
    }

    fn draw_beam(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&PlayerState, &Beam)>()
            .into_iter()
            .filter_map(|(_, (state, &Beam(r)))| match state {
                PlayerState::Beam => Some(r),
                _ => None,
            })
            .for_each(|r| ctx.draw.rect(r, WHITE, DrawLayers::PlayerBeam.order(0)));
    }
    
    fn _draw_hitboxes(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .map(|(_, (&Hitbox(rect), &Position(pos)))| rect.offset(pos))
            .for_each(|r| ctx.draw.rect_lines(r, 2.0, LIME, Some(DrawOrder(u32::MAX, 0))));
    }
    
    fn despawn_offscreen_bullets(ctx: &mut Context, events: &mut Events) {
        ctx.world
            .query_mut::<&Position>()
            .with::<&BulletSize>()
            .into_iter()
            .for_each(|(id, &Position(pos))| match SCREEN_RECT.contains(pos) {
                true => (),
                false => events.despawn(id),
            });
    }

    fn despawn_completed_ai_enemies(ctx: &mut Context, events: &mut Events) {
        ctx.world 
            .query_mut::<&Ai>()
            .into_iter()
            .filter_map(|(id, ai)| match ai.is_complete() {
                true => Some(id),
                false => None,
            })
            .for_each(|id| events.despawn(id));
    }
}