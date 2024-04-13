use macroquad::prelude::*;
use crate::sprite::*;

const SPAWN_POSITION: Vec2 = vec2(200.0, 150.0);
const SPEED: f32 = 60.0 * 2.0;

pub struct Player {
	bounds: Rect,
	pub hitbox: Rect,
	sprite: Sprite,
}

impl Player {
	pub fn new() -> Self {			
		Self {
			bounds: {
				let (w, h) = (30.0, 25.0);
				let Vec2 { x, y } = SPAWN_POSITION;
				Rect::new(x - w * 0.5, y - h * 0.5, w, h)
			},
			hitbox: {
				let size = 10.0;
				let Vec2 { x, y } = SPAWN_POSITION;
				Rect::new(x - size * 0.5, y - size * 0.5, size, size)
			},
			sprite: Sprite::definitions().remove("shmup_player").unwrap(),
		}
	}
	
	pub fn update_position(&mut self) {
		let (mut vx, mut vy) = (0.0, 0.0);
		let speed = SPEED * get_frame_time();
		if is_key_down(KeyCode::Left) { vx -= 1.0; }
		if is_key_down(KeyCode::Right) { vx += 1.0; }
		if is_key_down(KeyCode::Up) { vy -= 1.0; }
		if is_key_down(KeyCode::Down) { vy += 1.0; }
		if vx == 0.0 && vy == 0.0 { return }
		let velocity = vec2(vx, vy).normalize_or_zero() * vec2(speed, speed);
		self.bounds.x += velocity.x;
		self.bounds.y += velocity.y;
		
		let (bx, by) = (&mut self.bounds.x, &mut self.bounds.y);
		*bx = bx.clamp(0.0, 400.0 - self.bounds.w);
		*by = by.clamp(0.0, 300.0 - self.bounds.h);			
		let Vec2 { x: dx, y: dy } = self.bounds.center() - self.hitbox.center();
		self.hitbox.x += dx;
		self.hitbox.y += dy;
	}
	
	pub fn draw(&self) {			
		self.sprite.draw(self.bounds.center());
		
		// Test collision boxes
		let Rect { x, y, w, h } = self.hitbox;
		draw_rectangle_lines(x, y, w, h, 2.0, PINK);
		// let Rect { x, y, w, h } = self.bounds;
		// draw_rectangle_lines(x, y, w, h, 2.0, PINK);
	}
}