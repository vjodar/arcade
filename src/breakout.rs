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
        entities::new_brick_grid(ctx, 0);
        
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
    pub struct Collider(pub Rect);
}

mod entities {
    use macroquad::prelude::{        
        Vec2,
        Rect,
    };
    use crate::Context;
    use super::components::{ Brick, Position, Collider };
    
    const GRID_W: usize = 11;
    const GRID_H: usize = 13;
    const GRID_SIZE: usize = GRID_W * GRID_H;

    const BRICK_W: f32 = 12.0;
    const BRICK_H: f32 = 6.0;
    const WALL_TO_BRICK_SPACE: f32 = 4.0;
    const BRICK_TO_BRICK_SPACE: f32 = 1.0;
    const BRICK_COLLIDER: Rect = Rect { 
        x: BRICK_W * -0.5,
        y: BRICK_H * -0.5,
        w: BRICK_W, 
        h: BRICK_H,
    };

    const BRICK_GRIDS: &[&'static str] = &[
        "
            0...111...0
            0...222...0
            0...333...0
            0...111...0
            0...222...0
            0...333...0
        ",
        "goodbye",
    ];
    
    pub fn new_brick_grid(ctx: &mut Context, level: usize) {
        fn to_pos(i: usize) -> Vec2 {
            let gx = (i % GRID_W) as f32;
            let gy = (i / GRID_W) as f32;
            let x = gx * (BRICK_W + BRICK_TO_BRICK_SPACE);
            let y = gy * (BRICK_H + BRICK_TO_BRICK_SPACE);
            WALL_TO_BRICK_SPACE + Vec2 { x, y } + Vec2::new(BRICK_W, BRICK_H) * 0.5
        }
        
        let bricks = BRICK_GRIDS[level]
            .chars()
            .filter_map(|c| match c {
                '.' => Some(None),
                '0' => Some(Some("breakout_brick_00")),
                '1' => Some(Some("breakout_brick_01")),
                '2' => Some(Some("breakout_brick_02")),
                '3' => Some(Some("breakout_brick_03")),
                _ => None,
            })
            .take(GRID_SIZE)
            .enumerate()
            .filter_map(|(i, spr_opt)| spr_opt.map(|spr| (to_pos(i), ctx.assets.get_sprite(spr))))
            .map(|(pos, spr)| {
                (
                    Brick,
                    Collider(BRICK_COLLIDER),
                    spr,
                    Position(pos),
                )
            });
            
        ctx.world.spawn_batch(bricks);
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