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
use macroquad::math::{Rect, Vec2};
use crate::{
    audio::SoundName, 
    context::Context, 
    draw::DrawOrder, 
    particles::emitters::EmitterName, 
    shmup::player::FireHoldTimer, 
    utils::BlinkTimer,
    gui::entities::spawn_default_title_screen_entities,
};
use {
    ai::Ai, 
    components::*,
    player::{Player, PlayerState}, 
    scheduler::Scheduler,
};

pub const PLAY_AREA: Rect = crate::SCREEN_RECT;

#[derive(Copy, Clone)]
pub enum DrawLayers {
    Star,
    Enemy,
    PlayerBeam,
    BulletPlayer,
    Player,
    Particle,
    BulletLarge,
    BulletMedium,
    BulletSmall,
    Ui,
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

    fn flush(&mut self, ctx: &mut Context, player_id: Entity, scheduler: &Scheduler) {
        if self.is_player_killed {
            self.is_player_killed = false;

            // Transition Player to dead state
            let query = ctx.world.query_one_mut::<(
                &mut PlayerState, &mut Position, &mut Velocity, &mut BlinkTimer, &mut FireHoldTimer
            )>(player_id);
            let (state, Position(pos), Velocity(vel), blink_timer, FireHoldTimer { hold_timer, .. }) = query.unwrap();
            let emitter_name = EmitterName::BreakoutBombBig;
            let draw_order = DrawLayers::Particle.order(0);
            ctx.particle_emitter.emit(emitter_name, *pos, draw_order);
            *state = PlayerState::Dead(Player::DEAD_TIMER, Vec2::new(pos.x, Player::START_POS_Y));
            pos.y = Player::SPAWN_POS_Y;
            *vel = Vec2::ZERO;
            *blink_timer = Player::RESPAWN_BLINK_TIMER;
            hold_timer.stop();
            ctx.audio.play_sound(SoundName::ShmupShipExplode1);
            ctx.audio.play_sound(SoundName::ShmupPlayerDeath);
            
            self.despawn.extend(systems::clear_enemy_bullets(ctx));
        }

        let mut score_inc = 0;

        self.damage_enemy
            .drain()
            .for_each(|(id, dmg)| {
                let query = ctx.world.query_one_mut::<(&Ai, &SpawnInvulnerability, &mut Health, &mut Death)>(id);
                if let Ok((_, SpawnInvulnerability(timer), Health(hp), Death { is_dead, score, .. })) = query {
                    if timer.is_running() { return }
                    *hp -= dmg;
                    if *hp > 0.0 { return }
                    *is_dead = true;
                    score_inc += *score;

                    // Last enemy now dead, clear bullets
                    if !scheduler.has_remining_enemies() {
                        self.despawn.extend(systems::clear_enemy_bullets(ctx));
                    } 
                };
            });

        if score_inc > 0 {
            ctx.world.query_one_mut::<&mut Score>(player_id).unwrap().inc(score_inc);
        }

        self.despawn.drain().for_each(|id| ctx.world.despawn(id).unwrap());
    }
}

enum GameState {
    Title,
    Init,
	Play,
    GameOver,
}

pub struct Shmup {
	state: GameState,
    player: Entity,
    scheduler: Scheduler,
    events: Events,
}

impl Shmup {	
	pub fn new(ctx: &mut Context) -> Self {
        spawn_default_title_screen_entities(ctx, "Shmup", "instructions_shmup");

		Self {
			state: GameState::Title,
            player: Player::new(ctx),
            scheduler: Scheduler::default(),
            events: Events::default(),
		}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
		let update_res = systems::update(self, ctx);
        systems::draw(self, ctx);
		update_res
	}
}

pub mod components {
    use macroquad::{math::{Rect, Vec2, vec2}};
    use crate::{
        draw::{FontSize, TextBox, draw_buffer::Text}, 
        particles::emitters::EmitterName, 
        utils::{Timer, TimerBuilder, TimerResult},
        shmup::{PLAY_AREA, DrawLayers}, 
    };

    pub use crate::common::Position;

    pub struct Star;
    pub struct Velocity(pub Vec2);
    pub struct Health(pub f32);
    pub struct Hitbox(pub Rect);
    pub struct SpawnInvulnerability(pub Timer);

    pub struct Death {
        pub is_dead: bool,
        pub final_explosion: EmitterName,
        pub dying_explosions: Option<DyingExplosions>,
        pub score: u16,
    }

    pub struct DyingExplosions {
        pub emitter: EmitterName,
        pub interval: Timer,
        pub duration: Timer,
    }

    pub struct Lives {
        pub num: i8,
        pub text: Text,
    }
    impl Lives {
        pub const UI_POS: Vec2 = vec2(PLAY_AREA.x + PLAY_AREA.w, PLAY_AREA.y + PLAY_AREA.w);
        pub const TEXT_BOX: TextBox = TextBox::new()
            .align(Vec2::ONE)
            .padding(vec2(2.0, 2.0))
            .font_size(FontSize::Small)
            .draw_order(DrawLayers::Ui.order(0));

        pub fn new(lives: i8) -> Self {
            Self {
                num: lives,
                text: Text::string(Self::string(lives)),
            }
        }

        pub fn dec(&mut self) {
            self.set(self.num - 1);
        }

        pub fn set(&mut self, lives: i8) {
            self.num = lives;
            self.text.set(Self::string(lives));
        }

        fn string(lives: i8) -> String {
            format!("Lives: {lives}")
        }
    }

    pub struct Score {
        score: u16,
        display_score: u16,
        pub text: Text, 
        inc_timer: Timer,
    }

    impl Score {
        pub const UI_POS: Vec2 = vec2(PLAY_AREA.x, PLAY_AREA.y + PLAY_AREA.w);
        pub const TEXT_BOX: TextBox = TextBox::new()
            .align(vec2(0.0, 1.0))
            .padding(vec2(2.0, 2.0))
            .font_size(FontSize::Small)
            .draw_order(DrawLayers::Ui.order(0));
        const INC_TIMER_FRAMES: f32 = 3.0;
        const INC_TIMER_PERIOD: f32 = Self::INC_TIMER_FRAMES / crate::FRAMERATE;
        const INC_TIMER: Timer = TimerBuilder::new(Self::INC_TIMER_PERIOD).elapse().build();
        
        pub fn new() -> Self {
            let score = 0;

            Self {
                score,
                display_score: score,
                text: Text::string(Self::string(score)),
                inc_timer: Self::INC_TIMER,
            }
        }

        pub fn inc(&mut self, score_inc: u16) {
            self.score += score_inc;
        }

        pub fn update(&mut self) {
            if self.score == self.display_score { return }

            // Roll display_score up to actual score.
            // The greater the delta, the higher the increment. 
            if let TimerResult::Elapsed = self.inc_timer.update() {
                let delta = (self.score - self.display_score) as f32;
                let inc = u16::max(1, (delta / Self::INC_TIMER_FRAMES) as u16);
                self.display_score = u16::min(self.score, self.display_score + inc);
                self.text.set(Self::string(self.display_score));
            }
        }

        // Get the completed text without having to wait for update() to roll up to actual score.
        // Mainly to get real score text for game over.
        pub fn completed_text(&self) -> Text {
            Text::string(Self::string(self.score))
        }

        fn string(score: u16) -> String {
            format!("Score: {score}")
        }
    }
}

pub mod entities {
    use hecs::{Bundle, Entity};
    use macroquad::{math::Vec2, rand::gen_range};
    use crate::{
        context::Context, 
        draw::draw_buffer::Text, 
        gui::{components::{Ui, UiText}, consts::{GAMEOVER_UI_POSITION, GAMEOVER_UI_TEXTBOX}}
    };
    use super::{components::*, PLAY_AREA};

    const GAMEOVER_UI_SCORE_TEXT_POS: Vec2 = GAMEOVER_UI_POSITION;
    const GAMEOVER_UI_LIVES_TEXT_POS: Vec2 = Vec2 {
        x: GAMEOVER_UI_SCORE_TEXT_POS.x, 
        y: GAMEOVER_UI_SCORE_TEXT_POS.y - 12.0,
    };

    pub fn spawn_stars() -> impl Iterator<Item=impl Bundle> {
        const STAR_VELOCITY: Vec2 = Vec2::new(0.0, 50.0);

        let rand_pos = || Vec2 {
            x: gen_range(PLAY_AREA.left(), PLAY_AREA.right()),
            y: gen_range(PLAY_AREA.top(), PLAY_AREA.bottom()),
        };

        (0..40).flat_map(move |_| [1.0, 0.9, 0.8].map(|frac| {
            (
                Star, 
                Position(rand_pos()),
                Velocity(STAR_VELOCITY * frac)
            )
        }))
    }

    pub fn spawn_gameover_ui_entities(ctx: &mut Context, player_id: Entity) {
        let (score, lives) = ctx.world.query_one_mut::<(&Score, &Lives)>(player_id).unwrap();
        let lives_num = lives.num;       

        let score_text = (
            Ui,
            Position(GAMEOVER_UI_SCORE_TEXT_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: GAMEOVER_UI_TEXTBOX,
                text: score.completed_text(),
            },
        );

        ctx.world.spawn(score_text);

        if lives_num <= 0 { return }

        let lives_text = (
            Ui,
            Position(GAMEOVER_UI_LIVES_TEXT_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: GAMEOVER_UI_TEXTBOX,
                text: Text::string(format!("Extra Lives: {lives_num}")),
            },
        );

        ctx.world.spawn(lives_text);
    }
}

pub mod systems {
    use hecs::Entity;
    use macroquad::{
        color::{LIME, WHITE}, 
        input::{KeyCode, is_key_down}, 
        math::{Rect, Vec2, vec2}, 
        time::get_frame_time,
        rand::gen_range,
    };
    use crate::{
        audio::SoundName, 
        collision, 
        common::update_sprites, 
        context::Context, 
        draw::{DrawOrder, Sprite}, 
        particles::{components::Particle, emitters::EmitterName, systems as particle_systems}, 
        utils::{BlinkTimer, BlinkTimerResult, TimerResult},
        gui::{components::UiSimpleButtonType, systems as gui_systems, entities as gui_entities},
    };
    use super::{
        PLAY_AREA,
        GameState, 
        Shmup, 
        entities,
        ai::Ai, 
        scheduler::Scheduler,
        DrawLayers, Events, components::SpawnInvulnerability,
        components::{Position, Velocity, Hitbox, Lives, Score, Death, DyingExplosions, Star},
        bullet::{BulletSize, EnemyBullet, PlayerBullet, TunnelingVelocity}, 
        bullet_pattern::BulletPattern, 
        player::{FireHoldTimer, Player, PlayerState, Beam}
    };

    struct NoMorePlayerLives;

    pub fn update(game: &mut Shmup, ctx: &mut Context) -> Option<&'static str> {
        match &mut game.state { 
            GameState::Title => match gui_systems::update_title_screen_schedule(ctx) {
                Some(UiSimpleButtonType::No) => return Some("MainMenu"),
                Some(UiSimpleButtonType::Yes) => game.state = GameState::Init,
                None => (),
            },
            GameState::Init => {
                ctx.world.clear();
                ctx.world.spawn_batch(entities::spawn_stars());

                let schedule_start_y = {
                    let _start = 0.0;
                    let _boss = 2300.0;
                    let _act2 = 1100.0;
                    _start
                };

                *game = Shmup {
                    state: GameState::Play,
                    player: Player::new(ctx),
                    scheduler: Scheduler::new(ctx, schedule_start_y),
                    events: Events::default(),
		        };
            }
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
                update_death(ctx, events);
                update_score(ctx);
                reset_star_position(ctx);
                if let Some(NoMorePlayerLives) = run_dead_player_timer(ctx, player) {
                    game.state = transition_to_gameover(ctx, player);
                }
                despawn_offscreen_bullets(ctx, events);
                despawn_completed_ai_enemies(ctx, events);
                blink_sprites(ctx);
                particle_systems::update_particles(ctx);
                
				game.scheduler.update(ctx);
                events.flush(ctx, player, &game.scheduler);
                ctx.command_buffer.run_on(&mut ctx.world);
                ctx.particle_emitter.run_on(&mut ctx.world);

                if is_game_complete(ctx, &game.scheduler) {
                    game.state = transition_to_gameover(ctx, player);
                }
			},
            GameState::GameOver => {
                let player = game.player;
                let events = &mut game.events;

                apply_velocity(ctx);
                update_enemy_ai(ctx, player);
                update_sprites(ctx);
                reset_star_position(ctx);
                despawn_offscreen_bullets(ctx, events);
                despawn_completed_ai_enemies(ctx, events);
                particle_systems::update_particles(ctx);

                match gui_systems::press_and_handle_simple_ui_buttons(ctx) {
                    Some(UiSimpleButtonType::No) => return Some("MainMenu"),
                    Some(UiSimpleButtonType::Yes) => game.state = GameState::Init,
                    None => (),
                };
            },
		}

        None
    }

    fn transition_to_gameover(ctx: &mut Context, player_id: Entity) -> GameState { 
        entities::spawn_gameover_ui_entities(ctx, player_id);
        gui_entities::spawn_default_gameover_screen_entities(ctx);
        GameState::GameOver
    }

    fn is_game_complete(ctx: &mut Context, scheduler: &Scheduler) -> bool {
        scheduler.has_remining_enemies() == false
        && ctx.world.query_mut::<&Particle>().into_iter().next().is_none()
        && ctx.world.query_mut::<&Ai>().into_iter().next().is_none()
    }
    
    pub fn draw(game: &Shmup, ctx: &mut Context) {
        match &game.state {
            GameState::Title => {
                gui_systems::draw_default_ui_screen_schedule(ctx);
            },
            GameState::Init => (),
            GameState::Play => {
                draw_stars(ctx);
                draw_sprites(ctx);
                draw_beam(ctx);
                draw_lives_ui(ctx);
                draw_score_ui(ctx);
                particle_systems::draw_particles(ctx);
                // _draw_hitboxes(ctx);
            },
            GameState::GameOver => {
                draw_stars(ctx);
                draw_sprites(ctx);
                particle_systems::draw_particles(ctx);
                gui_systems::draw_default_ui_screen_schedule(ctx);
            },
        }
    }

    fn reset_star_position(ctx: &mut Context) {
        ctx.world   
            .query_mut::<&mut Position>()
            .with::<&Star>()
            .into_iter()
            .filter_map(|Position(pos)| match pos.y > PLAY_AREA.bottom() {
                true => Some(pos),
                false => None,
            })
            .for_each(|pos| {
                pos.y = PLAY_AREA.top();
                pos.x = gen_range(PLAY_AREA.left(), PLAY_AREA.right());
            });
    }

    pub fn clear_enemy_bullets(ctx: &mut Context) -> impl Iterator<Item=Entity> + use<'_> {
        ctx.world
            .query_mut::<(Entity, &Position)>()
            .with::<&EnemyBullet>()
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
            .query_mut::<(Entity, &Position, &Hitbox, &Death)>()
            .with::<&Ai>()
            .into_iter()
            .filter_map(|(id, &Position(p), Hitbox(r), &Death { is_dead, .. })| match is_dead {
                false => Some((id, r.offset(p))),
                true => None,
            })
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
        let (state, lives) = query.unwrap();

        if let PlayerState::Dead(timer, target) = state {
            if let TimerResult::Elapsed = timer.update() {
                match lives.num {
                    0 => return Some(NoMorePlayerLives),
                    _ => {
                        lives.dec();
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
            .for_each(|(Position(pos), &Velocity(vel))| *pos += vel * dt);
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
        let (player_state, fire_hold_timer) = query.unwrap();
        let FireHoldTimer { hold_timer, bullet_sfx_timer, beam_sfx_timer: lazer_sfx_timer } = fire_hold_timer;
        
        let (shot_btn, beam_btn) = (is_key_down(KeyCode::Z), is_key_down(KeyCode::X));
        let next_state = match (&player_state, shot_btn, beam_btn) {
            (PlayerState::Idle, false, false) => None,
            (PlayerState::Idle, false, true) => Some(PlayerState::Beam),
            (PlayerState::Idle, true, _) => {
                hold_timer.restart();
                Some(PlayerState::Spreadshot)
            },
            (PlayerState::Spreadshot, true, _) => {
                hold_timer.reset();
                None 
            },
            (PlayerState::Spreadshot, false, _) => match hold_timer.update() {
                TimerResult::Running => None,
                TimerResult::Elapsed => {
                    hold_timer.stop();
                    Some(PlayerState::Idle)
                },
                TimerResult::Stopped => Some(PlayerState::Idle),
            },
            (PlayerState::Beam, _, true) => {
                if lazer_sfx_timer.elapsed() {
                    ctx.audio.play_sound(SoundName::ShmupPlayerLazer);
                }
                None
            },
            (PlayerState::Beam, _, false) => {
                lazer_sfx_timer.elapse();
                ctx.audio.stop_sound(SoundName::ShmupPlayerLazer);
                Some(PlayerState::Idle)
            },
            (PlayerState::Spawn(..) | PlayerState::Dead(..), ..) => None,
        };

        if hold_timer.is_running() && bullet_sfx_timer.elapsed() {
            ctx.audio.play_sound(SoundName::ShmupPlayerBullet);
        }
        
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
        let Context { world, command_buffer: cmd, shmup_definitions, assets, .. } = ctx;
        
        let player_pos = world
            .query_one_mut::<(&Hitbox, &Position)>(player)
            .map(|(&Hitbox(rect), &Position(pos))| rect.offset(pos).center())
            .unwrap();

        world 
            .query_mut::<(&mut Ai, &mut Position, &Death)>()
            .into_iter()
            .filter_map(|(ai, Position(pos), &Death { is_dead, .. })| match is_dead {
                true => None,
                false => Some((ai, pos)),
            })
            .for_each(|(ai, pos)| ai.update(pos, player_pos, cmd, shmup_definitions, assets));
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
            .query_mut::<(Entity, &mut Position, &Hitbox, &TunnelingVelocity)>()
            .with::<&PlayerBullet>()
            .into_iter()
            .for_each(|(bullet_id, Position(pos), Hitbox(rect), &TunnelingVelocity(vel))| {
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
            .query_mut::<(Entity, &Hitbox, &Position)>()
            .with::<&EnemyBullet>()
            .into_iter()
            .filter_map(|(id, &Hitbox(rect), &Position(pos))| {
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
            .for_each(|SpawnInvulnerability(timer)| match timer.update() {
                TimerResult::Elapsed => timer.stop(),
                _ => (),
            });
    }

    fn blink_sprites(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&mut Sprite, &mut BlinkTimer)>()
            .into_iter()
            .for_each(|(spr, blink)| match blink.update() {
                BlinkTimerResult::Running | BlinkTimerResult::Complete => (),
                BlinkTimerResult::ToggleOn => spr.set_visible(true),
                BlinkTimerResult::ToggleOff => spr.set_visible(false),
            });
    }

    fn update_death(ctx: &mut Context, events: &mut Events) {
        let draw_order = DrawLayers::Particle.order(0);

        ctx.world 
            .query_mut::<(Entity, &Position, &mut Death, &Sprite)>()
            .into_iter()
            .filter_map(|(id, &Position(pos), death, spr)| match death.is_dead {
                true => Some((id, pos, death, spr.size())),
                false => None,
            })
            .for_each(|(id, pos, death, size)| {
                let completed = match &mut death.dying_explosions {
                    Some(DyingExplosions { emitter, interval, duration }) => {
                        if let TimerResult::Elapsed = interval.update() {
                            let (min, max) = (pos - size * 0.5, pos + size * 0.5);
                            let pos = vec2(gen_range(min.x, max.x), gen_range(min.y, max.y));
                            ctx.particle_emitter.emit(*emitter, pos, draw_order);
                            ctx.audio.play_sound(SoundName::ShmupShipExplode1);
                        }

                        duration.elapsed()
                    },
                    None => true,
                };

                if completed {
                    ctx.particle_emitter.emit(death.final_explosion, pos, draw_order);
                    let sound = match death.final_explosion {
                        EmitterName::ShmupExplosionSmall => SoundName::ShmupShipExplode1,
                        EmitterName::ShmupExplosionBig => SoundName::ShmupShipExplode2,
                        EmitterName::ShmupExplosionBoss => SoundName::ShmupShipExplode3,
                        _ => SoundName::ShmupShipExplode1,
                    };
                    ctx.audio.play_sound(sound);
                    events.despawn(id);
                }
            });
    }

    fn update_score(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&mut Score>()
            .into_iter()
            .for_each(Score::update);
    }
    
    pub fn draw_sprites(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Sprite, &Option<DrawOrder>)>()
            .into_iter()
            .for_each(|(&Position(pos), spr, &ord)| ctx.draw.sprite(spr, pos, ord));
    }

    fn draw_beam(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&PlayerState, &Beam)>()
            .into_iter()
            .filter_map(|(state, &Beam(r, _))| match state {
                PlayerState::Beam => Some(r),
                _ => None,
            })
            .for_each(|r| ctx.draw.rect(r, WHITE, DrawLayers::PlayerBeam.order(0)));
    }

    fn draw_lives_ui(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&Lives>()
            .into_iter()
            .next()
            .map(|lives| ctx.draw.text(&Lives::TEXT_BOX, &lives.text, Lives::UI_POS))
            .unwrap();
    }

    fn draw_score_ui(ctx: &mut Context) {
        ctx.world   
            .query_mut::<&Score>()
            .into_iter()
            .next()
            .map(|score| ctx.draw.text(&Score::TEXT_BOX, &score.text, Score::UI_POS))
            .unwrap();
    }

    fn draw_stars(ctx: &mut Context) {
        ctx.world
            .query_mut::<&Position>()
            .with::<&Star>()
            .into_iter()
            .for_each(|&Position(pos)| ctx.draw.point(pos, WHITE, DrawLayers::Star.order(0)));
    }
    
    fn _draw_hitboxes(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .map(|(&Hitbox(rect), &Position(pos))| rect.offset(pos))
            .for_each(|r| ctx.draw.rect_lines(r, 2.0, LIME, Some(DrawOrder(u32::MAX, 0))));
    }
    
    fn despawn_offscreen_bullets(ctx: &mut Context, events: &mut Events) {
        ctx.world
            .query_mut::<(Entity, &Position)>()
            .with::<&BulletSize>()
            .into_iter()
            .for_each(|(id, &Position(pos))| match PLAY_AREA.contains(pos) {
                true => (),
                false => events.despawn(id),
            });
    }

    fn despawn_completed_ai_enemies(ctx: &mut Context, events: &mut Events) {
        ctx.world 
            .query_mut::<(Entity, &Ai)>()
            .into_iter()
            .filter_map(|(id, ai)| match ai.is_complete() {
                true => Some(id),
                false => None,
            })
            .for_each(|id| events.despawn(id));
    }
}