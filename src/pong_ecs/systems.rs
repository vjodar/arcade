use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	WINDOW_WIDTH,
	WINDOW_HEIGHT,
	utils::rnd_sign,
	pong_ecs::{
		Pong,
		State as GameState,
		components::*,
		Entity,
		ball::new_ball,
	}
};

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
		.map(|e| (e.collider.as_mut().unwrap(), e.speed.as_ref().unwrap()));
	
	for (collider, speed) in query {
		if is_key_down(KeyCode::Up) {
			collider.y -= speed * get_frame_time();
		}
		
		if is_key_down(KeyCode::Down) {
			collider.y += speed * get_frame_time();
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
			
			// No collision
			if c1.overlaps(&c2) == false { continue }
			
			// Resolve collision by pushing ball out of paddle, bounce ball away by matching
			// velocity's signum to that of the resolution delta
			let (ball, paddle, ball_vel, ball_speed) = if e1.ball.is_some() { 
				(c1, c2, e1.velocity.as_mut().unwrap(), e1.speed.as_ref().unwrap()) 
			} else { 
				(c2, c1, e2.velocity.as_mut().unwrap(), e2.speed.as_ref().unwrap()) 
			};
		
			let dl = paddle.left() - ball.right();
			let dr = paddle.right() - ball.left();
			let dt = paddle.top() - ball.bottom();
			let db = paddle.bottom() - ball.top();
			let smallest = [dl, dr, dt]
				.iter()
				.fold(db, |s, &e| if e * e < s * s {e} else {s});
			
			if smallest == dl || smallest == dr {					
				ball.x += smallest;	
				ball_vel.x = ball_vel.x.copysign(smallest);
			
				// Influence the angle of travel with the y-distance from paddle to ball 
				let adjust = (ball.center().y - paddle.center().y) * 3.0;
				ball_vel.y += adjust;
				let normalized = ball_vel.normalize();
				ball_vel.x = normalized.x * ball_speed;
				ball_vel.y = normalized.y * ball_speed;
				
			} else {
				ball.y += smallest;
				ball_vel.y = ball_vel.y.copysign(smallest);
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

pub fn ball_state_machine(entities: &mut Vec<Entity>) {
	let query = entities 
		.iter_mut()
		.filter(|e| e.ball_state.is_some())
		.map(|e| (
			e.ball_state.as_mut().unwrap(),
			e.timer.as_mut().unwrap(),
			e.speed.as_ref().unwrap(),
			e.velocity.as_mut().unwrap(),
			e.collider.as_mut().unwrap(),
		));
		
	for (state, timer, speed, velocity, collider) in query {
		match state {
			BallState::Idle => {			
				timer.current += get_frame_time();
				if timer.current > timer.limit {
					timer.current = 0.0;	
					
					let angle = rand::gen_range(-0.25 * PI, 0.25 * PI);					
					velocity.x = angle.cos() * speed * rnd_sign();
					velocity.y = angle.sin() * speed;
					
					*state = BallState::Move;
				}
			},
			
			BallState::Move => {
				let dt = get_frame_time();
				collider.x += velocity.x * dt;
				collider.y += velocity.y * dt;
			},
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

// Increase appropriate scoreboard's score upon ball crossing a goal
pub fn score_goal(entities: &mut Vec<Entity>) {
	let query = entities 
		.iter_mut()
		.filter(|e| e.ball.is_some())
		.map(|e| (e.collider.as_mut().unwrap(), &mut e.reset)); 
		
	let mut player_score_increase = 0;
	let mut enemy_score_increase = 0;
		
	for (collider, reset) in query {
		if collider.right() < 0.0 {
			enemy_score_increase += 1;
			*reset = Some(Reset);
			
		} else if collider.left() > WINDOW_WIDTH {
			player_score_increase += 1;
			*reset = Some(Reset);
		}
	}
	
	if player_score_increase > 0 {
		entities
			.iter_mut()
			.filter(|e| e.scoreboard.is_some() && e.player.is_some())
			.for_each(|s| increase_score(s, player_score_increase));
	}
	
	if enemy_score_increase > 0 {
		entities
			.iter_mut()
			.filter(|e| e.scoreboard.is_some() && e.enemy.is_some())
			.for_each(|s| increase_score(s, enemy_score_increase));
	}
}

// Increases the score and text of a scoreboard by given amount
fn increase_score(scoreboard: &mut Entity, amount: u32) {
	let score = scoreboard.score.as_mut().unwrap();
	let text = scoreboard.text.as_mut().unwrap();
	*score += amount; 
	*text = String::from(score.to_string());	
}

// Resets any ball entity with reset component
pub fn reset_balls(entities: &mut Vec<Entity>) {
	entities
		.iter_mut()
		.filter(|e| e.reset.is_some() && e.ball.is_some())
		.for_each(reset_ball);
}

// Sets the ball to the center of the screen, changes state to Idle, and zeros out velocity.
fn reset_ball(ball: &mut Entity) {
	let collider = ball.collider.as_mut().unwrap();
	collider.x = (WINDOW_WIDTH - collider.w) * 0.5;
	collider.y = (WINDOW_HEIGHT - collider.h) * 0.5;
	ball.ball_state = Some(BallState::Idle);
	ball.velocity = Some(Vec2::ZERO);
	ball.reset = None;
}

// Sets gameover_text and updates game's state upon a scoreboard reaching game_point
pub fn check_gameover(game: &mut Pong) {
	let query = game.entities 
		.iter()
		.filter(|e| e.scoreboard.is_some());
		
	for scoreboard in query {
		let score = scoreboard.score.unwrap();
		if score < game.game_point { continue }
		
		if let Some(Player) = scoreboard.player {
			game.gameover_text = String::from("You Win!");
		}
		
		if let Some(Enemy) = scoreboard.enemy {
			game.gameover_text = String::from("You Lose!");
		}
		
		game.state = GameState::Gameover;
		return;
	}
}

// Runs enemy paddles' timer. Upon reaching time limit, set to move state with new y_target.
pub fn run_enemy_target_timer(entities: &mut Vec<Entity>) {
	let ball_pos_and_vel: Vec<(Vec2, Vec2)> = entities
		.iter()
		.filter(|e| e.ball.is_some())
		.map(|e| (e.collider.unwrap().center(), e.velocity.unwrap()))
		.collect();	
	
	let query = entities 
		.iter_mut()
		.filter(|e| e.enemy.is_some() && e.paddle.is_some())
		.map(|e| (
			e.timer.as_mut().unwrap(),
			e.collider.as_mut().unwrap(),
			e.enemy_state.as_mut().unwrap(),
		));
		
	for (timer, collider, state) in query {		
		timer.current += get_frame_time();
		if timer.current > timer.limit {
			timer.current = 0.0;
			let y_target = predict_ball_pos(collider.center(), &ball_pos_and_vel);
			*state = EnemyState::Move { y_target };
		}
	}
}

// Selects the closest ball moving toward the paddle. Uses position and velocity to 
// predict where the paddle should move to intercept the ball with some added variance.
fn predict_ball_pos(enemy_pos: Vec2, ball_pos_and_vel: &Vec<(Vec2, Vec2)>) -> f32 {
	let closest_ball = ball_pos_and_vel
		.iter()
		.filter(|(_, vel)| vel.x > 0.0)
		.map(|(pos, vel)| (vec2(pos.x, pos.y), vec2(vel.x, vel.y)))
		.reduce(|(closest_pos, closest_vel), (ball_pos, ball_vel)| 
			if ball_pos.x > closest_pos.x {
				(ball_pos, ball_vel)
			} else {
				(closest_pos, closest_vel)
			}
		);

	match closest_ball {
		// No ball moving toward paddle, target center of screen 
		None => return WINDOW_HEIGHT * 0.5,
		
		// Predict ball's y-pos when it reaches paddle's x-position, add some variance
		Some((ball_pos, ball_vel)) => {
			let tx = (enemy_pos.x - ball_pos.x) / ball_vel.x;
			let dy = ball_vel.y * tx;
			let y_target = ball_pos.y + dy;
			let variance = ball_vel.y * 0.5;
			
			return y_target + rand::gen_range(-variance, variance);
		}
	}
}

pub fn enemy_state_machine(entities: &mut Vec<Entity>) {
	let query = entities 
		.iter_mut()
		.filter(|e| e.enemy_state.is_some())
		.map(|e| (
			e.enemy_state.as_mut().unwrap(),
			e.collider.as_mut().unwrap(),
			e.speed.as_ref().unwrap(),
		));
		
	for (state, collider, speed) in query {		
		match *state {
			EnemyState::Idle => (),
			
			EnemyState::Move { y_target } => {	
				let dist = y_target - collider.center().y;
				
				// Reached target, return to idle state 
				if dist == 0.0 {
					*state = EnemyState::Idle;
					return;
				}
				
				// Move to target, clamp to ensure paddle doesn't overshoot target
				let vy = speed * get_frame_time();
				let dy = dist.clamp(-vy, vy);
				collider.y += dy;
			},
		}
	}
}

// Spawns a new ball every 10 seconds
pub fn spawn_new_ball(entities: &mut Vec<Entity>) {
	let query = entities 
		.iter_mut()
		.filter(|e| e.spawner.is_some())
		.map(|e| e.timer.as_mut().unwrap());
		
	let mut new_ball_count = 0;
	
	for timer in query {
		timer.current += get_frame_time();
		if timer.current > timer.limit {
			timer.current = 0.0;
			new_ball_count += 1;
		}
	}
	
	for _ in 0 .. new_ball_count {
		entities.push(new_ball());
	}
}