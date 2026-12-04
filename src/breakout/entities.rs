use macroquad::prelude::{        
    Vec2,
    Rect,
    rand::gen_range,
};
use hecs::{ Entity, CommandBuffer };
use crate::{ 
    Context, assets::Assets, audio::SoundName, draw::draw_buffer::Text, 
};
use super::{ 
    consts::*, 
    components::*, 
    PhysicsWorld,
    collision::CollisionType,
    Levels,
};
pub use crate::gui::{components::*, entities::*, consts::GAMEOVER_UI_TEXTBOX};

pub fn spawn_brick_grid(ctx: &mut Context, phys: &mut PhysicsWorld, level: &'static str) {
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
    
    impl From<char> for CharBrickMapping {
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
    
    level
        .chars()
        .filter_map(|c| match c.into() {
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
                Blink::Inactive,
                Bomb::Inactive,
                DespawnOnLevelComplete,
                DespawnQueue::new(DespawnActivity::Brick),
            );
            let id = ctx.world.spawn(brick);
            phys.spawn_item(id, BRICK_COLLIDER.offset(pos), CollisionType::Brick);
        });
        
}

pub fn spawn_shrinking_brick(cmd: &mut CommandBuffer, pos: Vec2) {
    let shrinking_brick = (
        ShrinkingBrick(BRICK_COLLIDER.offset(pos)),
        DespawnOnLevelComplete,
        DespawnQueue::default(),
    );
    
    cmd.spawn(shrinking_brick);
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
        EMISSION_TIMER_BALL_MAIN,
        DespawnOnDeath,
        DespawnOnLevelComplete,
        DespawnQueue::new(DespawnActivity::Ball),
    );
    
    let id = ctx.world.spawn(ball);
    phys.spawn_item(id, rect, CollisionType::Ball);
    ctx.audio.play_sound(SoundName::BreakoutBallSpawn);
}

pub fn spawn_balloon_balls(ctx: &mut Context, phys: &mut PhysicsWorld, pos: Vec2) {
    let (ball_type, spr, rect) = ball_spr_collider(BallType::Balloon, &ctx.assets);    
    let angles = [45.0, -135.0];
    
    angles.into_iter().for_each(|ang_deg| {
        let ball_state = BallState::new_move(ang_deg, &ball_type);
        
        let ball = (
            ball_type,
            ball_state,
            spr.clone_sprite(),
            Position(pos),
            EMISSION_TIMER_BALL_BALLOON,
            DespawnOnDeath,
            DespawnOnLevelComplete,
            DespawnQueue::new(DespawnActivity::Ball),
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
            EMISSION_TIMER_BALL_MINI,
            DespawnOnDeath,
            DespawnOnLevelComplete,
            DespawnQueue::new(DespawnActivity::Ball),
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
        DespawnQueue::new(DespawnActivity::Paddle),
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
        Position(pos.floor()),
        Pickup(pickup_rect),
        DespawnOnDeath,
        DespawnOnLevelComplete,
        DespawnQueue::default(),
    );
    
    cmd.spawn(powerup);
}

pub fn spawn_speed_mod(
    ctx: &mut Context, 
    speed_up_flag: bool,
    pwrup_stck: &mut Vec<Entity>,
) {
    let (text, spd_mod_trgt) = match speed_up_flag {
        true => ("Speed Up", SPEED_MOD_FAST),
        false => ("Slow Down", SPEED_MOD_SLOW),
    };
    
    let powerup_ui = (
        POWERUP_TEXT_BOX,
        Text::string(text),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
        UiBar::default(),
        SpeedMod {
            target: spd_mod_trgt,
            state: SpeedModState::Enter,
        },
        DespawnOnDeath,
        DespawnOnLevelComplete,
        DespawnQueue::default(),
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
        POWERUP_TEXT_BOX,
        Text::Str("Barrier"),
        UiBar::default(),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
        DespawnOnDeath,
        DespawnOnLevelComplete,
        DespawnQueue::default(),
    );
    
    let id = ctx.world.spawn(barrier);
    phys.spawn_item(id, BARRIER_COLLIDER, CollisionType::Barrier);
    pwrup_stck.push(id);
}

pub fn spawn_expand(ctx: &mut Context, pwrup_stck: &mut Vec<Entity>) {
    let expand = (
        ExpandState::Grow,
        POWERUP_TEXT_BOX,
        Text::Str("Expand"),
        UiBar::default(),
        Position(Vec2::new(POWERUP_UI_X_POS, 0.0)),
        DespawnOnDeath,
        DespawnOnLevelComplete,
        DespawnQueue::default(),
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
        DespawnQueue::new(DespawnActivity::Enemy),
    );
    
    let id = ctx.world.spawn(enemy);
    phys.spawn_item(id, rect, CollisionType::EnterEnemy);
}

pub fn spawn_lives_counter(ctx: &mut Context) {
    let count = LIVES_DEFAULT_COUNT; 
    
    let lives = (
        Lives(count),
        Text::string(format!("Lives: {count}")),
        LIVES_TEXT_BOX,
        Position(LIVES_UI_AREA.center()),
    );
    
    ctx.world.spawn(lives);
}

pub fn spawn_score_counter(ctx: &mut Context) {
    let score = Default::default();
    
    let score = (
        Score(score),
        Text::string(format!("Score: {score}")),
        SCORE_TEXT_BOX,
        Position(SCORE_UI_AREA.center()),
    );
    
    ctx.world.spawn(score);
}

pub fn spawn_gameover_ui_entities(ctx: &mut Context, final_score: i32, levels: &Levels) {
    let levels_completed = levels.levels_completed();
    let text = match levels_completed == super::levels::BRICK_GRIDS.len() {
        true => format!("All Levels Completed!"),
        false => format!("Levels Completed: {levels_completed}"),
    };

    let levels_text = (
        Ui,
        Position(GAMEOVER_UI_LEVELS_TEXT_POS),
        UiText {
            pos: Vec2::ZERO,
            text_box: GAMEOVER_UI_TEXTBOX,
            text: Text::string(text),
        },
    );

    let score_text = (
        Ui,
        Position(GAMEOVER_UI_SCORE_TEXT_POS),
        UiText {
            pos: Vec2::ZERO,
            text_box: GAMEOVER_UI_TEXTBOX,
            text: Text::string(format!("Score: {final_score}")),
        },
    );

    ctx.world.spawn_batch([levels_text, score_text]);
}