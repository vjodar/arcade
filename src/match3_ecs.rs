use macroquad::prelude::*;
use crate::{
    Context,
};

pub struct Match3 {
    
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {
        Self {
            
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod components {
    pub use macroquad::color::colors;
    pub use crate::{
        common::{ Position, },
    };
    
    pub struct Grid(pub i32, pub i32);
}

mod entities {
    use macroquad::prelude::{
        vec2,
    };
    use crate::Context;
    use super::components::*;
    
    pub fn spawn_piece(ctx: &mut Context) {
        let piece = (
            Position(vec2(100.0, 100.0)),
            colors::WHITE,
            Grid(0, 0),
        );
        
        ctx.world.spawn(piece);
    }
}

mod systems {
    
}