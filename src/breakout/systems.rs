use crate::{ SCREEN_RECT, Context };
use macroquad::prelude::{
    GREEN,
    WHITE,
    Vec2,
    Rect,
    KeyCode,
    draw_rectangle_lines,
    draw_line,
    is_key_down,
    is_key_pressed,
    get_frame_time,
};
use super::components::*;

const PLAY_AREA: Rect = Rect {
    x: 0.0, 
    y: 0.0,
    w: 150.0,
    h: SCREEN_RECT.h,
};
const WALLS: [(Vec2, Vec2); 4] = {
    let Rect { x, y, w, h } = PLAY_AREA;
    let (v1, v2, v3, v4) = (
        Vec2::new(x, y),
        Vec2::new(x + w, y),
        Vec2::new(x + w, y + h - 1.0),
        Vec2::new(x + 1.0, y + h),
    );
    [(v1, v2), (v2, v3), (v3, v4), (v4, v1)]
};
const PADDLE_MOVESPEED: f32 = 4.0 * 60.0;
const BALL_MOVESPEED: f32 = 4.0 * 60.0;

pub fn draw_walls() {
    WALLS
        .into_iter()
        .for_each(|(v1, v2)| draw_line(v1.x, v1.y, v2.x, v2.y, 1.0, WHITE, None));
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

const LAUNCH_BALL_POSITION_OFFSET: Vec2 = Vec2::new(0.0, -6.0);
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
                *state = BallState::Move { velocity };
            }
            _ => (),
        });
}

pub fn move_balls(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<(&BallState, &mut Position)>()
        .into_iter()
        .filter_map(|(_, (state, Position(pos)))| match state {
            &BallState::Move { velocity } => Some((pos, velocity)),
            _ => None,
        })
        .for_each(|(pos, vel)| *pos += vel * dt);
}

pub fn bounce_balls_off_walls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut BallState, &mut Position, &Collider)>()
        .into_iter()
        .filter_map(|(_, (state, Position(pos), Collider(rect)))| match state {
            BallState::Move { velocity } => {
                let b = rect.offset(*pos);
                let (dl, dr) = (b.left() - PLAY_AREA.left(), b.right() - PLAY_AREA.right());
                let (dt, db) = (b.top() - PLAY_AREA.top(), b.bottom() - PLAY_AREA.bottom());
                Some((velocity, pos, dl, dr, dt, db))
            },
            _ => None,
        })
        .for_each(|(vel, pos, dl, dr, dt, db)| {
            if dl < 0.0 {
                pos.x -= dl;
                vel.x *= -1.0;
            } else if dr > 0.0 {
                pos.x -= dr;
                vel.x *= -1.0;
            }
            
            if dt < 0.0 {
                pos.y -= dt;
                vel.y *= -1.0;
            } else if db > 0.0 {
                pos.y -= db;
                vel.y *= -1.0;
            }
        })
}