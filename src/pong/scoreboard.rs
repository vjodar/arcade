use macroquad::prelude::*;

pub struct Scoreboard {
	position: Vec2,
	score: i32,
	text: String,
}

impl Scoreboard {
	pub fn new(x: f32, y: f32) -> Self {
		Self {
			position: Vec2::new(x, y),
			score: 0,
			text: String::from("0"),
		}
	}
	
	pub fn draw(&self) {
		let Vec2 { x, y } = self.position;
		draw_text(&self.text, x, y, 50.0, WHITE);
	}
	
	pub fn increase(&mut self) {
		self.score += 1;
		self.text = self.score.to_string();
	}
	
	pub fn get_score(&self) -> i32 {
		return self.score;
	}
}