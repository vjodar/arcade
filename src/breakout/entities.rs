use macroquad::prelude::{        
    Vec2,
    Rect,
};
use hecs::CommandBuffer;
use crate::Context;
use super::components::*;

const GRID_W: usize = 11;
const GRID_H: usize = 14;
const GRID_SIZE: usize = GRID_W * GRID_H;
const BRICK_W: f32 = 12.0;
const BRICK_H: f32 = 6.0;
const WALL_TO_BRICK_SPACE: Vec2 = Vec2 { x: 4.0, y: 12.0 };
const BRICK_TO_BRICK_SPACE: f32 = 1.0;
const BRICK_COLLIDER: Rect = Rect { 
    x: BRICK_W * -0.5,
    y: BRICK_H * -0.5,
    w: BRICK_W, 
    h: BRICK_H,
};
const PADDLE_RECT: Rect = Rect { x: 67.0, y: 182.0, w: 20.0, h: 5.0 };
const WALLS: [Rect; 4] = {
    let Rect { x, y, w, h } = super::systems::PLAY_AREA;
    [
        Rect { x, y, w: 1.0, h },
        Rect { x: x + w, y, w: 1.0, h },
        Rect { x, y, w, h: 1.0 },
        Rect { x, y: y + h, w, h: 1.0 },
    ]
};
const POWERUP_HITBOX: Rect = {
    let (w, h) = (10.0, 10.0);
    Rect { x: w * -0.5, y: h * -0.5, w, h }
};

const BRICK_GRIDS: &[&'static str] = &[
    "
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
        0.0.0.0.0.0
    ",
    "
        .111111111.
        .111111111.
        .11.....11.
        .1.......1.
        .1...1...1.
        .11.111.11.
    ",
    "
        .2222.2220.
        .2.......0.
        .2.......1.
        .2.......1.
        .2.......0.
        .2.......0.
        .2.......1.
        .2.......1.
        .2....1110.
        .2....1110.
        .2....1111.
        .2....1111.
        .2....1110.
        .222222220.
    ",
];

pub fn spawn_brick_grid(ctx: &mut Context, _level: usize) {
    fn to_pos(i: usize) -> Vec2 {
        let gx = (i % GRID_W) as f32;
        let gy = (i / GRID_W) as f32;
        let x = gx * (BRICK_W + BRICK_TO_BRICK_SPACE);
        let y = gy * (BRICK_H + BRICK_TO_BRICK_SPACE);
        WALL_TO_BRICK_SPACE + Vec2 { x, y } + Vec2::new(BRICK_W, BRICK_H) * 0.5
    }
    
    enum CharBrickMapping {
        EmptySpace,
        ValidBrick((&'static str, Brick)),
        InvalidChar,
    }
    
    impl CharBrickMapping {
        fn from(c: char) -> Self {
            match c {
                '.' => Self::EmptySpace,
                '0' => Self::ValidBrick(("breakout_brick_00", Brick::Unbreakable)),
                '1' => Self::ValidBrick(("breakout_brick_01", Brick::Breakable(1))),
                '2' => Self::ValidBrick(("breakout_brick_02", Brick::Breakable(2))),
                '3' => Self::ValidBrick(("breakout_brick_03", Brick::Breakable(3))),
                _ => Self::InvalidChar
            }
        }
    }
    
    let bricks = BRICK_GRIDS[BRICK_GRIDS.len() - 1]
        .chars()
        .filter_map(|c| match CharBrickMapping::from(c) {
            CharBrickMapping::EmptySpace => Some(None),
            CharBrickMapping::ValidBrick(b) => Some(Some(b)),
            CharBrickMapping::InvalidChar => None,
        })
        .take(GRID_SIZE)
        .enumerate()
        .filter_map(|(i, b_opt)| b_opt.map(|(s, b)| (to_pos(i), ctx.assets.get_sprite(s), b)))
        .map(|(pos, spr, brick)| {
            (
                brick,
                Collider(BRICK_COLLIDER),
                spr,
                Position(pos),
            )
        });
        
    ctx.world.spawn_batch(bricks);
}

pub fn spawn_ball(ctx: &mut Context, ball_type: BallType) {
    let spr_name = match &ball_type {
        &BallType::Main => "breakout_ball_main",
        &BallType::Mini => "breakout_ball_mini",
        &BallType::Balloon => "breakout_ball_balloon",
    };
    let spr = ctx.assets.get_sprite(spr_name);    
    let rect = {
        let [w, h] = spr.size().to_array();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    
    let ball = (
        ball_type,
        BallState::Launch { angle_degrees: -45.0 },
        spr,
        Position(Vec2::ZERO),
        Collider(rect),
    );
    
    ctx.world.spawn(ball);
}

pub fn spawn_paddle(ctx: &mut Context) { 
    let pos = PADDLE_RECT.center();
    let rect = {
        let [w, h] = PADDLE_RECT.size().to_array();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    
    let paddle = (
        Paddle,
        Position(pos),
        Collider(rect),
    );
    
    ctx.world.spawn(paddle);
}

pub fn spawn_walls(ctx: &mut Context) {    
    let walls = WALLS.iter().map(|&r| {
        let pos = r.center();
        let rect = Rect::new(-r.w * 0.5, -r.h * 0.5, r.w, r.h);
        
        (
            Wall,
            Position(pos),
            Collider(rect),
        )
    });
    
    ctx.world.spawn_batch(walls);
}

pub fn spawn_powerup(cmd: &mut CommandBuffer, pos: Vec2) {    
    let powerup = (
        PowerupType::Ball,
        Position(pos),
        Pickup(POWERUP_HITBOX),
    );
    
    cmd.spawn(powerup);
}