use macroquad::{color::{BLACK, WHITE}, input::{MouseButton, is_mouse_button_pressed}, math::Rect};
use crate::{bejeweled::grid::GridPosition, context::Context, utils::{Timer, TimerResult}};
use super::consts::*;

pub struct Hint {
    pub valid_move: Option<GridPosition>,
    reveal_timer: Timer,
    blink_timer: Timer,
    is_visible: bool,
}

impl Hint {
    pub fn new(valid_move: Option<GridPosition>) -> Self {
        Self {
            reveal_timer: HINT_REVEAL_TIMER,
            blink_timer: HINT_BLINK_TIMER,
            is_visible: true,
            valid_move,
        }
    }

    pub fn update(&mut self) {
        match is_mouse_button_pressed(MouseButton::Left) {
            true => {
                self.reveal_timer.restart();
                self.blink_timer.restart();
            },
            false => {
                let Self { reveal_timer, blink_timer, is_visible, .. } = self;
                
                match reveal_timer.update() {
                    TimerResult::Running => (),
                    TimerResult::Elapsed => {
                        reveal_timer.stop();
                        blink_timer.restart();
                        *is_visible = true;
                    },
                    TimerResult::Stopped => if blink_timer.elapsed() {
                        *is_visible = !*is_visible;
                    }
                }                
            }
        }
    }

    pub fn draw(&self, ctx: &mut Context) {
        if self.reveal_timer.is_running() { return }
        if self.is_visible == false { return }
        if let Some(g_pos) = self.valid_move {
            let rect = PIECE_RECT.offset(g_pos.into());
            let bg_rect = Rect::new(rect.x - 1.0, rect.y - 1.0, rect.w + 2.0, rect.h + 2.0);
            ctx.draw.rect_lines(bg_rect, 3.0, BLACK, DrawOrders::Sprite.order());
            ctx.draw.rect_lines(rect, 1.0, WHITE, DrawOrders::Sprite.order());
        }
    }
}