use macroquad::prelude::{ 
    WHITE,
    Vec2,
    Rect,
    draw_rectangle, 
    draw_rectangle_lines,
};
use crate::{
    draw::TextBox, 
    utils::{ Timer, TimerResult },
};
use super::consts::*;

pub struct ScoreBoard {
    current: f32,
    max: f32,
    score_base: f32,
    score_multiplier: f32,
    score_multiplier_text: String,
    multiplier_decay_timer: Option<Timer>,
}

pub const SCOREBOARD_SCORE_BASE: f32 = 50.0;
pub const SCOREBOARD_SCORE_MULTIPLIER_MIN: f32 = 1.0;
pub const SCOREBOARD_SCORE_MULTIPLIER_INCREMENT: f32 = 0.1;
pub const SCOREBOARD_SCORE_MULTIPLIER_DECAY_BASE_DURATION: f32 = 2.0;
pub const SCOREBOARD_TEXT_BOX: TextBox = TextBox::new().align(Vec2::ZERO);

impl ScoreBoard {
    pub fn new(max: f32) -> Self {
        Self { 
            current: 0.0, 
            max, 
            score_base: SCOREBOARD_SCORE_BASE,
            score_multiplier: SCOREBOARD_SCORE_MULTIPLIER_MIN,
            score_multiplier_text: format_multiplier(SCOREBOARD_SCORE_MULTIPLIER_MIN),
            multiplier_decay_timer: None,
        }
    } 
    
    pub fn increase_score(&mut self) -> u32 {
        let score = self.score_base * self.score_multiplier;
        self.current = self.max.min(self.current + score);        
        self.increase_multiplier();        
        score as u32
    }
    
    fn increase_multiplier(&mut self) {
        let inc = SCOREBOARD_SCORE_MULTIPLIER_INCREMENT;
        self.score_multiplier += inc;
        self.score_multiplier_text = format_multiplier(self.score_multiplier);
        self.multiplier_decay_timer = match self.multiplier_decay_timer {
            Some(timer) => Some(Timer::new(timer.limit() - inc, true)),
            None => Some(Timer::new(SCOREBOARD_SCORE_MULTIPLIER_DECAY_BASE_DURATION, true)),
        };
    }
    
    pub fn decay_multiplier(&mut self) {
        let Some(timer) = self.multiplier_decay_timer.as_mut() else { return };
        let inc = SCOREBOARD_SCORE_MULTIPLIER_INCREMENT;
        let min = SCOREBOARD_SCORE_MULTIPLIER_MIN;
        
        if let TimerResult::Elapsed = timer.update() {
            self.score_multiplier = min.max(self.score_multiplier - inc);
            self.score_multiplier_text = format_multiplier(self.score_multiplier);            
            self.multiplier_decay_timer = match self.score_multiplier == min {
                true => None,
                false => Some(Timer::new(timer.limit() + inc, true)),
            };
        }
    }
    
    pub fn score_reached(&self) -> bool {
        self.current == self.max
    }
    
    pub fn draw(&self) {        
        self.draw_score_multiplier();
        self.draw_progress_bar();
    }
    
    fn draw_score_multiplier(&self) {
        SCOREBOARD_TEXT_BOX.draw(&self.score_multiplier_text, Vec2::ONE, None);
    }
    
    fn draw_progress_bar(&self) {
        let Rect { x, y, w, h } = PROGRESS_BAR;
        draw_rectangle_lines(x, y, w, h, 1.0, WHITE, None);
        let Vec2 { x, y } = PROGRESS_BAR.point() + Vec2::new(2.0, 2.0);
        let w = (w - 4.0) * (self.current / self.max);
        let h = h - 4.0;
        draw_rectangle(x, y, w, h, WHITE, None);
    }
}

fn format_multiplier(n: f32) -> String {
    format!("x{:.1}", n)
}