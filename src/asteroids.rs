use macroquad::prelude::*;
use crate::{
    Context,
    common::{
        Position,
        Velocity,
    },
};

struct Ship;
struct Rotation(f32);

enum State {
    Play,
}

pub struct Asteroids {
    state: State,
}

impl Asteroids {
    pub fn new(ctx: &mut Context) -> Self {
        Self {
            state: State::Play,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        
        
        match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
    }
}