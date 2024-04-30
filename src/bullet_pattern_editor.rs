use macroquad::prelude::*;
use std::{
	f32::consts::PI,
	io,
	fs,
};
use crate::{
	SCREEN_RECT,
	get_virtual_mouse,
	utils::*,
	utils::TextParams,
	shmup::{
		emitter_definitions,
	},	
};

// For visual guides when editing 
const COLOR: Color = Color::new(0.00, 0.62, 0.18, 0.5);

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
		draw_circle(x, y, 6.0, BLACK);
		draw_circle(x, y, 5.0, WHITE);
	}
}

enum State {
	SelectProperty,
	EditPosition,
	EditAim,
	EditShotCount,
	EditShotInterval,
	EditLoopInterval,
	EditSweepAngle,
	EditBulletSpeed,
	EditBulletSplit,
}

pub struct BulletPatternEditor {
	state: State,
	emitter_data: Vec<EmitterData>,
	emitters: Vec<Emitter>,	
	bullets: Vec<TestBullet>,
	current_i: usize,
	menu_hidden: bool,
}

impl BulletPatternEditor {
	pub async fn new() -> Self {
		let emitter_data = match emitter_definitions::DATA.len() {
			0 => vec![EmitterData::new()],
			_ => emitter_definitions::DATA.to_vec(),
		};
		let emitters = emitter_data.iter().map(|d| Emitter::new(d)).collect(); 
		
		Self {
			state: State::SelectProperty,
			emitter_data,
			emitters,
			bullets: Vec::new(),
			current_i: 0,
			menu_hidden: false,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		// Update and draw the emitter and bullets to preview bullet pattern.
		// Mouse will be the target for Aim::Target variants.
		let (mx, my) = get_virtual_mouse();
		let enemy_position = SCREEN_RECT.center();
		let target = vec2(mx, my);
		
		let emitter = &mut self.emitters[self.current_i];
		self.bullets.append(&mut emitter.update(&enemy_position, &target));
		
		self.bullets.iter_mut().for_each(TestBullet::update);
		self.bullets.retain(|b| SCREEN_RECT.contains(b.position));		
		self.bullets.iter().for_each(TestBullet::draw);
		
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export(&self.emitter_data) { panic!("{e}") }
		}
		
		if is_key_pressed(KeyCode::H) {
			self.menu_hidden = !self.menu_hidden;
		}
		
		match self.state {			
			State::SelectProperty => {				
				if is_key_pressed(KeyCode::Right) {
					self.bullets.clear();		
					self.emitters[self.current_i].reset();
					
					self.current_i = match self.current_i == self.emitters.len() - 1 {
						true => 0,
						false => self.current_i + 1,
					};
				} 
				
				if is_key_pressed(KeyCode::Left) {
					self.bullets.clear();		
					self.emitters[self.current_i].reset();
					
					self.current_i = match self.current_i == 0 {
						true => self.emitters.len() - 1,
						false => self.current_i - 1,
					};
				}
				
				if is_key_pressed(KeyCode::N) {
					self.bullets.clear();		
					self.emitters[self.current_i].reset();
					
					let new_data = EmitterData::new();
					self.emitters.push(Emitter::new(&new_data));
					self.emitter_data.push(new_data);
					
					self.current_i = self.emitters.len() - 1;
				}
				
				if is_key_pressed(KeyCode::Key1) { self.state = State::EditPosition; }
				if is_key_pressed(KeyCode::Key2) { self.state = State::EditAim; }
				if is_key_pressed(KeyCode::Key3) { self.state = State::EditShotCount; }
				if is_key_pressed(KeyCode::Key4) { self.state = State::EditShotInterval; }
				if is_key_pressed(KeyCode::Key5) { self.state = State::EditLoopInterval; }
				if is_key_pressed(KeyCode::Key6) { self.state = State::EditSweepAngle; }
				if is_key_pressed(KeyCode::Key7) { self.state = State::EditBulletSpeed; }
				if is_key_pressed(KeyCode::Key8) { self.state = State::EditBulletSplit; }
			},
			
			State::EditPosition => {
				let data = &mut self.emitter_data[self.current_i];
				
				let new_pos = if is_mouse_button_pressed(MouseButton::Left) {
					Some(target - enemy_position)
				} else if is_key_pressed(KeyCode::Left) {
					Some(data.position + vec2(-1.0, 0.0))
				}  else if is_key_pressed(KeyCode::Right) {
					Some(data.position + vec2(1.0, 0.0))
				}  else if is_key_pressed(KeyCode::Up) {
					Some(data.position + vec2(0.0, -1.0))
				}  else if is_key_pressed(KeyCode::Down) {
					Some(data.position + vec2(0.0, 1.0))
				} else {
					None
				};
				
				if let Some(pos) = new_pos {					
					data.position = pos;
					self.emitters[self.current_i] = Emitter::new(data);
					self.bullets.clear();					
				}
				
				// Draw some visual aides
				let pos = data.position + enemy_position;
				draw_line(enemy_position.x, enemy_position.y, target.x, target.y, 1.0, COLOR);
				draw_line(pos.x, 0.0, pos.x, 300.0, 1.0, COLOR);
				draw_line(0.0, pos.y, 400.0, pos.y, 1.0, COLOR);
			},
			
			State::EditAim => {	
				let data = &mut self.emitter_data[self.current_i];
				let mut rebuild_emitter = false;
				
				if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Down) {
					data.aim = match data.aim {
						Aim::Target => Aim::Angle(0.0),
						Aim::Angle(..) => Aim::Target,
					};
					
					rebuild_emitter = true;
				}
				
				if let Aim::Angle(ref mut angle) = data.aim {
					let (mx, my) = get_virtual_mouse();
					let Vec2 { x, y } = enemy_position + data.position;
					draw_line(mx, my, x, y, 1.0, COLOR);
					
					if is_mouse_button_pressed(MouseButton::Left) {
						*angle = f32::atan2(my - y, mx - x);
						rebuild_emitter = true;
					}
				}	
				
				if rebuild_emitter {
					self.emitters[self.current_i] = Emitter::new(data);
					self.bullets.clear();					
				}
			},
			
			State::EditShotCount => {
			},
			
			State::EditShotInterval => {
			},
			
			State::EditLoopInterval => {
			},
			
			State::EditSweepAngle => {
			},
			
			State::EditBulletSpeed => {
			},
			
			State::EditBulletSplit => {
			},			
		}
		
		// Return to SelectProperty state at any time with Q
		if is_key_pressed(KeyCode::Q) { 
			self.state = State::SelectProperty; 
		}
		
		if !self.menu_hidden {
			let y = |i: u16| (i * 12) as f32 + 4.0;
			let x = 200.0;
			let bg_color = Some(BLACK);
			let data = &self.emitter_data[self.current_i];
			
			match self.state {
				State::SelectProperty => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},
				
				State::EditPosition => {
					let t1 = format!("Click to position emitter");
					let t2 = format!("(q) back");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
				},
				
				State::EditAim => {
					let t1 = format!("(up/down) Change Aim type");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					if let Aim::Angle(_) = data.aim {
						let t2 = format!("Click to set Aim Angle");
						let t3 = format!("(<-/->) Adjust Aim Angle (q) back");
						text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });						
						text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });						
					}
				},
				
				State::EditShotCount => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},
				
				State::EditShotInterval => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},
				
				State::EditLoopInterval => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},
				
				State::EditSweepAngle => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},
				
				State::EditBulletSpeed => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},
				
				State::EditBulletSplit => {
					let t1 = format!("(1) pos, (2) aim, (3) s.count (4) s.interval");
					let t2 = format!("(5) l.interval, (6) s.angle, (7) b.speed 8) b.split");
					let t3 = format!("(<-/->) next (n) new emitter (h) hide menu (p) play");
					text_ex(&t1, TextParams { x, y: y(0), bg_color, ..Default::default() });
					text_ex(&t2, TextParams { x, y: y(1), bg_color, ..Default::default() });
					text_ex(&t3, TextParams { x, y: y(2), bg_color, ..Default::default() });
				},				
			}		
			
			let bullet_count = self.bullets.len().to_string();
			let align = TextAlign::TopLeft;
			let t1 = format!("Bullets: {bullet_count}");
			let t2 = format!("FPS: {}", get_fps());
			let t3 = format!("Emitter #{}", self.current_i);
			text_ex(&t1, TextParams { y: y(3), align, bg_color, ..Default::default()});
			text_ex(&t2, TextParams { y: y(4), align, bg_color, ..Default::default()});
			text_ex(&t3, TextParams { y: y(5), align, bg_color, ..Default::default()});
			
			let align = TextAlign::TopRight;
			let x = 400.0;
			let t1 = format!("position: {:?}", data.position);
			let t2 = format!("aim: {:?}", data.aim);
			let t3 = format!("shot_count: {:?}", data.shot_count);
			let t4 = format!("shot_interval: {:?}", data.shot_interval);
			let t5 = format!("loop_interval: {:?}", data.loop_interval);
			let t6 = format!("sweep_angle: {:?}", data.sweep_angle);
			let t7 = format!("bullet_speed: {:?}", data.bullet_speed);
			let t8 = format!("bullet_split: {:?}", data.bullet_split);
			text_ex(&t1, TextParams { x, y: y(3), align, bg_color, ..Default::default()});
			text_ex(&t2, TextParams { x, y: y(4), align, bg_color, ..Default::default()});
			text_ex(&t3, TextParams { x, y: y(5), align, bg_color, ..Default::default()});
			text_ex(&t4, TextParams { x, y: y(6), align, bg_color, ..Default::default()});
			text_ex(&t5, TextParams { x, y: y(7), align, bg_color, ..Default::default()});
			text_ex(&t6, TextParams { x, y: y(8), align, bg_color, ..Default::default()});
			text_ex(&t7, TextParams { x, y: y(9), align, bg_color, ..Default::default()});
			text_ex(&t8, TextParams { x, y: y(10), align, bg_color, ..Default::default()});
		}
		
		None
	}
}

#[derive(Copy, Clone, Debug)]
pub enum Aim {
	Angle(f32),
	Target,
}

impl Aim {
	fn get_angle(&self, position: &Vec2, target: &Vec2) -> f32 {
		match self {
			Aim::Angle(a) => *a,
			Aim::Target => (target.y - position.y).atan2(target.x - position.x),
		}
	}
}

#[derive(Debug, Clone)]
pub enum BulletSplit {
	// Splits each bullet into a Spreadshot of bullets evenly distributed along a given angle 
	Spread { count: i32, angle: f32 },
	
	// Splits each bullet into a Circle of bullets of given radius.
	// Circle will have a center bullet when count is odd, and no center bullet when even.
	Circle { count: i32, radius: f32 },
	
	// Splits each bullet into a Buckshot, randomly distributed within given radius.
	Burst { count: i32, radius: f32 },
	
	// Easier than Option<BulletSplit>
	None,
}

impl BulletSplit {
	fn new_spread() -> Self {
		Self::Spread { count: 3, angle: PI * 0.25 }
	}
	
	fn new_circle() -> Self {
		Self::Circle { count: 5, radius: 30.0 }
	}
	
	fn new_burst() -> Self {
		Self::Burst { count: 5, radius: 30.0 }
	}
}

#[derive(Debug, Clone)]
pub struct EmitterData {
	pub position: Vec2,				// Position relative to center of enemy
	pub aim: Aim,					// Aim shot at given angle / angle to player
	pub shot_count: i32,			// Number of shots (not bullets) per pattern 
	pub shot_interval: f32, 		// Time (sec) between shots
	pub loop_interval: f32,			// Time (sec) between pattern repeats 
	pub sweep_angle: f32,			// Angle which the shots will sweep across
	pub bullet_speed: Vec2,			// Bullet's movespeed (as Vec2 for convenience)
	pub bullet_split: BulletSplit,	// Bullet modifiers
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
			bullet_split: BulletSplit::None,
		}
	}

	fn generate_bullet_data(&self) -> Vec<(Timer, Vec2, f32)> {
		let mut data = Vec::new();
		
		let spread_evenly = |count: i32, angle: f32| {
			if count == 1 { return (0.0, 0.0) }
			let count = (count - 1) as f32;
			let angle_increment = angle / count;
			let initial_angle = -angle_increment * count * 0.5;
			(initial_angle, angle_increment)
		};
	
		let (initial_angle, angle_increment) = spread_evenly(self.shot_count, self.sweep_angle);
		
		for i in 0..self.shot_count {
			let i = i as f32;
			data.push((
				Timer::new(i * self.shot_interval, true),
				self.position,
				initial_angle + angle_increment * i,
			))
		}
		
		match self.bullet_split {
			BulletSplit::Spread { count, angle } => {
				let (initial_angle, angle_increment) = spread_evenly(count, angle);
				let mut new_data = Vec::with_capacity(data.len() * count as usize);					
				for (timer, pos, b_angle) in data.iter() {
					for i in 0..count {
						let new_angle = *b_angle + initial_angle + angle_increment * i as f32; 
						new_data.push((*timer,	*pos, new_angle));
					}
				}				
				new_data 
			},
			
			BulletSplit::Circle { count, radius } => {
				if count < 1 { return data }
				
				let is_odd = count % 2 != 0;
				let count = if is_odd { count - 1 } else { count };
				let (initial_angle, angle_increment) = spread_evenly(count + 1, 2.0 * PI);
				let mut new_data = Vec::with_capacity(data.len() * count as usize);				
				for (timer, pos, b_angle) in data.iter() {
					for i in 0..count {
						let a = *b_angle + initial_angle + angle_increment * i as f32;
						let offset = Vec2::from_angle(a) * Vec2::splat(radius);
						new_data.push((*timer, *pos + offset, *b_angle));
					}
				}
				
				// If count is odd, add back original bullet as circle's center
				if is_odd {
					new_data.append(&mut data);
				}
				new_data
			},
			
			BulletSplit::Burst { count, radius } => {
				let mut new_data = Vec::with_capacity(data.len() * count as usize);				
				for (timer, pos, b_angle) in data.iter() {
					for _ in 0..count {
						let dist = rand::gen_range(-radius, radius);
						let angle = rand::gen_range(0.0, 2.0 * PI);
						let offset = Vec2::from_angle(angle) * Vec2::splat(dist);
						new_data.push((*timer, *pos + offset, *b_angle));
					}
				}				
				new_data
			},
			
			BulletSplit::None => data,
		}
	}
}

enum EmitterState {
	Emit(f32),
	Cooldown,
}

struct Emitter {
	state: EmitterState,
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
				for (timer, pos, angle) in self.bullet_data.iter_mut() {			
					if let TimerResult::Elapsed = timer.update() {
						timer.stop();
						let vel = Vec2::from_angle(emit_angle + *angle) * self.bullet_speed;
						bullets.push(TestBullet::new(*position + *pos, vel));
					}
				}
				
				if self.bullet_data.iter().all(|(timer, ..)| !timer.is_running()) {
					self.cooldown_timer.reset();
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
	
	fn reset(&mut self) {
		self.cooldown_timer.elapse();
		self.bullet_data.iter_mut().for_each(|(timer, ..)| timer.reset());
		self.state = EmitterState::Cooldown;
	}
}

fn export(emitter_data: &Vec<EmitterData>) -> io::Result<()> {
	let contents = format!(
"use macroquad::math::vec2;
use crate::bullet_pattern_editor::{{
	EmitterData,
	Aim::*,
	BulletSplit::*,
}};

pub const DATA: [EmitterData; {}] = {:#?};", emitter_data.len(), emitter_data
	);
	
	let contents = contents.replace("Vec2", "vec2");
	fs::write("src/shmup/emitter_definitions.rs", contents)?;
	println!("emitter_definitions.rs saved successfully!");
	Ok(())
}