use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	breakout_ecs::{
		components::*,
	}
};

const BALL_SERVE_X: f32 = WINDOW_WIDTH * 0.5;
const BALL_SERVE_Y: f32 = WINDOW_HEIGHT * 0.5;
const BALL_SIZE: f32 = 12.;
const BALL_SPEED: f32 = 4. * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;

pub struct Ball {
	pub state: BallState,
	pub collider: Rect,
	pub velocity: Vec2,
	pub speed: f32,
}

impl Ball {
	pub fn new() -> Self {
		let state = BallState::Serve(Timer { 
			current: 0.0,
			limit: BALL_SERVE_TIMER,
		});
		
		let x = BALL_SERVE_X - BALL_SIZE * 0.5;
		let y = BALL_SERVE_Y - BALL_SIZE * 0.5;
		let collider = Rect::new(x, y, BALL_SIZE, BALL_SIZE);
		
		let speed = BALL_SPEED;
		
		let angle = rand::gen_range(1.1 * PI, 1.9 * PI);
		let vx = angle.cos() * speed;
		let vy = angle.sin() * speed;
		let velocity = vec2(vx, vy);
		
		return Self {
			state,
			collider,
			velocity,
			speed,
		}
	}
}