use macroquad::prelude::{ Vec2, Rect };
use crate::{ 
    SCREEN_RECT, 
    draw::{ FontSize, TextBox }, 
    particles::emitters::EmitterName, 
    utils::Timer,
    gui::consts::{GuiDrawLayers, GAMEOVER_UI_RECT},
};
use super::components::EmissionTimer;

pub const GRID_W: usize = 11;
pub const GRID_H: usize = 15;
pub const GRID_SIZE: usize = GRID_W * GRID_H;
pub const BRICK_W: f32 = 12.0;
pub const BRICK_H: f32 = 6.0;
pub const WALL_TO_BRICK_SPACE: Vec2 = Vec2 { x: 4.0, y: 14.0 };
pub const BRICK_TO_BRICK_SPACE: f32 = 1.0;
pub const PLAY_AREA: Rect = Rect {
    x: 0.0, 
    y: 0.0,
    w: 150.0,
    h: SCREEN_RECT.h,
};
pub const UI_AREA: Rect = {
    let x = PLAY_AREA.x + PLAY_AREA.w;
    let w = SCREEN_RECT.w - x;
    let h = SCREEN_RECT.h;
    Rect { x, y: 0.0, w, h }
};
pub const SCORE_UI_AREA: Rect = Rect {
    h: 20.0,
    ..UI_AREA
};
pub const POWERUP_UI_AREA: Rect = {
    let y = UI_AREA.y + SCORE_UI_AREA.h - 1.0;
    let h = UI_AREA.h - y - 20.0;
    Rect { y, h, ..UI_AREA }
};
pub const LIVES_UI_AREA: Rect = {
    let y = POWERUP_UI_AREA.y + POWERUP_UI_AREA.h - 1.0;
    let h = UI_AREA.h - y;
    Rect { y, h, ..UI_AREA }
};
pub const BRICK_COLLIDER: Rect = Rect { 
    x: BRICK_W * -0.5,
    y: BRICK_H * -0.5,
    w: BRICK_W, 
    h: BRICK_H,
};
pub const PADDLE_RECT: Rect = Rect { x: 67.0, y: 182.0, w: 24.0, h: 5.0 };
pub const WALLS: [Rect; 3] = {
    let Rect { x, y, w, h } = PLAY_AREA;
    [
        Rect { x, y, w: 1.0, h },
        Rect { x: x + w, y, w: 1.0, h },
        Rect { x, y, w, h: 1.0 },
    ]
};
pub const FLOOR: Rect = {
    let Rect { x, y, w, h } = PLAY_AREA;
    Rect { x, y: y + h, w, h: 1.0 }
};
pub const LIVES_DEFAULT_COUNT: i32 = 0;
pub const PADDLE_MOVESPEED: f32 = 3.0 * 60.0;
pub const BALL_MOVESPEED_MAIN: f32 = PADDLE_MOVESPEED * 0.80;
pub const BALL_MOVESPEED_MINI: f32 = PADDLE_MOVESPEED;
pub const BALL_MOVESPEED_BALLOON: f32 = PADDLE_MOVESPEED * 0.50;
pub const LAUNCH_BALL_POSITION_OFFSET: Vec2 = Vec2::new(0.0, -7.0);
pub const PICKUP_GRAVITY: f32 = 1.2 * 60.0;
pub const SPEED_MOD_INC: f32 = 1.5;
pub const SPEED_MOD_DURATION: f32 = 6.0;
pub const SPEED_MOD_DECAY_RATE: f32 = 1.0 / SPEED_MOD_DURATION;
pub const SPEED_MOD_FAST: f32 = 1.5;
pub const SPEED_MOD_SLOW: f32 = 0.5;
pub const POWERUP_TEXT_BOX: TextBox = TextBox::new().align(Vec2::ZERO).font_size(FontSize::Small);
pub const UI_BAR_OFFSET: Vec2 = Vec2::new(0.0, 8.0);
pub const UI_BAR_SIZE: Vec2 = Vec2::new(40.0, 8.0);
pub const POWERUP_UI_X_POS: f32 = POWERUP_UI_AREA.x + 2.0;
pub const POWERUP_UI_Y_POS_START: f32 = POWERUP_UI_AREA.y + 4.0;
pub const POWERUP_UI_Y_POS_INC_FACTOR: f32 = 20.0;
pub const BARRIER_COLLIDER: Rect = Rect { x: 1.0, y: 186.0, w: 148.0, h: 1.0 };
pub const MAIN_BALL_BARRIER_DAMAGE: f32 = 0.33;
pub const MINI_BALL_BARRIER_DAMAGE: f32 = MAIN_BALL_BARRIER_DAMAGE * 0.25;
pub const BALLOON_BALL_BARRIER_DAMAGE: f32 = 0.0;
pub const EXPAND_MAX_PADDLE_WIDTH: f32 = PADDLE_RECT.w + 16.0;
pub const EXPAND_GROW_RATE: f32 = 60.0;
pub const EXPAND_HOLD_DURATION: f32 = 12.0;
pub const EXPAND_HOLD_DECAY_RATE: f32 = 1.0 / EXPAND_HOLD_DURATION;
pub const ENEMY_WALL_RECT: Rect = {
    let Rect { x, w, .. } = PLAY_AREA;
    Rect { x, y: 144.0, w, h: 1.0 }
};
pub const ENEMY_ENTER_MOVESPEED: f32 = 1.2 * 60.0;
pub const ENEMY_FLOAT_MOVESPEED: f32 = 0.6 * 60.0;
pub const ENEMY_STATE_CHANGE_DURATION: f32 = 1.0;
pub const ENEMY_STATE_CHANGE_FLOAT_CHANCE: f32 = 66.0;
pub const ENEMY_SPAWN_TIMER_INTERVAL: f32 = 5.0;
pub const LIVES_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Small);
pub const SCORE_TEXT_BOX: TextBox = LIVES_TEXT_BOX;
pub const SCORE_INCREMENT: i32 = 10;
pub const EMISSION_TIMER_BALL_MAIN: EmissionTimer = EmissionTimer {
    timer: Timer::new(0.02, false),
    emitter_name: EmitterName::BreakoutBallMain,
};
pub const EMISSION_TIMER_BALL_MINI: EmissionTimer = EmissionTimer {
    timer: Timer::new(0.015, true),
    emitter_name: EmitterName::BreakoutBallMini,
};
pub const EMISSION_TIMER_BALL_BALLOON: EmissionTimer = EmissionTimer {
    timer: Timer::new(0.06, true),
    emitter_name: EmitterName::BreakoutBallBalloon,
};
pub const BRICK_SHRINK_RATE: Vec2 = Vec2::new(-1.0 * 60.0, -0.5 * 60.0);
pub const BLINK_DURATION: f32 = 0.15;
pub const BOMB_FUSE_DURATION: f32 = 8.0;
pub const BOMB_PAUSE_DURATION: f32 = 0.8;
pub const EXP_RECT_SMALL_SIZE: Vec2 = Vec2::new(BRICK_W * 3.0, BRICK_H * 3.0);
pub const EXP_RECT_BIG_SIZE: Vec2 = Vec2::new(BRICK_W * 5.0, BRICK_H * 5.0);
pub const EXPLOSION_RECT_SMALL: Rect = Rect {
    x: EXP_RECT_SMALL_SIZE.x * -0.5,
    y: EXP_RECT_SMALL_SIZE.y * -0.5,
    w: EXP_RECT_SMALL_SIZE.x,
    h: EXP_RECT_SMALL_SIZE.y,
};
pub const EXPLOSION_RECT_BIG: Rect = Rect {
    x: EXP_RECT_BIG_SIZE.x * -0.5,
    y: EXP_RECT_BIG_SIZE.y * -0.5,
    w: EXP_RECT_BIG_SIZE.x,
    h: EXP_RECT_BIG_SIZE.y,
};
pub const SPAWN_PADDLE_DURATION: f32 = 0.3;
pub const DEATH_PAUSE_DURATION: f32 = 1.3 - SPAWN_PADDLE_DURATION;
pub const LEVEL_TRANSITION_PAUSE_DURATION: f32 = 1.0;
pub const SPAWN_PADDLE_TIMER: Timer = Timer::new(SPAWN_PADDLE_DURATION, true);
pub const DEATH_PAUSE_TIMER: Timer = Timer::new(DEATH_PAUSE_DURATION, true);
pub const LEVEL_TRANSITION_PAUSE_TIMER: Timer = Timer::new(LEVEL_TRANSITION_PAUSE_DURATION, true);
pub const BOUNCE_DIRECTION_INFLUENCE: Vec2 = Vec2::new(1.7, 0.0);
pub const BOUNCE_DIRECTION_MIN_RAD: f32 = -2.8797932;
pub const BOUNCE_DIRECTION_MAX_RAD: f32 = -0.2617994;
pub const GAMEOVER_UI_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .draw_order(GuiDrawLayers::Text.order());
pub const GAMEOVER_UI_SCORE_TEXT_POS: Vec2 = GAMEOVER_UI_RECT.center();
pub const GAMEOVER_UI_LEVELS_TEXT_POS: Vec2 = Vec2 {
    x: GAMEOVER_UI_SCORE_TEXT_POS.x,
    y: GAMEOVER_UI_SCORE_TEXT_POS.x - 12.0,
};