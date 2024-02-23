use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	WINDOW_WIDTH,
	WINDOW_HEIGHT,
	utils::{
		rnd_sign,
	},
	pong_ecs::{
		components::*,
		Entity,
	}
};
	
// Moves entities' colliders based on velocity 
pub fn update_collider_position(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.collider.is_some() && e.velocity.is_some())
		.map(|e| (e.collider.as_mut().unwrap(), e.velocity.as_ref().unwrap()));
		
	for (collider, velocity) in query {
		let dt = get_frame_time();
		collider.x += velocity.x * dt;
		collider.y += velocity.y * dt;
	}
}

// Bounces ball entities off of ceilings and floors
pub fn bounce_off_walls(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.ball.is_some())
		.map(|e| (e.collider.as_mut().unwrap(), e.velocity.as_mut().unwrap()));
	
	for (collider, velocity) in query {		
		if collider.top() < 0.0 {
			collider.y = 0.0;
			velocity.y *= -1.0;
			
		} else if collider.bottom() > WINDOW_HEIGHT {
			collider.y = WINDOW_HEIGHT - collider.h;
			velocity.y *= -1.0;
		}
	}
}

// Draws entities' colliders to screen
pub fn draw_collider(entities: &Vec<Entity>) {
	let query = entities
		.iter()
		.filter(|e| e.collider.is_some() && e.color.is_some())
		.map(|e| (e.collider.unwrap(), e.color.unwrap()));
	
	for (collider, color) in query {
		let Rect { x, y, w, h } = collider;
		draw_rectangle(x, y, w, h, color);
	}	
}

// Updates player entities' collider based on keyboard input
pub fn handle_input(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.player.is_some() && e.paddle.is_some())
		.map(|e| (e.velocity.as_mut().unwrap(), e.speed.as_ref().unwrap()));
	
	for (velocity, speed) in query {
		velocity.y = 0.0;
		
		if is_key_down(KeyCode::Up) {
			velocity.y -= speed;
		}
		
		if is_key_down(KeyCode::Down) {
			velocity.y += speed;
		}
	}
}

// Resolves collisions between ball and paddle entities 
pub fn resolve_collisions(entities: &mut Vec<Entity>) {
	let mut query: Vec<&mut Entity> = entities 
		.iter_mut()
		.filter(|e| e.ball.is_some() || e.paddle.is_some())
		.collect();
		
	// Iterates through query, uses split_at_mut() to yeild all unique entity pairs 
	for i in 1 .. query.len() {
		let (left, right) = query.split_at_mut(i);
		let e1 = left.last_mut().unwrap();		
		for e2 in right {
			
			// Only resolve ball to paddle collisions 
			if e1.ball.is_some() && e2.ball.is_some() { continue }
			if e1.paddle.is_some() && e2.paddle.is_some() { continue }
			
			let c1 = e1.collider.as_mut().unwrap();
			let c2 = e2.collider.as_mut().unwrap();
			
			// If there's a collision, resolve by pushing ball out of paddle, then bounce
			// ball away by matching velocity's sign to that of then resolution directon.
			if c1.overlaps(&c2) {
				let (ball, paddle, ball_vel) = if e1.ball.is_some() { 
					(c1, c2, e1.velocity.as_mut().unwrap()) 
				} else { 
					(c2, c1, e2.velocity.as_mut().unwrap()) 
				};
			
				let dl = paddle.left() - ball.right();
				let dr = paddle.right() - ball.left();
				let dt = paddle.top() - ball.bottom();
				let db = paddle.bottom() - ball.top();
				let smallest = [dl, dr, dt]
					.iter()
					.fold(db, |s, &e| if e.abs() < s.abs() {e} else {s});
				
				if smallest == dl || smallest == dr {					
					ball.x += smallest;					
					ball_vel.x = ball_vel.x.copysign(smallest);
					
				} else {
					ball.y += smallest;
					ball_vel.y = ball_vel.y.copysign(smallest);
				}				
			}
		}
	}
}

// Clamp paddle's collider to within the screen 
pub fn clamp_paddles(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.paddle.is_some())
		.map(|e| e.collider.as_mut().unwrap());
		
	for collider in query {
		if collider.top() < 0.0 {
			collider.y = 0.0;
			
		} else if collider.bottom() > WINDOW_HEIGHT {
			collider.y = WINDOW_HEIGHT - collider.h;
		}
	}
}

// Runs the 'serve_timer' of any ball in the Idle BallState. 
// Once depleted, pick semi-random angle to move in, change BallState to Move.
pub fn run_serve_timer(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.ball.is_some())
		.filter(|e| matches!(e.ball_state, Some(BallState::Idle {..})))
		.map(|e| (
			e.ball_state.as_mut().unwrap(), 
			e.speed.as_ref().unwrap(),
			e.velocity.as_mut().unwrap(),
		));
		
	for (state, speed, velocity) in query {
		if let BallState::Idle { serve_timer } = state {
			*serve_timer -= get_frame_time();
			if *serve_timer < 0.0 {
				let angle = rand::gen_range(-0.25 * PI, 0.25 * PI);
				velocity.x = angle.cos() * speed * rnd_sign();
				velocity.y = angle.sin() * speed;
				*state = BallState::Move;
			}
		}
	}
}

// Draw (centered) Scoreboard text
pub fn draw_scoreboard(entities: &Vec<Entity>) {
	let query = entities 
		.iter()
		.filter(|e| e.scoreboard.is_some())
		.map(|e| (
			e.text.as_ref().unwrap(), 
			e.position.as_ref().unwrap(),
			e.size.unwrap(),
			e.color.unwrap(),
		));
		
	for (text, position, size, color) in query {		
		let offset = get_text_center(text, None, size as u16, 1.0, 0.0);
		draw_text(text, position.x - offset.x, position.y - offset.y, size, color);
	}
}

pub fn score_goal(entities: &mut Vec<Entity>) {
	let query = entities 
		.iter_mut()
		.filter(|e| e.ball.is_some());
		
	let mut player_score_increase = 0;
	let mut enemy_score_increase = 0;
		
	for ball in query {
		let collider = ball.collider.as_mut().unwrap();
		if collider.right() < 0.0 {
			enemy_score_increase += 1;
			ball.reset = Some(Reset);
			
		} else if collider.left() > WINDOW_WIDTH {
			player_score_increase += 1;
			ball.reset = Some(Reset);
		}
	}
	
	if player_score_increase > 0 {
		entities.iter_mut()
			.filter(|e| e.scoreboard.is_some() && e.player.is_some())
			.for_each(|s| increase_score(s, player_score_increase));
	}
	
	if enemy_score_increase > 0 {
		entities.iter_mut()
			.filter(|e| e.scoreboard.is_some() && e.enemy.is_some())
			.for_each(|s| increase_score(s, enemy_score_increase));
	}
}

fn increase_score(scoreboard: &mut Entity, increment: u32) {
	let score = scoreboard.score.as_mut().unwrap();
	let text = scoreboard.text.as_mut().unwrap();
	*score += increment; 
	*text = String::from(score.to_string());	
}

pub fn reset_balls(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.reset.is_some() && e.ball.is_some());
		
	for ball in query {
		let collider = ball.collider.as_mut().unwrap();
		collider.x = (WINDOW_WIDTH - collider.w) * 0.5;
		collider.y = (WINDOW_HEIGHT - collider.h) * 0.5;
		ball.ball_state = Some(BallState::Idle { serve_timer: 1.0 });
		ball.velocity = Some(vec2(0.0, 0.0));
		ball.reset = None;
	}
}