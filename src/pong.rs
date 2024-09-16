use macroquad::prelude::*;
use crate::{
    FRAMERATE,
    SCREEN_RECT,
    context::Context,
	collision,
    draw::{
        Drawable, 
        DrawType, 
        DrawOrder,
        TextParams,
    },
    common::Position,
    utils::{
        Timer, 
        TimerResult,
        rnd_sign,
    },
};

const SCOREBOARD_LAYER: u32 = 0;
const GAME_LAYER: u32 = 1;
const TEXT_LAYER: u32 = 2;
const DEFAULT_PLAYER_COUNT: u8 = 1;
const PADDLE_SIZE: Vec2 = Vec2 { x: 6.0, y: 22.0 };
const PADDLE_COLLIDER: Rect = Rect { 
    x: -PADDLE_SIZE.x * 0.5, 
    y: -PADDLE_SIZE.y * 0.5,
    w: PADDLE_SIZE.x,
    h: PADDLE_SIZE.y,
};
const PADDLE_WALL_GAP: f32 = 15.0;
const PADDLE_MOVESPEED: f32 = 4.0 * FRAMERATE;
const PADDLE_AI_MOVE_TIMER: f32 = 0.25;
const BALL_SIZE: Vec2 = Vec2 { x: 6.0, y: 6.0 };
const BALL_COLLIDER: Rect = Rect {
    x: -BALL_SIZE.x * 0.5, 
    y: -BALL_SIZE.y * 0.5,
    w: BALL_SIZE.x,
    h: BALL_SIZE.y,
};
const BALL_SERVE_SPEED: f32 = 1.5 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;
const BALL_SPEED_UP_TIMER: f32 = 0.5;
const BALL_SPEED_UP_MULTIPLIER: f32 = 1.025;
const GAMEPOINT: u32 = 3;

struct Paddle;
struct Collider(Rect);
struct Scoreboard(u32);
struct BallBouncer(bool);
struct PlayerCountText;
struct PaddleAi {
	move_timer: Timer,
	move_target: f32,
}
enum BallState {
    Serve(Timer, Side),
    Move(Vec2, Timer),
    Scored(Side),
}

#[derive(Copy, Clone, PartialEq)]
enum Side {
    Left, 
    Right,
}
impl Side {
	fn to_controls(&self) -> (KeyCode, KeyCode) {
		match self {
			Self::Left => (KeyCode::W, KeyCode::S),
			Self::Right => (KeyCode::Up, KeyCode::Down),
		}
	}
	
	fn to_x_dir(&self) -> f32 {
		match self {
			Self::Left => -1.0,
			Self::Right => 1.0,
		}
	}
	
	fn to_paddle_position(&self) -> Vec2 {
		match self {
			Self::Left => vec2(PADDLE_WALL_GAP, SCREEN_RECT.center().y),
			Self::Right => vec2(SCREEN_RECT.right() - PADDLE_WALL_GAP, SCREEN_RECT.center().y),
		}
	}
}

enum State {
    Title { player_count: u8 },
    Play,
    GameOver,
}

pub struct Pong {
    state: State,
}

impl Pong {
    pub fn new(ctx: &mut Context) -> Self {
        spawn_title_screen_entities(ctx);
        
        Self {
            state: State::Title { player_count: DEFAULT_PLAYER_COUNT },
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {        
		match self.state {
            State::Title { ref mut player_count } => {
                let prev = *player_count;
                if is_key_pressed(KeyCode::Up) && prev < 2 { *player_count += 1 };
                if is_key_pressed(KeyCode::Down) && prev > 0 { *player_count -= 1 };
                if *player_count != prev {
                    let query = ctx.world.query_mut::<&mut Drawable>().with::<&PlayerCountText>();
                    for (_, drawable) in query {
                        if let DrawType::Text(ref mut text, ..) = drawable.draw_type {
                            *text = format!("Player Count: {player_count}");
                        }
                    }
                }
                
                if is_key_pressed(KeyCode::Space) {
                    ctx.world.clear();
					spawn_floor_and_ceiling(ctx);
                    spawn_scoreboards(ctx);
                    spawn_ball(ctx);
                    match player_count {
                        0 => {
							spawn_ai_paddle(ctx, Side::Left);
							spawn_ai_paddle(ctx, Side::Right);
						},
                        1 => {
							spawn_player_paddle(ctx, Side::Left);
							spawn_ai_paddle(ctx, Side::Right);
						},
                        2 => {
							spawn_player_paddle(ctx, Side::Left);
							spawn_player_paddle(ctx, Side::Right);
						},
                        _ => panic!(),
                    }
                    
                    self.state = State::Play;
                }
            },
            
			State::Play => {
                run_ball_serve_timers(ctx);
                control_player_paddles(ctx);
				run_paddle_ai_move_timers(ctx);
				move_ai_paddles(ctx);
                clamp_paddles(ctx);
                speed_up_balls(ctx);
                move_and_resolve_balls(ctx);
                score_offscreen_balls(ctx);
                update_scoreboards(ctx);
                reset_scored_balls(ctx);
                if let Some(winner_string) = check_for_winner(ctx) {
                    self.transition_to_gameover(ctx, winner_string);
                }
            },
            
            State::GameOver => if is_key_pressed(KeyCode::Space) {
                return Some("Pong")
            }
		};
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
    
    fn transition_to_gameover(&mut self, ctx: &mut Context, winner_string: &str) {
        let Vec2 { x, y } = SCREEN_RECT.center();
        let text_params = TextParams::new().bg_color(Some(BLACK));
        let winner_text = (
            Position(vec2(x, y)),
            Drawable::new(
                DrawType::Text(format!("{winner_string}"), None, text_params),
                DrawOrder(TEXT_LAYER, 0),
                Vec2::ZERO,
            ),
        );        
        let main_menu_text = (
            Position(vec2(x, y + 32.0)),
            Drawable::new(
                DrawType::Text("Space: Return to Menu".into(), None, text_params),
                DrawOrder(TEXT_LAYER, 0),
                Vec2::ZERO,
            ),
        );
        
        ctx.world.clear();
        ctx.world.spawn_batch([winner_text, main_menu_text]);                    
        self.state = State::GameOver;
    }
}

// Systems
fn check_for_winner(ctx: &mut Context) -> Option<&'static str> {
    let mut left_score = 0;
    let mut right_score = 0;
    let query = ctx.world.query_mut::<(&Scoreboard, &Side)>();
    for (_, (Scoreboard(ref score), side)) in query {
        match side {
            Side::Left => left_score += *score,
            Side::Right => right_score += *score,
        }
    }
    
    match (left_score >= GAMEPOINT, right_score >= GAMEPOINT) {
        (true, true) => Some("Draw!"),
        (true, false) => Some("Left Player Wins!"),
        (false, true) => Some("Right Player Wins!"),
        _ => None,
    }
}

fn run_paddle_ai_move_timers(ctx: &mut Context) {
    let balls: Vec<_> = ctx.world
        .query_mut::<(&BallState, &Position)>()
        .into_iter()
        .filter_map(|(_, (s, Position(ref pos)))| match s {
            BallState::Move(ref vel, ..) => Some((*pos, *vel)),
            _ => None,
        })
        .collect();
    
    let query = ctx.world.query_mut::<(&mut PaddleAi, &Side, &Position)>();
    for (_, (PaddleAi { ref mut move_timer, ref mut move_target }, side, Position(ref pos))) in query {
        if let TimerResult::Elapsed = move_timer.update() {				
            let closest: Option<(Vec2, Vec2)> = balls.iter()
                .filter_map(|(p, v)| match (*side, v.x > 0.0, v.x < 0.0) {
                    (Side::Left, _, true) => Some((*p, *v)),
                    (Side::Right, true, _) => Some((*p, *v)),
                    _ => None,
                })
                .reduce(|(cp, cv), (bp, bv)| match side {
                    Side::Left => if bp.x < cp.x { (bp, bv) } else { (cp, cv) },
                    Side::Right => if bp.x > cp.x { (bp, bv) } else { (cp, cv) },
                });

            *move_target = match closest {
                None => SCREEN_RECT.center().y,
                Some((ball_pos, ball_vel)) => {
                    let tx = (pos.x - ball_pos.x) / ball_vel.x;
                    let dy = ball_vel.y * tx;
                    let y_target = ball_pos.y + dy;
                    let variance = ball_vel.length() * 0.1;						
                    y_target + rand::gen_range(-variance, variance)
                }
            };
        }
    }
}

fn move_ai_paddles(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&PaddleAi, &mut Position)>();
    for (_, (PaddleAi { ref move_target, .. }, Position(ref mut pos))) in query {
        let dy = *move_target - pos.y;
        let vy = PADDLE_MOVESPEED * get_frame_time();
        pos.y += dy.clamp(-vy, vy);
    }
}

fn score_offscreen_balls(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut BallState, &Position)>();
    for (_, (ball_state, Position(ref pos))) in query {
        if let BallState::Move(..) = ball_state {
            if pos.x > SCREEN_RECT.right() {
                *ball_state = BallState::Scored(Side::Left);
            } else if pos.x < SCREEN_RECT.left() {
                *ball_state = BallState::Scored(Side::Right);
            }
        }
    }
}

fn update_scoreboards(ctx: &mut Context) {
    let scored_sides: Vec<_> = ctx.world
        .query_mut::<&BallState>()
        .into_iter()
        .filter_map(|(_, ball_state)| match ball_state {
            BallState::Scored(ref side) => Some(*side),
            _ => None,
        })
        .collect();
    
    let query = ctx.world.query_mut::<(&mut Scoreboard, &Side, &mut Drawable)>();
    for (_, (Scoreboard(ref mut score), board_side, drawable)) in query {
        for scored_side in scored_sides.iter() {
            if board_side == scored_side {
                *score += 1;
                if let DrawType::Text(ref mut text, ..) = drawable.draw_type {
                    *text = format!("{score}");
                }
            }
        }
    }
}

fn reset_scored_balls(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut BallState, &mut Position)>();
    for (_, (ball_state, Position(ref mut pos))) in query {
        if let BallState::Scored(ref side) = ball_state {
            *pos = SCREEN_RECT.center();
            *ball_state = BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), *side);
        }
    }
}

fn control_player_paddles(ctx: &mut Context) {
    let query = ctx.world
        .query_mut::<(&Side, &mut Position)>()
        .with::<&Paddle>()
        .without::<&PaddleAi>();
        
    for (_, (side, Position(ref mut pos))) in query {
        let (up_btn, down_btn) = side.to_controls();
        let mut vy = 0.0;
        if is_key_down(up_btn) { vy -= 1.0 }
        if is_key_down(down_btn) { vy += 1.0 }            
        pos.y += vy * PADDLE_MOVESPEED * get_frame_time();
    }
}

fn clamp_paddles(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut Position, &Collider)>().with::<&Paddle>();
    for (_, (Position(ref mut pos), Collider(ref rect))) in query {
        let paddle = rect.offset(*pos);
        let dy = paddle.y.clamp(SCREEN_RECT.top(), SCREEN_RECT.bottom() - paddle.h) - paddle.y;
        pos.y += dy;
    }
}

fn move_and_resolve_balls(ctx: &mut Context) {
    let bouncers: Vec<_> = ctx.world
        .query_mut::<(&BallBouncer, &Position, &Collider)>()
        .into_iter()
        .map(|(_, (BallBouncer(ref affect_angle), Position(ref pos), Collider(ref rect)))| {
            (*affect_angle, rect.offset(*pos))
        })
        .collect();
        
    let query = ctx.world.query_mut::<(&mut BallState, &mut Position, &Collider)>();
    for (_, (ball_state, Position(ref mut pos), Collider(ref rect))) in query { 
        if let BallState::Move(ref mut vel, ..) = ball_state {
            let ball = rect.offset(*pos);
            let dest = ball.point() + *vel * get_frame_time();
            let others = bouncers.iter().map(|(_, r)| *r);
            match collision::resolve(&ball, dest, others) {
                Some(result) => {
                    *pos += result.position - ball.point();
                    let (affect_angle, rect) = bouncers[result.index];
                    if affect_angle {
                        let influence = vec2(1.0, 0.5);
                        let delta = (ball.center() - rect.center()) * influence;
                        *vel = vel.length() * delta.normalize();
                    } else {
                        let [dx, dy] = result.direction.to_array();
                        if dx != 0.0 { vel.x = vel.x.copysign(dx) }
                        if dy != 0.0 { vel.y = vel.y.copysign(dy) }
                    }
                },
                None => *pos += dest - ball.point(),
            }
        }
    }
}

fn speed_up_balls(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&mut BallState>();
    for (_, ball_state) in query {
        if let BallState::Move(ref mut vel, ref mut speed_up_timer) = ball_state {
            if let TimerResult::Elapsed = speed_up_timer.update() {
                *vel *= BALL_SPEED_UP_MULTIPLIER;
            }
        }
    }
}

fn run_ball_serve_timers(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&mut BallState>();
    for (_, state) in query {
        if let BallState::Serve(ref mut serve_timer, ref side) = state { 
            if let TimerResult::Elapsed = serve_timer.update() { 
                let x_dir = side.to_x_dir();
                let rnd_vec2 = vec2(x_dir, rand::gen_range(-1.5, 1.5));
                let vel = rnd_vec2.normalize() * BALL_SERVE_SPEED;
                *state = BallState::Move(
                    vel, 
                    Timer::new(BALL_SPEED_UP_TIMER, true),
                );
            }
        }
    }
}

// Spawners
fn spawn_player_paddle(ctx: &mut Context, side: Side) {
    let player_paddle = (
        Drawable::new(
            DrawType::Rectangle(PADDLE_SIZE.x, PADDLE_SIZE.y),
            ctx.unique_draw_order(GAME_LAYER),
            Vec2::ZERO,
        ),
        Paddle,
        Position(side.to_paddle_position()),
        side,
        Collider(PADDLE_COLLIDER),
		BallBouncer(true),
    );
	ctx.world.spawn(player_paddle);
}

fn spawn_ai_paddle(ctx: &mut Context, side: Side) {
    let ai_paddle = (
        Drawable::new(
            DrawType::Rectangle(PADDLE_SIZE.x, PADDLE_SIZE.y),
            ctx.unique_draw_order(GAME_LAYER),
            Vec2::ZERO,
        ),
        Paddle,
		PaddleAi {
			move_timer: Timer::new(PADDLE_AI_MOVE_TIMER, true),
			move_target: SCREEN_RECT.center().y,
		},
        Position(side.to_paddle_position()),
        side,
        Collider(PADDLE_COLLIDER),
		BallBouncer(true),
    );
	ctx.world.spawn(ai_paddle);
}

fn spawn_scoreboards(ctx: &mut Context) {
    let start_score = 0;
    let y = SCREEN_RECT.h * 0.25;
    let text_params = TextParams::new().font_size(32);
    
    let left_scoreboard = (
        Side::Left,
        Scoreboard(start_score),
        Position(vec2(SCREEN_RECT.w * 0.25, y)),
        Drawable::new(
            DrawType::Text(start_score.to_string(), None, text_params),
            DrawOrder(SCOREBOARD_LAYER, 0),
            Vec2::ZERO,
        ),
    );
    
    let right_scoreboard = (
        Side::Right,
        Scoreboard(start_score),
        Position(vec2(SCREEN_RECT.w * 0.75, y)),
        Drawable::new(
            DrawType::Text(start_score.to_string(), None, text_params),
            DrawOrder(SCOREBOARD_LAYER, 0),
            Vec2::ZERO,
        ),
    );
    
    ctx.world.spawn_batch([left_scoreboard, right_scoreboard]);
}

fn spawn_ball(ctx: &mut Context) {
    let serve_direction = match rnd_sign() == 1.0 {
        true => Side::Right,
        false => Side::Left,
    };
    let ball = (
        Drawable::new(
            DrawType::RectangleBordered(BALL_SIZE.x, BALL_SIZE.y),
            ctx.unique_draw_order(GAME_LAYER),
            Vec2::ZERO,
        ),
        Position(SCREEN_RECT.center()),
        Collider(BALL_COLLIDER),
        BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), serve_direction),
    );
    ctx.world.spawn(ball);
}

fn spawn_floor_and_ceiling(ctx: &mut Context) {
	let Rect { x, y, w, h } = SCREEN_RECT;
	let ceiling = (
        Position(vec2(x, y)),
		Collider(Rect::new(0.0, 0.0, w, 1.0)),
		BallBouncer(false),
	);
	let floor = (
        Position(vec2(x, y + h)),
		Collider(Rect::new(0.0, 0.0, w, 1.0)),
		BallBouncer(false),
	);
	ctx.world.spawn_batch([ceiling, floor]);
}

fn spawn_title_screen_entities(ctx: &mut Context) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let text_params = TextParams::new();
    let title_text = (
        Position(vec2(x, y * 0.5)),
        Drawable::new(
            DrawType::Text("Pong".into(), None, text_params.font_size(32)),
            DrawOrder(TEXT_LAYER, 0),
            Vec2::ZERO,
        ),
    );
    
    let player_count_text = (
        PlayerCountText,
        Position(vec2(x, y)),
        Drawable::new(
            DrawType::Text(format!("Player Count: {DEFAULT_PLAYER_COUNT}"), None, text_params),
            DrawOrder(TEXT_LAYER, 0),
            Vec2::ZERO,
        ),
    );
    
    let adjust_count_text = (
        Position(vec2(x, y + 20.0)),
        Drawable::new(
            DrawType::Text("Adjust with UP/DOWN".into(), None, text_params),
            DrawOrder(TEXT_LAYER, 0),
            Vec2::ZERO,
        ),
    );
    
    let start_text = (
        Position(vec2(x, y + 40.0)),
        Drawable::new(
            DrawType::Text("Spacebar to Start".into(), None, text_params),
            DrawOrder(TEXT_LAYER, 0),
            Vec2::ZERO,
        ),
    );    
    
    ctx.world.spawn_batch([title_text, adjust_count_text, start_text]);
    ctx.world.spawn(player_count_text);
}