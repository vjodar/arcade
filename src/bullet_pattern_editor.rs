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
	ChooseEmitter,
	PreviewEmitter(usize),
}

pub struct BulletPatternEditor {
	state: State,	
	emitters: Vec<Emitter>,	
	bullets: Vec<TestBullet>,
}

impl BulletPatternEditor {
	pub async fn new() -> Self {
		let emitter_data = create_test_emitters();
		
		Self {
			state: State::ChooseEmitter,
			emitters: emitter_data.iter().map(|d| Emitter::new(d)).collect(),
			bullets: Vec::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		match self.state {
			State::ChooseEmitter => {
				draw_text_aligned("Select Pattern", 200.0, 150.0, 32, TextAlign::Center);
				
				if is_key_pressed(KeyCode::Space) {
					self.state = State::PreviewEmitter(0);
				}
			}
			
			State::PreviewEmitter(current_i) => {
				let (mx, my) = get_virtual_mouse();
				let position = vec2(200.0, 150.0);
				let target = vec2(mx, my);
				
				let emitter = &mut self.emitters[current_i];
				self.bullets.append(&mut emitter.update(&position, &target));
				
				self.bullets.iter_mut().for_each(TestBullet::update);
				self.bullets.retain(|b| SCREEN_RECT.contains(b.position));
				self.bullets.iter().for_each(TestBullet::draw);
				
				draw_text_aligned(&self.bullets.len().to_string(), 0.0, 0.0, 32, TextAlign::TopLeft);
			}
		}
		
		None
	}
}

#[derive(Copy, Clone)]
enum Aim {
	Angle(f32),
	Target,
	Random,
}

impl Aim {
	fn get_angle(&self, position: &Vec2, target: &Vec2) -> f32 {
		match self {
			Aim::Angle(a) => *a,
			Aim::Target => (target.y - position.y).atan2(target.x - position.x),
			Aim::Random => rand::gen_range(0.0, 2.0 * PI),
		}
	}
}

struct EmitterData {
	position: Vec2,		// Position relative to center of enemy
	aim: Aim,			// Aim shot at given angle / angle to player / random angle
	shot_count: i32,	// Number of shots (not bullets) per pattern 
	shot_interval: f32, // Time (sec) between shots
	loop_interval: f32,	// Time (sec) between pattern repeats 
	sweep_angle: f32,	// Angle which the shots will sweep across
	bullet_speed: Vec2,	// Bullet's movespeed (as Vec2 for convenience)
}

fn create_test_emitters() -> Vec<EmitterData> {
	vec![
		EmitterData {
			position: Vec2::ZERO,
			aim: Aim::Target,
			shot_count: 10,
			shot_interval: 0.01,
			loop_interval: 0.1,
			sweep_angle: PI,
			bullet_speed: Vec2::splat(120.0),
		},
		EmitterData::new(),
	]
}

impl EmitterData {
	fn new() -> Self {
		Self {
			position: Vec2::ZERO,
			aim: Aim::Angle(0.0),
			shot_count: 3,
			shot_interval: 0.25,
			loop_interval: 1.0,
			sweep_angle: 0.0,			
			bullet_speed: Vec2::splat(60.0),
		}
	}

	fn generate_bullet_data(&self) -> Vec<(Timer, Vec2, f32)> {
		let mut data = Vec::new();
	
		let shot_count = (self.shot_count - 1) as f32;
		let angle_inc = self.sweep_angle / shot_count;
		let initial_angle = -angle_inc * shot_count * 0.5;
		
		for i in 0..self.shot_count {
			let i = i as f32;
			data.push((
				Timer::new(i * self.shot_interval, true),
				self.position,
				initial_angle + angle_inc * i,
			))
		}
		
		data 
	}
}

enum EmitterState {
	Emit(f32),
	Cooldown,
}

struct Emitter {
	state: EmitterState,
	position: Vec2,
	aim: Aim,
	cooldown_timer: Timer,
	bullet_speed: Vec2,
	bullet_data: Vec<(Timer, Vec2, f32)>,
}

impl Emitter {	
	fn new(data: &EmitterData) -> Self {
		let mut cooldown_timer = Timer::new(data.loop_interval, true);
		cooldown_timer.elapse(); // Immediately elapse timer upon start
		
		Self {
			state: EmitterState::Cooldown,
			position: data.position,
			aim: data.aim,
			cooldown_timer,
			bullet_speed: data.bullet_speed,
			bullet_data: data.generate_bullet_data(),
		}
	}

	fn update(&mut self, position: &Vec2, target: &Vec2) -> Vec<TestBullet> {
		let mut bullets = Vec::new();
		
		match self.state {
			EmitterState::Emit(emit_angle) => {
				let position = *position + self.position;
				
				for (timer, pos, angle) in self.bullet_data.iter_mut() {			
					if let TimerResult::Elapsed = timer.update() {
						timer.stop();
						let vel = Vec2::from_angle(emit_angle + *angle) * self.bullet_speed;
						bullets.push(TestBullet::new(position + *pos, vel));
					}
				}
				
				if self.bullet_data.iter().all(|(timer, ..)| !timer.is_running()) {
					self.cooldown_timer.start();
					self.state = EmitterState::Cooldown;
				}
			},
			
			EmitterState::Cooldown => if let TimerResult::Elapsed = self.cooldown_timer.update() {
				self.bullet_data.iter_mut().for_each(|(timer, ..)| timer.start());
				self.state = EmitterState::Emit(self.aim.get_angle(position, target));
			},
		}

		bullets 
	}
}