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

const DEFAULT_PLAYER_COUNT: u8 = 1;
const PADDLE_SIZE: Vec2 = Vec2 { x: 10.0, y: 44.0 };
const PADDLE_WALL_GAP: f32 = 30.0;
const PADDLE_MOVESPEED: f32 = 8.0 * FRAMERATE;
const PADDLE_AI_MOVE_TIMER: f32 = 0.25;
const BALL_SIZE: Vec2 = Vec2 { x: 12.0, y: 12.0 };
const BALL_SERVE_SPEED: f32 = 3.0 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;
const BALL_SPEED_UP_TIMER: f32 = 0.5;
const BALL_SPEED_UP_MULTIPLIER: f32 = 1.025;
const GAMEPOINT: u32 = 3;

struct Paddle;
struct Collider(Rect);
struct Scoreboard(u32);
struct BallBouncer(bool);
struct PlayerCountText;
struct Text {
    string: String,
    params: TextParams,
}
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
    world: World,
}

impl Pong {
    pub fn new() -> Self {
        let mut world = World::new();
        spawn_title_screen_entities(&mut world);
        
        Self {
            state: State::Title { player_count: DEFAULT_PLAYER_COUNT },
            world,
        }
    }
    
    pub fn update(&mut self) -> Option<&str> {
        self.draw_text();
        
		match self.state {
            State::Title { ref mut player_count } => {
                let prev = *player_count;
                if is_key_pressed(KeyCode::Up) && prev < 2 { *player_count += 1 };
                if is_key_pressed(KeyCode::Down) && prev > 0 { *player_count -= 1 };
                if *player_count != prev {
                    let query = self.world.query_mut::<&mut Text>().with::<&PlayerCountText>();
                    for (_, Text { ref mut string, .. }) in query {
                        *string = format!("Player Count: {player_count}");
                    }                    
                }
                
                if is_key_pressed(KeyCode::Space) {
                    let world = &mut self.world;
                    world.clear();
					spawn_floor_and_ceiling(world);
                    spawn_scoreboards(world);
                    spawn_ball(world);
                    match player_count {
                        0 => {
							spawn_ai_paddle(world, Side::Left);
							spawn_ai_paddle(world, Side::Right);
						},
                        1 => {
							spawn_player_paddle(world, Side::Left);
							spawn_ai_paddle(world, Side::Right);
						},
                        2 => {
							spawn_player_paddle(world, Side::Left);
							spawn_player_paddle(world, Side::Right);
						},
                        _ => panic!(),
                    }
                    
                    self.state = State::Play;
                }
            },
            
			State::Play => {
                self.run_ball_serve_timers();
                self.control_player_paddles();
				self.run_paddle_ai_move_timers();
				self.move_ai_paddles();
                self.clamp_paddles();
                self.speed_up_balls();
                self.move_and_resolve_balls();
                self.score_offscreen_balls();
                self.update_scoreboards();
                self.reset_scored_balls();
                self.draw_colliders();
                if let Some(winner_string) = self.check_for_winner() {
                    self.transition_to_gameover(winner_string);
                }
            },
            
            State::GameOver => if is_key_pressed(KeyCode::Space) {
                *self = Self::new();
            }
		};
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
    
    fn transition_to_gameover(&mut self, winner_string: &str) {
        let Vec2 { x, y } = SCREEN_RECT.center();
        let bg_color = Some(BLACK);
        let winner_text = (
            Text {
                string: format!("{winner_string}"),
                params: TextParams { x, y, size: 48, bg_color, ..Default::default() },
            },
        );        
        let main_menu_text = (
            Text {
                string: format!("Space: Return to Menu"),
                params: TextParams { x, y: y + 32.0, size: 32, bg_color, ..Default::default() },
            },
        );
        
        self.world.clear();
        self.world.spawn_batch([winner_text, main_menu_text]);                    
        self.state = State::GameOver;
    }
    
    fn check_for_winner(&mut self) -> Option<&'static str> {
        let mut left_score = 0;
        let mut right_score = 0;
        let query = self.world.query_mut::<(&Scoreboard, &Side)>();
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
	
	fn run_paddle_ai_move_timers(&mut self) {
		let balls: Vec<_> = self.world
			.query_mut::<(&BallState, &Collider)>()
			.into_iter()
			.filter_map(|(_, (s, Collider(ref r)))| match s {
				BallState::Move(ref v, ..) => Some((r.center(), *v)),
				_ => None,
			})
			.collect();
		
		let query = self.world.query_mut::<(&mut PaddleAi, &Side, &Collider)>();
		for (_, (PaddleAi { ref mut move_timer, ref mut move_target }, side, Collider(ref rect))) in query {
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
						let tx = (rect.x - ball_pos.x) / ball_vel.x;
						let dy = ball_vel.y * tx;
						let y_target = ball_pos.y + dy;
						let variance = ball_vel.length() * 0.1;						
						y_target + rand::gen_range(-variance, variance)
					}
				};
			}
		}
	}
	
	fn move_ai_paddles(&mut self) {
		let query = self.world.query_mut::<(&PaddleAi, &mut Collider)>();
		for (_, (PaddleAi { ref move_target, .. }, Collider(ref mut rect))) in query {
			let dy = *move_target - rect.center().y;
			let vy = PADDLE_MOVESPEED * get_frame_time();
			rect.y += dy.clamp(-vy, vy);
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
        let query = self.world
			.query_mut::<(&Side, &mut Collider)>()
			.with::<&Paddle>()
			.without::<&PaddleAi>();
			
        for (_, (side, Collider(ref mut rect))) in query {
			let (up_btn, down_btn) = side.to_controls();
			let mut vy = 0.0;
			if is_key_down(up_btn) { vy -= 1.0 }
			if is_key_down(down_btn) { vy += 1.0 }            
			rect.y += vy * PADDLE_MOVESPEED * get_frame_time();        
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
			if let BallState::Move(ref mut vel, ..) = ball_state {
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
            if let BallState::Move(ref mut vel, ref mut speed_up_timer) = ball_state {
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

fn spawn_player_paddle(world: &mut World, side: Side) {
	let position = side.to_paddle_position();
    let collider = rect_centered(position, PADDLE_SIZE, None);
    let player_paddle = (
        Paddle,
        side,
        Collider(collider),
		BallBouncer(true),
    );
	world.spawn(player_paddle);
}

fn spawn_ai_paddle(world: &mut World, side: Side) {
	let position = side.to_paddle_position();
    let collider = rect_centered(position, PADDLE_SIZE, None);
    let ai_paddle = (
        Paddle,
		PaddleAi {
			move_timer: Timer::new(PADDLE_AI_MOVE_TIMER, true),
			move_target: SCREEN_RECT.center().y,
		},
        side,
        Collider(collider),
		BallBouncer(true),
    );
	world.spawn(ai_paddle);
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
            params: TextParams { x, y, size: 48, ..default_params },
        },
    );
    
    let x = SCREEN_RECT.w * 0.75;
    let right_scoreboard = (
        Side::Right,
        Scoreboard(start_score),
        Text {
            string: format!("{start_score}"),
            params: TextParams { x, y, size: 48, ..default_params },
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

fn spawn_title_screen_entities(world: &mut World) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let title_text = (
        Text {
            string: format!("Pong"),
            params: TextParams { x, y: y * 0.5, size: 64, ..Default::default() },
        },
    );
    
    let player_count_text = (
        Text {
          string: format!("Player Count: {DEFAULT_PLAYER_COUNT}"),
          params: TextParams { x, y, size: 32, ..Default::default() },
        },
        PlayerCountText,
    );
    
    let adjust_count_text = (
        Text {
            string: format!("Adjust with UP/DOWN"),
            params: TextParams { x, y: y + 20.0, size: 16, ..Default::default() },
        },
    );
    
    let start_text = (
        Text {
            string: format!("Spacebar to Start"),
            params: TextParams { x, y: y * 1.5, size: 32, ..Default::default() },
        },
    );    
    
    world.spawn_batch([title_text, adjust_count_text, start_text]);
    world.spawn(player_count_text);
}