use macroquad::prelude::*;
use hecs::{ World };
use crate::{
    FRAMERATE,
    SCREEN_RECT,
	collision,
    utils::{
        rect_centered,
        text_ex,
        TextParams,
        Timer, 
        TimerResult,
        rnd_sign,
    },
};

const PADDLE_SIZE: Vec2 = Vec2 { x: 10.0, y: 44.0 };
const PADDLE_WALL_GAP: f32 = 30.0;
const PADDLE_MOVESPEED: f32 = 8.0 * FRAMERATE;
const BALL_SIZE: Vec2 = Vec2 { x: 12.0, y: 12.0 };
const BALL_SERVE_SPEED: f32 = 3.0 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;
const BALL_SPEED_UP_TIMER: f32 = 0.5;
const BALL_SPEED_UP_MULTIPLIER: f32 = 1.025;

struct Paddle;
struct Collider(Rect);
struct Velocity(Vec2);
struct Scoreboard(u32);
struct BallBouncer(bool);
struct Text {
    string: String,
    params: TextParams,
}
enum Player {
    Human, 
    Bot,
}
#[derive(Copy, Clone, PartialEq)]
enum Side {
    Left, 
    Right,
}
enum BallState {
    Serve(Timer, Side),
    Move(Velocity, Timer),
    Scored(Side),
}

enum State {
    Title {
        player_count: usize,
    },
    Play,
}

pub struct Pong {
    state: State,
    world: World,
}

impl Pong {
    pub fn new() -> Self {
        let mut world = World::new();
        spawn_title_text(&mut world);
        
        Self {
            state: State::Title { player_count: 2 },
            world,
        }
    }
    
    pub fn update(&mut self) -> Option<&str> {
        self.draw_text();
        
		match self.state {
            State::Title { ref mut player_count } => {
                if is_key_pressed(KeyCode::Up) && *player_count < 2 { *player_count += 1 };
                if is_key_pressed(KeyCode::Down) && *player_count > 0 { *player_count -= 1 };
                
                if !is_key_pressed(KeyCode::Space) {
                    let world = &mut self.world;
                    let players = match player_count {
                        0 => [Player::Bot, Player::Bot],
                        1 => [Player::Human, Player::Bot],
                        2 => [Player::Human, Player::Human],
                        _ => panic!(),
                    };
                    
                    world.clear();
					spawn_floor_and_ceiling(world);
                    spawn_paddles(world, players);
                    spawn_scoreboards(world);
                    spawn_ball(world);
                    
                    self.state = State::Play;
                }
            },
            
			State::Play => {
                self.run_ball_serve_timers();
                self.control_player_paddles();
                self.move_paddles();
                self.clamp_paddles();
                self.speed_up_balls();
                self.move_and_resolve_balls();
                self.score_offscreen_balls();
                self.update_scoreboards();
                self.reset_scored_balls();
                self.draw_colliders();
            },
		};
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
    
    fn score_offscreen_balls(&mut self) {
        let query = self.world.query_mut::<(&mut BallState, &Collider)>();
        for (_, (ball_state, Collider(ref rect))) in query {
            if let BallState::Move(..) = ball_state {
                let mut scored_side = None;
                if rect.left() > SCREEN_RECT.right() { scored_side = Some(Side::Left) }
                if rect.right() < SCREEN_RECT.left() { scored_side = Some(Side::Right) }                
                if let Some(side) = scored_side {
                    *ball_state = BallState::Scored(side);
                }
            }
        }
    }
    
    fn update_scoreboards(&mut self) {
        let scored_sides: Vec<_> = self.world
            .query_mut::<&BallState>()
            .into_iter()
            .filter_map(|(_, ball_state)| match ball_state {
                BallState::Scored(ref side) => Some(*side),
                _ => None,
            })
            .collect();
            
        let query = self.world.query_mut::<(&mut Scoreboard, &Side, &mut Text)>();
        for (_, (Scoreboard(ref mut score), board_side, Text { ref mut string, .. })) in query {
            for scored_side in scored_sides.iter() {
                if board_side == scored_side {
                    *score += 1;
                    *string = format!("{score}");
                }
            }
        }
    }
    
    fn reset_scored_balls(&mut self) {
        let query = self.world.query_mut::<(&mut BallState, &mut Collider)>();
        for (_, (ball_state, Collider(ref mut rect))) in query {
            if let BallState::Scored(ref side) = ball_state {
                rect.move_to(SCREEN_RECT.center() - rect.size() * 0.5);
                *ball_state = BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), *side);
            }
        }
    }
    
    fn control_player_paddles(&mut self) {
        let query = self.world.query_mut::<(&Player, &Side, &mut Velocity)>();
        for (_, (player, side, Velocity(ref mut vel))) in query {
            if let Player::Bot = player { continue }
            
            let (up_btn, down_btn) = match side {
                Side::Left => (KeyCode::W, KeyCode::S),
                Side::Right => (KeyCode::Up, KeyCode::Down),
            };
            let mut vy = 0.0;
            if is_key_down(up_btn) { vy -= 1.0 }
            if is_key_down(down_btn) { vy += 1.0 }            
            vel.y = vy * PADDLE_MOVESPEED;
        }
    }
    
    fn clamp_paddles(&mut self) {
        let query = self.world.query_mut::<&mut Collider>().with::<&Paddle>();
		for (_, Collider(ref mut rect)) in query {
			rect.y = rect.y.clamp(SCREEN_RECT.top(), SCREEN_RECT.bottom() - rect.h);
		}
    }
    
    fn move_and_resolve_balls(&mut self) {
		let bouncers: Vec<_> = self.world
			.query_mut::<(&BallBouncer, &Collider)>()
			.into_iter()
			.map(|(_, (BallBouncer(ref affect_angle), Collider(ref rect)))| (*affect_angle, *rect))
			.collect();
			
        let query = self.world.query_mut::<(&mut BallState, &mut Collider)>();
		for (_, (ball_state, Collider(ref mut ball))) in query { 
			if let BallState::Move(Velocity(ref mut vel), ..) = ball_state {
				let dest = ball.point() + *vel * get_frame_time();
				let others = bouncers.iter().map(|(_, r)| *r);
				match collision::resolve(ball, dest, others) {
					Some(result) => {
						ball.move_to(result.position);                        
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
					None => ball.move_to(dest),
				}
			}
		}
    }
    
    fn speed_up_balls(&mut self) {
        let query = self.world.query_mut::<&mut BallState>();
        for (_, ball_state) in query {
            if let BallState::Move(Velocity(ref mut vel), ref mut speed_up_timer) = ball_state {
                if let TimerResult::Elapsed = speed_up_timer.update() {
                    *vel *= BALL_SPEED_UP_MULTIPLIER;
                }
            }
        }
    }
    
    fn run_ball_serve_timers(&mut self) {
        let query = self.world.query_mut::<&mut BallState>();
        for (_, state) in query {
            if let BallState::Serve(ref mut serve_timer, ref side) = state { 
                if let TimerResult::Elapsed = serve_timer.update() { 
                    let x_dir = match side {
                        Side::Left => -1.0,
                        Side::Right => 1.0,
                    };
                    let rnd_vec2 = vec2(x_dir, rand::gen_range(-1.5, 1.5));
                    let vel = rnd_vec2.normalize() * BALL_SERVE_SPEED;
                    *state = BallState::Move(
                        Velocity(vel), 
                        Timer::new(BALL_SPEED_UP_TIMER, true),
                    );
                }
            }
        }
    }
    
    fn move_paddles(&mut self) {
        let query = self.world.query_mut::<(&mut Collider, &Velocity)>().with::<&Paddle>();
        for (_, (Collider(ref mut rect), Velocity(ref vel))) in query {
            let pos = rect.point() + *vel * get_frame_time();
            rect.move_to(pos);
        }
    }
    
    fn draw_colliders(&mut self) {
        for (_, Collider(ref rect)) in self.world.query_mut::<&Collider>() {
            let Rect { x, y, w, h } = *rect;
            draw_rectangle(x, y, w, h, WHITE);
        }
    }
    
    fn draw_text(&mut self) {
        let query = self.world.query_mut::<&Text>();
        for (_, Text { ref string, ref params }) in query {
            text_ex(string, *params);
        }
    }
}

fn spawn_paddles(world: &mut World, [left_player, right_player]: [Player; 2]) {
    let position = vec2(PADDLE_WALL_GAP, SCREEN_RECT.center().y);
    let collider = rect_centered(position, PADDLE_SIZE, None);
    let left_paddle = (
        left_player,
        Side::Left,
        Paddle,
        Collider(collider),
        Velocity(Vec2::ZERO),
		BallBouncer(true),
    );    
    
    let position = vec2(SCREEN_RECT.right() - PADDLE_WALL_GAP, SCREEN_RECT.center().y);
    let collider = rect_centered(position, PADDLE_SIZE, None);
    let right_paddle = (
        right_player,
        Side::Right,
        Paddle,
        Collider(collider),
        Velocity(Vec2::ZERO),
		BallBouncer(true),
    );    
    
    world.spawn_batch([left_paddle, right_paddle]);
}

fn spawn_scoreboards(world: &mut World) {
    let start_score = 0;
    let default_params = TextParams::default();
    
    let x = SCREEN_RECT.w * 0.25;
    let y = SCREEN_RECT.h * 0.25;
    let left_scoreboard = (
        Side::Left,
        Scoreboard(start_score),
        Text {
            string: format!("{start_score}"),
            params: TextParams { x, y, size: 32, ..default_params },
        },
    );
    
    let x = SCREEN_RECT.w * 0.75;
    let right_scoreboard = (
        Side::Right,
        Scoreboard(start_score),
        Text {
            string: format!("{start_score}"),
            params: TextParams { x, y, size: 32, ..default_params },
        },
    );
    
    world.spawn_batch([left_scoreboard, right_scoreboard]);
}

fn spawn_ball(world: &mut World) {
    let collider = rect_centered(SCREEN_RECT.center(), BALL_SIZE, None);
    let serve_direction = match rnd_sign() == 1.0 {
        true => Side::Right,
        false => Side::Left,
    };
    let ball = (
        Collider(collider),
        Velocity(Vec2::ZERO),
        BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), serve_direction),
    );
    world.spawn(ball);
}

fn spawn_floor_and_ceiling(world: &mut World) {
	let Rect { x, y, w, h } = SCREEN_RECT;
	let ceiling = (
		Collider(Rect::new(x, y, w, 1.0)),
		BallBouncer(false),
	);
	let floor = (
		Collider(Rect::new(x, y + h, w, 1.0)),
		BallBouncer(false),
	);
	world.spawn_batch([ceiling, floor]);
}

fn spawn_title_text(world: &mut World) {    
    let Vec2 { x, y } = SCREEN_RECT.center();
    let title_text = (
        Text {
            string: format!("Pong"),
            params: TextParams { x, y, size: 48, bg_color: Some(BLACK), ..Default::default() },
        },
    );
    world.spawn(title_text);
    
    let y = y + 34.0;
    let start_text = (
        Text {
            string: format!("Spacebar to Start"),
            params: TextParams { x, y, size: 32, bg_color: Some(BLACK), ..Default::default() },
        },
    );
    world.spawn(start_text);
}