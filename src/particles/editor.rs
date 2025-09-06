use macroquad::prelude::{ is_key_pressed, KeyCode };
use crate::{ Context, get_virtual_mouse };
use super::{
    Emitter,
    // components::*,
    systems,
    emitters::EMITTERS,
};

pub struct ParticleEditor {
    current: usize, // Index of currently selected editor
    emitters: Vec<Emitter>,
}

impl ParticleEditor {
    pub fn new() -> Self {
        let emitters = match EMITTERS.len() {
            0 => Vec::from([Emitter::DEFAULT]),
            _ => Vec::from(EMITTERS),
        };
        
        Self {
            current: 0,
            emitters,
        }
    }
    
    pub fn update(&self, ctx: &mut Context) -> Option<&'static str> {
        let mouse = get_virtual_mouse();
        let mapping = [
            KeyCode::Key1,
            KeyCode::Key2,
            KeyCode::Key3,
            KeyCode::Key4,
            KeyCode::Key5,
        ];
        
        self.emitters
            .iter()
            .zip(mapping.iter())
            .find(|(_, k)| is_key_pressed(**k))
            .map(|(e, _)| e.emit(mouse, &mut ctx.command_buffer));

        ctx.command_buffer.run_on(&mut ctx.world);
        
        systems::update_particles(ctx);            
        systems::draw_particles(ctx);
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}