use macroquad::prelude::*;
use crate::utils::*;

pub struct Scoreboard {
    score: u32,
    text: String,
    font_size: i32,
}

impl Scoreboard {
    pub fn new() -> Self {
        let score: u32 = 0;
        let text = String::from("Score: 0");
        let font_size = 35;
        
        Self { score, text, font_size }
    }
    
    pub fn increase(&mut self) {
        self.score += 1;
        self.text = String::from("Score: ");
        self.text.push_str(&self.score.to_string());
    }
    
    pub fn draw(&self, x: f32, y: f32) {
        text(&self.text, x, y, self.font_size);
    }
}