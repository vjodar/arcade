use macroquad::prelude::{
    GREEN,
    WHITE,
    Vec2,
    Rect,
    KeyCode,
    draw_rectangle,
    draw_rectangle_lines,
    is_key_down,
    is_key_pressed,
    get_frame_time,
};
use crate::{ SCREEN_RECT, Context, collision, draw::TextBox };
use super::{ entities, components::* };

pub const PLAY_AREA: Rect = Rect {
    x: 0.0, 
    y: 0.0,
    w: 150.0,
    h: SCREEN_RECT.h,
};
const PADDLE_MOVESPEED: f32 = 3.0 * 60.0;
const BALL_MOVESPEED: f32 = PADDLE_MOVESPEED;
const LAUNCH_BALL_POSITION_OFFSET: Vec2 = Vec2::new(0.0, -7.0);
const PADDLE_BOUNCE_ANGLE_INFLUENCE: Vec2 = Vec2::new(0.5, 1.0);
const POWERUP_TEXTBOX: TextBox = TextBox::new().font_size(4);
const PICKUP_GRAVITY: f32 = 1.2 * 60.0;

pub fn update(ctx: &mut Context) {
    move_paddle(ctx);
    clamp_paddle(ctx);
    update_launch_ball_position(ctx);
    launch_balls(ctx);
    move_and_resolve_balls(ctx);
    handle_ball_collisions(ctx);
    despawn_bricks_spawn_powerups(ctx);
    lower_pickups(ctx);
    let powerups = collect_powerups(ctx);
    activated_collected_powerups(ctx, &powerups);
    despawn_offscreen_pickups(ctx);
}

pub fn draw(ctx: &mut Context) {
    draw_walls(ctx);
    draw_powerups(ctx);
    draw_sprites(ctx);
    _draw_colliders(ctx);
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

fn draw_powerups(ctx: &mut Context) {
    let font = ctx.assets.get_font("small");
    
    ctx.world   
        .query_mut::<(&PowerupType, &Position, &Pickup)>()
        .into_iter()
        .for_each(|(_, (pup, &Position(pos), &Pickup(rect)))| {
            let Rect { x, y, w, h } = rect.offset(pos);
            draw_rectangle_lines(x, y, w, h, 1.0, WHITE, None);
            POWERUP_TEXTBOX.draw(pup.letter(), pos, Some(font));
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
        .query_mut::<&mut BallState>()
        .into_iter()
        .for_each(|(_, state)| match &state {
            &&mut BallState::Launch { angle_degrees } => {
                let velocity = Vec2::from_angle(angle_degrees.to_radians()) * BALL_MOVESPEED;
                *state = BallState::Move { velocity, collisions: Default::default() };
            }
            _ => (),
        });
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
            entities::spawn_powerup(&mut ctx.command_buffer, pos);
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


fn collect_powerups(ctx: &mut Context) -> Vec<PowerupType> {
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
        .collect::<Vec<_>>();
    
    ctx.command_buffer.run_on(&mut ctx.world);
    
    collected_powerups
}

fn activated_collected_powerups(ctx: &mut Context, powerups: &[PowerupType]) {
    if powerups.is_empty() { return }
    
    let balls = ctx.world 
        .query_mut::<&BallState>()
        .into_iter()
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    
    powerups
        .iter()
        .for_each(|_| {});
}

fn despawn_offscreen_pickups(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Pickup, &Position)>()
        .into_iter()
        .filter_map(|(id, (&Pickup(rect), &Position(pos)))| match rect.offset(pos).overlaps(&SCREEN_RECT) {
            true => None,
            false => Some(id),
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}