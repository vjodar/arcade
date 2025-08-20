use macroquad::prelude::{        
    Vec2,
    Rect,
    rand::gen_range,
};
use hecs::{ Entity, CommandBuffer };
use crate::{ 
    Context,
    assets::Assets,
    physics::{ CollisionFilter, CollisionResponse }, 
};
use super::{ consts::*, components::*, PhysicsWorld };

pub const BRICK_GRIDS: &[&'static str] = &[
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
    Balloon,
    Wall,
    Brick,
    Paddle,
    Barrier,
    Enemy,
    EnterEnemy,
    EnemyWall,
    BalloonFloor,
}

impl CollisionFilter for CollisionType {
    fn respond(&self, other: &Self) -> CollisionResponse {
        match self {
            Self::Ball => match other {
                Self::Ball
                | Self::Balloon
                | Self::BalloonFloor
                | Self::EnemyWall => CollisionResponse::Ignore,
                Self::Brick 
                | Self::Wall 
                | Self::Paddle 
                | Self::Barrier 
                | Self::EnterEnemy
                | Self::Enemy => CollisionResponse::Bounce,
            },
            Self::Balloon => match other {
                Self::Ball
                | Self::Balloon
                | Self::Barrier 
                | Self::EnemyWall => CollisionResponse::Ignore,
                Self::Paddle => CollisionResponse::Touch,
                Self::Brick 
                | Self::Wall
                | Self::BalloonFloor
                | Self::EnterEnemy
                | Self::Enemy => CollisionResponse::Bounce,
            }
            Self::Paddle => match other {
                Self::Wall 
                | Self::Ball
                | Self::Balloon => CollisionResponse::Touch,
                Self::Barrier => CollisionResponse::Ignore,
                _ => panic!("Undefined Collision: {self:?}, {other:?}"),
            },
            Self::EnterEnemy => match other {
                Self::EnterEnemy
                | Self::Wall => CollisionResponse::Ignore,
                Self::Enemy 
                | Self::Ball
                | Self::Balloon => CollisionResponse::Slide,
                _ => panic!("Undefined Collision: {self:?}, {other:?}"),
            },
            Self::Enemy => match other {
                Self::Ball
                | Self::Balloon
                | Self::Wall 
                | Self::Brick 
                | Self::Enemy 
                | Self::EnterEnemy 
                | Self::EnemyWall => CollisionResponse::Slide,
                _ => panic!("Undefined Collision: {self:?}, {other:?}"),
            },
            _ => panic!("Undefined Collision: {self:?}, {other:?}"),
        }
    }
}

pub fn spawn_brick_grid(ctx: &mut Context, phys: &mut PhysicsWorld, level: usize) {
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
    
    BRICK_GRIDS[level]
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
                DespawnOnLevelComplete,
            );
            let id = ctx.world.spawn(brick);
            phys.spawn_item(id, BRICK_COLLIDER.offset(pos), CollisionType::Brick);
        });
        
}

fn ball_spr_collider(ball_type: BallType, assets: &Assets) -> (BallType, Sprite, Rect) {
    let spr = ball_type.to_spr(assets);    
    let rect = {
        let [w, h] = spr.size().to_array();
        Rect::new(-w * 0.5, -h * 0.5, w, h)
    };
    (ball_type, spr, rect)
}

pub fn spawn_main_ball(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let (ball_type, spr, rect) = ball_spr_collider(BallType::Main, &ctx.assets);
    
    let ball = (
        ball_type,
        BallState::Launch { angle_degrees: -50.0 },
        spr,
        Position(Vec2::ZERO),
        DespawnOnDeath,
        DespawnOnLevelComplete,
    );
    
    let id = ctx.world.spawn(ball);
    phys.spawn_item(id, rect, CollisionType::Ball);
}

pub fn spawn_balloon_balls(ctx: &mut Context, phys: &mut PhysicsWorld, pos: Vec2) {
    let (ball_type, spr, rect) = ball_spr_collider(BallType::Balloon, &ctx.assets);    
    let angle_pos = [
        (45.0, pos + Vec2::new(4.0, -2.0)), 
        (-135.0, pos + Vec2::new(-3.0, 3.0)),
    ];
    
    angle_pos.into_iter().for_each(|(angle_deg, pos)| {
        let ball_state = BallState::new_move(angle_deg, &ball_type);
        
        let ball = (
            ball_type,
            ball_state,
            spr.clone_sprite(),
            Position(pos),
            DespawnOnDeath,
            DespawnOnLevelComplete,
        );
        
        let id = ctx.world.spawn(ball);
        phys.spawn_item(id, rect.offset(pos), CollisionType::Balloon);
    })    
}

pub fn split_main_ball(
    ctx: &mut Context, 
    phys: &mut PhysicsWorld, 
    position: Vec2, 
    start_angle_deg: f32,
) {
    let (ball_type, spr, rect) = ball_spr_collider(BallType::Mini, &ctx.assets);
    
    (0..4).for_each(|i| {
        let angle_deg = start_angle_deg + 45.0 + 90.0 * i as f32;
        let ball_state = BallState::new_move(angle_deg, &ball_type);
        
        let ball = (
            ball_type,
            ball_state,
            spr.clone_sprite(),
            Position(position),
            DespawnOnDeath,
            DespawnOnLevelComplete,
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
        DespawnOnDeath,
        DespawnOnLevelComplete,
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

pub fn spawn_balloon_floor(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let floor = (
        BalloonFloor,
    );
    
    let id = ctx.world.spawn(floor);
    phys.spawn_item(id, FLOOR, CollisionType::BalloonFloor);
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
        DespawnOnDeath,
        DespawnOnLevelComplete,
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
        UiBar::default(),
        SpeedMod {
            target: spd_mod_trgt,
            state: SpeedModState::Enter,
        },
        powerup_type,
        DespawnOnDeath,
        DespawnOnLevelComplete,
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
        UiBar::default(),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
        DespawnOnDeath,
        DespawnOnLevelComplete,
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
        UiBar::default(),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
        DespawnOnDeath,
        DespawnOnLevelComplete,
    );
    
    let id = ctx.world.spawn(expand);
    pwrup_stck.push(id);
}

pub fn spawn_enemy_wall(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let enemy_wall = (
        EnemyWall,
    );
    
    let id = ctx.world.spawn(enemy_wall);
    phys.spawn_item(id, ENEMY_WALL_RECT, CollisionType::EnemyWall);
}

pub fn spawn_enemy(ctx: &mut Context, phys: &mut PhysicsWorld, held_item: HeldItem) {
    let base_sprite = ctx.assets.get_sprite("breakout_enemy_base");
    let [spr_w, spr_h] = base_sprite.size().to_array();
    let buffer = 4.0;
    let (w_buffer, h_buffer) = (spr_w + buffer, spr_h + buffer);
    let rect = Rect {
        x: gen_range(
            PLAY_AREA.left() + buffer,
            PLAY_AREA.right() - w_buffer,
        ),
        y: PLAY_AREA.top() - h_buffer,
        w: spr_w,
        h: spr_h,
    };
    let pos = rect.center();
    let move_target = pos + Vec2::new(0.0, h_buffer + 1.0);
    let item_sprite = held_item.to_spr(&ctx.assets);  
    
    let enemy = (
        EnemyState::Enter { move_target },
        StateChangeTimer(Timer::new(ENEMY_STATE_CHANGE_DURATION, true)),
        base_sprite,
        held_item,
        item_sprite,
        Position(pos),
        DespawnOnLevelComplete,
    );
    
    let id = ctx.world.spawn(enemy);
    phys.spawn_item(id, rect, CollisionType::EnterEnemy);
}