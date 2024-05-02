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

enum EditBulletSplitState {
	ChooseSplit,
	EditCount,
	EditSpread,
	EditRadius,
}

enum State {
	SelectEmitter,
	EditPosition,
	EditAim,
	EditShotCount,
	EditShotInterval,
	EditLoopInterval,
	EditSweepAngle,
	EditBulletSpeed,
	EditBulletSplit(EditBulletSplitState),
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
			state: State::SelectEmitter,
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
			self.state = State::SelectEmitter;
		}
		
		if is_key_pressed(KeyCode::H) {
			self.menu_hidden = !self.menu_hidden;
		}
		
		if is_key_pressed(KeyCode::Q) { self.state = State::SelectEmitter; }
		if is_key_pressed(KeyCode::Key1) { self.state = State::EditPosition; }
		if is_key_pressed(KeyCode::Key2) { self.state = State::EditAim; }
		if is_key_pressed(KeyCode::Key3) { self.state = State::EditShotCount; }
		if is_key_pressed(KeyCode::Key4) { self.state = State::EditShotInterval; }
		if is_key_pressed(KeyCode::Key5) { self.state = State::EditLoopInterval; }
		if is_key_pressed(KeyCode::Key6) { self.state = State::EditSweepAngle; }
		if is_key_pressed(KeyCode::Key7) { self.state = State::EditBulletSpeed; }
		if is_key_pressed(KeyCode::Key8) { 
			self.state = State::EditBulletSplit(EditBulletSplitState::ChooseSplit); 
		}
		
		let rebuild_current_emitter = match self.state {
			State::SelectEmitter => {				
				if is_key_pressed(KeyCode::A) {
					self.bullets.clear();		
					self.emitters[self.current_i].reset();
					
					self.current_i = match self.current_i == self.emitters.len() - 1 {
						true => 0,
						false => self.current_i + 1,
					};
				} 
				
				if is_key_pressed(KeyCode::D) {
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
				
				false
			},
			
			State::EditPosition => {
				let data = &mut self.emitter_data[self.current_i];				
				let new_pos = if is_mouse_button_pressed(MouseButton::Left) {
					Some(target - enemy_position)
				} else if is_key_pressed(KeyCode::A) {
					Some(data.position + vec2(-1.0, 0.0))
				}  else if is_key_pressed(KeyCode::D) {
					Some(data.position + vec2(1.0, 0.0))
				}  else if is_key_pressed(KeyCode::W) {
					Some(data.position + vec2(0.0, -1.0))
				}  else if is_key_pressed(KeyCode::S) {
					Some(data.position + vec2(0.0, 1.0))
				} else {
					None
				};
				
				// Draw some visual aides
				let pos = data.position + enemy_position;
				draw_line(enemy_position.x, enemy_position.y, target.x, target.y, 1.0, COLOR);
				draw_line(pos.x, 0.0, pos.x, 300.0, 1.0, COLOR);
				draw_line(0.0, pos.y, 400.0, pos.y, 1.0, COLOR);
				
				if let Some(pos) = new_pos {					
					data.position = pos;
					true 
				} else {
					false 
				}
			},
			
			State::EditAim => {
				self.draw_bullet_trajectory(enemy_position, target);
				
				let data = &mut self.emitter_data[self.current_i];
				let mut rebuild_emitter = false;
				
				if is_key_pressed(KeyCode::W) {
					data.aim = match data.aim {
						Aim::Target => Aim::Angle(0.0),
						Aim::Angle(..) => Aim::Target,
					};
					
					rebuild_emitter = true;
				}
				
				if let Aim::Angle(ref mut angle) = data.aim {
					let (mx, my) = get_virtual_mouse();
					let Vec2 { x, y } = enemy_position + data.position;					
					if is_mouse_button_pressed(MouseButton::Left) {
						*angle = f32::atan2(my - y, mx - x);
						rebuild_emitter = true;
					}
				}	
				
				rebuild_emitter 
			},
			
			State::EditShotCount => match get_scroll() {
				Some(inc) => {
					let shot_count = &mut self.emitter_data[self.current_i].shot_count;
					*shot_count = (*shot_count + inc as i32).max(1);
					true 
				},
				None => false,
			},
			
			State::EditShotInterval => match get_scroll() {
				Some(inc) => {
					let shot_interval = &mut self.emitter_data[self.current_i].shot_interval;
					*shot_interval = (*shot_interval + inc * 0.01).max(0.0);
					true 
				},
				None => false,
			},
			
			State::EditLoopInterval => match get_scroll() {
				Some(inc) => {
					let loop_interval = &mut self.emitter_data[self.current_i].loop_interval;
					*loop_interval = (*loop_interval + inc * 0.01).max(0.0);
					true 
				},
				None => false,
			},
			
			State::EditSweepAngle => {
				self.draw_bullet_trajectory(enemy_position, target);
				
				let sweep_angle = &mut self.emitter_data[self.current_i].sweep_angle;				
				match get_scroll() {
					None => false,
					Some(inc) => {
						*sweep_angle += inc * 0.01 * PI;
						true 
					},
				}
			},
			
			State::EditBulletSpeed => match get_scroll() {
				Some(inc) => {
					let bullet_speed = &mut self.emitter_data[self.current_i].bullet_speed;
					let speed = (bullet_speed.x + inc * 0.1).max(0.01);
					*bullet_speed = Vec2::splat(speed);
					true 
				},
				None => false,
			},
			
			State::EditBulletSplit(ref mut substate) => {				
				let bullet_split = &mut self.emitter_data[self.current_i].bullet_split;
				let btn_pressed = is_key_pressed(KeyCode::W);
				let scroll = get_scroll();				
				use EditBulletSplitState as S;
				use BulletSplit as B;
				
				if btn_pressed {
					match (&substate, &bullet_split) {
						(S::ChooseSplit, B::None)  => (),
						(S::ChooseSplit, _) => *substate = S::EditCount,
						(S::EditCount, B::Spread {..}) => *substate = S::EditSpread,
						(S::EditSpread, B::Spread {..}) => *substate = S::ChooseSplit,
						(S::EditCount, _) => *substate = S::EditRadius,
						(S::EditRadius, _) => *substate = S::ChooseSplit,
						_ => panic!(),
					}
				}
				
				if let Some(inc) = scroll {
					let inc_int = inc as i32;
					
					match *substate {
						S::ChooseSplit => *bullet_split = match (&bullet_split, inc > 0.0) {
							(B::None, true) => B::new_burst(),
							(B::None, false) => B::new_spread(),
							(B::Spread {..}, true) => B::None,
							(B::Spread {..}, false) => B::new_circle(),
							(B::Circle {..}, true) => B::new_spread(),
							(B::Circle {..}, false) => B::new_burst(),
							(B::Burst {..}, true) => B::new_circle(),
							(B::Burst {..}, false) => B::None,
						},
						
						S::EditCount => match *bullet_split {
							B::None => (),
							B::Spread { ref mut count, .. } => *count = (*count + inc_int).max(1),
							B::Circle { ref mut count, .. } => *count = (*count + inc_int).max(1),
							B::Burst { ref mut count, .. } => *count = (*count + inc_int).max(1),
						},
						
						S::EditSpread => if let B::Spread { ref mut angle, .. } = *bullet_split {
							*angle += inc * 0.01 * PI;
						},
						
						S::EditRadius => match *bullet_split {
							B::Circle { ref mut radius, .. } => *radius = (*radius + inc).max(0.1),
							B::Burst { ref mut radius, .. } => *radius = (*radius + inc).max(0.1),
							_ => (),
						},
					}
				}
				
				self.draw_bullet_trajectory(enemy_position, target);
				
				btn_pressed || scroll.is_some()				
			},
		};
		
		if rebuild_current_emitter {
			self.emitters[self.current_i] = Emitter::new(&self.emitter_data[self.current_i]);
			self.bullets.clear();
		}
		
		if !self.menu_hidden {
			let y = |i: usize| (i * 12) as f32 + 4.0;
			let x = 200.0;
			let bg_color = Some(BLACK);
			let data = &self.emitter_data[self.current_i];			
			let texts = match self.state {
				State::SelectEmitter => [
					"(1 - 8) Select Property To Edit",
					"(A/D) next emitter (N) new emitter (H) hide menu", 
					"",			
				],				
				State::EditPosition => [
					"Click to position emitter",			
					"(WASD) Adjust",
					"(Q) back", 
				],
				State::EditAim => [
					"(W) Change Aim type",
					if let Aim::Angle(_) = data.aim { "Click to set Aim Angle" } else { "" },
					"(Q) back",
				],
				State::EditShotCount => [
					"(Scroll Wheel) increase/decrease shot count by 1",
					"Hold (shift) for x10 adjustment",
					"(Q) back",
				],				
				State::EditShotInterval => [
					"(Scroll Wheel) increase/decrease shot interval by 0.01",
					"Hold (shift) for x10 adjustment",
					"(Q) back",
				],				
				State::EditLoopInterval => [
					"(Scroll Wheel) increase/decrease loop interval by 0.01",
					"Hold (shift) for x10 adjustment",
					"(Q) back",
				],					
				State::EditSweepAngle => [
					"(Scroll Wheel) increase/decrease sweep angle by PI/100",
					"Hold (shift) for x10 adjustment",
					"(Q) back",
				],				
				State::EditBulletSpeed => [
					"(Scroll Wheel) increase/decrease bullet speed by 0.1",
					"Hold (shift) for x10 adjustment",
					"(Q) back",
				],				
				State::EditBulletSplit(ref substate) => {
					let bullet_split = &self.emitter_data[self.current_i].bullet_split;
					use EditBulletSplitState as S;
					use BulletSplit as B;
					match (&substate, &bullet_split) {
						(S::ChooseSplit, b) => [
							"(Scroll Wheel) to choose Bullet Split type",
							if let B::None = b { "" } else { "(W) edit bullet count" },
							"(Q) back",
						],						
						(S::EditCount, B::Spread {..}) => [
							"(Scroll Wheel) increase/decrease bullet count",
							"(W) edit spread angle", 
							"(Q) back",
						],
						(S::EditCount, B::Circle {..} | B::Burst {..}) => [
							"(Scroll Wheel) increase/decrease bullet count",
							"(W) edit radius", 
							"(Q) back",
						],
						(S::EditSpread, B::Spread {..}) => [
							"(Scroll Wheel) increase/decrease spread angle",
							"(W) edit Bullet Split type", 
							"(Q) back",
						],
						(S::EditRadius, B::Circle {..} | B::Burst {..}) => [
							"(Scroll Wheel) increase/decrease radius",
							"(W) choose Bullet Split type", 
							"(Q) back",
						],
						_ => panic!(),
					}
				},				
			};
			
			for (i, t) in texts.iter().enumerate() {
				text_ex(t, TextParams { x, y: y(i), bg_color, ..Default::default() });
			}
			
			let bullet_count = self.bullets.len().to_string();
			let align = TextAlign::TopLeft;
			let t1 = format!("Bullets: {bullet_count}");
			let t2 = format!("FPS: {}", get_fps());
			let t3 = format!("Emitter #{}", self.current_i);
			text_ex(&t1, TextParams { y: y(3), align, bg_color, ..Default::default()});
			text_ex(&t2, TextParams { y: y(4), align, bg_color, ..Default::default()});
			text_ex(&t3, TextParams { y: y(5), align, bg_color, ..Default::default()});
			
			let x = 400.0;
			let align = TextAlign::TopRight;
			let text = [
				format!("position: {:?}", data.position),
				format!("aim: {:?}", data.aim),
				format!("shot_count: {:?}", data.shot_count),
				format!("shot_interval: {:?}", data.shot_interval),
				format!("loop_interval: {:?}", data.loop_interval),
				format!("sweep_angle: {:?}", data.sweep_angle),
				format!("bullet_speed: {:?}", data.bullet_speed.x),
				format!("bullet_split: {:?}", data.bullet_split),			
			];
			let highlight_i = match self.state {
				State::SelectEmitter => usize::MAX,
				State::EditPosition => 0,
				State::EditAim => 1,
				State::EditShotCount => 2,
				State::EditShotInterval => 3,
				State::EditLoopInterval => 4,
				State::EditSweepAngle => 5,
				State::EditBulletSpeed => 6,
				State::EditBulletSplit(_) => 7,
			};
			for (i, t) in text.iter().enumerate() {
				let y = y(3 + i);
				let bg_color = if i == highlight_i { Some(DARKGRAY) } else { bg_color };
				text_ex(t, TextParams { x, y, align, bg_color, ..Default::default()});
			}
		}
		
		None
	}
	
	fn draw_bullet_trajectory(&self, enemy_pos: Vec2, target_pos: Vec2) {
		let dist = SCREEN_RECT.w;
		let data = &self.emitter_data[self.current_i];
		let emitter_pos = enemy_pos + data.position;
		let Vec2 { x: target_x, y: target_y } = target_pos - emitter_pos;
		let aim_angle = match data.aim {
			Aim::Angle(a) => a,
			Aim::Target => f32::atan2(target_y, target_x),
		};	
		for (_, b_pos, b_angle) in self.emitters[self.current_i].bullet_data.iter() {
			let Vec2 { x, y } = enemy_pos + *b_pos;
			let x2 = x + (aim_angle + b_angle).cos() * dist;
			let y2 = y + (aim_angle + b_angle).sin() * dist;
			draw_line(x, y, x2, y2, 1.0, COLOR);
		}
	}
}

// Used to increment the values for various edit states
fn get_scroll() -> Option<f32> {
	let (_, scroll_y) = mouse_wheel();
	if scroll_y == 0.0 { return None }
	
	let increment = match is_key_down(KeyCode::LeftShift) {
		true => scroll_y.clamp(-10.0, 10.0),
		false => scroll_y.clamp(-1.0, 1.0),
	};

	Some(increment)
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
				let position = *position + self.position;
				self.state = EmitterState::Emit(self.aim.get_angle(&position, target));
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