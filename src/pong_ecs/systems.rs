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

pub fn bounce_off_walls(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.ball.is_some())
		.map(|e| (e.collider.as_mut().unwrap(), e.velocity.as_mut().unwrap()));
	
	for (collider, velocity) in query {		
		if collider.left() < 0.0 {
			collider.x = 0.0;
			velocity.x *= -1.0;
			
		} else if collider.right() > WINDOW_WIDTH {
			collider.x = WINDOW_WIDTH - collider.w;
			velocity.x *= -1.0;
		}
		
		if collider.top() < 0.0 {
			collider.y = 0.0;
			velocity.y *= -1.0;
			
		} else if collider.bottom() > WINDOW_HEIGHT {
			collider.y = WINDOW_HEIGHT - collider.h;
			velocity.y *= -1.0;
		}
	}
}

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

pub fn handle_input(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.player.is_some())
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

pub fn resolve_collisions(entities: &mut Vec<Entity>) {
	let mut query: Vec<&mut Entity> = entities 
		.iter_mut()
		.filter(|e| e.collider.is_some())
		.collect();
		
	// Iterates through query, uses split_at_mut() to yeild all unique entity pairs 
	for i in 1 .. query.len() {
		let (left, right) = query.split_at_mut(i);
		let e1 = left.last_mut().unwrap();
		
		// Only resolve collisions if ball 
		if e1.ball.is_none() { continue }
		
		for e2 in right {
			let c1 = e1.collider.as_mut().unwrap();
			let c2 = e2.collider.as_ref().unwrap();
			let vel = e1.velocity.as_mut().unwrap();
			
			// Resolve collision to nearest side, update velocity sign to 'bounce away'
			if c1.overlaps(&c2) {				
				let dl = c2.left() - c1.right();
				let dr = c2.right() - c1.left();
				let dt = c2.top() - c1.bottom();
				let db = c2.bottom() - c1.top();
				let smallest = [dl, dr, dt]
					.iter()
					.fold(db, |s, &e| if e.abs() < s.abs() {e} else {s});
				
				if smallest == dl || smallest == dr {
					c1.x += smallest;
					vel.x = vel.x.copysign(smallest);
					
				} else {
					c1.y += smallest;
					vel.y = vel.y.copysign(smallest);
				}
				
			}
		}
	}
}

pub fn clamp_paddles(entities: &mut Vec<Entity>) {
	let query = entities
		.iter_mut()
		.filter(|e| e.player.is_some() || e.enemy.is_some())
		.map(|e| e.collider.as_mut().unwrap());
		
	for collider in query {
		if collider.top() < 0.0 {
			collider.y = 0.0;
			
		} else if collider.bottom() > WINDOW_HEIGHT {
			collider.y = WINDOW_HEIGHT - collider.h;
		}
	}
}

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