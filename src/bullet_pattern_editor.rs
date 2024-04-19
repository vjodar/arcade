use macroquad::prelude::*;
use std::f32::consts::PI;
use crate::{
	SCREEN_RECT,
	get_virtual_mouse,
	utils::*,
	// shmup::*,
};

struct TestBullet {
	position: Vec2,
	velocity: Vec2,	
}

impl TestBullet {
	fn new(position: Vec2, velocity: Vec2) -> Self {
		Self { position, velocity }
	}
	
	fn update(&mut self) {
		self.position += self.velocity * Vec2::splat(get_frame_time());
	}
	
	fn draw(&self) {
		let Vec2 { x, y } = self.position;
		draw_circle(x, y, 6.0, WHITE);
	}
}

enum State {
	ChoosePattern,
	Idle,
}

pub struct BulletPatternEditor {
	state: State,
	
	current_pattern: usize,
	pattern_data: Vec<PatternData>,
	bullet_patterns: Vec<BulletPattern>,
	
	bullets: Vec<TestBullet>,
}

impl BulletPatternEditor {
	pub async fn new() -> Self {
		let pattern_data = vec![
			PatternData::new(),
			PatternData {
				position: vec2(0.0, 10.0),
				speed: 120.0,
				mode: TargetMode::Angle(0.0),
				loop_interval: 1.0,
				modifiers: vec![
					PatternModifier::Split { count: 5, angle: 0.3 * PI },
					PatternModifier::Split { count: 3, angle: 0.05 * PI },
				],
			}
		];
		
		let bullet_patterns = pattern_data.iter().map(|d| BulletPattern::new(d)).collect();
		
		Self {
			state: State::ChoosePattern,
			current_pattern: 0,
			pattern_data,
			bullet_patterns,
			bullets: Vec::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::ChoosePattern => {
				draw_text_aligned("Select Pattern", 200.0, 150.0, 32, TextAlign::Center);
				
				if is_key_pressed(KeyCode::Space) {
					self.current_pattern = 1;
					self.state = State::Idle;
				}
			}
			
			State::Idle => {
				let (mx, my) = get_virtual_mouse();
				let position = vec2(200.0, 150.0);
				let target = vec2(mx, my);
				
				let pattern = &mut self.bullet_patterns[self.current_pattern];
				self.bullets.append(&mut pattern.update(&position, &target));
				
				self.bullets.iter_mut().for_each(TestBullet::update);
				self.bullets.retain(|b| SCREEN_RECT.contains(b.position));
				self.bullets.iter().for_each(TestBullet::draw);
				
				draw_text_aligned(&self.bullets.len().to_string(), 0.0, 0.0, 32, TextAlign::TopLeft);
			}
		}
		
		None
	}
}

#[derive(Debug)]
pub enum PatternModifier {
	// Split a bullet into multiple bullets, each seperated by given angle.
	// Original bullet will remain if count is odd.
	Split { count: i32, angle: f32 },
	
	// Repeats the pattern so far for a given amount of times.
	Repeat { count: i32, interval: f32 },
	
	// Turns a bullet into a cluster of bullets
	Burst { count: i32, radius: f32 },
	
	// Turns a bullet into a circle of bullets surrounding original. 
	// If count it odd, original center bullet will be present, no center bullet if even.
	Circle { count: i32, radius: f32 },
}

/*
	pub struct Emitter {
		pub position: Vec2,
		pub mode: TargetMode,
		pub timer: Timer,
		pub speed: f32,
		// (position, angle) for each bullet 
		pub bullets: Vec<(Vec2, f32)>,
	}	
*/
impl PatternModifier {
	fn apply(&self, emitters: &mut Vec<Emitter>) {		
		match self {
			Self::Split { count, angle } => {
				// Split the bullets of each emitter into multiple and adjust their angle 
				for e in emitters.iter_mut() {
					let mut new_bullets = Vec::new();
					
					for bullet_data in e.bullets.iter() {
						let (pos, initial_angle) = *bullet_data;
						let initial_angle = {
							let a = initial_angle - (count / 2) as f32 * angle;
							match count % 2 == 0 {
								false => a,
								true => a + angle * 0.5,
							}
						};
						
						let f = |i: i32| (pos, initial_angle + angle * i as f32);
						new_bullets.append(&mut (0..*count).map(f).collect());
					}
					
					e.bullets = new_bullets;
				}
			},
			
			Self::Repeat { count, interval } => (),			
			Self::Burst { count, radius } => (),
			Self::Circle { count, radius } => (),
		};
	}
}

#[derive(Debug, Copy, Clone)]
enum TargetMode {
	Angle(f32),
	Player,
	Random,
}

// A Bullet Pattern starts as a single bullet with a given speed traveling at a given Optional
// angle or toward the player if None.
// From there, modifiers can be added to change the amount of bullets, spread, etc.
#[derive(Debug)]
pub struct PatternData {
	position: Vec2,		// Position relative center of enemy
	speed: f32,			// Movespeed
	mode: TargetMode,	// Fire bullet at given angle, angle to player, or random angle
	loop_interval: f32,	// Time in seconds between pattern repeats 
	modifiers: Vec<PatternModifier>
}

impl PatternData {
	fn new() -> Self {
		Self {
			position: Vec2::ZERO,
			speed: 60.0,
			mode: TargetMode::Angle(PI * 0.5),
			loop_interval: 1.0,
			modifiers: Vec::new(),
		}
	}
}

struct Emitter {
	pub position: Vec2,
	pub mode: TargetMode,
	pub timer: Timer,
	pub speed: f32,
	// (position, angle) for each bullet 
	pub bullets: Vec<(Vec2, f32)>,
}

impl Emitter {	
	pub fn emit(&self, position: &Vec2, target: &Vec2) -> Vec<TestBullet> {
		let position = *position + self.position;
		let speed = Vec2::splat(self.speed);
		let angle = match self.mode {
			TargetMode::Angle(a) => a,
			TargetMode::Player => (target.y - position.y).atan2(target.x - position.x),
			TargetMode::Random => rand::gen_range(0.0, 2.0 * PI),
		};
		
		self.bullets
			.iter()
			.map(|(p, a)| TestBullet::new(position + *p, Vec2::from_angle(angle + *a) * speed))
			.collect()
	}
}

pub struct BulletPattern {
	emitters: Vec<Emitter>,
}

impl BulletPattern {
	fn new(data: &PatternData) -> Self {
		let mut emitters = vec![
			Emitter {
				position: data.position,
				mode: data.mode,
				speed: data.speed,
				timer: Timer::new(data.loop_interval, true),
				bullets: vec![(Vec2::ZERO, 0.0)],
			},		
		];
		
		data.modifiers.iter().for_each(|m| m.apply(&mut emitters));
		
		Self { emitters }
	}
	
	fn update(&mut self, position: &Vec2, target: &Vec2) -> Vec<TestBullet> {	
		let mut new_bullets = Vec::new();
		for emitter in self.emitters.iter_mut() {
			if let TimerResult::Elapsed = emitter.timer.update() {
				new_bullets.append(&mut emitter.emit(position, target));
			}
		}
		new_bullets
	}
}