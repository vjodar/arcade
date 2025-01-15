mod hex_grid;

use macroquad::prelude::*;
use crate::{
    Context,
    match3_ecs::{
        hex_grid::*,
    },
};

pub struct Match3 {
    grid: HexGrid,
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {     
        let mut grid = HexGrid::new();
        for i in 0..50 {
            let grid_position = GridPosition::from_index(i);
            let bubble = entities::spawn_bubble(ctx, grid_position);
            grid.set(grid_position, bubble);
        }
    
        Self {
            grid,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        // self.grid._debug_draw();
        
        systems::draw_bubbles(ctx);
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod components {
    pub use macroquad::prelude::*;
    pub use crate::{
        common::{ Position },
        match3_ecs::{
            hex_grid::GridPosition,
        },
    };
    
    pub struct Bubble;
}

mod entities {
    use hecs::Entity;
    use crate::Context;
    use super::components::*;
    
    pub fn spawn_bubble(ctx: &mut Context, grid_position: GridPosition) -> Entity {
        let bubble = (
            Bubble,
            Position(grid_position.to_screen_position()),
            grid_position,
            BLUE,
        );
        
        ctx.world.spawn(bubble)
    }
}

mod systems {
    use crate::Context;
    use super::components::*;
    
    pub fn draw_bubbles(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Position, &Color)>().with::<&Bubble>();
        for (_, (Position(pos), color)) in query {
            macroquad::prelude::draw_circle(pos.x, pos.y, 8.0, *color, None);
        }
    }
}