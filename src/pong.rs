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
const BALL_SIZE: Vec2 = Vec2 { x: 14.0, y: 14.0 };
const BALL_SERVE_SPEED: f32 = 3.0 * FRAMERATE;

struct Player;
struct Enemy;
struct Paddle;
struct Collider(Rect);
struct Velocity(Vec2);
struct Title;
struct ServeTimer(Timer);
struct BallBouncer;
struct Text {
    string: String,
    params: TextParams,
}
enum BallState {
    Idle,
    Move,
}

enum State {
    Title,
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
            state: State::Title,
            world,
        }
    }
    
    pub fn update(&mut self) -> Option<&str> {
		match self.state {
            State::Title => {
                self.draw_text();
                
                if !is_key_pressed(KeyCode::Space) {
                    self.despawn_title_text();
                    
					spawn_floor_and_ceiling(&mut self.world);
                    spawn_player_paddle(&mut self.world);
                    spawn_enemy_paddle(&mut self.world);
                    spawn_ball(&mut self.world);
                    
                    self.state = State::Play;
                }
            },
            
			State::Play => {
                self.run_serve_timers();
                self.control_player_paddle();
                self.move_paddles();
                self.clamp_paddles();
                self.move_and_resolve_ball();
                self.draw_colliders();
            },
		};
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
    
    fn control_player_paddle(&mut self) {
        let query = self.world.query_mut::<&mut Velocity>().with::<&Player>();
        for (_, Velocity(ref mut vel)) in query {
            let y = if is_key_down(KeyCode::Up) {
                -1.0
            } else if is_key_down(KeyCode::Down) {
                1.0
            } else {
                0.0
            };
            
            vel.y = y * PADDLE_MOVESPEED;
        }
    }
    
    fn move_and_resolve_ball(&mut self) {
		let bouncers: Vec<_> = self.world
			.query_mut::<&Collider>()
			.with::<&BallBouncer>()
			.into_iter()
			.map(|(_, Collider(ref rect))| *rect)
			.collect();
			
        let query = self.world.query_mut::<(&BallState, &mut Collider, &mut Velocity)>();
		for (_, (ball_state, Collider(ref mut ball), Velocity(ref mut vel))) in query { 
			if let BallState::Move = ball_state { 
				let dest = ball.point() + *vel * get_frame_time();
				let others = bouncers.iter().map(|r| *r);
				match collision::resolve(ball, dest, others) {
					Some(result) => {
						ball.move_to(result.position);
						let [dx, dy] = result.direction.to_array();
						if dx != 0.0 { vel.x = vel.x.copysign(dx) }
						if dy != 0.0 { vel.y = vel.y.copysign(dy) }						
					},
					None => ball.move_to(dest),
				}
			}
		}
    }
    
    fn clamp_paddles(&mut self) {
        let query = self.world.query_mut::<&mut Collider>().with::<&Paddle>();
		for (_, Collider(ref mut rect)) in query {
			rect.y = rect.y.clamp(SCREEN_RECT.top(), SCREEN_RECT.bottom() - rect.h);
		}
    }
    
    fn run_serve_timers(&mut self) {
        let query = self.world.query_mut::<(&mut BallState, &mut ServeTimer, &mut Velocity)>();
        for (_, (state, ServeTimer(ref mut timer), Velocity(ref mut vel))) in query {
            if let BallState::Idle = state { 
                if let TimerResult::Elapsed = timer.update() { 
                    let rnd_vec2 = vec2(rnd_sign(), rand::gen_range(-1.5, 1.5));
                    *vel = rnd_vec2.normalize() * BALL_SERVE_SPEED;
                    *state = BallState::Move; 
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
    
    fn despawn_title_text(&mut self) {
        let ids: Vec<_> = self.world
            .query_mut::<&Title>()
            .into_iter()
            .map(|(id, _)| id)
            .collect();
            
        for id in ids {
            if let Err(_) = self.world.despawn(id) { panic!() }
        }
    }
}

fn spawn_player_paddle(world: &mut World) {
    let position = vec2(PADDLE_WALL_GAP, SCREEN_RECT.center().y);
    let collider = rect_centered(position, PADDLE_SIZE, None);
    let player = (
        Player,
        Paddle,
        Collider(collider),
        Velocity(Vec2::ZERO),
		BallBouncer,
    );    
    world.spawn(player);
}

fn spawn_enemy_paddle(world: &mut World) {
    let position = vec2(SCREEN_RECT.right() - PADDLE_WALL_GAP, SCREEN_RECT.center().y);
    let collider = rect_centered(position, PADDLE_SIZE, None);
    let enemy = (
        Enemy,
        Paddle,
        Collider(collider),
        Velocity(Vec2::ZERO),
		BallBouncer,
    );    
    world.spawn(enemy);
}

fn spawn_ball(world: &mut World) {
    let collider = rect_centered(SCREEN_RECT.center(), BALL_SIZE, None);
    let ball = (
        Collider(collider),
        Velocity(Vec2::ZERO),
        BallState::Idle,
        ServeTimer(Timer::new(1.0, true)),
    );
    world.spawn(ball);
}

fn spawn_floor_and_ceiling(world: &mut World) {
	let Rect { x, y, w, h } = SCREEN_RECT;
	let ceiling = (
		Collider(Rect::new(x, y, w, 1.0)),
		BallBouncer,
	);
	let floor = (
		Collider(Rect::new(x, y + h, w, 1.0)),
		BallBouncer,
	);
	world.spawn_batch([ceiling, floor]);
}

fn spawn_title_text(world: &mut World) {    
    let Vec2 { x, y } = SCREEN_RECT.center();
    let title_text = (
        Title,
        Text {
            string: format!("Pong"),
            params: TextParams { x, y, size: 48, bg_color: Some(BLACK), ..Default::default() },
        }
    );
    world.spawn(title_text);
    
    let y = y + 34.0;
    let start_text = (
        Title,
        Text {
            string: format!("Spacebar to Start"),
            params: TextParams { x, y, size: 32, bg_color: Some(BLACK), ..Default::default() },
        },
    );
    world.spawn(start_text);
}