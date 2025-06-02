use macroquad::prelude::*;
use crate::{
    FRAMERATE,
    SCREEN_RECT,
    context::Context,
	collision,
    draw::{
        Text,
        TextBox,
        Shape,
        ShapeType,
        draw_text,
        draw_shapes,
    },
    common::Position,
    utils::{
        Timer, 
        TimerResult,
        rnd_sign,
    },
};

const SCOREBOARD_LAYER: i32 = 0;
const GAME_LAYER: i32 = 1;
const TEXT_LAYER: i32 = 2;
const SCOREBOARD_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(SCOREBOARD_LAYER, 0));
const GAME_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(GAME_LAYER, 0));
const TEXT_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(TEXT_LAYER, 0));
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
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
		match self.state {
            State::Title { ref mut player_count } => {
                let prev = *player_count;
                if is_key_pressed(KeyCode::Up) && prev < 2 { *player_count += 1 };
                if is_key_pressed(KeyCode::Down) && prev > 0 { *player_count -= 1 };
                if *player_count != prev {
                    let query = ctx.world.query_mut::<&mut Text>().with::<&PlayerCountText>();
                    for (_, Text { ref mut text, .. }) in query {
                        *text = format!("Player Count: {player_count}");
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
        
        draw_text(ctx);
        draw_shapes(ctx);
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
    
    fn transition_to_gameover(&mut self, ctx: &mut Context, winner_string: &str) {
        let Vec2 { x, y } = SCREEN_RECT.center();
        let params = TextBox::new().draw_order(TEXT_DRAW_ORDER);
        
        let winner_text = (
            Position(vec2(x, y)),
            Text {
                text: format!("{winner_string}"),
                params,
            }
        );
        
        let main_menu_text = (
            Position(vec2(x, y + 32.0)),
            Text {
                text: "Space: Return to Menu".into(),
                params,
            }
        );
        
        ctx.world.clear();
        ctx.world.spawn_batch([winner_text, main_menu_text]);                    
        self.state = State::GameOver;
    }
}

// Systems
fn check_for_winner(ctx: &mut Context) -> Option<&'static str> {
    let UVec2 { x: left_score, y: right_score } = ctx.world 
        .query_mut::<(&Scoreboard, &Side)>()
        .into_iter()
        .map(|(_, (&Scoreboard(score), side))| match side {
            Side::Left => UVec2::new(score, 0),
            Side::Right => UVec2::new(0, score),
        })
        .sum();
    
    match (left_score >= GAMEPOINT, right_score >= GAMEPOINT) {
        (true, true) => Some("Draw!"),
        (true, false) => Some("Left Player Wins!"),
        (false, true) => Some("Right Player Wins!"),
        _ => None,
    }
    
}

fn run_paddle_ai_move_timers(ctx: &mut Context) {
    let balls = ctx.world
        .query_mut::<(&BallState, &Position)>()
        .into_iter()
        .filter_map(|(_, (s, Position(ref pos)))| match s {
            BallState::Move(ref vel, ..) => Some((*pos, *vel)),
            _ => None,
        })
        .collect::<Vec<_>>();
    
    ctx.world
        .query_mut::<(&mut PaddleAi, &Side, &Position)>()
        .into_iter()
        .filter_map(|(_, (PaddleAi { move_timer, move_target }, side, &Position(pos)))| {
            match move_timer.update() {
                TimerResult::Elapsed => Some((move_target, side, pos)),
                _ => None,
            }
        })
        .for_each(|(move_target, side, pos)| {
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
                Some((ball_pos, ball_vel)) => {
                    let tx = (pos.x - ball_pos.x) / ball_vel.x;
                    let dy = ball_vel.y * tx;
                    let y_target = ball_pos.y + dy;
                    let variance = ball_vel.length() * 0.1;						
                    y_target + rand::gen_range(-variance, variance)
                },
                None => SCREEN_RECT.center().y,
            };
        });
}

fn move_ai_paddles(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&PaddleAi, &mut Position)>()
        .into_iter()
        .for_each(|(_, (&PaddleAi { move_target, .. }, Position(pos)))| {
            let dy = move_target - pos.y;
            let vy = PADDLE_MOVESPEED * get_frame_time();
            pos.y += dy.clamp(-vy, vy);
        });
}

fn score_offscreen_balls(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&mut BallState, &Position)>()
        .into_iter()
        .filter_map(|(_, (state, &Position(Vec2 { x, .. })))| match state {
            BallState::Move(..) => Some((state, x)),
            _ => None,
        })
        .for_each(|(state, x)| match (x > SCREEN_RECT.right(), x < SCREEN_RECT.left()) {
            (true, false) => *state = BallState::Scored(Side::Left),
            (false, true) => *state = BallState::Scored(Side::Right),
            _ => (),
        });
}

fn update_scoreboards(ctx: &mut Context) {
    let scored_sides = ctx.world
        .query_mut::<&BallState>()
        .into_iter()
        .filter_map(|(_, ball_state)| match ball_state {
            BallState::Scored(ref side) => Some(*side),
            _ => None,
        })
        .collect::<Vec<_>>();
    
    ctx.world
        .query_mut::<(&mut Scoreboard, &Side, &mut Text)>()
        .into_iter()
        .filter_map(|(_, (Scoreboard(score), board_side, Text { text, .. }))| {
            match scored_sides.contains(board_side) {
                true => Some((score, text)),
                false => None,
            }
        })
        .for_each(|(score, text)| {
            *score += 1;
            *text = format!("{score}");
        });
}

fn reset_scored_balls(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&mut BallState, &mut Position)>()
        .into_iter()
        .for_each(|(_, (state, Position(pos)))| if let BallState::Scored(side) = state {
            *pos = SCREEN_RECT.center();
            *state = BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), *side);
        });
}

fn control_player_paddles(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&Side, &mut Position)>()
        .with::<&Paddle>()
        .without::<&PaddleAi>()
        .into_iter()
        .for_each(|(_, (side, Position(pos)))| {
            let (up_btn, down_btn) = side.to_controls();
            let mut vy = 0.0;
            if is_key_down(up_btn) { vy -= 1.0 }
            if is_key_down(down_btn) { vy += 1.0 }            
            pos.y += vy * PADDLE_MOVESPEED * get_frame_time();            
        });
}

fn clamp_paddles(ctx: &mut Context) {    
    ctx.world
        .query_mut::<(&mut Position, &Collider)>()
        .with::<&Paddle>()
        .into_iter()
        .for_each(|(_, (Position(pos), &Collider(rect)))| {
            let paddle = rect.offset(*pos);
            let dy = paddle.y.clamp(SCREEN_RECT.top(), SCREEN_RECT.bottom() - paddle.h) - paddle.y;
            pos.y += dy;
        })
}

fn move_and_resolve_balls(ctx: &mut Context) {
    let others = ctx.world
        .query_mut::<(&BallBouncer, &Position, &Collider)>()
        .into_iter()
        .map(|(_, (BallBouncer(ref affect_angle), Position(ref pos), Collider(ref rect)))| {
            (*affect_angle, rect.offset(*pos))
        })
        .collect::<Vec<_>>();
        
    ctx.world
        .query_mut::<(&mut BallState, &mut Position, &Collider)>()
        .into_iter()
        .filter_map(|(_, (state, Position(pos), Collider(rect)))| match state {
            BallState::Move(vel, ..) => Some((vel, pos, rect)),
            _=> None,
        })
        .for_each(|(vel, pos, rect)| {
            let ball = rect.offset(*pos);
            let dest = ball.point() + *vel * get_frame_time();
            let res = collision::resolve(ball, dest, (&others, |e| e.iter().map(|(_, r)| *r)));
            let vel_signum = res.vel_signum();
            *pos += res.pos_delta();            
            *vel *= vel_signum;
            if let [-1.0, 1.0] = vel_signum.to_array() {
                if let Some((true, other_rect)) = res.collisions().last() {
                    let influence = vec2(1.0, 0.5);
                    let delta = (ball.center() - other_rect.center()) * influence;
                    *vel = vel.length() * delta.normalize()  
                }
            }
        });
}

fn speed_up_balls(ctx: &mut Context) {    
    ctx.world 
        .query_mut::<&mut BallState>()
        .into_iter()
        .filter_map(|(_, state)| match state {
            BallState::Move(vel, speed_up_timer) => match speed_up_timer.update() {
                TimerResult::Elapsed => Some(vel),
                _ => None,
            },
            _ => None,
        })
        .for_each(|vel| *vel *= BALL_SPEED_UP_MULTIPLIER);
}

fn run_ball_serve_timers(ctx: &mut Context) {    
    ctx.world   
        .query_mut::<&mut BallState>()
        .into_iter()
        .filter_map(|(_, state)| match state {
            BallState::Serve(serve_timer, side) => match serve_timer.update() {
                TimerResult::Elapsed => Some((side.to_x_dir(), state)),
                _ => None,
            },
            _ => None,
        })
        .for_each(|(x_dir, state)| {
            let rnd_vec2 = vec2(x_dir, rand::gen_range(-1.5, 1.5));
            *state = BallState::Move(
                rnd_vec2.normalize() * BALL_SERVE_SPEED,
                Timer::new(BALL_SPEED_UP_TIMER, true),
            );
        })
}

// Spawners
fn spawn_player_paddle(ctx: &mut Context, side: Side) {
    let player_paddle = (
        Shape {
            shape: ShapeType::Rectangle(PADDLE_COLLIDER),
            draw_order: GAME_DRAW_ORDER,
        },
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
        Shape {
            shape: ShapeType::Rectangle(PADDLE_COLLIDER),
            draw_order: GAME_DRAW_ORDER,
        },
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
    let params = TextBox::new().font_size(32).draw_order(SCOREBOARD_DRAW_ORDER);
    let text = || Text { text: start_score.to_string(), params };
    
    let left_scoreboard = (
        Side::Left,
        Scoreboard(start_score),
        Position(vec2(SCREEN_RECT.w * 0.25, y)),
        text(),
    );
    
    let right_scoreboard = (
        Side::Right,
        Scoreboard(start_score),
        Position(vec2(SCREEN_RECT.w * 0.75, y)),
        text(),
    );
    
    ctx.world.spawn_batch([left_scoreboard, right_scoreboard]);
}

fn spawn_ball(ctx: &mut Context) {
    let serve_direction = match rnd_sign() == 1.0 {
        true => Side::Right,
        false => Side::Left,
    };
    let ball = (
        Shape {
            shape: ShapeType::Rectangle(BALL_COLLIDER),
            draw_order: GAME_DRAW_ORDER,
        },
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
    let params = TextBox::new().draw_order(TEXT_DRAW_ORDER);
    
    let title_text = (
        Position(vec2(x, y * 0.5)),
        Text {
            text: "Pong".into(),
            params: params.font_size(32),
        },
    );
    
    let player_count_text = (
        PlayerCountText,
        Position(vec2(x, y)),
        Text {
            text: format!("Player Count: {DEFAULT_PLAYER_COUNT}"),
            params,
        },
    );
    
    let adjust_count_text = (
        Position(vec2(x, y + 20.0)),
        Text {
            text: "Adjust with UP/DOWN".into(),
            params,
        },
    );
    
    let start_text = (
        Position(vec2(x, y + 40.0)),
        Text {
            text: "Spacebar to Start".into(),
            params,
        },
    );    
    
    ctx.world.spawn_batch([title_text, adjust_count_text, start_text]);
    ctx.world.spawn(player_count_text);
}