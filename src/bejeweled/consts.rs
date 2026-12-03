use macroquad::prelude::{ Vec2, vec2, Rect, BLACK, WHITE };
use crate::{
    SCREEN_RECT,
    utils::{ Timer, TimerBuilder, vec2_add },
    draw::{ TextBox, FontSize, DrawOrder },
    gui::consts::{GuiDrawLayers, GAMEOVER_UI_RECT},
    particles::emitters::EmitterName,
};

pub const GRID_W: i32 = 8;
pub const GRID_H: i32 = 8;
pub const GRID_SIZE: usize = (GRID_W * GRID_H) as usize;
pub const ADJACENT_GRID_POSITIONS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
pub const PLAY_AREA: Rect = SCREEN_RECT;

pub const CELL_SIZE: Vec2 = Vec2::splat(22.0);
pub const CELL_OFFSET: Vec2 = {
    let bounds_w = GRID_W as f32 * CELL_SIZE.x;
    let bounds_h = GRID_H as f32 * CELL_SIZE.y;
    let Rect { w, h, .. } = PLAY_AREA;
    let (diff_w, diff_h) = (w - bounds_w, h - bounds_h);
    vec2((diff_w + CELL_SIZE.x) * 0.5, (diff_h + CELL_SIZE.y) * 0.5)
};

pub const PIECE_RECT: Rect = Rect {
    x: CELL_SIZE.x * -0.5,
    y: CELL_SIZE.y * -0.5,
    w: CELL_SIZE.x,
    h: CELL_SIZE.y,
};
pub const PIECE_SWAP_SPEED: f32 = 2.0 * 60.0;
pub const PIECE_RESIZE_RATE: f32 = 0.12 * 60.0;
pub const PIECE_MAX_SCALE: Vec2 = Vec2::splat(1.5);
pub const PIECE_COMBINE_TIME: f32 = 0.25;
pub const PIECE_BASE_FALL_SPEED: f32 = 1.0 * 60.0;
pub const PIECE_FALL_ACCELERATION: f32 = 10.0 * 60.0;
pub const PIECE_SPAWN_DELAY_DURATION: f32 = 0.2;

pub const RAY_SIGNUMS: [[f32; 2]; 4] = [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]];  
pub const RAY_MOVESPEED: f32 = 8.0 * 60.0;
pub const RAY_THIN_RATE: f32 = RAY_MOVESPEED * 0.1;
pub const RAY_THICKNESS: Vec2 = {
    let size_fraction = 0.5;
    vec2(CELL_SIZE.x * size_fraction, CELL_SIZE.y * size_fraction)
};
pub const RAY_SHOOT_DURATION: Vec2 = {
    let dist_fraction = 1.2;
    let dist_x = CELL_SIZE.x * GRID_W as f32 * dist_fraction;
    let dist_y = CELL_SIZE.y * GRID_H as f32 * dist_fraction;
    vec2(dist_x / RAY_MOVESPEED, dist_y / RAY_MOVESPEED)
};
pub const ACTIVATOR_MOVESPEED: f32 = 4.0 * 60.0;
pub const ADAPT_MISSILE_SPEED: f32 = 10.0 * 60.0;
pub const ADAPT_MISSILE_EMITTER_TIMER: Timer = TimerBuilder::new(0.01).elapse().build();
pub const ADAPT_MISSILE_EMITTER_NAME: EmitterName = EmitterName::BejeweledAdaptMissile;

pub const BOMB_EXPLOSION_RECT: Rect = {
    let [w, h] = vec2(CELL_SIZE.x * 2.6, CELL_SIZE.y * 2.6).to_array();
    Rect { x: w * -0.5, y: h * -0.5, w, h }
};
pub const BOMB_EXPLOSION_EMITTER_NAME: EmitterName = EmitterName::BejeweledBombExplosion;

// Offsets used to determine if a given GridPosition is part of a Match3
pub const MATCH3_CONFIGURATIONS: [[(i32, i32); 2]; 6] = [
    [(-1, 0), (-2, 0)], // two pieces to the left
    [(1, 0), (2, 0)], 	// two pieces to the right
    [(0, -1), (0, -2)], // two pieces above 
    [(0, 1), (0, 2)], 	// two pieces below
    [(-1, 0), (1, 0)], 	// middle of two pieces horizontally
    [(0, -1), (0, 1)], 	// middle of two pieces vertically
];

// These offsets are used to determine if a piece can be swapped into a match3
// . . . o . . .
// . . o o o . .
// . o o 3 o o .
// o o 1 p 2 o o
// . o o 4 o o .
// . . o o o . .
// . . . o . . .
pub const VALID_SWAP_CONFIGURATIONS: [[(i32, i32); 2]; 16] = [
    [(-3, 0), (-2, 0)], [(-1, -1), (-1, 1)], [(-1, -1), (-1, -2)], [(-1, 1), (-1, 2)],
    [(3, 0), (2, 0)], [(1, -1), (1, 1)], [(1, -1), (1, -2)], [(1, 1), (1, 2)],
    [(0, -3), (0, -2)], [(-1, -1), (1, -1)], [(-1, -1), (-2, -1)], [(1, -1), (2, -1)],
    [(0, 3), (0, 2)], [(-1, 1), (1, 1)], [(-1, 1), (-2, 1)], [(1, 1), (2, 1)],
];

pub const TEXT_BOX: TextBox = TextBox::new().draw_order(DrawOrders::Text.order());
pub const START_MAX_SCORE: f32 = 5_000.0;
pub const SCOREBOARD_SCORE_BASE: f32 = 50.0;
pub const SCOREBOARD_SCORE_MULTIPLIER_MIN: f32 = 1.0;
pub const SCOREBOARD_MULTIPLIER_INCREMENT: f32 = 0.1;
pub const SCOREBOARD_MULTIPLIER_DECAY_INTERVAL: f32 = 0.2;
pub const SCOREBOARD_MULTIPLIER_DECAY_DELAY: f32 = 1.5;
pub const SCOREBOARD_MULTIPLIER_MIN: f32 = 1.0;
pub const SCOREBOARD_MULTIPLIER_MAX: f32 = 5.0;
pub const SCOREBOARD_NEXT_LEVEL_MAX_MULTIPLIER: f32 = 1.1;
pub const SCOREBOARD_PROGRESS_BAR: Rect = {
    let h = 10.0;
    Rect { x: 1.0, y: PLAY_AREA.h - h - 1.0, w: PLAY_AREA.w - 2.0, h }
};
pub const SCOREBOARD_TEXT_BOX: TextBox = TEXT_BOX
    .font_size(FontSize::Big)
    .padding(Vec2::splat(1.0))
    .background(Some(BLACK))
    .align(vec2(0.5, 0.0));

pub const SCORE_TEXT_MOVE_TARGET_OFFSET: Vec2 = vec2(0.0, -PIECE_RECT.h * 0.8);
pub const SCORE_TEXT_MOVESPEED: f32 = 1.0 * 60.0;
pub const SCORE_TEXT_HANG_TIME: f32 = 0.5;
pub const SCORE_TEXT_BOX: TextBox = TEXT_BOX
    .font_size(FontSize::Small)
    .padding(Vec2::splat(2.0))
    .background(Some(BLACK))
    .border(Some(WHITE));

pub const TEXT_BAR_TEXT: TextBox = TEXT_BOX.font_size(FontSize::Big);
pub const TEXT_BAR_GROW_RATE_SPAWN: f32 = 60.0;
pub const TEXT_BAR_GROW_RATE_COVER: f32 = TEXT_BAR_GROW_RATE_SPAWN * 6.0;
pub const TEXT_BAR_MAX_HEIGHT: f32 = 20.0;
pub const TEXT_BAR_TEXT_MOVESPEED: f32 = 60.0 * 5.0;
pub const TEXT_BAR_TEXT_PAUSE_DURATION: f32 = 0.5;

pub const PARTICLE_EMIITER_TIMER_BOMB: Timer = TimerBuilder::new(0.2).elapse().build();
pub const PARTICLE_EMIITER_TIMER_STAR: Timer = TimerBuilder::new(0.08).elapse().build();
pub const PARTICLE_EMIITER_TIMER_ADAPT: Timer = TimerBuilder::new(0.35).elapse().build();
pub const PARTICLE_EMITTER_NAME_BOMB: EmitterName= EmitterName::BejeweledEffectBomb;
pub const PARTICLE_EMITTER_NAME_ADAPT: EmitterName = EmitterName::BejeweledEffectAdapt;
pub const PARTICLE_EMITTER_NAME_STAR: EmitterName = EmitterName::BejeweledEffectStar;

pub const DROP_PIECE_BASE_SPEED: f32 = 6.0 * 60.0;
pub const DROP_PIECE_ACCELERATION: f32 = 4.0 * 60.0;

pub const HINT_REVEAL_TIMER: Timer = TimerBuilder::new(10.0).build();
pub const HINT_BLINK_TIMER: Timer = TimerBuilder::new(0.5).build();

pub const GAMEOVER_UI_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .draw_order(GuiDrawLayers::Text.order());
pub const GAMEOVER_UI_SCORE_TEXT_POS: Vec2 = GAMEOVER_UI_RECT.center();
pub const GAMEOVER_UI_LEVELS_TEXT_POS: Vec2 = vec2_add(GAMEOVER_UI_SCORE_TEXT_POS, vec2(0.0, -12.0));

pub enum DrawOrders {
    ParticleBackground,
    Sprite,
    ParticleForeground,
    Text,
}

impl DrawOrders {
    pub const fn order(self) -> Option<DrawOrder> {
        Some(DrawOrder(self as u32, 0))
    }
}