use macroquad::prelude::*;
use crate::{
	WINDOW_WIDTH,
	pong_ecs::{
		components::*,
		Entity,			
	},
};

const PLAYER_SCOREBOARD_X: f32 = WINDOW_WIDTH * 0.25;
const ENEMY_SCOREBOARD_X: f32 = WINDOW_WIDTH * 0.75;
const SCOREBOARD_Y: f32 = 50.0;
const FONT_SIZE: f32 = 50.0;
const COLOR: Color = WHITE;

pub fn new_player_scoreboard() -> Entity {	
	return Entity {
		player: Some(Player),
		scoreboard: Some(Scoreboard),
		position: Some(vec2(PLAYER_SCOREBOARD_X, SCOREBOARD_Y)),
		score: Some(0),
		text: Some(String::from("0")),
		color: Some(COLOR),
		size: Some(FONT_SIZE),
		..Default::default()
	}
}

pub fn new_enemy_scoreboard() -> Entity {	
	return Entity {
		enemy: Some(Enemy),
		scoreboard: Some(Scoreboard),
		position: Some(vec2(ENEMY_SCOREBOARD_X, SCOREBOARD_Y)),
		score: Some(0),
		text: Some(String::from("0")),
		color: Some(COLOR),
		size: Some(FONT_SIZE),
		..Default::default()
	}
}