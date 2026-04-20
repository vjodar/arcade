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
use macroquad::{input::{KeyCode, is_key_pressed}, math::{Rect, Vec2}};
use crate::{
    context::Context, 
    draw::DrawOrder, 
    particles::emitters::EmitterName, 
    utils::{Timer, TimerBuilder, BlinkTimer},
};
use {
    ai::Ai, 
    components::*,
    player::{Player, PlayerState}, 
    scheduler::Scheduler,
    systems::BossDefeated,
};

pub const PLAY_AREA: Rect = crate::SCREEN_RECT;

#[derive(Copy, Clone)]
pub enum DrawLayers {
    Enemy,
    PlayerBeam,
    BulletPlayer,
    Player,
    Particle,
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

    fn flush(&mut self, ctx: &mut Context, player_id: Entity) -> Option<BossDefeated> {
        let mut result = None;

        if self.is_player_killed {
            self.is_player_killed = false;

            // Transition Player to dead state
            let query = ctx.world.query_one_mut::<(&mut PlayerState, &mut Position, &mut Velocity, &mut BlinkTimer)>(player_id);
            let (state, Position(pos), Velocity(vel), blink_timer) = query.unwrap();
            let emitter_name = EmitterName::BreakoutBombBig;
            let draw_order = DrawLayers::Particle.order(0);
            ctx.particle_emitter.emit(emitter_name, *pos, draw_order);
            *state = PlayerState::Dead(Player::DEAD_TIMER, Vec2::new(pos.x, Player::START_POS_Y));
            pos.y = Player::SPAWN_POS_Y;
            *vel = Vec2::ZERO;
            *blink_timer = Player::RESPAWN_BLINK_TIMER;
            
            self.despawn.extend(systems::clear_bullets(ctx));
        }

        self.damage_enemy
            .drain()
            .for_each(|(id, dmg)| {
                let query = ctx.world.query_one_mut::<(&Ai, &SpawnInvulnerability, &mut Health, &Position, &DeathParticle, &Boss)>(id);
                if let Ok((_, SpawnInvulnerability(timer), Health(hp), &Position(pos), &DeathParticle(emitter_name), &Boss(is_boss))) = query {
                    if timer.is_running() == false {
                        *hp -= dmg;
                        match dbg!(*hp <= 0.0, is_boss) {
                            (true, true) => {
                                self.despawn.extend(systems::clear_bullets(ctx));
                                result = Some(BossDefeated(id));
                            },
                            (true, false) => {
                                ctx.particle_emitter.emit(emitter_name, pos, DrawLayers::Particle.order(0));
                                self.despawn.insert(id);
                            },
                            (false, _) => (),
                        }
                    }

                    return;
                };
            });

        self.despawn.drain().for_each(|id| ctx.world.despawn(id).unwrap());

        result
    }
}

enum GameState {
	Play,
    BlowUpBoss { 
        boss_id: Entity, 
        explosion_timer: Timer,
    },
    GameOver,
}

impl GameState {
    pub fn blow_up_boss(boss_id: Entity) -> Self {
        Self::BlowUpBoss { 
            boss_id, 
            explosion_timer: TimerBuilder::new(0.1).elapse().build(),
        }
    }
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
        let schedule_start_y = match true {
            true => 2300.0,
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
    use crate::{particles::emitters::EmitterName, utils::Timer};

    pub struct Position(pub Vec2);
    pub struct Velocity(pub Vec2);
    pub struct Health(pub f32);
    pub struct Hitbox(pub Rect);
    pub struct SpawnInvulnerability(pub Timer);
    pub struct DeathParticle(pub EmitterName);
    pub struct Lives(pub i8);
    pub struct Boss(pub bool);
}

pub mod systems {
    use hecs::Entity;
    use macroquad::{
        rand,
        color::{LIME, WHITE}, 
        input::{KeyCode, is_key_down, is_key_pressed}, 
        math::{Rect, Vec2, vec2}, 
        time::get_frame_time,
    };
    use crate::{
        collision, context::Context, draw::{DrawOrder, Sprite}, 
        utils::{BlinkTimer, BlinkTimerResult, TimerResult},
        particles::{emitters::EmitterName, systems as particle_systems},
    };
    use super::{
        PLAY_AREA,
        GameState, 
        Shmup, 
        ai::Ai, 
        DrawLayers, Events, components::SpawnInvulnerability,
        components::{Position, Velocity, Hitbox, Lives},
        bullet::{BulletSize, EnemyBullet, PlayerBullet, TunnelingVelocity}, 
        bullet_pattern::BulletPattern, 
        player::{FireHoldTimer, Player, PlayerState, Beam}
    };

    struct NoMorePlayerLives;
    pub struct BossDefeated(pub Entity);

    pub fn update(game: &mut Shmup, ctx: &mut Context) {
        match &mut game.state { 
			GameState::Play => {
                let player = game.player;
                let events = &mut game.events;
                
                update_respawn_player_position(ctx, player);
                transition_respawn_player_to_idle(ctx, player);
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
                if let Some(NoMorePlayerLives) = run_dead_player_timer(ctx, player) {
                    game.state = GameState::GameOver;
                }
                despawn_offscreen_bullets(ctx, events);
                despawn_completed_ai_enemies(ctx, events);
                blink_sprites(ctx);
                particle_systems::update_particles(ctx);
                
				game.scheduler.update(ctx);
                if let Some(BossDefeated(boss_id)) = events.flush(ctx, player) {
                    game.state = GameState::blow_up_boss(boss_id);
                }
                ctx.command_buffer.run_on(&mut ctx.world);
                ctx.particle_emitter.run_on(&mut ctx.world);
			},
            GameState::BlowUpBoss { boss_id, explosion_timer } => {
                particle_systems::update_particles(ctx);

                // TODO: Move Boss to PALY_AREA.center()
                if let TimerResult::Elapsed = explosion_timer.update() {
                    let query = ctx.world.query_one_mut::<(&Position, &Sprite)>(*boss_id);
                    let (&Position(pos), sprite) = query.unwrap();
                    let size = sprite.size();
                    let (min, max) = (pos - size * 0.5, pos + size * 0.5);
                    let x = rand::gen_range(min.x, max.x);
                    let y = rand::gen_range(min.y, max.y);
                    let emitter_names = [EmitterName::ShmupExplosionBig, EmitterName::ShmupExplosionSmall];
                    let emitter_name = emitter_names[rand::gen_range(0, emitter_names.len())];
                    let draw_order = DrawLayers::Particle.order(0);
                    ctx.particle_emitter.emit(emitter_name, vec2(x, y), draw_order);
                }

                ctx.particle_emitter.run_on(&mut ctx.world);
            },
            GameState::GameOver => {
                if is_key_pressed(KeyCode::Space) {

                }
            },
		}
    }
    
    pub fn draw(game: &Shmup, ctx: &mut Context) {
        match game.state {
            GameState::Play => {
                draw_sprites(ctx);
                draw_beam(ctx);
                particle_systems::draw_particles(ctx);
                // _draw_hitboxes(ctx);
            },
            GameState::BlowUpBoss {..} => {
                draw_sprites(ctx);
                particle_systems::draw_particles(ctx);
            },
            GameState::GameOver => {

            },
        }
    }

    pub fn clear_bullets(ctx: &mut Context) -> impl Iterator<Item=Entity> + use<'_> {
        ctx.world
            .query_mut::<&Position>()
            .with::<&BulletSize>()
            .into_iter()
            .map(|(id, &Position(pos))| {
                let emitter_name = EmitterName::ShmupBulletClear;
                let draw_order = DrawLayers::Particle.order(0);
                ctx.particle_emitter.emit(emitter_name, pos, draw_order);
                id
            })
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
    // If player is Blinking (invulnerable while spawning), return None
    fn get_player_hitbox(ctx: &mut Context, player: Entity) -> Option<Rect> {
        ctx.world 
            .query_one_mut::<(&BlinkTimer, &Hitbox, &Position)>(player)
            .ok()
            .and_then(|(timer, &Hitbox(rect), &Position(pos))| match timer.is_complete() {
                true => Some(rect.offset(pos)),
                false => None,
            })
    }

    fn update_respawn_player_position(ctx: &mut Context, player: Entity) {
        let query = ctx.world.query_one_mut::<(&PlayerState, &mut Position)>(player);
        let (state, Position(pos)) = query.unwrap();

        if let &PlayerState::Spawn(target) = state {
            *pos = pos.move_towards(target, Player::FULL_MOVESPEED * get_frame_time());
        }
    }

    fn transition_respawn_player_to_idle(ctx: &mut Context, player: Entity) {
        let query = ctx.world.query_one_mut::<(&mut PlayerState, &Position)>(player);
        let (state, Position(pos)) = query.unwrap();

        if let &mut PlayerState::Spawn(target) = state {
            if *pos == target {
                *state = PlayerState::Idle;
            }
        }
    }

    fn run_dead_player_timer(ctx: &mut Context, player: Entity) -> Option<NoMorePlayerLives> {
        let query = ctx.world.query_one_mut::<(&mut PlayerState, &mut Lives)>(player);
        let (state, Lives(lives)) = query.unwrap();

        if let PlayerState::Dead(timer, target) = state {
            if let TimerResult::Elapsed = timer.update() {
                match *lives {
                    0 => return Some(NoMorePlayerLives),
                    _ => {
                        *lives -= 1;
                        *state = PlayerState::Spawn(*target);
                    }
                }              
            }
        }

        None
    }

    fn apply_velocity(ctx: &mut Context) {
        let dt = get_frame_time();

        ctx.world 
            .query_mut::<(&mut Position, &Velocity)>()
            .into_iter()
            .for_each(|(_, (Position(pos), &Velocity(vel)))| *pos += vel * dt);
    }
    
    fn process_player_movement_input(ctx: &mut Context, player: Entity) {
        let query = ctx.world.query_one_mut::<(&PlayerState, &mut Velocity)>(player);
        let (player_state, Velocity(ref mut vel)) = query.unwrap();
        
        let speed = match player_state {
            PlayerState::Beam => Player::BEAM_MOVESPEED,
            PlayerState::Idle | PlayerState::Spreadshot => Player::FULL_MOVESPEED,
            PlayerState::Spawn(..) | PlayerState::Dead(..) => return,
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
            (PlayerState::Spawn(..) | PlayerState::Dead(..), ..) => None,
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
        let (Beam(beam_rect, emission_timer), state, Position(pos), spr) = query.unwrap();
        
        if let PlayerState::Beam = state {
            let beam_w = Player::BEAM_WIDTH;
            let x = pos.x - beam_w * 0.5;
            let bottom = pos.y - spr.size().y * 0.3;
            let mut top = PLAY_AREA.top();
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
                if let TimerResult::Elapsed = emission_timer.update() {
                    let name = EmitterName::ShmupBeam;
                    let order = DrawLayers::Particle.order(0);
                    ctx.particle_emitter.emit(name, vec2(pos.x, top), order);
                }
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
        let query = ctx.world.query_one_mut::<(&PlayerState, &mut Position, &Sprite)>(player);
        let (state, Position(ref mut pos), spr) = query.unwrap();
        match state {
            PlayerState::Idle | PlayerState::Beam | PlayerState::Spreadshot => (),
            PlayerState::Dead(..) | PlayerState::Spawn(..) => return,
        }
        let [w, h] = spr.size().to_array();
        let Rect { x, y, w, h } = Rect::new(pos.x - w * 0.5, pos.y - h * 0.5, w, h);
        let min = PLAY_AREA.point();
        let max = vec2(PLAY_AREA.right() - w, PLAY_AREA.bottom() - h);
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
                        ctx.particle_emitter.emit(
                            EmitterName::ShmupBullet, 
                            vec2(pos.x + bullet.w * 0.5, pos.y), 
                            DrawLayers::Particle.order(0)
                        );
                    }
                }
            })
    }
    
    fn collide_enemy_bullets(ctx: &mut Context, player_hitbox: Option<Rect>, events: &mut Events) {
        let Some(player_hitbox) = player_hitbox else { return };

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
        player_hitbox: Option<Rect>, 
        events: &mut Events,
    ) {
        let Some(player_hitbox) = player_hitbox else { return };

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

    fn blink_sprites(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&mut Sprite, &mut BlinkTimer)>()
            .into_iter()
            .for_each(|(_, (spr, blink))| match blink.update() {
                BlinkTimerResult::Running | BlinkTimerResult::Complete => (),
                BlinkTimerResult::ToggleOn => spr.set_visible(true),
                BlinkTimerResult::ToggleOff => spr.set_visible(false),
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
            .filter_map(|(_, (state, &Beam(r, _)))| match state {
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
            .for_each(|(id, &Position(pos))| match PLAY_AREA.contains(pos) {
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