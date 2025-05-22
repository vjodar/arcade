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
use hecs::Entity;
use crate::{ SCREEN_RECT, Context, collision };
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

pub fn draw_walls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Wall>()
        .into_iter()
        .map(|(_, (&Collider(rect), &Position(pos))| rect.offset(pos))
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

pub fn physics(ctx: &mut Context) {
    calculate_ball_next_positions(ctx);
    let (paddles, walls, mut bricks) = get_collidables(ctx);
    resolve_ball_to_paddle_collisions(ctx, &paddles);
    resolve_ball_to_brick_collisions(ctx, &mut bricks);
    resolve_ball_to_wall_collisions(ctx, &bricks);
    move_balls(ctx);
}

pub fn get_collidables(ctx: &mut Context) -> (Vec<Rect>, Vec<(Entity, Rect, i32)>) {    
    let paddles = ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Paddle>()
        .into_iter()
        .map(|(_, (&Collider(rect), &Position(pos)))| rect.offset(pos))
        .collect::<Vec<_>>();
    
    let bricks = ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Brick>()
        .into_iter()
        .map(|(id, (&Collider(rect), &Position(pos)))| (id, rect.offset(pos), 0))
        .collect::<Vec<_>>();
        
    let walls = ctx.world 
        .query_mut::<(&Collider, &Position)>()
        .with::<&Wall>()
        .into_iter()
        .map(|(_, (&Collider(rest), &Position(pos)))| rect.offset(pos))
        .collect::<Vec<_>>();
        
    (paddles, bricks, walls)
}

pub fn calculate_ball_next_positions(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<(&BallState, &Position, &mut Physics)>()
        .into_iter()
        .filter_map(|(_, (state, &Position(pos), phys))| match state {
            &BallState::Move { velocity } => Some((pos + velocity * dt, phys)),
            _ => None,
        })
        .for_each(|(next_pos, phys)| *phys = Physics { next_pos, has_collided: false });
}

pub fn resolve_ball_to_paddle_collisions(ctx: &mut Context, paddles: &[Rect]) {
    ctx.world 
        .query_mut::<(&mut BallState, &Collider, &mut Physics)>()
        .into_iter()
        .filter_map(|(_, (state, &Collider(rect), phys))| match (state, phys.has_collided) {
            (BallState::Move { velocity }, false) => Some(
                (velocity, rect.offset(phys.next_pos), phys)
            ),
            _ => None,
        })
        .filter_map(|(vel, ball, phys)| {
            let dest = ball.point();
            let others = paddles.iter().map(|r| *r);
            collision::resolve(&ball, dest, others).map(|res| (dest, res, phys, vel))
        })
        .for_each(|(dest, res, phys, vel)| {
            phys.next_pos += res.position - dest;
            phys.has_collided = true;
            let [dir_x, dir_y] = res.direction.to_array();
            if dir_x != 0.0 { vel.x = vel.x.copysign(dir_x) }
            if dir_y != 0.0 { vel.y = vel.y.copysign(dir_y) }
        })
}

pub fn resolve_ball_to_wall_collisions(ctx: &mut Context, walls: &[Rect]) {
    
}

pub fn resolve_ball_to_brick_collisions(ctx: &mut Context, bricks: &mut [(Entity, Rect, i32)]) {
    ctx.world 
        .query_mut::<(&mut BallState, &Collider, &mut Physics)>()
        .into_iter()
        .filter_map(|(_, (state, &Collider(rect), phys))| match (state, phys.has_collided) {
            (BallState::Move { velocity }, false) => Some(
                (velocity, rect.offset(phys.next_pos), phys)
            ),
            _ => None,
        })
        .for_each(|(vel, ball, phys)| {
            let dest = ball.point();
            let others = bricks.iter().map(|(_, r, _)| *r);
            if let Some(res) = collision::resolve(&ball, dest, others) {
                phys.next_pos += res.position - dest;
                phys.has_collided = true;
                let [dir_x, dir_y] = res.direction.to_array();
                if dir_x != 0.0 { vel.x = vel.x.copysign(dir_x) }
                if dir_y != 0.0 { vel.y = vel.y.copysign(dir_y) }
                bricks.get_mut(res.index).map(|(.., dmg)| *dmg += 1);                
            }
        });
        
    bricks
        .into_iter()
        .filter_map(|(id, _, dmg)| match *dmg > 0 {
            true => Some((*id, *dmg)),
            false => None,
        })
        .for_each(|(id, dmg)| match ctx.world.query_one_mut::<&mut Brick>(id) {
            Ok(Brick::Breakable(hp)) => *hp -= dmg,
            _ => (),
        });
}

pub fn move_balls(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&BallState, &mut Position, &Physics)>()
        .into_iter()
        .filter_map(|(_, (state, Position(pos), phys))| match state {
            &BallState::Move { .. } => Some((pos, phys.next_pos)),
            _ => None,
        })
        .for_each(|(pos, next_pos)| *pos = next_pos);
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

// pub fn bounce_balls_off_walls(ctx: &mut Context) {
    // ctx.world 
        // .query_mut::<(&mut BallState, &mut Position, &Collider)>()
        // .into_iter()
        // .filter_map(|(_, (state, Position(pos), Collider(rect)))| match state {
            // BallState::Move { velocity } => {
                // let b = rect.offset(*pos);
                // let (dl, dr) = (b.left() - PLAY_AREA.left(), b.right() - PLAY_AREA.right());
                // let (dt, db) = (b.top() - PLAY_AREA.top(), b.bottom() - PLAY_AREA.bottom());
                // Some((velocity, pos, dl, dr, dt, db))
            // },
            // _ => None,
        // })
        // .for_each(|(vel, pos, dl, dr, dt, db)| {
            // if dl < 0.0 {
                // pos.x -= dl;
                // vel.x *= -1.0;
            // } else if dr > 0.0 {
                // pos.x -= dr;
                // vel.x *= -1.0;
            // }
            
            // if dt < 0.0 {
                // pos.y -= dt;
                // vel.y *= -1.0;
            // } else if db > 0.0 {
                // pos.y -= db;
                // vel.y *= -1.0;
            // }
        // })
// }