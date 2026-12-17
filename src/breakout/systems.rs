use macroquad::{
    color::WHITE, 
    input::{KeyCode, is_key_down, is_key_pressed}, 
    math::{Rect, Vec2}, 
    time::get_frame_time,
};
use hecs::Entity;
use crate::{ 
    Context, 
    SCREEN_RECT, 
    audio::SoundName, 
    breakout::IsGameOver, 
    draw::draw_buffer::Text, 
    gui::{
        components::UiSimpleButtonType, 
        systems as gui_systems,
        entities as gui_entities,
    }, 
    particles::{emitters::EmitterName, systems as particle_systems}, 
    utils::{ TimerResult, shuffle },
};
use super::{
    Breakout,
    PhysicsWorld,
    State,
    Levels,
    consts::*,
    collision::CollisionType,
    entities, 
    components::*, 
    drop_rate::DropRate,
};

pub fn update(game: &mut Breakout, ctx: &mut Context) -> Option<&'static str> {
    let Breakout {
        levels,
        state,
        physics_world: phys,
        ball_speed_modifier: ball_spd_mod,
        powerup_display_stack: pwrup_stck,
        enemy_spawn_timer,
        drop_rate,
    } = game;
    
    match state {
        State::Title => match gui_systems::update_title_screen_schedule(ctx) {
            Some(UiSimpleButtonType::No) => return Some("MainMenu"),
            Some(UiSimpleButtonType::Yes) => *state = State::Init,
            None => (),
        },

        State::Init => {
            let mut physics_world = PhysicsWorld::new();
            let phys = &mut physics_world;
            let mut levels = {
                Levels::new()
                    .shuffle(5)
                    // .nth(50)
                    // .last()
            };

            ctx.world.clear();
            entities::spawn_brick_grid(ctx, phys, levels.next().unwrap());
            entities::spawn_walls(ctx, phys);
            entities::spawn_enemy_wall(ctx, phys);
            entities::spawn_balloon_floor(ctx, phys);
            entities::spawn_lives_counter(ctx);
            entities::spawn_score_counter(ctx);

            *game = Breakout { 
                levels,
                state: State::spawn_paddle(),
                physics_world, 
                ball_speed_modifier: 1.0,
                powerup_display_stack: Vec::new(),
                enemy_spawn_timer: Timer::new(ENEMY_SPAWN_TIMER_INTERVAL, true),
                drop_rate: DropRate::default(),
            };
        },

        State::SpawnPaddle(timer) => {
            particle_systems::update_particles(ctx);
            
            if let TimerResult::Elapsed = timer.update() {
                entities::spawn_paddle(ctx, phys);
                entities::spawn_main_ball(ctx, phys);
                *state = State::Play;
            }
        },
        
        State::Play => {
            let pwrup_stck_len = pwrup_stck.len();
            let mut score_inc = 0;
            
            drop_rate.update();
            move_paddle(ctx, phys);
            update_launch_ball_position(ctx, phys);
            handle_launch_ball_input(ctx);
            move_and_resolve_balls(ctx, phys, *ball_spd_mod);
            handle_ball_collisions(ctx, &mut score_inc);
            despawn_dead_bricks(ctx);
            despawn_dead_barrier(ctx);
            lower_pickups(ctx);
            despawn_offscreen_pickups(ctx);
            let powerup_counter = &collect_powerups(ctx, phys);
            activate_ball_powerup(powerup_counter, ctx, phys);
            activate_barrier_powerup(powerup_counter, ctx, phys, pwrup_stck);
            activate_expand_powerup(powerup_counter, ctx, pwrup_stck);
            activate_life_powerup(powerup_counter, ctx);
            activate_speed_slow_powerup(powerup_counter, ctx, pwrup_stck);
            activate_split_powerup(powerup_counter, ctx, phys);
            activate_brick_powerup(powerup_counter, ctx);
            update_powerup_display_stack(ctx, pwrup_stck, pwrup_stck_len);
            update_enter_speed_mod_powerups(ctx, ball_spd_mod);
            update_hold_speed_mod_powerups(ctx);
            update_exit_speed_mod_powerups(ctx, ball_spd_mod);   
            update_grow_expand_powerups(ctx, phys);
            update_hold_expand_powerups(ctx);
            update_shrink_expand_powerups(ctx, phys);
            move_enter_enemies(ctx, phys);
            transition_enter_enemies(ctx, phys);
            move_float_enemies(ctx, phys);
            run_enemy_state_change_timers(ctx);
            run_enemy_spawn_timer(ctx, phys, enemy_spawn_timer, drop_rate);
            queue_dead_enemies_despawn(ctx);
            despawn_offscreen_balls(ctx);
            run_emission_timers(ctx);
            shrink_bricks(ctx);
            despawn_shrunk_bricks(ctx);
            run_active_blink_timers(ctx);
            run_bomb_fuses(ctx);
            blink_bomb_bricks(ctx);
            particle_systems::update_particles(ctx);
            update_score_counter(ctx, score_inc);
            
            if powerup_counter.death > 0 || no_remaining_main_balls(ctx) {
                despawn_on_death(ctx);
                ctx.audio.play_sound(SoundName::BreakoutDeath);
                *ball_spd_mod = 1.0;
                let is_gameover = update_lives_counter(ctx, -1);
                *state = State::death_pause(is_gameover);
            }
            
            if level_complete(ctx) {
                *state = match levels.next() {
                    None => State::game_complete_pause(),
                    Some(lvl) => {
                        despawn_on_level_complete(ctx);
                        *ball_spd_mod = 1.0;
                        *drop_rate = DropRate::default();
                        State::level_transition(lvl)
                    },
                };
            }
            
            run_despawn_queue(ctx, phys, &mut score_inc, drop_rate);
            ctx.particle_emitter.run_on(&mut ctx.world);
            
            #[cfg(debug_assertions)] {
                use macroquad::input::{KeyCode, is_key_pressed};
                use crate::get_virtual_mouse;

                let selected = if is_key_pressed(KeyCode::Key1) { Some(PowerupType::Ball)        
                    } else if is_key_pressed(KeyCode::Key2) { Some(PowerupType::Barrier) 
                    } else if is_key_pressed(KeyCode::Key3) { Some(PowerupType::Expand) 
                    } else if is_key_pressed(KeyCode::Key4) { Some(PowerupType::Life) 
                    } else if is_key_pressed(KeyCode::Key5) { Some(PowerupType::Speed) 
                    } else if is_key_pressed(KeyCode::Key6) { Some(PowerupType::Slow) 
                    } else if is_key_pressed(KeyCode::Key7) { Some(PowerupType::Split) 
                    } else if is_key_pressed(KeyCode::Key8) { Some(PowerupType::Brick) 
                    } else if is_key_pressed(KeyCode::Minus) { Some(PowerupType::Death) 
                    } else { None };
                
                if let Some(p) = selected {
                    let Context { command_buffer, assets, world, .. } = ctx;
                    entities::spawn_powerup_pickup(command_buffer, assets, p, get_virtual_mouse());
                    command_buffer.run_on(world);
                }
                
                if is_key_pressed(KeyCode::Q) {
                    entities::spawn_enemy(ctx, phys, HeldItem::Balloon);
                } else if is_key_pressed(KeyCode::W) {
                    entities::spawn_balloon_balls(ctx, phys, PLAY_AREA.center());
                } else if is_key_pressed(KeyCode::E) {
                    use macroquad::{math::Vec2, prelude::Rect};
                    let Vec2 { x, y } = get_virtual_mouse();
                    if let Some(id) = phys.query_rect(Rect::new(x, y, 1.0, 1.0)).next() {
                        if let Ok(bomb) = ctx.world.query_one_mut::<&mut Bomb>(id) {
                            bomb.light();
                        }
                    };
                } else if is_key_pressed(KeyCode::R) {
                    entities::spawn_enemy(ctx, phys, HeldItem::Powerup(PowerupType::Life));
                }
                
                if is_key_pressed(KeyCode::F) {
                    macroquad::window::set_fullscreen(true);
                }
            }
        },

        State::DeathPause(pause_timer, is_gameover) => {
            particle_systems::update_particles(ctx);
            
            if let TimerResult::Elapsed = pause_timer.update() {
                *state = match is_gameover {
                    IsGameOver(true) => transition_to_gameover(ctx, levels),
                    IsGameOver(false) => State::spawn_paddle(),
                };
            }
        },
        
        State::LevelTransition(timer, lvl) => {
            particle_systems::update_particles(ctx); 
            
            if let TimerResult::Elapsed = timer.update() {
                particle_systems::clear_particles(ctx);
                entities::spawn_brick_grid(ctx, phys, lvl);
                *state = State::spawn_paddle();
            }
        }

        State::GameCompletePause(timer) => {
            shrink_bricks(ctx);
            particle_systems::update_particles(ctx); 
            
            if let TimerResult::Elapsed = timer.update() {
                *state = transition_to_gameover(ctx, levels);
            }
        },
        
        State::GameOver { .. } => match gui_systems::press_and_handle_simple_ui_buttons(ctx) {
            Some(UiSimpleButtonType::Yes) => *state = State::Init,
            Some(UiSimpleButtonType::No) => return Some("MainMenu"),
            None => (),
        },
    } 

    None
}

pub fn draw(game: &Breakout, ctx: &mut Context) {
    let phys = &game.physics_world;
    
    match &game.state {
        State::Title => {
            gui_systems::draw_default_ui_screen_schedule(ctx);
        },

        State::Init => (),

        &State::SpawnPaddle(timer) => {
            draw_ui_rects(ctx);
            draw_walls(ctx, phys);
            particle_systems::draw_particles(ctx);
            draw_shrinking_bricks(ctx);
            draw_sprites(ctx);
            draw_blinking_bricks(ctx);
            draw_item_sprites(ctx);
            draw_barrier(ctx, phys);
            draw_spawning_paddle(ctx, timer.ratio());
            draw_text(ctx);
            draw_ui_bars(ctx);
        },
        
        State::Play 
        | State::DeathPause {..} 
        | State::LevelTransition(..) 
        | State::GameCompletePause(..) => {
            draw_ui_rects(ctx);
            draw_walls(ctx, phys);
            particle_systems::draw_particles(ctx);
            draw_shrinking_bricks(ctx);
            draw_sprites(ctx);
            draw_blinking_bricks(ctx);
            draw_item_sprites(ctx);
            draw_barrier(ctx, phys);
            draw_paddle(ctx, phys);
            draw_text(ctx);
            draw_ui_bars(ctx);
            
            #[cfg(debug_assertions)] {
                if false {
                    use macroquad::prelude::GREEN;
                    phys.iter_rects().for_each(|r| ctx.draw.rect_lines(r, 1.0, GREEN, None));
                }
            }
        },
        
        State::GameOver { .. } => {
            draw_ui_rects(ctx);
            draw_walls(ctx, phys);
            particle_systems::draw_particles(ctx);
            draw_shrinking_bricks(ctx);
            draw_sprites(ctx);
            draw_blinking_bricks(ctx);
            draw_item_sprites(ctx);
            draw_barrier(ctx, phys);
            draw_paddle(ctx, phys);
            draw_text(ctx);
            draw_ui_bars(ctx);
            gui_systems::draw_default_ui_screen_schedule(ctx);
        },
    }    
}

fn transition_to_gameover(ctx: &mut Context, levels: &Levels) -> State {
    let final_score = get_current_score(ctx);
    gui_entities::spawn_default_gameover_screen_entities(ctx);
    entities::spawn_gameover_ui_entities(ctx, final_score, levels);
    State::GameOver
}

fn draw_spawning_paddle(ctx: &mut Context, progress: f32) {
    let h = PADDLE_RECT.h;
    let w = PADDLE_RECT.w * progress;
    let Vec2 { x, y } = PADDLE_RECT.center() - Vec2::new(w, h) * 0.5;
    ctx.draw.rect_lines(Rect::new(x, y, w, h), 1.0, WHITE, None);
}

fn draw_blinking_bricks(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Blink, &Position)>()
        .with::<&Brick>()
        .into_iter()
        .filter_map(|(blink, &Position(pos))| match blink {
            Blink::Active(_) => Some(BRICK_COLLIDER.offset(pos)),
            Blink::Inactive => None,
        })
        .for_each(|r| ctx.draw.rect(r, WHITE, None));
}

fn draw_shrinking_bricks(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&ShrinkingBrick>()
        .into_iter()
        .for_each(|&ShrinkingBrick(r)| ctx.draw.rect_lines(r, 1.0, WHITE, None));
}

fn draw_walls(ctx: &mut Context, phys: &PhysicsWorld) {
    ctx.world 
        .query_mut::<Entity>()
        .with::<&Wall>()
        .into_iter()
        .map(|id| phys.get_rect(id))
        .for_each(|r| ctx.draw.rect(r, WHITE, None));
}

fn draw_sprites(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Sprite, &Position)>()
        .into_iter()
        .for_each(|(spr, &Position(pos))| ctx.draw.sprite(spr, pos, None));
}

fn draw_item_sprites(ctx: &mut Context) {
    ctx.world   
        .query_mut::<(&HeldItemSprite, &Position)>()
        .into_iter()
        .for_each(|(HeldItemSprite(spr), &Position(pos))| ctx.draw.sprite(spr, pos, None));
}

fn draw_barrier(ctx: &mut Context, phys: &PhysicsWorld) {
    ctx.world 
        .query_mut::<Entity>()
        .with::<&Barrier>()
        .into_iter()
        .map(|id| phys.get_rect(id))
        .for_each(|r| ctx.draw.rect_lines(r, 1.0, WHITE, None));
}

fn draw_paddle(ctx: &mut Context, phys: &PhysicsWorld) {
    ctx.world 
        .query_mut::<Entity>()
        .with::<&Paddle>()
        .into_iter()
        .map(|id| phys.get_rect(id))
        .for_each(|r| ctx.draw.rect_lines(r, 1.0, WHITE, None));
}

fn draw_ui_rects(ctx: &mut Context) {
    let rects = [SCORE_UI_AREA, POWERUP_UI_AREA, LIVES_UI_AREA];    
    rects.into_iter().for_each(|r| ctx.draw.rect_lines(r, 1.0, WHITE, None));
}

fn draw_text(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&TextBox, &Text, &Position)>()
        .into_iter()
        .for_each(|(t_box, text, &Position(pos))| ctx.draw.text(t_box, text, pos));
}

fn draw_ui_bars(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Position, &UiBar)>()
        .into_iter()
        .for_each(|(&Position(pos), &UiBar(progress))| {
            let Vec2 { x, y } = pos + UI_BAR_OFFSET;
            let Vec2 { x: w, y: h } = UI_BAR_SIZE;
            ctx.draw.rect_lines(Rect::new(x, y, w, h), 1.0, WHITE, None);
            ctx.draw.rect(Rect::new(x, y, w * progress, h), WHITE, None);
        });
}

fn move_paddle(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let move_left = is_key_down(KeyCode::Left);
    let move_right = is_key_down(KeyCode::Right);
    
    let signum = match (move_left, move_right) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => return,
    };
    let vel = Vec2::new(PADDLE_MOVESPEED * signum * get_frame_time(), 0.0);
    
    ctx.world 
        .query_mut::<(Entity, &mut Position)>()
        .with::<&Paddle>()
        .into_iter()
        .for_each(|(id, Position(pos))| *pos += phys.move_item(id, vel).pos_delta());
}

fn update_launch_ball_position(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let paddle_pos = ctx.world 
        .query_mut::<&Position>()
        .with::<&Paddle>()
        .into_iter()
        .find_map(|&Position(pos)| Some(pos))
        .unwrap();
        
    ctx.world
        .query_mut::<(Entity, &BallState, &mut Position)>()
        .into_iter()
        .filter_map(|(id, state, Position(pos))| match state {
            &BallState::Launch { .. } => Some((id, pos)),
            _ => None,
        })
        .for_each(|(id, pos)| {
            *pos = paddle_pos + LAUNCH_BALL_POSITION_OFFSET;
            phys.relocate_item(id, *pos, Vec2::new(0.5, 0.5));
        });
}

fn handle_launch_ball_input(ctx: &mut Context) {
    if is_key_pressed(KeyCode::Space) { 
        launch_balls(ctx);
    }
}

fn launch_balls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut BallState, &BallType, &mut EmissionTimer)>()
        .into_iter()
        .filter_map(|(state, ball_type, emission_timer)| match state {
            BallState::Launch { .. } => Some((state, ball_type, emission_timer)),
            BallState::Move { .. } => None,
        })
        .for_each(|(state, ball_type, emission_timer)| {
            emission_timer.timer.start();
            state.to_move(ball_type);
            ctx.audio.play_sound(SoundName::BreakoutBallLaunch);
        });
}

fn move_and_resolve_balls(ctx: &mut Context, phys: &mut PhysicsWorld, ball_spd_mod: f32) {
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<(Entity, &mut Position, &mut BallState)>()
        .into_iter()
        .filter_map(|(id, Position(pos), state)| match state {
            BallState::Move { speed, direction, collisions } => Some(
                (id, pos, speed, direction, collisions)
            ),
            _ => None,
        })
        .for_each(|(id, pos, spd, dir, cols)| {
            let vel = *spd * *dir * ball_spd_mod * dt;
            let res = phys.move_item(id, vel);
            *pos += res.pos_delta();
            *dir *= res.vel_signum();
            res.collisions()
                .map(|col| col.id)
                .zip(cols.iter_mut())
                .for_each(|(col_id, ball_col_slot)| *ball_col_slot = Some(col_id));
        });
}

fn handle_ball_collisions(ctx: &mut Context, score_inc: &mut i32) {
    ctx.world 
        .query_mut::<(Entity, &mut BallState)>()
        .into_iter()
        .filter_map(|(id, state)| match state {
            BallState::Move { collisions, .. } => Some((id, collisions)),
            _ => None,
        })
        .flat_map(|(id, cols)| cols.iter_mut().map(move |c| (id, c.take())))
        .filter_map(|(id, col)| col.map(|c| (id, c)))
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|(ball, trgt)| {
            if ctx.world.query_one_mut::<&Wall>(trgt).is_ok() {
                ctx.audio.play_sound(SoundName::BreakoutBounce2);
                return;
            }
            
            // Damage Bricks if breakable, update sprite, explode active bombs
            let q = ctx.world.query_one_mut::<(&mut Brick, &mut Sprite, &mut Blink, &mut Bomb)>(trgt);
            if let Ok((brick, spr, blink, bomb)) = q {
                match brick {
                    Brick::Breakable(hp) => {
                        match bomb {
                            Bomb::Inactive => {
                                *score_inc += SCORE_INCREMENT;
                                *hp -= 1;
                                let new_spr = match *hp {
                                    3 => Some("breakout_brick_03"),
                                    2 => Some("breakout_brick_02"),
                                    1 => Some("breakout_brick_01"),
                                    _ => None,
                                };
                                new_spr.map(|s| *spr = ctx.assets.get_sprite(s));
                            },
                            _ => {
                                *score_inc += *hp * SCORE_INCREMENT;
                                *hp = 0;
                                *bomb = Bomb::Explode(ExplosionSize::Big);
                            },
                        }
                        ctx.audio.play_sound(SoundName::BreakoutBounce3);
                        return;                        
                    },
                    Brick::Unbreakable => {
                        ctx.audio.play_sound(SoundName::BreakoutBounce4);
                        blink.activate();
                        return;
                    },
                }
            }
            
            // Damage Barrier 
            if ctx.world.query_one_mut::<&Barrier>(trgt).is_ok() {
                let damage = match ctx.world.query_one_mut::<&BallType>(ball).unwrap() {
                    BallType::Main => MAIN_BALL_BARRIER_DAMAGE,
                    BallType::Mini => MINI_BALL_BARRIER_DAMAGE,
                    BallType::Balloon => BALLOON_BALL_BARRIER_DAMAGE,
                };
                if let Ok(UiBar(hp)) = ctx.world.query_one_mut::<&mut UiBar>(trgt) {
                    *hp = (*hp - damage).max(0.0);                    
                }
                ctx.audio.play_sound(SoundName::BreakoutBounce2);
                return;
            }
            
            // Adjust angle of Ball if hit top of a Paddle.
            // Ball's direction will rotate left or right depending on the distance from the ball
            // to the center of the paddle.
            if let Ok((_, &Position(pos))) = ctx.world.query_one_mut::<(&Paddle, &Position)>(trgt) {
                let q = ctx.world.query_one_mut::<(&mut BallState, &BallType, &Position, &mut DespawnQueue)>(ball);
                if let Ok((BallState::Move { direction, .. }, ball_type, &Position(ball_pos), despawn)) = q {
                    match ball_type {
                        &BallType::Main | &BallType::Mini => if ball_pos.y < pos.y {
                            let dx = (ball_pos.x - pos.x) / (PADDLE_RECT.x * 0.5);
                            let dir = *direction + BOUNCE_DIRECTION_INFLUENCE * dx;
                            let (min, max) = (BOUNCE_DIRECTION_MIN_RAD, BOUNCE_DIRECTION_MAX_RAD);
                            let dir_ang = dir.normalize().to_angle().clamp(min, max);
                            *direction = Vec2::from_angle(dir_ang);
                            ctx.audio.play_sound(SoundName::BreakoutBounce1);         
                        },
                        &BallType::Balloon => despawn.on(),
                    }                    
                }    
                return;
            }
            
            // Kill enemy
            if let Ok(enemy_state) = ctx.world.query_one_mut::<&mut EnemyState>(trgt) {
                *enemy_state = EnemyState::Dead;
                ctx.audio.play_sound(SoundName::BreakoutEnemyHit);
                return;
            }
        });
}

fn despawn_dead_barrier(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&UiBar, &mut DespawnQueue)>()
        .with::<&Barrier>()
        .into_iter()
        .for_each(|(&UiBar(hp), despawn)| if hp == 0.0 {
            despawn.on();
            ctx.audio.play_sound(SoundName::BreakoutBarrierOff);
        });
}

fn despawn_dead_bricks(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Brick, &mut DespawnQueue)>()
        .into_iter()
        .for_each(|(brick, despawn)| match brick {
            &Brick::Breakable(hp) if hp <= 0 => despawn.on(),
            _ => (),
        });
}

fn lower_pickups(ctx: &mut Context) {    
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<&mut Position>()
        .with::<&Pickup>()
        .into_iter()
        .for_each(|Position(pos)| pos.y += PICKUP_GRAVITY * dt);
}

fn collect_powerups(ctx: &mut Context, phys: &PhysicsWorld) -> PowerupCounter {
    let paddle = ctx.world 
        .query_mut::<Entity>()
        .with::<&Paddle>()
        .into_iter()
        .map(|id| phys.get_rect(id))
        .next()
        .unwrap();
    
    ctx.world 
        .query_mut::<(&Pickup, &Position, &PowerupType, &mut DespawnQueue)>()
        .into_iter()
        .filter_map(|(&Pickup(rect), &Position(pos), powerup, despawn)| {
            match rect.offset(pos).overlaps(&paddle) {
                true => {
                    despawn.on();
                    Some(*powerup)
                },
                false => None,
            }
        })
        .collect::<PowerupCounter>()
}

fn activate_ball_powerup(
    &PowerupCounter { ball, .. }: &PowerupCounter,
    ctx: &mut Context, 
    phys: &mut PhysicsWorld,
) {
    match ball {
        0 => (),
        count => (0..count).for_each(|_| {
            launch_balls(ctx);
            entities::spawn_main_ball(ctx, phys);
        }),
    }
}

fn activate_barrier_powerup(
    &PowerupCounter { barrier, .. }: &PowerupCounter,
    ctx: &mut Context, 
    phys: &mut PhysicsWorld, 
    pwrup_stck: &mut Vec<Entity>
) {
    match barrier { 
        0 => (),
        _ => {
            let existing = ctx.world 
                .query_mut::<&mut UiBar>()
                .with::<&Barrier>()
                .into_iter()
                .find_map(|ui_bar| Some(ui_bar));
                
            match existing {
                Some(ui_bar) => *ui_bar = UiBar::default(),
                None => entities::spawn_barrier(ctx, phys, pwrup_stck),
            };
            ctx.audio.play_sound(SoundName::BreakoutBarrierOn);
        }
    }
}

fn activate_expand_powerup(
    &PowerupCounter { expand, .. }: &PowerupCounter,
    ctx: &mut Context, 
    pwrup_stck: &mut Vec<Entity>,
) {
    match expand {
        0 => (),
        _ => {
            let existing = ctx.world
                .query_mut::<(&mut ExpandState, &mut UiBar)>()
                .into_iter()
                .next();
                
            match existing {
                Some((state, ui_bar)) => {
                    *state = ExpandState::Grow;
                    *ui_bar = UiBar::default();
                },
                None => {
                    entities::spawn_expand(ctx, pwrup_stck);
                    ctx.audio.play_sound(SoundName::BreakoutExpand);
                },
            }
        }
    }
}

fn activate_life_powerup(&PowerupCounter { life, .. }: &PowerupCounter, ctx: &mut Context) {
    if life > 0 {
        update_lives_counter(ctx, life as i32);
        ctx.audio.play_sound(SoundName::BreakoutOneUp);
    }
}

fn update_lives_counter(ctx: &mut Context, inc: i32) -> IsGameOver {
    ctx.world 
        .query_mut::<(&mut Lives, &mut Text)>()
        .into_iter()
        .find_map(|(Lives(count), text)| {
            *count += inc;
            text.set(format!("Lives: {}", i32::max(*count, 0)));
            Some(IsGameOver(*count < 0))
        })
        .unwrap()
}

fn activate_speed_slow_powerup(
    &PowerupCounter { speed, slow, .. }: &PowerupCounter,
    ctx: &mut Context, 
    pwrup_stck: &mut Vec<Entity>,
) {
    match (speed, slow) == (0, 0) {
        true => (),
        false => {
            let speed_up = slow == 0;
            let existing = ctx.world 
                .query_mut::<(&mut SpeedMod, &mut UiBar, &mut Text)>()
                .into_iter()
                .next()        ;
            
            match existing {
                Some((SpeedMod { target, state }, ui_bar, text)) => {
                    let res = match (speed_up, *target) {
                        (true, SPEED_MOD_SLOW) => Some(
                            (SPEED_MOD_FAST, String::from("Speed Up"), SoundName::BreakoutSpeedUp)
                        ),
                        (false, SPEED_MOD_FAST) => Some(                            
                            (SPEED_MOD_SLOW, String::from("Slow Down"), SoundName::BreakoutSlowDown)
                        ),
                        _ => None,
                    };
                    if let Some((trgt, txt, sfx)) = res {
                        *state = SpeedModState::Enter;
                        *target = trgt;
                        text.set(txt);
                        ctx.audio.play_sound(sfx);
                    }
                    *ui_bar = UiBar::default();
                },
                None => {
                    entities::spawn_speed_mod(ctx, speed_up, pwrup_stck);
                    match speed_up {
                        true => ctx.audio.play_sound(SoundName::BreakoutSpeedUp),
                        false => ctx.audio.play_sound(SoundName::BreakoutSlowDown),
                    }
                },
            }
        }
    }
}

fn activate_split_powerup(
    &PowerupCounter { split, .. }: &PowerupCounter,
    ctx: &mut Context, 
    phys: &mut PhysicsWorld,
) {
    match split {
        0 => (),
        count => {
            let main_balls = ctx.world
                .query_mut::<(&BallType, &BallState, &Position)>()
                .into_iter()
                .filter_map(|(ball, state, Position(pos))| match (ball, state) {
                    (&BallType::Main, &BallState::Move { .. }) => Some(*pos),
                    _ => None,
                })
                .collect::<Vec<_>>();

            if main_balls.len() > 0 {
                ctx.audio.play_sound(SoundName::BreakoutSplit);
            }
            
            // Adjust angle of direction for each powerup to avoid multiple Split activations
            // resulting in overlapping mini balls with the same velocity (they'll never diverge).
            (0..count)
                .flat_map(|i| main_balls.iter().map(move |&p| (i as f32, p)))
                .for_each(|(ang_deg, pos)| entities::split_main_ball(ctx, phys, pos, ang_deg));
        }
    }
}

fn activate_brick_powerup(&PowerupCounter { brick, .. }: &PowerupCounter, ctx: &mut Context) {
    match brick {
        0 => (),
        count => {
            let mut bricks = ctx.world 
                .query_mut::<(Entity, &Brick, &Bomb)>()
                .into_iter()
                .filter_map(|(id, brick, bomb)| match (brick, bomb) {
                    (Brick::Breakable(_), Bomb::Inactive) => Some(id),
                    _ => None,
                })
                .collect::<Vec<_>>();
                
            shuffle(&mut bricks);
            
            (0..count)
                .filter_map(|_| bricks.pop())
                .for_each(|id| {
                    type Q<'a> = (&'a mut Brick, &'a mut Sprite, &'a mut Bomb, &'a mut Blink);
                    let query = ctx.world.query_one_mut::<Q>(id);
                    let (Brick::Breakable(hp), spr, bomb, blink) = query.unwrap() else { return };
                    
                    if *hp > 1 {
                        *hp = 1;
                        *spr = ctx.assets.get_sprite("breakout_brick_01");
                    }
                    bomb.light();
                    blink.activate();
                    ctx.audio.play_sound(SoundName::BreakoutBombTick);
                });
        },
    }
}

fn update_powerup_display_stack(
    ctx: &mut Context, 
    pwrup_stck: &mut Vec<Entity>,
    prev_len: usize,
) {    
    pwrup_stck.retain(|&id| ctx.world.contains(id));

    if pwrup_stck.len() == prev_len { return }
    
    pwrup_stck
        .iter()
        .enumerate()
        .for_each(|(i, &id)| if let Ok(Position(pos)) = ctx.world.query_one_mut::<&mut Position>(id) {
            pos.y = POWERUP_UI_Y_POS_START + i as f32 * POWERUP_UI_Y_POS_INC_FACTOR;
        });
}

fn update_enter_speed_mod_powerups(ctx: &mut Context, ball_spd_mod: &mut f32) {
    ctx.world 
        .query_mut::<&mut SpeedMod>()
        .into_iter()
        .for_each(|spd_mod| if let SpeedModState::Enter = spd_mod.state {
            match *ball_spd_mod == spd_mod.target {
                true => spd_mod.state = SpeedModState::Hold,
                false => spd_mod.increment(ball_spd_mod, get_frame_time()),
            }
        });
}

fn update_hold_speed_mod_powerups(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut SpeedMod, &mut UiBar)>()
        .into_iter()
        .filter_map(|(SpeedMod { target, state }, UiBar(progress))| match state {
            SpeedModState::Hold => Some((target, state, progress)),
            _ => None,
        })
        .for_each(|(target, state, progress)| {
            *progress -= SPEED_MOD_DECAY_RATE * get_frame_time();
            if *progress < 0.0 {
                *progress = 0.0;
                *target = 1.0;
                *state = SpeedModState::Exit;
            }
        });
}

fn update_exit_speed_mod_powerups(ctx: &mut Context, ball_spd_mod: &mut f32) {
    ctx.world
        .query_mut::<(&mut SpeedMod, &mut DespawnQueue)>()
        .into_iter()
        .for_each(|(spd_mod, despawn)| if let SpeedModState::Exit = spd_mod.state {
            match *ball_spd_mod == spd_mod.target {
                true => despawn.on(),
                false => spd_mod.increment(ball_spd_mod, get_frame_time()),
            }
        });
}

fn update_grow_expand_powerups(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let Some(expand_id) = ctx.world 
        .query_mut::<(Entity, &ExpandState)>()
        .into_iter()
        .find_map(|(id, state)| match state {
            ExpandState::Grow => Some(id),
            _ => None,
        }) else { return };
        
    let (paddle_id, paddle_pos) = ctx.world
        .query_mut::<(Entity, &mut Position)>()
        .with::<&Paddle>()
        .into_iter()
        .find_map(|(id, Position(pos))| Some((id, pos)))
        .unwrap();
        
    let paddle_rect = phys.get_rect_mut(paddle_id);
    
    match paddle_rect.w == EXPAND_MAX_PADDLE_WIDTH {
        true => if let Ok(state) = ctx.world.query_one_mut::<&mut ExpandState>(expand_id) {
            *state = ExpandState::Hold;
        },
        false => {
            let dw_frame = paddle_rect.w + EXPAND_GROW_RATE * get_frame_time();
            let next_w = EXPAND_MAX_PADDLE_WIDTH.min(dw_frame);
            let dw = next_w - paddle_rect.w;
            paddle_rect.w = next_w;
            paddle_rect.x -= dw * 0.5;            
            
            let dr = PLAY_AREA.right() - paddle_rect.right();
            let dl = PLAY_AREA.left() + 1.0 - paddle_rect.left();
            
            paddle_rect.x += match (dr < 0.0, dl > 0.0) {
                (true, false) => dr,
                (false, true) => dl,
                _ => 0.0,
            };            
            *paddle_pos = paddle_rect.center();
        }
    }
}

fn update_hold_expand_powerups(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut ExpandState, &mut UiBar)>()
        .into_iter()
        .filter_map(|(state, UiBar(progress))| match state {
            ExpandState::Hold => Some((state, progress)),
            _ => None,
        })
        .for_each(|(state, progress)| {
            *progress -= EXPAND_HOLD_DECAY_RATE * get_frame_time();
            if *progress < 0.0 {
                *progress = 0.0;
                *state = ExpandState::Shrink;
                ctx.audio.play_sound(SoundName::BreakoutShrink);
            }
        });
}

fn update_shrink_expand_powerups(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let Some(expand_id) = ctx.world 
        .query_mut::<(Entity, &ExpandState)>()
        .into_iter()
        .find_map(|(id, state)| match state {
            ExpandState::Shrink => Some(id),
            _ => None,
        }) else { return };
        
    let (paddle_id, paddle_pos) = ctx.world
        .query_mut::<(Entity, &mut Position)>()
        .with::<&Paddle>()
        .into_iter()
        .find_map(|(id, Position(pos))| Some((id, pos)))
        .unwrap();
        
    let paddle_rect = phys.get_rect_mut(paddle_id);
    
    match paddle_rect.w == PADDLE_RECT.w {
        true => ctx.world.query_one_mut::<&mut DespawnQueue>(expand_id).unwrap().on(),
        false => {
            let dw_frame = paddle_rect.w - EXPAND_GROW_RATE * get_frame_time();
            let next_w = PADDLE_RECT.w.max(dw_frame);
            let dw = next_w - paddle_rect.w;
            paddle_rect.w = next_w;
            paddle_rect.x -= dw * 0.5;
            *paddle_pos = paddle_rect.center();
        }
    }
}

fn move_enter_enemies(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let movespeed = ENEMY_ENTER_MOVESPEED * get_frame_time();
    
    ctx.world 
        .query_mut::<(Entity, &mut Position, &EnemyState)>()
        .into_iter()
        .filter_map(|(id, Position(pos), state)| match state {
            &EnemyState::Enter { move_target } => Some((id, pos, move_target)),
            _ => None,
        })
        .for_each(|(id, pos, move_target)| {
            let vel = pos.move_towards(move_target, movespeed) - *pos;
            let res = phys.move_item(id, vel);
            *pos += res.pos_delta();
        });
}

fn transition_enter_enemies(ctx: &mut Context, phys: &mut PhysicsWorld) {
    ctx.world
        .query_mut::<(Entity, &Position, &mut EnemyState)>()
        .into_iter()
        .filter_map(|(id, &Position(pos), state)| match state {
            &mut EnemyState::Enter { move_target } => match pos == move_target {
                true => Some((id, state)),
                false => None,
            },
            _ => None,
        })
        .for_each(|(id, state)| {
            state.to_float_state();
            phys.set_item_filter(id, CollisionType::Enemy);
        });
}

fn move_float_enemies(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let movespeed = ENEMY_FLOAT_MOVESPEED * get_frame_time();
    
    ctx.world   
        .query_mut::<(Entity, &mut Position, &EnemyState)>()
        .into_iter()
        .filter_map(|(id, Position(pos), state)| match state {
            &EnemyState::Float { move_direction } => Some((id, pos, move_direction)),
            _ => None,
        })
        .for_each(|(id, pos, dir)| {
            let vel = movespeed * dir;
            let res = phys.move_item(id, vel);
            *pos += res.pos_delta();
        });
}

fn run_enemy_state_change_timers(ctx: &mut Context) {
    ctx.world   
        .query_mut::<(&mut EnemyState, &mut StateChangeTimer)>()
        .into_iter()
        .filter_map(|(state, StateChangeTimer(timer))| match &state {
            EnemyState::Float { .. } | EnemyState::Idle => match timer.update() {
                TimerResult::Elapsed => Some(state),
                _ => None,
            },
            EnemyState::Enter { .. } | EnemyState::Dead => None,
        })
        .for_each(|state| state.to_rnd_state());
}

fn queue_dead_enemies_despawn(ctx: &mut Context) {    
    ctx.world 
        .query_mut::<(&EnemyState, &mut DespawnQueue)>()
        .into_iter()
        .for_each(|(state, despawn)| match state {
            EnemyState::Dead => despawn.on(),
            _ => (),
        })
}

fn run_enemy_spawn_timer(
    ctx: &mut Context, 
    phys: &mut PhysicsWorld,
    enemy_spawn_timer: &mut Timer, 
    drop_rate: &mut DropRate,
) {
    let TimerResult::Elapsed = enemy_spawn_timer.update() else { return };
    if ctx.world.query_mut::<&EnemyState>().into_iter().count() > MAX_ENEMY_COUNT {
        ctx.world
            .query_mut::<&mut DespawnQueue>()
            .with::<&EnemyState>()
            .into_iter()
            .next()
            .map(|despawn| {
                despawn.on();
                ctx.audio.play_sound(SoundName::BreakoutEnemyHit);
            });
    }
    let full_drop_table = || {
        3 < ctx.world
            .query_mut::<&Brick>()
            .into_iter()
            .filter(|&brick| matches!(brick, Brick::Breakable(..)))
            .count()
    };
    let Some(held_item) = drop_rate.roll_enemy(full_drop_table) else { return };
    entities::spawn_enemy(ctx, phys, held_item);
}

fn despawn_offscreen_pickups(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Pickup, &Position, &mut DespawnQueue)>()
        .into_iter()
        .for_each(|(&Pickup(r), &Position(p), despawn)| match r.offset(p).overlaps(&SCREEN_RECT) {
            true => (),
            false => despawn.on(),
        });
}

fn despawn_offscreen_balls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Position, &mut DespawnQueue)>()
        .with::<&BallType>()
        .into_iter()
        .filter_map(|(&Position(pos), despawn)| match PLAY_AREA.contains(pos) {
            true => None,
            false => Some(despawn),
        })
        .for_each(|despawn| despawn.on());
}

fn level_complete(ctx: &mut Context) -> bool {
    false == ctx.world 
        .query_mut::<&Brick>()
        .into_iter()
        .any(|brick| matches!(brick, &Brick::Breakable(..)))
}

fn no_remaining_main_balls(ctx: &mut Context) -> bool {
    false == ctx.world 
        .query_mut::<&BallType>()
        .into_iter()
        .any(|b_type| matches!(b_type, &BallType::Main))
}

fn run_emission_timers(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&mut EmissionTimer, &Position)>()
        .into_iter()
        .filter_map(|(emission_timer, &Position(pos))| match emission_timer.timer.update() {
            TimerResult::Elapsed => Some((emission_timer.emitter_name, pos)),
            _ => None,
        })
        .for_each(|(name, pos)| ctx.particle_emitter.emit(name, pos, None));
}

fn shrink_bricks(ctx: &mut Context) {
    let ds = BRICK_SHRINK_RATE * get_frame_time();
    
    ctx.world 
        .query_mut::<&mut ShrinkingBrick>()
        .into_iter()
        .for_each(|ShrinkingBrick(rect)| {
            let size = rect.size();
            let Vec2 { x: w, y: h } = Vec2::ZERO.max(size + ds);
            rect.w = w;
            rect.h = h;
            rect.x -= (w - size.x) * 0.5;
            rect.y -= (h - size.y) * 0.5;
        });
}

fn despawn_shrunk_bricks(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&ShrinkingBrick, &mut DespawnQueue)>()
        .into_iter()
        .for_each(|(ShrinkingBrick(rect), despawn)| match rect.size() == Vec2::ZERO {
            true => despawn.on(),
            false => (),
        });
}

fn run_active_blink_timers(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut Blink>()
        .into_iter()
        .for_each(|blink| if let Blink::Active(timer) = blink {
            if let TimerResult::Elapsed = timer.update() {
                *blink = Blink::Inactive;
            }
        });
}

fn run_bomb_fuses(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world
        .query_mut::<(&mut Bomb, &mut Brick)>()
        .into_iter()
        .for_each(|(bomb, brick)| {
            let Bomb::Active { countdown, .. } = bomb else { return };
            let Brick::Breakable(hp) = brick else { return };
            
            *countdown -= dt;
            if *countdown < 0.0 {
                *bomb = Bomb::Explode(ExplosionSize::Small);
                *hp = 0;
            }
        })
}

fn blink_bomb_bricks(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut Bomb, &mut Blink)>()
        .with::<&Brick>()
        .into_iter()
        .for_each(|(bomb, blink)| if let Blink::Inactive = blink {
            if let Bomb::Active { pause_timer, .. } = bomb {
                if let TimerResult::Elapsed = pause_timer.update() {
                    bomb.reset_pause_timer();
                    blink.activate();
                    ctx.audio.play_sound(SoundName::BreakoutBombTick);
                }
            }
        });
}

fn update_score_counter(ctx: &mut Context, score_inc: i32) {
    if score_inc == 0 { return }
    
    let (score, text) = ctx.world 
        .query_mut::<(&mut Score, &mut Text)>()
        .into_iter()
        .find_map(|(Score(score), text)| Some((score, text)))
        .unwrap();
        
    *score += score_inc;
    text.set(format!("Score: {score}"));
}

fn get_current_score(ctx: &mut Context) -> i32 {
    ctx.world 
        .query_mut::<&Score>()
        .into_iter()
        .find_map(|&Score(score)| Some(score))
        .unwrap()
}

fn despawn_on_death(ctx: &mut Context) {
    ctx.world    
        .query_mut::<&mut DespawnQueue>()
        .with::<&DespawnOnDeath>()
        .into_iter()
        .for_each(DespawnQueue::on);
}

fn despawn_on_level_complete(ctx: &mut Context) {
    ctx.world    
        .query_mut::<&mut DespawnQueue>()
        .with::<&DespawnOnLevelComplete>()
        .into_iter()
        .for_each(|despawn| {
            *despawn = DespawnQueue::default(); // Skip any despawn activity
            despawn.on();
        });
}

fn run_despawn_queue(ctx: &mut Context, phys: &mut PhysicsWorld, score_inc: &mut i32, drop_rate: &mut DropRate) {
    let ids = ctx.world 
        .query_mut::<(Entity, &DespawnQueue)>()
        .into_iter()
        .filter_map(|(id, despawn)| match despawn {
            &DespawnQueue(true, activity) => Some((id, activity)),
            &DespawnQueue(false, _) => None,
        })
        .collect::<Vec<_>>();
        
    ids.into_iter().for_each(|(id, despawn_activity)| {
        match despawn_activity {
            DespawnActivity::Nothing => (),
            
            DespawnActivity::Ball => {
                let query = ctx.world.query_one_mut::<(&BallType, &Position)>(id);
                if let Ok((ball_type, &Position(pos))) = query {
                    let emitter_name = match ball_type {
                        BallType::Main => EmitterName::BreakoutDeathMain,
                        BallType::Mini => EmitterName::BreakoutDeathMini,
                        BallType::Balloon => {
                            ctx.audio.play_sound(SoundName::BreakoutBalloonDespawn);
                            EmitterName::BreakoutDeathBalloon
                        },
                    };
                    
                    ctx.particle_emitter.emit(emitter_name, pos, None);
                }
            },
            
            DespawnActivity::Brick => {
                let Context { world, command_buffer: cmd, assets, particle_emitter, audio, .. } = ctx;
                
                if let Ok((&Position(pos), bomb)) = world.query_one_mut::<(&Position, &Bomb)>(id) {
                    if let Some(powerup) = drop_rate.roll_brick() {
                        entities::spawn_powerup_pickup(cmd, assets, powerup, pos);
                    }
                    
                    match bomb {
                        &Bomb::Explode(size) => {
                            particle_emitter.emit(size.get_emitter_name(), pos, None);
                            audio.play_sound(SoundName::BreakoutBombExplode);
                            phys.query_rect(size.get_rect(pos))
                                .filter(|&other| other != id)
                                .for_each(|id| {
                                    let query = world.query_one_mut::<(&mut Brick, &mut Bomb)>(id);
                                    let Ok((brick, bomb)) = query else { return };
                                    
                                    if let Brick::Breakable(hp) = brick {
                                        *score_inc += *hp * SCORE_INCREMENT;
                                        *hp = 0;
                                        if let Bomb::Active { .. } = bomb {
                                            *bomb = Bomb::Explode(ExplosionSize::Big)
                                        }
                                    }
                                })
                        },
                        _ => {
                            entities::spawn_shrinking_brick(cmd, pos);
                        },
                    }                    
                }
            },
            
            DespawnActivity::Enemy => {
                let query = ctx.world.query_one_mut::<(&HeldItem, &Position)>(id);
                if let Ok((item, &Position(pos))) = query {
                    match item {
                        HeldItem::Balloon => entities::spawn_balloon_balls(ctx, phys, pos),
                        HeldItem::Powerup(pwrup) => {
                            let Context { command_buffer: cmd, assets, .. } = ctx;
                            entities::spawn_powerup_pickup(cmd, assets, *pwrup, pos);
                        }, 
                    }
                }
            },
            
            DespawnActivity::Paddle => {
                if let Ok(&Position(pos)) = ctx.world.query_one_mut::<&Position>(id) {
                    ctx.particle_emitter.emit(EmitterName::BreakoutDeathPaddle, pos, None);
                }
            },
        }
                       
        ctx.command_buffer.run_on(&mut ctx.world); 
        
        ctx.world.despawn(id).unwrap();                
        if phys.contains_item(id) { 
            phys.despawn_item(id) 
        }
    });
}

#[derive(Default)]
struct PowerupCounter {
    ball: usize,
    barrier: usize,
    death: usize,
    expand: usize,
    life: usize,
    speed: usize,
    slow: usize,
    split: usize,
    brick: usize,
}

impl FromIterator<PowerupType> for PowerupCounter {
    fn from_iter<I: IntoIterator<Item=PowerupType>>(iter: I) -> Self {
        let mut powerups = Self::default();
        
        iter.into_iter().for_each(|p| match p {
            PowerupType::Ball => powerups.ball += 1,
            PowerupType::Barrier => powerups.barrier += 1,
            PowerupType::Death => powerups.death += 1,
            PowerupType::Expand => powerups.expand += 1,
            PowerupType::Life => powerups.life += 1,
            PowerupType::Speed => powerups.speed += 1,
            PowerupType::Slow => powerups.slow += 1,
            PowerupType::Split => powerups.split += 1,
            PowerupType::Brick => powerups.brick += 1,
        });
        
        powerups
    }
}