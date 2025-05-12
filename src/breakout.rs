mod entities;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode::{ Backspace },
};
use crate::{
    Context,
};

pub struct Breakout {}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_brick_grid(ctx, 0);        
        entities::spawn_ball(
            ctx,
            macroquad::prelude::Vec2::new(100.0, 100.0),
            components::Ball::Main,
        );
        entities::spawn_paddle(ctx);
        
		Self {}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        
        systems::move_paddle(ctx);
        systems::clamp_paddle(ctx);
        systems::draw_walls();
        systems::draw_sprites(ctx);
        systems::_draw_colliders(ctx);
        
		match is_key_pressed(Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
	}
}

mod components {
    use macroquad::prelude::{ Rect };
    pub use crate::{
        common::Position,
        draw::Sprite,
    };
    
    pub struct Brick;
    pub struct Paddle;
    pub struct Collider(pub Rect);
    
    pub enum Ball {
        Main,
        Mini,
        Balloon,
    }
}

mod systems {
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
}