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
    use crate::Context;
    use macroquad::prelude::{
        draw_rectangle_lines,
        GREEN,
    };
    use super::components::*;
    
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
}