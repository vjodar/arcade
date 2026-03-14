use std::f32::consts::PI;
use macroquad::prelude::*;
use hecs::CommandBuffer;
use crate::{
    assets::Assets,
    draw::Sprite,
	utils::{ Timer, TimerResult },
	shmup::{
        definitions::ShmupDefinitions,
        bullet::{ 
            BulletSpawnParams, 
            BulletSize,
            PlayerBulletBundle,
            EnemyBulletBundle,
        },
    },
};

#[derive(Copy, Clone, Debug)]
pub enum Aim {
	Angle(f32),	// Fixed angle
	// This aim type restricts the emitter aim to a fixed amount of angles, evenly spread within a range. 
	// Aim::get_angle() will return the angle closest to the true angle to target.
	FixedAngles {
		angle: f32,
		range: f32,
		count: u8,
	},
	Target,		// Angle toward target at start of emission
	Follow,		// Angle toward target throughout emission
}

impl Aim {
	pub fn fixed_angles_default() -> Self {
		Self::FixedAngles { 
			angle: 0.0, 
			range: PI, 
			count: 2,
		}
	}

	pub fn get_angle(&self, position: Vec2, target: Vec2) -> f32 {
		match self {
			&Aim::Angle(a) => a,
			&Aim::Target | &Aim::Follow => Vec2::to_angle(target - position),
			&Aim::FixedAngles { angle, range, count } => {
				let angle_to_target = Aim::Target.get_angle(position, target);
				Self::get_all_angles(angle, range, count)
					.map(|a| (a, f32::abs(angle_to_target - a)))
					.reduce(|(a1, d1), (a2, d2)| match d1 < d2 {
						true => (a1, d1),
						false => (a2, d2),
					})
					.map(|(a, _)| a)
					.unwrap_or(PI / 2.0)
			},
		}
	}

	// Mostly so that I can have an "angle preview" for Aim::FixedAngles in construction kit
	pub fn get_all_angles(
		angle: f32, 
		range: f32, 
		count: u8,
	) -> impl Iterator<Item=f32> {
		let angle_inc = range / (count as f32 - 1.0);
		(0..count).map(move |i| angle + angle_inc * i as f32)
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
    
    // Splits each bullet into a Line of bullets, distributed along given length, 
	// rotated by the given angle.
    Line { count: i32, length: f32, angle: f32 },
}

impl BulletSplit {    
    pub fn new(name: &str) -> Self {
        match name {
            "Spread" => Self::Spread { count: 3, angle: PI * 0.25 },
            "Circle" => Self::Circle { count: 5, radius: 30.0 },
            "Burst" => Self::Burst { count: 5, radius: 30.0 },
            "Line" => Self::Line { count: 5, length: 20.0, angle: 0.0 },
            _ => panic!(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct EmitterData {
	pub aim: Aim,							// Aim shot at given angle / angle to player
	pub shot_count: i32,					// Number of shots (not bullets) per pattern 
	pub shot_interval: f32, 				// Time (sec) between shots
	pub loop_interval: f32,					// Time (sec) between pattern repeats 
	pub sweep_angle: f32,					// Angle which the shots will sweep across
	pub bullet_sprite: &'static str, 		// Name of bullet's sprite 
	pub bullet_speed: f32,					// Bullet's movespeed 
	pub bullet_split: Option<BulletSplit>,	// Bullet modifiers
}

impl EmitterData {
	pub fn new() -> Self {
		Self {
			aim: Aim::Angle(0.0),
			shot_count: 3,
			shot_interval: 0.25,
			loop_interval: 1.0,
			sweep_angle: 0.0,
			bullet_sprite: "shmup_bullet_small",
			bullet_speed: 60.0,
			bullet_split: None,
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
			None => data,
			
			Some(BulletSplit::Spread { count, angle }) => {
				let (initial_angle, angle_increment) = spread_evenly(count, angle);
				let mut new_data = Vec::with_capacity(data.len() * count as usize);					
				for (timer, pos, b_angle) in data.iter() {
					for i in 0..count {
						let new_angle = *b_angle + initial_angle + angle_increment * i as f32; 
						new_data.push((*timer, *pos, new_angle));
					}
				}				
				new_data 
			},
			
			Some(BulletSplit::Circle { count, radius }) => {
				if count < 1 { return data }
				
				let is_odd = count % 2 != 0;
				let count = if is_odd { count - 1 } else { count };
				let (initial_angle, angle_increment) = spread_evenly(count + 1, 2.0 * PI);
				let mut new_data = Vec::with_capacity(data.len() * count as usize);				
				for (timer, pos, b_angle) in data.iter() {
					for i in 0..count {
						let a = *b_angle + initial_angle + angle_increment * i as f32;
						let offset = Vec2::from_angle(a) * radius;
						new_data.push((*timer, *pos + offset, *b_angle));
					}
				}
				
				// If count is odd, add back original bullet as circle's center
				if is_odd {
					new_data.append(&mut data);
				}
				new_data
			},
			
			Some(BulletSplit::Burst { count, radius }) => {
				let mut new_data = Vec::with_capacity(data.len() * count as usize);				
				for (timer, pos, b_angle) in data.iter() {
					for _ in 0..count {
						let dist = rand::gen_range(-radius, radius);
						let angle = rand::gen_range(0.0, 2.0 * PI);
						let offset = Vec2::from_angle(angle) * dist;
						new_data.push((*timer, *pos + offset, *b_angle));
					}
				}				
				new_data
			},
            
            Some(BulletSplit::Line { count, length, angle }) => {
                if count < 2 { return data }
                
				let mut new_data = Vec::with_capacity(data.len() * count as usize);	
                for (timer, pos, b_angle) in data.iter() {
                    let aim_angle = *b_angle + match self.aim {
                        Aim::Angle(a) => a,
                        Aim::Target | Aim::Follow | Aim::FixedAngles {..} => 0.0,
                    };
                    let perp = Vec2::from_angle(aim_angle + angle).perp(); 
                    let inc = length / (count - 1) as f32;
                    let l = length * -0.5;
                    for i in 0..count {
                        let pos = *pos + perp * (l + inc * i as f32);
                        new_data.push((*timer, pos, *b_angle));
                    }
                } 
                
                new_data
            },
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
	pub bullet_sprite: Sprite,
    pub bullet_size: BulletSize,
	pub bullet_speed: Vec2,
	pub bullet_data: Vec<(Timer, Vec2, f32)>,
}

impl Emitter {	
	pub fn new(id: usize, defs: &ShmupDefinitions, assets: &Assets) -> Self {
        let data = &defs.emitter_data[id];
        
		let mut cooldown_timer = Timer::new(data.loop_interval, true);
		cooldown_timer.elapse(); // Immediately elapse timer upon start
		
		Self {
			state: EmitterState::Cooldown,
			aim: data.aim,
			cooldown_timer,
			bullet_sprite: assets.get_sprite(data.bullet_sprite), 
            bullet_size: match data.bullet_sprite {
                "shmup_bullet_small" => BulletSize::Small,
                "shmup_bullet_medium" => BulletSize::Medium,
                "shmup_bullet_large" => BulletSize::Large,
                "shmup_bullet_player" => BulletSize::Player,
                _ => panic!(),
            },
			bullet_speed: Vec2::splat(data.bullet_speed),
			bullet_data: data.generate_bullet_data(),
		}
	}

	pub fn update(
        &mut self, 
        position: Vec2, 
        target: Vec2, 
        cmd: &mut CommandBuffer,
    ) {
		match &mut self.state {
			EmitterState::Emit(emit_angle) => { 
				if let Aim::Follow = self.aim {
					*emit_angle = self.aim.get_angle(position, target);
				}

                self.bullet_data
                    .iter_mut()
                    .filter_map(|(timer, pos, angle)| match timer.update() {
                        TimerResult::Elapsed => {
                            timer.stop();
                            let sprite = self.bullet_sprite.clone_sprite();
                            let size = self.bullet_size;
							let position = position + *pos;
                            let velocity = Vec2::from_angle(*emit_angle + *angle) * self.bullet_speed;
							Some(BulletSpawnParams { sprite, size, position, velocity })
                        },
                        _ => None,
                    })
                    .for_each(|spawn_params| match self.bullet_size {
                        BulletSize::Player => cmd.spawn(PlayerBulletBundle::from(spawn_params)),
                        _ => cmd.spawn(EnemyBulletBundle::from(spawn_params)),
                    });
                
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
	}
}