use macroquad::prelude::{
    GREEN, WHITE,
    Rect,
    KeyCode,
    draw_rectangle, draw_rectangle_lines,
    is_key_down, is_key_pressed,
    get_frame_time,
};
use crate::{ 
    SCREEN_RECT, 
    Context,
    utils::rng_check, collision
};
use super::{
    PhysicsWorld,
    consts::*, 
    entities, 
    components::*, 
};

pub fn update(ctx: &mut Context, phys: &mut PhysicsWorld) {
    move_paddle(ctx);
    clamp_paddle(ctx);
    update_launch_ball_position(ctx);
    launch_balls(ctx);
    move_and_resolve_balls(ctx);
    handle_ball_collisions(ctx);
    despawn_bricks_spawn_powerups(ctx);
    lower_pickups(ctx);
    let powerup_counter = collect_powerups(ctx);
    activated_collected_powerups(ctx, phys, powerup_counter);
    despawn_offscreen_pickups(ctx);
}

pub fn draw(ctx: &mut Context) {
    draw_walls(ctx);
    draw_powerups(ctx);
    draw_sprites(ctx);
    draw_paddle(ctx);
    // _draw_colliders(ctx);
}

fn draw_walls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Wall>()
        .into_iter()
        .map(|(_, (&Collider(rect), &Position(pos)))| rect.offset(pos))
        .for_each(|r| draw_rectangle(r.x, r.y, r.w, r.h, WHITE, None));
}

fn draw_sprites(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Sprite, &Position)>()
        .into_iter()
        .for_each(|(_, (spr, &Position(pos)))| spr.draw(pos, None));
}

fn draw_paddle(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Paddle>()
        .into_iter()
        .map(|(_, (&Collider(rect), &Position(pos)))| rect.offset(pos))
        .for_each(|r| draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, WHITE, None));
}

fn draw_powerups(ctx: &mut Context) {
    let font = ctx.assets.get_font("small");
    
    ctx.world   
        .query_mut::<(&PowerupType, &Position, &Pickup)>()
        .into_iter()
        .for_each(|(_, (powerup, &Position(pos), &Pickup(rect)))| {
            let Rect { x, y, w, h } = rect.offset(pos);
            draw_rectangle_lines(x, y, w, h, 1.0, WHITE, None);
            POWERUP_TEXTBOX.draw(powerup.letter(), pos, Some(font));
        });
}

fn _draw_colliders(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .into_iter()
        .map(|(_, (Collider(rect), &Position(pos)))| rect.offset(pos))
        .for_each(|r| draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, GREEN, None));
}

fn move_paddle(ctx: &mut Context) {
    let move_left = is_key_down(KeyCode::Left);
    let move_right = is_key_down(KeyCode::Right);
    
    let signum = match (move_left, move_right) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => return,
    };
    let vx = PADDLE_MOVESPEED * signum * get_frame_time();
    
    ctx.world 
        .query_mut::<&mut Position>()
        .with::<&Paddle>()
        .into_iter()
        .for_each(|(_, Position(pos))| pos.x += vx);
}

fn clamp_paddle(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut Position, &Collider)>()
        .with::<&Paddle>()
        .into_iter()
        .map(|(_, (Position(pos), Collider(rect)))| (rect.offset(*pos), pos))
        .map(|(r, p)| (r.left() - PLAY_AREA.left(), r.right() - PLAY_AREA.right(), p))
        .for_each(|(dl, dr, pos)| match (dl < 0.0, dr > 0.0) {
            (true, false) => pos.x -= dl,
            (false, true) => pos.x -= dr,
            _ => ()
        });
}

fn update_launch_ball_position(ctx: &mut Context) {
    let paddle_pos = ctx.world 
        .query_mut::<&Position>()
        .with::<&Paddle>()
        .into_iter()
        .find_map(|(_, &Position(pos))| Some(pos))
        .unwrap();
        
    ctx.world
        .query_mut::<(&BallState, &mut Position)>()
        .into_iter()
        .filter_map(|(_, (state, Position(pos)))| match state {
            &BallState::Launch { .. } => Some(pos),
            _ => None,
        })
        .for_each(|pos| *pos = paddle_pos + LAUNCH_BALL_POSITION_OFFSET);
}

fn launch_balls(ctx: &mut Context) {
    if !is_key_pressed(KeyCode::Space) { return }
    
    ctx.world 
        .query_mut::<(&mut BallState, &BallType)>()
        .into_iter()
        .for_each(|(_, (state, ball_type))| state.to_move(ball_type));
}

fn move_and_resolve_balls(ctx: &mut Context) {    
    let dt = get_frame_time();
    let others = ctx.world
        .query_mut::<(&Collider, &Position)>()
        .without::<&BallState>()
        .into_iter()
        .map(|(id, (&Collider(r), &Position(p)))| (id, r.offset(p)))
        .collect::<Vec<_>>();
        
    ctx.world 
        .query_mut::<(&mut BallState, &Collider, &mut Position)>()
        .into_iter()
        .filter_map(|(_, (state, &Collider(r), Position(pos)))| match state {
            BallState::Move { velocity, collisions } => {
                let rect = r.offset(*pos);
                Some((velocity, collisions, rect, pos))
            },
            _ => None,
        })
        .for_each(|(vel, cols, ball, pos)| {  
            let dest = ball.point() + *vel * dt;
            let res = collision::resolve(ball, dest, (&others, |e| e.iter().map(|(_, r)| *r)));
            *pos += res.pos_delta();
            *vel *= res.vel_signum();
            res.collisions()
                .map(|&(id, _)| id)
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
                if let Ok((BallState::Move { velocity, .. }, &Position(ball_pos))) = query {                    
                    if ball_pos.y < pos.y {
                        let delta = (ball_pos - pos) * PADDLE_BOUNCE_ANGLE_INFLUENCE;
                        *velocity = velocity.length() * delta.normalize();                        
                    }
                }                
                return;
            }
        });
}

fn despawn_bricks_spawn_powerups(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Brick, &Position)>()
        .into_iter()
        .filter_map(|(id, (brick, Position(pos)))| match brick {
            &Brick::Breakable(hp) if hp <= 0 => Some((id, *pos)),
            _ => None,
        })
        .for_each(|(id, pos)| {
            if rng_check(25) {
                entities::spawn_powerup(&mut ctx.command_buffer, pos);                
            }
            ctx.command_buffer.despawn(id);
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

fn collect_powerups(ctx: &mut Context) -> PowerupCounter {
    let paddle = ctx.world 
        .query_mut::<(&Position, &Collider)>()
        .with::<&Paddle>()
        .into_iter()
        .map(|(_, (&Position(pos), &Collider(rect)))| rect.offset(pos))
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
) {
    match powerups.ball {
        0 => (),
        count => (0..count).for_each(|_| {
            ctx.world
                .query_mut::<(&mut BallState, &BallType)>()
                .into_iter()
                .for_each(|(_, (state, ball_type))| state.to_move(ball_type));
            entities::spawn_ball_main(ctx, phys);
        }),
    }
    
    match powerups.split {
        0 => (),
        count => {
            let main_ball_vels = ctx.world
                .query_mut::<(&BallType, &BallState, &Position)>()
                .into_iter()
                .filter_map(|(_, (ball, state, Position(pos)))| match (ball, state) {
                    (&BallType::Main, &BallState::Move { velocity, .. }) => Some((velocity, *pos)),
                    _ => None,
                })
                .collect::<Vec<_>>();
            
            // Adjust angle of direction each powerup to avoid multiple Split activations resulting
            // in overlapping mini balls with the same velocity (they'll never diverge).
            (0..count)
                .flat_map(|i| main_ball_vels.iter().map(move |&(v, p)| (i as f32, v, p)))
                .map(|(rot_deg, v, p)| (p, rot_deg + v.to_angle().to_degrees()))
                .for_each(|(pos, ang_deg)| entities::split_main_ball(ctx, phys, pos, ang_deg));
        }
    }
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
    split: usize,
}

impl FromIterator<PowerupType> for PowerupCounter {
    fn from_iter<I: IntoIterator<Item=PowerupType>>(iter: I) -> Self {
        let mut powerups = Self::default();
        
        iter.into_iter().for_each(|p| match p {
            PowerupType::Ball => powerups.ball += 1,
            PowerupType::Split => powerups.split += 1,
        });
        
        powerups
    }
}