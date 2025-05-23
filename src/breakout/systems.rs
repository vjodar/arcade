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
use hecs::Entity;
use crate::{ SCREEN_RECT, Context, collision };
use super::components::*;

pub const PLAY_AREA: Rect = Rect {
    x: 0.0, 
    y: 0.0,
    w: 150.0,
    h: SCREEN_RECT.h,
};
const PADDLE_MOVESPEED: f32 = 4.0 * 60.0;
const BALL_MOVESPEED: f32 = 4.0 * 60.0;
const LAUNCH_BALL_POSITION_OFFSET: Vec2 = Vec2::new(0.0, -7.0);

pub fn draw_walls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Wall>()
        .into_iter()
        .map(|(_, (&Collider(rect), &Position(pos)))| rect.offset(pos))
        .for_each(|r| draw_rectangle(r.x, r.y, r.w, r.h, WHITE, None));
}

pub fn draw_sprites(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Sprite, &Position)>()
        .into_iter()
        .for_each(|(_, (spr, &Position(pos)))| spr.draw(pos, None));
}

pub fn _draw_colliders(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .into_iter()
        .map(|(_, (Collider(rect), &Position(pos)))| rect.offset(pos))
        .for_each(|r| draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, GREEN, None));
}

pub fn move_paddle(ctx: &mut Context) {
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

pub fn clamp_paddle(ctx: &mut Context) {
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

pub fn update_launch_ball_position(ctx: &mut Context) {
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

pub fn launch_balls(ctx: &mut Context) {
    if !is_key_pressed(KeyCode::Space) { return }
    
    ctx.world 
        .query_mut::<&mut BallState>()
        .into_iter()
        .for_each(|(_, state)| match &state {
            &&mut BallState::Launch { angle_degrees } => {
                let velocity = Vec2::from_angle(angle_degrees.to_radians()) * BALL_MOVESPEED;
                *state = BallState::Move { velocity, collision_target: None };
            }
            _ => (),
        });
}

pub fn physics(ctx: &mut Context) {
    
    let dt = get_frame_time();
    let colliders = ctx.world
        .query_mut::<(&Collider, &Position)>()
        .without::<&BallState>()
        .into_iter()
        .map(|(id, (&Collider(r), &Position(p)))| (id, r.offset(p)))
        .collect::<Vec<_>>();
        
    ctx.world 
        .query_mut::<(&mut BallState, &Collider, &mut Position)>()
        .into_iter()
        .filter_map(|(_, (state, &Collider(r), Position(pos)))| match state {
            BallState::Move { velocity, collision_target } => {
                let rect = r.offset(*pos);
                Some((velocity, collision_target, rect, pos))
            },
            _ => None,
        })
        .for_each(|(vel, trgt, ball, pos)| {  
            let dest = ball.point() + *vel * dt;
            let others = colliders.iter().map(|(_, r)| *r);
            match collision::check(&ball, dest, others) {
                Some(res) => {
                    let (collided, _) = colliders[res.index];
                    *trgt = Some(collided);
                    *pos += res.position - dest;
                    match res.horizontal_entry {
                        true => vel.x *= -1.0,
                        false => vel.y *= -1.0,
                    }                    
                },
                None => *pos += dest - ball.point(),
            }
        });
}

pub fn despawn_bricks(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&Brick>()
        .into_iter()
        .filter_map(|(id, brick)| match brick {
            &Brick::Breakable(hp) if hp <= 0 => Some(id),
            _ => None,
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
    
    ctx.command_buffer.run_on(&mut ctx.world);
}