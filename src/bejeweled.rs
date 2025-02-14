use macroquad::prelude::{
    is_key_pressed,
    KeyCode,
};

pub struct Bejeweled {
    
}

impl Bejeweled {
    pub fn new() -> Self {
        Self {
            
        }
    }
    
    pub fn update(&mut self) -> Option<&'static str> {
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}