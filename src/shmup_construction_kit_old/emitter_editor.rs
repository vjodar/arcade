use std::{ f32::consts::PI,	io,	fs };
use macroquad::{
	prelude::*,
	ui::{ root_ui, hash, Ui },
};
use crate::{
	assets::*,
	utils::*,
	shmup_construction_kit::{
		*,
		bullet::*,
	},
};

pub struct EmitterEditor {
	emitter_data: Vec<EmitterData>,
	emitters: Vec<Emitter>,	
	current_i: usize,
	bullets: Vec<Bullet>,
	enemy_position: Vec2,
	enemy_texture: Option<Texture2D>,
}

impl EmitterEditor {
	pub fn new() -> Self {
		let emitter_data = match emitter_definitions::DEFINITIONS.len() {
			0 => vec![EmitterData::new()],
			_ => emitter_definitions::DEFINITIONS.to_vec(),
		};
		let emitters = emitter_data.iter().map(|d| Emitter::new(d)).collect(); 
		
		Self {
			emitter_data,
			emitters,
			current_i: 0,
			bullets: Vec::new(),
			enemy_position: CANVAS_RECT.center(),
			enemy_texture: None,
		}
	}
	
	pub fn update(&mut self) {		
		// Update and draw the emitter and bullets to preview bullet pattern.
		// Mouse will be the target for Aim::Target variants.
		let (mx, my) = mouse_position();
		let enemy_position = self.enemy_position;
		let target = vec2(mx, my);
		let mut current_i = self.current_i;
		
		let emitter = &mut self.emitters[current_i];
		self.bullets.append(&mut emitter.update(&enemy_position, &target));		
		self.bullets.iter_mut().for_each(update_bullet);
		self.bullets.retain(|b| CANVAS_RECT.overlaps(&b.body));	
		
		if let Some(ref texture) = self.enemy_texture {
			draw_enemy(texture, enemy_position);
		}
		self.bullets.iter().for_each(draw_bullet);
		draw_bullet_trajectory(emitter, Vec2::ZERO, enemy_position, target);	
		
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export(&self.emitter_data) { panic!("{e}") }
		}
		
		// Left side pane: General info, select emitter to edit 
		root_ui().window(hash!(), vec2(0., 0.), vec2(200., 300.), |ui| {
			ui.label(None, &format!("Emitter ID: {}", current_i));
			ui.label(None, &format!("FPS: {}", get_fps()));
			ui.label(None, &format!("Bullets: {}", self.bullets.len().to_string()));
			
			ui.label(None, "Select Emitter");
			ui.group(hash!(), vec2(87., 100.), |ui| {
				for i in 0..self.emitter_data.len() {
					if ui.button(None, format!("Emitter {i}")) {
						current_i = i;
					}
				}
			});
			
			if ui.button(None, "New Emitter") {
				let new_data = EmitterData::new();				
				self.emitters.push(Emitter::new(&new_data));
				self.emitter_data.push(new_data);
				current_i = self.emitters.len() - 1;
			}
			
			ui.separator();
			ui.label(None, "Select Enemy Texture");
			ui.separator();
			ui.group(hash!(), vec2(150., 80.), |ui| {
				let options = ["None"].into_iter().chain(SHMUP_ENEMY_TEXTURES.into_iter());
				for (i, name) in options.enumerate() {
					if ui.button(None, name) {
						self.enemy_texture = match i {
							0 => None,
							_ => Some(get_texture(SHMUP_ENEMY_TEXTURES[i - 1])),
						};
					}
				}
			});			
		});
		
		// Clear bullets and reset previous emitter when switching to different emitter 
		if self.current_i != current_i {
			self.bullets.clear();		
			self.emitters[current_i].reset();
			self.current_i = current_i;
		}
		
		let mut rebuild_emitter = false;
		
		// Right side pane: Editable Properties of currently selected emitter
		root_ui().window(hash!(), vec2(600., 0.), vec2(200., 300.), |ui| {
			let data = &mut self.emitter_data[current_i];
			
			ui.tree_node(hash!(), "Aim", |ui| {
				let aim = match data.aim {
					Aim::Angle(_) => 0,
					Aim::Target => 1,
				};
				
				let mut new_val = aim;				
				ui.combo_box(hash!(), "Aim Type", &["Angle", "Target"], &mut new_val);
				
				if new_val != aim {
					rebuild_emitter = true;
					data.aim = match new_val {
						0 => Aim::Angle(0.0),
						1 => Aim::Target,
						_ => panic!(),
					};					
				}
				
				if let Aim::Angle(ref mut a) = data.aim {
					ui.label(None, "Click to set:");
					ui.same_line(0.);
					ui.label(None, &format!("{}°", a.to_degrees()));
					let m_pos = vec2(mx, my);
					if is_mouse_button_pressed(MouseButton::Left) && !ui.is_mouse_over(m_pos) {
						rebuild_emitter = true;
						let Vec2 { x, y } = enemy_position;
						*a = f32::atan2(my - y, mx - x);
					}
				}
			});
			
			ui.tree_node(hash!(), "Shot Count", |ui| {
				if let Some(new_val) = adjust_count(ui, data.shot_count) {
					data.shot_count = new_val;
					rebuild_emitter = true;
				}
			});
			
			ui.tree_node(hash!(), "Shot Interval", |ui| {
				let shot_interval = data.shot_interval;
				let mut new_val = shot_interval;
				
				ui.label(None, &format!("{:.2}", shot_interval));
				ui.same_line(50.);
				if ui.button(None, "-.1") { new_val += -0.1 }
				ui.same_line(0.);
				if ui.button(None, "-.01") { new_val += -0.01 }
				ui.same_line(0.);
				if ui.button(None, "+.01") { new_val += 0.01 }
				ui.same_line(0.);
				if ui.button(None, "+.1") { new_val += 0.1 }
				
				if new_val != shot_interval {
					data.shot_interval = new_val.max(0.0);
					rebuild_emitter = true;
				}
			});
			
			ui.tree_node(hash!(), "Loop Interval", |ui| {
				let loop_interval = data.loop_interval;
				let mut new_val = loop_interval;
				
				ui.label(None, &format!("{:.2}", loop_interval));
				ui.same_line(50.);
				if ui.button(None, "-.1") { new_val += -0.1 }
				ui.same_line(0.);
				if ui.button(None, "-.01") { new_val += -0.01 }
				ui.same_line(0.);
				if ui.button(None, "+.01") { new_val += 0.01 }
				ui.same_line(0.);
				if ui.button(None, "+.1") { new_val += 0.1 }
				
				if new_val != loop_interval {
					data.loop_interval = new_val.max(0.0);
					rebuild_emitter = true;
				}
			});
			
			ui.tree_node(hash!(), "Sweep Angle", |ui| {
				if let Some(new_val) = adjust_angle(ui, data.sweep_angle) {
					data.sweep_angle = new_val;
					rebuild_emitter = true;
				}
			});
			
			ui.tree_node(hash!(), "Bullet Texture", |ui| {				
				ui.label(None, data.bullet_texture);
				ui.separator();
				ui.group(hash!(), vec2(150., 70.), |ui| {
					for (i, name) in SHMUP_BULLET_TEXTURES.into_iter().enumerate() {
						if ui.button(None, name) {
							data.bullet_texture = SHMUP_BULLET_TEXTURES[i];
							rebuild_emitter = true;
						}
					}
				});
			});
			
			ui.tree_node(hash!(), "Bullet Speed", |ui| {
				let bullet_speed = data.bullet_speed;
				let mut new_val = bullet_speed;
				
				ui.slider(hash!(), "[10 .. 150]", 10.0..150.0, &mut new_val);	
				
				if new_val != bullet_speed {
					data.bullet_speed = new_val;
					rebuild_emitter = true;
				}
			});
			
			ui.tree_node(hash!(), "Bullet Split", |ui| {
				let bullet_split = match data.bullet_split {
					BulletSplit::None => 0,
					BulletSplit::Spread {..} => 1,
					BulletSplit::Circle {..} => 2,
					BulletSplit::Burst {..} => 3,
				};
				
				let mut new_val = bullet_split;		
				let variants = ["None", "Spread", "Circle", "Burst"];
				ui.combo_box(hash!(), "Split Type", &variants, &mut new_val);
				
				if new_val != bullet_split {
					rebuild_emitter = true;
					data.bullet_split = match new_val {
						0 => BulletSplit::None,
						1 => BulletSplit::new_spread(),
						2 => BulletSplit::new_circle(),
						3 => BulletSplit::new_burst(),
						_ => panic!(),
					};					
				}
				
				match data.bullet_split {
					BulletSplit::None => (),
					BulletSplit::Spread { ref mut count, ref mut angle } => {
						if let Some(new_val) = adjust_count(ui, *count) {
							*count = new_val;
							rebuild_emitter = true;
						} 
						
						if let Some(new_val) = adjust_angle(ui, *angle) {
							*angle = new_val;
							rebuild_emitter = true;
						}
					},
					BulletSplit::Circle { ref mut count, ref mut radius } => {
						if let Some(new_val) = adjust_count(ui, *count) {
							*count = new_val;
							rebuild_emitter = true;
						}
						
						if let Some(new_val) = adjust_radius(ui, *radius) {
							*radius = new_val;
							rebuild_emitter =  true;
						}
					},
					BulletSplit::Burst { ref mut count, ref mut radius } => {
						if let Some(new_val) = adjust_count(ui, *count) {
							*count = new_val;
							rebuild_emitter = true;
						}
						
						if let Some(new_val) = adjust_radius(ui, *radius) {
							*radius = new_val;
							rebuild_emitter =  true;
						}
					},
				}
			});
		
			ui.tree_node(hash!(), "Bullet Class", |ui| {
				let is_enemy = data.is_enemy;
				let mut new_val = is_enemy;
				
				let label = if is_enemy { "Enemy Bullet" } else { "Player Bullet" };
				ui.checkbox(hash!(), label, &mut new_val);
				
				if new_val != is_enemy {
					data.is_enemy = new_val;
					rebuild_emitter = true;
				}
			});
		});
		
		if rebuild_emitter {
			self.emitters[current_i] = Emitter::new(&self.emitter_data[current_i]);
			self.bullets.clear();
		}
	}
}

// Helper function to increase the count for shot_count and BulletSplit variants
fn adjust_count(ui: &mut Ui, count: i32) -> Option<i32> {
	let mut new_val = count;
	
	ui.label(None, &format!("Count: {}", count));	
	ui.same_line(90.);
	if ui.button(None, "-10") { new_val -= 10 }
	ui.same_line(0.);
	if ui.button(None, "-1") { new_val -= 1 }
	ui.same_line(0.);
	if ui.button(None, "+1") { new_val += 1 }
	ui.same_line(0.);
	if ui.button(None, "+10") { new_val += 10 }
	
	match new_val != count {
		true => Some(new_val.max(1)),
		false => None,
	}
}

// Helper function to adjust the angle for sweep_angle and BulletSplit::Spread
fn adjust_angle(ui: &mut Ui, angle: f32) -> Option<f32> {
	let mut new_val = angle;	
	ui.label(None, &format!("Angle: {}°", angle.to_degrees()));
	ui.drag(hash!(), "Drag", None, &mut new_val);
	
	match new_val != angle {
		true => Some(new_val),
		false => None,
	}
}

// Helper funciton to adjust the radius for BulletSplit::Circle, BulletSplit::Burst
fn adjust_radius(ui: &mut Ui, radius: f32) -> Option<f32> {
	let mut new_val = radius;
	ui.label(None, &format!("Radius: {}", radius));
	ui.slider(hash!(), "[1 .. 50]", 1.0..50.0, &mut new_val);
	
	match new_val != radius {
		true => Some(new_val),
		false => None,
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
	pub aim: Aim,						// Aim shot at given angle / angle to player
	pub shot_count: i32,				// Number of shots (not bullets) per pattern 
	pub shot_interval: f32, 			// Time (sec) between shots
	pub loop_interval: f32,				// Time (sec) between pattern repeats 
	pub sweep_angle: f32,				// Angle which the shots will sweep across
	pub bullet_texture: &'static str, 	// Name of bullet's texture 
	pub bullet_speed: f32,				// Bullet's movespeed 
	pub bullet_split: BulletSplit,		// Bullet modifiers
	pub is_enemy: bool,					// Bullet fired from enemy (false if from player)
}

impl EmitterData {
	fn new() -> Self {
		Self {
			aim: Aim::Angle(0.0),
			shot_count: 3,
			shot_interval: 0.25,
			loop_interval: 1.0,
			sweep_angle: 0.0,
			bullet_texture: "shmup_bullet_small",
			bullet_speed: 60.0,
			bullet_split: BulletSplit::None,
			is_enemy: true,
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
				Vec2::ZERO,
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

pub enum EmitterState {
	Emit(f32),
	Cooldown,
}

pub struct Emitter {
	pub state: EmitterState,
	pub aim: Aim,
	pub cooldown_timer: Timer,
	pub bullet_texture: Texture2D,
	pub bullet_speed: Vec2,
	pub is_enemy: bool,
	pub bullet_data: Vec<(Timer, Vec2, f32)>,
}

impl Emitter {	
	pub fn new(data: &EmitterData) -> Self {
		let mut cooldown_timer = Timer::new(data.loop_interval, true);
		cooldown_timer.elapse(); // Immediately elapse timer upon start
		
		Self {
			state: EmitterState::Cooldown,
			aim: data.aim,
			cooldown_timer,
			bullet_texture: get_texture(data.bullet_texture),  
			bullet_speed: Vec2::splat(data.bullet_speed),
			bullet_data: data.generate_bullet_data(),
			is_enemy: data.is_enemy,  
		}
	}

	pub fn update(&mut self, position: &Vec2, target: &Vec2) -> Vec<Bullet> {
		let mut new_bullets = Vec::new();
		
		match self.state {
			EmitterState::Emit(emit_angle) => {
				for (timer, pos, angle) in self.bullet_data.iter_mut() {			
					if let TimerResult::Elapsed = timer.update() {
						timer.stop();
						new_bullets.push(Bullet::new(
							self.bullet_texture.weak_clone(),
							*position + *pos,
							Vec2::from_angle(emit_angle + *angle) * self.bullet_speed,
							self.is_enemy,
						));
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

		new_bullets 
	}
	
	pub fn reset(&mut self) {
		self.cooldown_timer.elapse();
		self.bullet_data.iter_mut().for_each(|(timer, ..)| timer.reset());
		self.state = EmitterState::Cooldown;
	}
}

fn export(emitter_data: &Vec<EmitterData>) -> io::Result<()> {
	let contents = format!(
"use crate::shmup_construction_kit::{{
	emitter_editor::{{
		EmitterData,
		Aim::*,
		BulletSplit::*,
	}},
}};

pub const DEFINITIONS: [EmitterData; {}] = {:#?};", emitter_data.len(), emitter_data
	);
	
	let path = "src/shmup_construction_kit/emitter_definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully!");
	Ok(())
}