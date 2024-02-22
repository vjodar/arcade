use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,	
	pong_ecs::{
		components::*,
		Entity,			
	},
};

const BALL_SIZE: f32 = 14.0;
const BALL_SPAWN_X: f32 = (WINDOW_WIDTH - BALL_SIZE) * 0.5;
const BALL_SPAWN_Y: f32 = (WINDOW_HEIGHT - BALL_SIZE) * 0.5;
const BALL_COLOR: Color = WHITE;
const BALL_MIN_SPEED: f32 = 2.5 * FRAMERATE;
const BALL_MAX_SPEED: f32 = 3.0 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;

pub fn new_ball() -> Entity {
	let x = BALL_SPAWN_X;
	let y = BALL_SPAWN_Y;
	let w = BALL_SIZE;
	let h = BALL_SIZE;			
	
	let speed = rand::gen_range(BALL_MIN_SPEED, BALL_MAX_SPEED);
	
	return Entity {
		ball: Some(Ball),
		ball_state: Some(BallState::Idle {
			serve_timer: BALL_SERVE_TIMER,
		}),
		collider: Some(Rect::new(x, y, w, h)),
		speed: Some(speed),
		velocity: Some(vec2(0.0, 0.0)),
		color: Some(BALL_COLOR),
		..Default::default()
	}
}