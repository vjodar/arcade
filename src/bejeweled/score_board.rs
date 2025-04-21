use macroquad::prelude::{ 
    WHITE,
    Vec2,
    Rect,
    draw_rectangle, 
    draw_rectangle_lines,
};
use super::consts::*;

pub struct ScoreBoard {
    pub current: f32,
    pub max: f32,
}

impl ScoreBoard {
    pub fn new(max: f32) -> Self {
        Self { current: 0.0, max }
    } 
    
    pub fn increase(&mut self, inc: f32) {
        self.current += inc;
        self.current = self.current.min(self.max);
    }
    
    pub fn filled(&self) -> bool {
        self.current == self.max
    }
    
    pub fn draw(&self) {
        let Rect { x, y, w, h } = PROGRESS_BAR;
        draw_rectangle_lines(x, y, w, h, 1.0, WHITE, None);
        let Vec2 { x, y } = PROGRESS_BAR.point() + Vec2::new(2.0, 2.0);
        let w = (w - 4.0) * (self.current / self.max);
        let h = h - 4.0;
        draw_rectangle(x, y, w, h, WHITE, None);
    }
}