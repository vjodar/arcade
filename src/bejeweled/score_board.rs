use macroquad::{math::{Vec2, Rect}, color::WHITE};
use crate::{SCREEN_RECT, context::Context, draw::draw_buffer::Text, utils::{ Timer, TimerResult }};
use super::consts::*;

#[derive(Clone)]
struct DecayTimer {
    pub delay: Timer,
    pub interval: Timer,
}

#[derive(Clone)]
pub struct ScoreBoard {
    pub levels_completed: u32,
    pub score_text: Text,
    current: f32,   // Current score for current level
    max: f32,       // Maximum score for current level
    total: f32,     // Total accumulated score throughout entire game
    score_multiplier: f32,
    multiplier_decay_timer: DecayTimer,    
}

impl ScoreBoard {
    pub fn new(max: f32) -> Self {
        let current = f32::default();

        Self { 
            current, 
            max, 
            total: current,
            levels_completed: 0,
            score_multiplier: SCOREBOARD_SCORE_MULTIPLIER_MIN,
            multiplier_decay_timer: DecayTimer { 
                delay: Timer::new(SCOREBOARD_MULTIPLIER_DECAY_DELAY, true),
                interval: Timer::new(SCOREBOARD_MULTIPLIER_DECAY_INTERVAL, true),
            },
            score_text: Text::string(score_text(current)),
        }
    } 

    pub fn next_level(&self) -> Self {
        let Self { total, score_text, levels_completed, max, .. } = self.clone();
        let levels_completed = levels_completed + 1;
        let new_max = max * SCOREBOARD_NEXT_LEVEL_MAX_MULTIPLIER;

        Self {
            total, 
            score_text, 
            levels_completed,
            ..Self::new(new_max)
        }
    }
    
    pub fn increase_score(&mut self) -> &'static str {
        let score = SCOREBOARD_SCORE_BASE * self.score_multiplier;
        self.current = self.max.min(self.current + score);
        self.total += self.current;
        self.score_text.set(score_text(self.total));    
        self.increase_multiplier();        
        to_static_str(score)
    }
    
    fn increase_multiplier(&mut self) {
        let multiplier = self.score_multiplier + SCOREBOARD_MULTIPLIER_INCREMENT;
        self.score_multiplier = SCOREBOARD_MULTIPLIER_MAX.min(multiplier);
        self.multiplier_decay_timer.delay.restart();
    }
    
    pub fn decay_multiplier(&mut self) {
        if self.score_multiplier == SCOREBOARD_MULTIPLIER_MIN { return }
        
        let decay = &mut self.multiplier_decay_timer;
        
        match decay.delay.update() {
            TimerResult::Running => (),
            TimerResult::Elapsed => decay.delay.stop(),
            TimerResult::Stopped => if let TimerResult::Elapsed = decay.interval.update() {
                let multiplier = self.score_multiplier - SCOREBOARD_MULTIPLIER_INCREMENT;
                self.score_multiplier = SCOREBOARD_MULTIPLIER_MIN.max(multiplier);
            }
        }
    }
    
    pub fn is_score_reached(&self) -> bool {
        self.current == self.max
    }
    
    pub fn draw(&self, ctx: &mut Context) {
        self.draw_progress_bar(ctx);
        // self.draw_score_multiplier(ctx);
        self.draw_score_text(ctx);
    }
    
    fn draw_progress_bar(&self, ctx: &mut Context) {
        let Rect { x, y, w, h } = SCOREBOARD_PROGRESS_BAR;
        ctx.draw.rect_lines(Rect::new(x, y, w, h), 1.0, WHITE, None);
        let w = (w - 4.0) * (self.current / self.max);
        let h = h - 4.0;
        ctx.draw.rect(Rect::new(x + 2.0, y + 2.0, w, h), WHITE, None);
    }
    
    fn _draw_score_multiplier(&self, ctx: &mut Context) {
        let Rect { x, y, w, h } = Rect::new(2.0, 2.0, 30.0, 8.0);
        ctx.draw.rect_lines(Rect::new(x, y, w, h), 1.0, WHITE, None);
        let w = {
            let min = SCOREBOARD_MULTIPLIER_MIN;
            let ratio = (self.score_multiplier - min) / (SCOREBOARD_MULTIPLIER_MAX - min);
            (w - 4.0) * ratio
        };
        let h = h - 4.0;
        ctx.draw.rect(Rect::new(x + 2.0, y + 2.0, w, h), WHITE, None);
    }

    fn draw_score_text(&self, ctx: &mut Context) {
        ctx.draw.text(&SCOREBOARD_TEXT_BOX, &self.score_text, Vec2::new(SCREEN_RECT.center().x, 0.0));
    }
}

fn score_text(score: f32) -> String {
    format!("Score: {score}")
}

fn to_static_str(n: f32) -> &'static str {
    match n {
        250.0.. => "250",
        240.0.. => "240",
        230.0.. => "230",
        220.0.. => "220",
        210.0.. => "210",
        200.0.. => "200",
        190.0.. => "190",
        180.0.. => "180",
        170.0.. => "170",
        160.0.. => "160",
        150.0.. => "150",
        140.0.. => "140",
        130.0.. => "130",
        120.0.. => "120",
        110.0.. => "110",
        100.0.. => "100",
        90.0.. => "90",
        80.0.. => "80",
        70.0.. => "70",
        60.0.. => "60",
        50.0.. => "50",
        40.0.. => "40",
        30.0.. => "30",
        20.0.. => "20",
        10.0.. => "10",
        _ => "0",
    }
}