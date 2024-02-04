use macroquad::prelude::*;

pub struct Scoreboard {
    score: u32,
    text: String,
    font_size: f32,
}

impl Scoreboard {
    pub fn new() -> Self {
        let score: u32 = 0;
        let text = String::from("Score: 0");
        let font_size = 30.0;
        
        Self { score, text, font_size }
    }
    
    pub fn increase(&mut self) {
        self.score += 1;
        self.text = String::from("Score: ");
        self.text.push_str(&self.score.to_string());
    }
    
    pub fn draw(&self, x: f32, y: f32) {
        draw_text(&self.text, x, y, self.font_size, WHITE);
    }
}