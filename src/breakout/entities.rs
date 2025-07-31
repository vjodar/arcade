use macroquad::prelude::{        
    Vec2,
    Rect,
};
use hecs::{ Entity, CommandBuffer };
use crate::{ 
    Context,
    assets::Assets,
    physics::{ CollisionFilter, CollisionResponse }, 
};
use super::{ consts::*, components::*, PhysicsWorld };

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

#[derive(Debug)]
pub enum CollisionType {
    Ball,
    Wall,
    Brick,
    Paddle,
    Barrier,
}

impl CollisionFilter for CollisionType {
    fn respond(&self, other: &Self) -> CollisionResponse {
        match (self, other) {
            (Self::Ball, Self::Brick | Self::Wall | Self::Paddle | Self::Barrier) => {
                CollisionResponse::Bounce
            },
            (Self::Ball, Self::Ball) => CollisionResponse::Ignore,            
            (Self::Paddle, Self::Wall | Self::Ball) => CollisionResponse::Touch,
            (Self::Paddle, Self::Brick | Self::Barrier) => CollisionResponse::Ignore,
            _ => panic!("Undefined Collision: {self:?}, {other:?}"),
        }
    }
}

pub fn spawn_brick_grid(ctx: &mut Context, phys: &mut PhysicsWorld, _level: usize) {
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
    
    BRICK_GRIDS[BRICK_GRIDS.len() - 1]
        .chars()
        .filter_map(|c| match CharBrickMapping::from(c) {
            CharBrickMapping::EmptySpace => Some(None),
            CharBrickMapping::ValidBrick(b) => Some(Some(b)),
            CharBrickMapping::InvalidChar => None,
        })
        .take(GRID_SIZE)
        .enumerate()
        .filter_map(|(i, b_opt)| b_opt.map(|(s, b)| (to_pos(i), ctx.assets.get_sprite(s), b)))
        .for_each(|(pos, spr, brick)| {
            let brick = (
                brick,
                spr,
                Position(pos),
            );
            let id = ctx.world.spawn(brick);
            phys.spawn_item(id, BRICK_COLLIDER.offset(pos), CollisionType::Brick);
        });
        
}

pub fn spawn_main_ball(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let ball_type = BallType::Main;
    let spr = ball_type.to_spr(&ctx.assets);    
    let rect = {
        let [w, h] = spr.size().to_array();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    
    let ball = (
        ball_type,
        BallState::Launch { angle_degrees: -50.0 },
        spr,
        Position(Vec2::ZERO),
    );
    
    let id = ctx.world.spawn(ball);
    phys.spawn_item(id, rect, CollisionType::Ball);
}

pub fn split_main_ball(
    ctx: &mut Context, 
    phys: &mut PhysicsWorld, 
    position: Vec2, 
    start_angle_deg: f32,
) {
    let ball_type = BallType::Mini;
    let spr = ball_type.to_spr(&ctx.assets);
    let rect = {
        let [w, h] = spr.size().to_array();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    
    (0..4).for_each(|i| {
        let angle_deg = start_angle_deg + 45.0 + 90.0 * i as f32;
        let ball_state = BallState::new_move(angle_deg, &ball_type);
        
        let ball = (
            ball_type,
            ball_state,
            spr.clone_sprite(),
            Position(position),
        );
        
        let id = ctx.world.spawn(ball);
        phys.spawn_item(id, rect.offset(position), CollisionType::Ball);
    });
}

pub fn spawn_paddle(ctx: &mut Context, phys: &mut PhysicsWorld) { 
    let pos = PADDLE_RECT.center();
    let rect = {
        let [w, h] = PADDLE_RECT.size().to_array();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    
    let paddle = (
        Paddle,
        Position(pos),
    );
    
    let id = ctx.world.spawn(paddle);
    phys.spawn_item(id, rect.offset(pos), CollisionType::Paddle);
}

pub fn spawn_walls(ctx: &mut Context, phys: &mut PhysicsWorld) {    
    WALLS.iter().for_each(|&r| {        
        let wall = (
            Wall,
            Position(r.center()),
        );
        
        let id = ctx.world.spawn(wall);
        phys.spawn_item(id, r, CollisionType::Wall);
    });
}

pub fn spawn_powerup_pickup(
    cmd: &mut CommandBuffer, 
    assets: &Assets, 
    powerup_type: PowerupType,
    pos: Vec2,
) {
    let sprite = powerup_type.to_spr(assets);
    let pickup_rect = {
        let Vec2 { x: w, y: h } = sprite.size();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    
    let powerup = (
        sprite,
        powerup_type,
        Position(pos),
        Pickup(pickup_rect),
    );
    
    cmd.spawn(powerup);
}

pub fn spawn_speed_mod(
    ctx: &mut Context, 
    speed_up_flag: bool,
    pwrup_stck: &mut Vec<Entity>,
) {
    let (powerup_type, spd_mod_trgt) = match speed_up_flag {
        true => (PowerupType::Speed, SPEED_MOD_FAST),
        false => (PowerupType::Slow, SPEED_MOD_SLOW),
    };
    
    let powerup_ui = (
        UiText,
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
        UiBar::new(),
        SpeedMod {
            target: spd_mod_trgt,
            state: SpeedModState::Enter,
        },
        powerup_type,
    );
    
    let id = ctx.world.spawn(powerup_ui);
    pwrup_stck.push(id);
}

pub fn spawn_barrier(
    ctx: &mut Context,
    phys: &mut PhysicsWorld,
    pwrup_stck: &mut Vec<Entity>,
) {    
    let barrier = (
        Barrier,
        UiText,
        PowerupType::Barrier,
        UiBar::new(),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
    );
    
    let id = ctx.world.spawn(barrier);
    phys.spawn_item(id, BARRIER_COLLIDER, CollisionType::Barrier);
    pwrup_stck.push(id);
}

pub fn spawn_expand(ctx: &mut Context, pwrup_stck: &mut Vec<Entity>) {
    let expand = (
        ExpandState::Grow,
        PowerupType::Expand,
        UiText,
        UiBar::new(),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
    );
    
    let id = ctx.world.spawn(expand);
    pwrup_stck.push(id);
}