use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH, WINDOW_HEIGHT, FRAMERATE,
	pong_ecs::{
		components::*,
		Entity,	
	},
};

const WIDTH: f32 = 10.0;
const HEIGHT: f32 = 50.0;
const COLOR: Color = WHITE;
const SPEED: f32 = 5.0 * FRAMERATE;

const PLAYER_SPAWN_X: f32 = 20.0;
const PLAYER_SPAWN_Y: f32 = (WINDOW_HEIGHT - HEIGHT) * 0.5;

const ENEMY_SPAWN_X: f32 = WINDOW_WIDTH - 20.0 - WIDTH;
const ENEMY_SPAWN_Y: f32 = (WINDOW_HEIGHT - HEIGHT) * 0.5;
const REFRESH_TARGET_RATE: f32 = 0.3;

pub fn new_player() -> Entity {
	return Entity {
		player: Some(Player),
		paddle: Some(Paddle),
		collider: Some(Rect::new(PLAYER_SPAWN_X, PLAYER_SPAWN_Y, WIDTH, HEIGHT)),
		speed: Some(SPEED),
		color: Some(COLOR),
		..Default::default()
	}
}

pub fn new_enemy() -> Entity {
	return Entity {
		enemy: Some(Enemy),
		paddle: Some(Paddle),
		collider: Some(Rect::new(ENEMY_SPAWN_X, ENEMY_SPAWN_Y, WIDTH, HEIGHT)),
		speed: Some(SPEED),
		color: Some(COLOR),
		enemy_state: Some(EnemyState::Idle),
		timer: Some(Timer { current: 0.0, limit: REFRESH_TARGET_RATE }),
		..Default::default()
	}
}