use macroquad::prelude::*;
use crate::{
	WINDOW_HEIGHT, FRAMERATE,
	pong_ecs::{
		components::*,
		Entity,			
	},
};

const PLAYER_WIDTH: f32 = 10.0;
const PLAYER_HEIGHT: f32 = 50.0;
const PLAYER_SPAWN_X: f32 = 20.0;
const PLAYER_SPAWN_Y: f32 = (WINDOW_HEIGHT - PLAYER_HEIGHT) * 0.5;
const PLAYER_COLOR: Color = WHITE;
const PLAYER_SPEED: f32 = 5.0 * FRAMERATE;

pub fn new_player_paddle() -> Entity {
	let x = PLAYER_SPAWN_X;
	let y = PLAYER_SPAWN_Y;
	let w = PLAYER_WIDTH;
	let h = PLAYER_HEIGHT;
	
	return Entity {
		player: Some(Player),
		paddle: Some(Paddle),
		collider: Some(Rect::new(x, y, w, h)),
		speed: Some(PLAYER_SPEED),
		velocity: Some(vec2(0.0, 0.0)),
		color: Some(PLAYER_COLOR),
		..Default::default()
	}
}

pub fn new_enemy_paddle() -> Entity {
	
	return Entity {
		..Default::default()
	}
}