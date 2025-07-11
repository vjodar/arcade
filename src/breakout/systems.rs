use macroquad::prelude::{
    GREEN, WHITE,
    Vec2,
    KeyCode,
    draw_rectangle, draw_rectangle_lines,
    is_key_down, is_key_pressed,
    get_frame_time,
    rand::gen_range,
};
use hecs::Entity;
use crate::{ 
    SCREEN_RECT, 
    Context,
    utils::{ rng_check, TimerResult },
    get_virtual_mouse,
};
use super::{
    Breakout,
    PhysicsWorld,
    consts::*, 
    entities, 
    components::*, 
};

pub fn update(game: &mut Breakout, ctx: &mut Context) {
    let phys = &mut game.physics_world;
    let spd_mod = &mut game.ball_speed_modifier;
    let pwrup_stck = &mut game.powerup_display_stack;
    
    move_paddle(ctx, phys);
    update_launch_ball_position(ctx, phys);
    launch_balls(ctx);
    move_and_resolve_balls(ctx, phys, *spd_mod);
    handle_ball_collisions(ctx);
    despawn_bricks_spawn_powerups(ctx, phys);
    lower_pickups(ctx);
    let powerup_counter = collect_powerups(ctx, phys);
    activated_collected_powerups(ctx, phys, powerup_counter, spd_mod, pwrup_stck);
    update_duration_timers(ctx);
    update_ui_bars_with_timers(ctx);
    restore_speed_modifiers(ctx, spd_mod);
    update_powerup_display_stack(ctx, pwrup_stck);
    despawn_offscreen_pickups(ctx);
    despawn_expired_entities(ctx);
    
    #[cfg(debug_assertions)]
    {
        let selected = if is_key_pressed(KeyCode::Key1) { Some(PowerupType::Ball)        
            } else if is_key_pressed(KeyCode::Key2) { Some(PowerupType::Barrier) 
            } else if is_key_pressed(KeyCode::Key3) { Some(PowerupType::Expand) 
            } else if is_key_pressed(KeyCode::Key4) { Some(PowerupType::Life) 
            } else if is_key_pressed(KeyCode::Key5) { Some(PowerupType::Speed) 
            } else if is_key_pressed(KeyCode::Key6) { Some(PowerupType::Slow) 
            } else if is_key_pressed(KeyCode::Key7) { Some(PowerupType::Split) 
            } else if is_key_pressed(KeyCode::Key0) { Some(PowerupType::Death) 
            } else { None };
        
        if let Some(p) = selected {
            let Context { command_buffer, assets, world, .. } = ctx;
            entities::spawn_powerup_pickup(command_buffer, assets, p, get_virtual_mouse());
            command_buffer.run_on(world);
        }
    }
}

pub fn draw(game: &Breakout, ctx: &mut Context) {
    let phys = &game.physics_world;
    
    draw_walls(ctx, phys);
    draw_sprites(ctx);
    draw_paddle(ctx, phys);
    draw_ui_text(ctx);
    draw_ui_bars(ctx);
    
    #[cfg(debug_assertions)]
    {        
        phys.iter_rects().for_each(|r| draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, GREEN, None));
    }
}

fn draw_walls(ctx: &mut Context, phys: &PhysicsWorld) {
    ctx.world 
        .query_mut::<&Wall>()
        .into_iter()
        .map(|(id, _)| phys.get_rect(id))
        .for_each(|r| draw_rectangle(r.x, r.y, r.w, r.h, WHITE, None));
}

fn draw_sprites(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Sprite, &Position)>()
        .into_iter()
        .for_each(|(_, (spr, &Position(pos)))| spr.draw(pos, None));
}

fn draw_paddle(ctx: &mut Context, phys: &PhysicsWorld) {
    ctx.world 
        .query_mut::<&Paddle>()
        .into_iter()
        .map(|(id, _)| phys.get_rect(id))
        .for_each(|r| draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, WHITE, None));
}

fn draw_ui_text(ctx: &mut Context) {
    let font = Some(ctx.assets.get_font("small"));
    
    ctx.world 
        .query_mut::<(&Position, &UiText)>()
        .into_iter()
        .for_each(|(_, (&Position(pos), &UiText(text)))| UI_TEXT_BOX.draw(text, pos, font));
}

fn draw_ui_bars(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Position, &UiBar)>()
        .into_iter()
        .for_each(|(_, (&Position(pos), &UiBar(progress)))| {
            let Vec2 { x, y } = pos + UI_BAR_OFFSET;
            let Vec2 { x: w, y: h } = UI_BAR_SIZE;
            draw_rectangle_lines(x, y, w, h, 1.0, WHITE, None);
            draw_rectangle(x, y, w * progress, h, WHITE, None);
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
        .query_mut::<&mut Position>()
        .with::<&Paddle>()
        .into_iter()
        .for_each(|(id, Position(pos))| *pos += phys.move_item(id, vel).pos_delta());
}

fn update_launch_ball_position(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let paddle_pos = ctx.world 
        .query_mut::<&Position>()
        .with::<&Paddle>()
        .into_iter()
        .find_map(|(_, &Position(pos))| Some(pos))
        .unwrap();
        
    ctx.world
        .query_mut::<(&BallState, &mut Position)>()
        .into_iter()
        .filter_map(|(id, (state, Position(pos)))| match state {
            &BallState::Launch { .. } => Some((id, pos)),
            _ => None,
        })
        .for_each(|(id, pos)| {
            *pos = paddle_pos + LAUNCH_BALL_POSITION_OFFSET;
            phys.relocate_item(id, *pos, Vec2::new(0.5, 0.5));
        });
}

fn launch_balls(ctx: &mut Context) {
    if !is_key_pressed(KeyCode::Space) { return }
    
    ctx.world 
        .query_mut::<(&mut BallState, &BallType)>()
        .into_iter()
        .for_each(|(_, (state, ball_type))| state.to_move(ball_type));
}

fn move_and_resolve_balls(ctx: &mut Context, phys: &mut PhysicsWorld, spd_mod: f32) {
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<(&mut Position, &mut BallState)>()
        .into_iter()
        .filter_map(|(id, (Position(pos), state))| match state {
            BallState::Move { speed, direction, collisions } => Some(
                (id, pos, speed, direction, collisions)
            ),
            _ => None,
        })
        .for_each(|(id, pos, spd, dir, cols)| {
            let vel = *spd * *dir * spd_mod * dt;
            let res = phys.move_item(id, vel);
            *pos += res.pos_delta();
            *dir *= res.vel_signum();
            res.collisions()
                .map(|col| col.id)
                .zip(cols.iter_mut())
                .for_each(|(col_id, ball_col_slot)| *ball_col_slot = Some(col_id));
        });
}

fn handle_ball_collisions(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut BallState>()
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
            // Ignore collision with Walls
            if ctx.world.query_one_mut::<&Wall>(trgt).is_ok() {
                return;
            }
            
            // Damage Bricks if breakable
            if let Ok(bricks) = ctx.world.query_one_mut::<&mut Brick>(trgt) {
                match bricks {
                    Brick::Breakable(hp) => {
                        *hp -= 1;
                        return;                        
                    },
                    Brick::Unbreakable => return,
                }
            }
            
            // Adjust angle of Ball if hit top of a Paddle
            if let Ok((_, &Position(pos))) = ctx.world.query_one_mut::<(&Paddle, &Position)>(trgt) {
                let query = ctx.world.query_one_mut::<(&mut BallState, &Position)>(ball);
                if let Ok((BallState::Move { direction, .. }, &Position(ball_pos))) = query {                    
                    if ball_pos.y < pos.y {
                        let delta = (ball_pos - pos) * PADDLE_BOUNCE_ANGLE_INFLUENCE;
                        *direction = delta.normalize();
                    }
                }                
                return;
            }
        });
}

fn despawn_bricks_spawn_powerups(ctx: &mut Context, phys: &mut PhysicsWorld) {
    ctx.world 
        .query_mut::<(&Brick, &Position)>()
        .into_iter()
        .filter_map(|(id, (brick, Position(pos)))| match brick {
            &Brick::Breakable(hp) if hp <= 0 => Some((id, *pos)),
            _ => None,
        })
        .for_each(|(id, pos)| {
            if rng_check(10) {
                let powerups = [
                    PowerupType::Ball,
                    PowerupType::Barrier,
                    PowerupType::Expand,
                    PowerupType::Life,
                    PowerupType::Speed,
                    PowerupType::Slow,
                    PowerupType::Split,
                ];
                
                entities::spawn_powerup_pickup(
                    &mut ctx.command_buffer,
                    &ctx.assets, 
                    powerups[gen_range(0, powerups.len())],
                    pos,
                );
            }
            ctx.command_buffer.despawn(id);
            phys.despawn_item(id);
        });

    ctx.command_buffer.run_on(&mut ctx.world);
}

fn lower_pickups(ctx: &mut Context) {    
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<&mut Position>()
        .with::<&Pickup>()
        .into_iter()
        .for_each(|(_, Position(pos))| pos.y += PICKUP_GRAVITY * dt);
}

fn collect_powerups(ctx: &mut Context, phys: &PhysicsWorld) -> PowerupCounter {
    let paddle = ctx.world 
        .query_mut::<&Paddle>()
        .into_iter()
        .map(|(id, _)| phys.get_rect(id))
        .next()
        .unwrap();
    
    let collected_powerups = ctx.world 
        .query_mut::<(&Pickup, &Position, &PowerupType)>()
        .into_iter()
        .filter_map(|(id, (&Pickup(rect), &Position(pos), powerup))| {
            match rect.offset(pos).overlaps(&paddle) {
                true => {
                    ctx.command_buffer.despawn(id);                    
                    Some(*powerup)
                },
                false => None,
            }
        })
        .collect::<PowerupCounter>();
    
    ctx.command_buffer.run_on(&mut ctx.world);
    
    collected_powerups
}

fn activated_collected_powerups(
    ctx: &mut Context, 
    phys: &mut PhysicsWorld, 
    powerups: PowerupCounter,
    spd_mod: &mut f32,
    pwrup_stck: &mut Vec<Entity>,
) {
    let PowerupCounter { ball, barrier, death, expand, life, speed, slow, split } = powerups;
    
    match ball {
        0 => (),
        count => (0..count).for_each(|_| {
            ctx.world
                .query_mut::<(&mut BallState, &BallType)>()
                .into_iter()
                .for_each(|(_, (state, ball_type))| state.to_move(ball_type));
            entities::spawn_main_ball(ctx, phys);
        }),
    }
    
    match barrier {
        0 => (),
        1.. => {
            // TODO: Activate barrier, max out barrier health
        },
    }
    
    match death {
        0 => (),
        1.. => {
            ctx.world
                .query_mut::<&BallType>()
                .into_iter()
                .filter_map(|(id, ball_type)| match ball_type {
                    &BallType::Main => Some(id),
                    _ => None,
                })
                .for_each(|id| {
                    ctx.command_buffer.despawn(id);
                    phys.despawn_item(id);
                });
            ctx.command_buffer.run_on(&mut ctx.world);
        }
    }
    
    match expand {
        0 => (),
        1.. => {
            // TODO: expand paddle or refresh Expand duration
        },
    }
    
    match life {
        0 => (),
        count => (0..count).for_each(|_| {
            // TODO: increase life count 
        }),
    }
    
    match speed {
        0 => (),
        1.. => {
            let existing = ctx.world 
                .query_mut::<(&PowerupUiType, &mut Duration)>()
                .into_iter()
                .find_map(|(_, (ui_type, Duration(timer)))| match ui_type {
                    &PowerupUiType::SpeedUp => Some(timer),
                    _ => None,
                });
                
            match existing {
                Some(timer) => timer.restart(),
                None => {
                    *spd_mod += SPEED_MODIFIER_INC;
                    let id = entities::spawn_powerup_ui(ctx, PowerupUiType::SpeedUp);
                    pwrup_stck.push(id);
                }
            }
        }
    }
    
    match slow {
        0 => (),
        1.. => {
            let existing = ctx.world 
                .query_mut::<(&PowerupUiType, &mut Duration)>()
                .into_iter()
                .find_map(|(_, (ui_type, Duration(timer)))| match ui_type {
                    &PowerupUiType::SlowDown => Some(timer),
                    _ => None,
                });
                
            match existing {
                Some(timer) => timer.restart(),
                None => {
                    *spd_mod -= SPEED_MODIFIER_INC;
                    let id = entities::spawn_powerup_ui(ctx, PowerupUiType::SlowDown);
                    pwrup_stck.push(id);
                }
            }
        }
    }
    
    match split {
        0 => (),
        count => {
            let main_ball_dirs = ctx.world
                .query_mut::<(&BallType, &BallState, &Position)>()
                .into_iter()
                .filter_map(|(_, (ball, state, Position(pos)))| match (ball, state) {
                    (&BallType::Main, &BallState::Move { direction, .. }) => Some(
                        (direction, *pos)
                    ),
                    _ => None,
                })
                .collect::<Vec<_>>();
            
            // Adjust angle of direction for each powerup to avoid multiple Split activations
            // resulting in overlapping mini balls with the same velocity (they'll never diverge).
            (0..count)
                .flat_map(|i| main_ball_dirs.iter().map(move |&(d, p)| (i as f32, d, p)))
                .map(|(rot_deg, dir, pos)| (pos, rot_deg + dir.to_angle().to_degrees()))
                .for_each(|(pos, ang_deg)| entities::split_main_ball(ctx, phys, pos, ang_deg));
        }
    }
    
    ctx.command_buffer.run_on(&mut ctx.world);
}

fn update_powerup_display_stack(ctx: &mut Context, pwrup_stck: &mut Vec<Entity>) {
    if pwrup_stck.is_empty() { return }
    
    pwrup_stck.retain(|&id| ctx.world.contains(id));
    
    ctx.world 
        .query_mut::<&mut Position>()
        .with::<&PowerupUiType>()
        .into_iter()
        .enumerate()
        .for_each(|(i, (_, Position(pos)))| {
            pos.y = POWERUP_UI_Y_POS_START + i as f32 * POWERUP_UI_Y_POS_INC_FACTOR;
        });
}

fn update_duration_timers(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut Duration>()
        .into_iter()
        .for_each(|(_, Duration(timer))| match timer.update() {
            TimerResult::Elapsed => timer.stop(),
            _ => (),
        });
}

fn update_ui_bars_with_timers(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut UiBar, &Duration)>()
        .into_iter()
        .for_each(|(_, (UiBar(progress), Duration(timer)))| *progress = 1.0 - timer.ratio());
}

fn restore_speed_modifiers(ctx: &mut Context, spd_mod: &mut f32) {
    ctx.world 
        .query_mut::<(&PowerupUiType, &Duration)>()
        .into_iter()
        .filter_map(|(_, (p_type, Duration(timer)))| match (p_type, timer.is_running()) {
            (&PowerupUiType::SpeedUp, false) => Some(-1.0),
            (&PowerupUiType::SlowDown, false) => Some(1.0),
            _ => None,
        })
        .for_each(|signum| *spd_mod += SPEED_MODIFIER_INC * signum);
}

fn despawn_expired_entities(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&Duration>()
        .into_iter()
        .filter_map(|(id, Duration(timer))| match timer.is_running() {
            true => None,
            false => Some(id),
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

fn despawn_offscreen_pickups(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Pickup, &Position)>()
        .into_iter()
        .filter_map(|(id, (&Pickup(r), &Position(p)))| match r.offset(p).overlaps(&SCREEN_RECT) {
            true => None,
            false => Some(id),
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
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
        });
        
        powerups
    }
}