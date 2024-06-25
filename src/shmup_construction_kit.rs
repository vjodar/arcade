mod bullet;
mod emitter;
mod bullet_pattern;
mod movement_pattern;
mod enemy;
mod scheduler;
mod definitions;

use std::{ io, fs };
use macroquad::{
	prelude::*,
	ui::{ root_ui, hash, Ui },
};
use crate::{
    SCREEN_RECT,
    assets::*,
	shmup_construction_kit::{
		bullet::Bullet,
		emitter::*,
		bullet_pattern::*,
        enemy::*,
		movement_pattern::*,
        scheduler::*,
	},
};

const MAX_TEXTURE_DRAWS: u16 = 832; // workaround for issue #724

const LEFT_MENU: Rect = Rect { x: 0., y: 0., w: 200., h: 300. };
const CANVAS: Rect = Rect { x: 200., y: 0., w: SCREEN_RECT.w, h: SCREEN_RECT.h };
const RIGHT_MENU: Rect = Rect { x: 600., y: 0., w: 200., h: 300. };

pub struct ShmupDefinitions {
    emitter_data: Vec<EmitterData>,
    pattern_data: Vec<PatternData>,
    movement_data: Vec<MovementData>,
    enemy_data: Vec<EnemyData>,
    schedule_data: Vec<ScheduleData>,
}

impl ShmupDefinitions {
    fn new() -> Self {  
        let emitter_data = match definitions::EMITTERS.is_empty() {
            true => vec![EmitterData::new()],
            false => definitions::EMITTERS.to_vec(),
        };
        
        let pattern_data = match definitions::BULLET_PATTERNS.is_empty() {
            true => vec![PatternData::new()],
            false => definitions::BULLET_PATTERNS.to_vec(),
        };
		
		let movement_data = match definitions::MOVEMENT.is_empty() {
			true => vec![MovementData::new()],
			false => definitions::MOVEMENT.to_vec(),
		};
        
        let enemy_data = match definitions::ENEMIES.is_empty() {
            true => vec![EnemyData::new()],
            false => definitions::ENEMIES.to_vec(),
        };
        
        let schedule_data = definitions::SCHEDULE.to_vec();
        
        Self {
            emitter_data,
            pattern_data,
            movement_data,
            enemy_data,
            schedule_data,
        }
    }
}

enum EditScheduleState {
	Stamp(usize, Enemy),
	Select(Option<Rect>, Vec<usize>),
}

enum State {
    SelectEditor,
    EditEmitters {
        current_emitter_i: usize,
        emitter: Emitter,
    },
	EditBulletPatterns {
        current_pattern_i: usize,
        pattern: BulletPattern,
        preview_enemy: Option<Enemy>,
    },
	EditMovementPatterns {
        current_movement_i: usize,
        movement_pattern: MovementPattern,
		enemy: Enemy,
        spawn_pos: Vec2,
        current_waypoint_i: Option<(usize, &'static str)>,
        path_lines: Vec<(Vec2, Vec2)>,
	},
    EditEnemies {
        current_enemy_i: usize,
        enemy: Enemy,
        show_pattern: bool,
        show_hitboxes: bool,
    },
    EditSchedule {
		substate: EditScheduleState,
        scroll: f32,
        enemies: Vec<Enemy>,
    },
    Preview {
        enemies: Vec<Enemy>,
        scheduler: Scheduler,
		scroll: f32,
    },
}

pub struct ShmupConstructionKit {
	state: State,
	bullets: Vec<Bullet>,
	definitions: ShmupDefinitions,
}

impl ShmupConstructionKit {
	pub fn new() -> Self {
		// Increase screen size to allow space for GUI
		request_new_screen_size(800.0, 300.0);
		
		Self {
			state: State::SelectEditor,
			bullets: Vec::new(),
			definitions: ShmupDefinitions::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
        // Wrapper for hash!() to be used when creating UI elements that need id in a loop.
		// Otherwise, programatically creating tree_node() will have one node affect multiple.
		let mut id_counter = 0;
        let mut id = || { 
            id_counter += 1; 
            hash!(id_counter)
        };
        
        let (mx, my) = mouse_position();
        let mouse = vec2(mx, my);
        let enemy_position = CANVAS.center();
        let target = mouse;
        let mut draw_counter = 0; // issue #724 
		
		let canvas_clicked = || is_mouse_button_pressed(MouseButton::Left) && CANVAS.contains(mouse);
        
		match self.state {	
            State::SelectEditor => {                
				root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
					if ui.button(None, "Edit Emitters") {
						self.state = State::EditEmitters {
							current_emitter_i: 0,
							emitter: Emitter::new(0, &self.definitions),
						};
					}
					
					if ui.button(None, "Edit Bullet Patterns") {
						self.state = State::EditBulletPatterns {
							current_pattern_i: 0,
							pattern: BulletPattern::new(0, &self.definitions),
							preview_enemy: None,
						};
					}
					
					if ui.button(None, "Edit Movement AI") {   
                        let spawn_pos = vec2(CANVAS.center().x, CANVAS.top());
                        let mut enemy = Enemy::new(0, spawn_pos, &self.definitions);
                        enemy.set_texture(SHMUP_ENEMY_TEXTURES[0]);
                        
                        let movement_pattern = MovementPattern::new(0, spawn_pos, &self.definitions);
                        let path_lines = movement_pattern_lines(&movement_pattern);
                        
						self.state = State::EditMovementPatterns {
                            current_movement_i: 0,
                            movement_pattern,
							enemy,
                            spawn_pos,
                            current_waypoint_i: None,
                            path_lines,
						};
					}
					
					if ui.button(None, "Edit Enemies") {
						self.state = State::EditEnemies {
							current_enemy_i: 0,
							enemy: Enemy::new(0, enemy_position, &self.definitions),
							show_pattern: false,
							show_hitboxes: true,
						};
					}
					
					if ui.button(None, "Edit Enemy Schedule") {
						let canvas_enemy = |d: &ScheduleData| Enemy::new(
							d.enemy_id, vec2(d.x + CANVAS.x, d.y), &self.definitions
						);
						
                        let mut preview_enemy = Enemy::new(0, Vec2::ZERO, &self.definitions);
                        preview_enemy.set_texture(SHMUP_ENEMY_TEXTURES[0]);
						
						self.state = State::EditSchedule {
							substate: EditScheduleState::Stamp(0, preview_enemy),
							scroll: 0.0,
							enemies: self.definitions.schedule_data.iter().map(canvas_enemy).collect(),
						};
					}
					
                    if ui.button(None, "Preview Game") {
                        self.state = State::Preview {
                            enemies: Vec::new(),
                            scheduler: Scheduler::new(&self.definitions),
							scroll: 0.0,
                        }
                    }
				});
			},
        
            State::EditEmitters {
                ref mut current_emitter_i,
                ref mut emitter,
            } => {
                let emitter_data = &mut self.definitions.emitter_data;
                let mut current_i = *current_emitter_i;
                let mut rebuild = false;
                
                emitter.update(&enemy_position, &target, &mut self.bullets);
                draw_bullet_trajectory(emitter, Vec2::ZERO, enemy_position, target);
                
                // Left side pane: General info, select emitter to edit 
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {                    
                    ui.label(None, &format!("Emitter ID: {}", current_i));
                    ui.label(None, &format!("FPS: {}", get_fps()));
                    ui.label(None, &format!("Bullets: {}", self.bullets.len().to_string()));
                    
                    ui.label(None, "Select Emitter");
                    ui.group(id(), vec2(87., 100.), |ui| {
                        for i in 0..emitter_data.len() {
                            if ui.button(None, format!("Emitter {i}")) {
                                current_i = i;
                                rebuild = true;
                            }
                        }
                    });
                    
                    if ui.button(None, "New Emitter") {
                        emitter_data.push(EmitterData::new());
                        current_i = emitter_data.len() - 1;
                        rebuild = true;
                    }
                });
                
                // Right side pane: Editable Properties of currently selected emitter
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                    let data = &mut emitter_data[current_i];
                    
                    ui.tree_node(id(), "Aim", |ui| {
                        let aim = match data.aim {
                            Aim::Angle(_) => 0,
                            Aim::Target => 1,
                        };
                        
                        let mut new_val = aim;				
                        ui.combo_box(id(), "Aim Type", &["Angle", "Target"], &mut new_val);
                        
                        if new_val != aim {
                            data.aim = match new_val {
                                0 => Aim::Angle(0.0),
                                1 => Aim::Target,
                                _ => panic!(),
                            };					
                            rebuild = true;
                        }
                        
                        if let Aim::Angle(ref mut a) = data.aim {
                            ui.label(None, "Click to set:");
                            ui.same_line(0.);
                            ui.label(None, &format!("{}°", a.to_degrees()));
							if canvas_clicked() {
								let Vec2 { x, y } = enemy_position;
								*a = f32::atan2(my - y, mx - x);                                    
								rebuild = true;
							}
                        }
                    });
                    
                    ui.tree_node(id(), "Shot Count", |ui| {
                        if let Some(new_val) = adjust_count(ui, data.shot_count) {
                            data.shot_count = new_val;
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(id(), "Shot Interval", |ui| {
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
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(id(), "Loop Interval", |ui| {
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
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(id(), "Sweep Angle", |ui| {
                        if let Some(new_val) = adjust_angle(ui, id(), data.sweep_angle) {
                            data.sweep_angle = new_val;
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(id(), "Bullet Texture", |ui| {				
                        ui.label(None, data.bullet_texture);
                        ui.separator();
                        ui.group(id(), vec2(150., 70.), |ui| {
                            for (i, name) in SHMUP_BULLET_TEXTURES.into_iter().enumerate() {
                                if ui.button(None, name) {
                                    data.bullet_texture = SHMUP_BULLET_TEXTURES[i];
                                    rebuild = true;
                                }
                            }
                        });
                    });
                    
                    ui.tree_node(id(), "Bullet Speed", |ui| {
                        let bullet_speed = data.bullet_speed;
                        let mut new_val = bullet_speed;
                        
                        ui.slider(id(), "[10 .. 150]", 10.0..150.0, &mut new_val);	
                        
                        if new_val != bullet_speed {
                            data.bullet_speed = new_val;
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(id(), "Bullet Split", |ui| {                        
                        let options = ["None", "Spread", "Circle", "Burst"];
                        ui.separator();
                        ui.group(id(), vec2(90., 90.), |ui| {
                            for (i, split) in options.into_iter().enumerate() {
                                if ui.button(None, split) {
                                    data.bullet_split = match i {
                                        0 => None,
                                        1 => Some(BulletSplit::new_spread()),
                                        2 => Some(BulletSplit::new_circle()),
                                        3 => Some(BulletSplit::new_burst()),
                                        _ => panic!(),
                                    };
                                    rebuild = true;
                                }
                            }
                        });
                        
                        if let Some(ref mut bullet_split) = data.bullet_split {
                            match bullet_split {
                                BulletSplit::Spread { ref mut count, ref mut angle } => {
                                    if let Some(new_val) = adjust_count(ui, *count) {
                                        *count = new_val;
                                        rebuild = true;
                                    } 
                                    
                                    if let Some(new_val) = adjust_angle(ui, id(), *angle) {
                                        *angle = new_val;
                                        rebuild = true;
                                    }
                                },
                                BulletSplit::Circle { ref mut count, ref mut radius } => {
                                    if let Some(new_val) = adjust_count(ui, *count) {
                                        *count = new_val;
                                        rebuild = true;
                                    }
                                    
                                    if let Some(new_val) = adjust_radius(ui, id(), *radius) {
                                        *radius = new_val;
                                        rebuild =  true;
                                    }
                                },
                                BulletSplit::Burst { ref mut count, ref mut radius } => {
                                    if let Some(new_val) = adjust_count(ui, *count) {
                                        *count = new_val;
                                        rebuild = true;
                                    }
                                    
                                    if let Some(new_val) = adjust_radius(ui, id(), *radius) {
                                        *radius = new_val;
                                        rebuild =  true;
                                    }
                                },
                            }
                        }
                    });
                
                    ui.tree_node(id(), "Bullet Class", |ui| {
                        let is_enemy = data.is_enemy;
                        let mut new_val = is_enemy;
                        
                        let label = if is_enemy { "Enemy Bullet" } else { "Player Bullet" };
                        ui.checkbox(id(), label, &mut new_val);
                        
                        if new_val != is_enemy {
                            data.is_enemy = new_val;
                            rebuild = true;
                        }
                    });
                });
                
                if rebuild {
                    *current_emitter_i = current_i;
                    *emitter = Emitter::new(current_i, &self.definitions);
                    self.bullets.clear();
                }
            },
        	
            State::EditBulletPatterns {
                ref mut current_pattern_i,
                ref mut pattern,
                ref mut preview_enemy,
            } => { 
                let pattern_data = &mut self.definitions.pattern_data;
				let mut current_i = *current_pattern_i;
                let mut set_preview_enemy = None;
				let mut rebuild = false;
				
				// Update currently selected bullet pattern and all bullets 
                pattern.update(&enemy_position, &target, &mut self.bullets);
                if let Some(ref e) = *preview_enemy {
                    canvas_image(&e.texture, &e.body, true, &mut draw_counter);
                }
				draw_pattern_trajectory(pattern, enemy_position, target);
				
				// Left panel: General info, Select or Add Bullet Pattern
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {                    
					ui.label(None, &format!("Pattern ID: {}", current_i));
					ui.label(None, &format!("FPS: {}", get_fps()));
					ui.label(None, &format!("Bullets: {}", self.bullets.len()));
					
					ui.label(None, "Select Pattern");
					ui.group(id(), vec2(85., 100.), |ui| {
						for i in 0..pattern_data.len() {
							if ui.button(None, format!("Pattern {i}")) {
								current_i = i;
                                rebuild = true;
							}
						}
					});
					
					if ui.button(None, "New Pattern") {
						pattern_data.push(PatternData::new());
						current_i = pattern_data.len() - 1;
                        rebuild = true;
					}
                    
                    ui.tree_node(id(), "Select Enemy Texture", |ui| {
                        let options = ["None"].into_iter().chain(SHMUP_ENEMY_TEXTURES);
                        for (i, name) in options.enumerate() {
                            if ui.button(None, name) {
                                set_preview_enemy = Some(i);
                            }
                        }
                    });
				});
                
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                    let emitter_entries = &mut pattern_data[current_i].emitter_entries;
                    let mut delete_i = None;
                    
                    for (i, entry) in emitter_entries.iter_mut().enumerate() {
                        let Some(ref mut emitter) = entry else { continue };
                        
                        ui.label(None, &format!("---- Emitter Entry #{i} ----"));
                        ui.tree_node(id(), "position:", |ui| {
                            ui.label(None, &format!("x:{}, y:{}", emitter.x, emitter.y));
                            if canvas_clicked() {
                                let pos = mouse - enemy_position;
                                emitter.x = pos.x;
                                emitter.y = pos.y;
                                rebuild = true;
                            }
                        });                        
                        
                        ui.tree_node(id(), &format!("emitter_id: {}", emitter.id), |ui| {
                            for i in 0..definitions::EMITTERS.len() {
                                if ui.button(None, format!("Emitter #{i}")) {
                                    emitter.id = i;
                                    rebuild = true;
                                }
                            }   
                        });
                
                        let prev = emitter.start_time;
                        ui.slider(id(), "start_time", 0.0..10.0, &mut emitter.start_time);
                        if prev != emitter.start_time {
                            rebuild = true;
                        } 
                        
                        if ui.button(None, "Delete") {
                            delete_i = Some(i);
                        }
                        
                        ui.label(None, &format!("----------------------------")); 
                    }
                    
                    if let Some(i) = delete_i {
                        emitter_entries[i] = None;
                        rebuild = true;
                    }
                    
                    // Add a new emitter if there's space
                    let has_space = pattern.0.len() < PatternData::MAX_EMITTER_COUNT;
                    if has_space && ui.button(None, "Add Emitter") {
                        if let Some(i) = emitter_entries.iter().position(|e| e.is_none()) {
                            emitter_entries[i] = Some(EmitterEntry::default());
                            rebuild = true;
                        }	
                    }		
                });
                
                if let Some(i) = set_preview_enemy {
                    *preview_enemy = match i == 0 {
                        true => None,
                        false => {
                            let mut e = Enemy::new(0, enemy_position, &self.definitions);
                            e.set_texture(SHMUP_ENEMY_TEXTURES[i - 1]);
                            Some(e)
                        }
                    }
                }
                
                // Recreate current bullet pattern with updated pattern data 
                if rebuild {
                    *current_pattern_i = current_i;
                    *pattern = BulletPattern::new(current_i, &self.definitions);
                    self.bullets.clear();
                }
			},
		
            State::EditMovementPatterns {
                ref mut current_movement_i,
                ref mut movement_pattern,
				ref mut enemy,
                ref mut spawn_pos,
                ref mut current_waypoint_i,
                ref mut path_lines,
			} => {
                let data = &mut self.definitions.movement_data;
				let mut current_i = *current_movement_i;
                let mut rebuild = false;
                
                // Preview movement pattern and paths between waypoints
                canvas_image(&enemy.texture, &enemy.body, true, &mut draw_counter);
                if let Some(delta) = movement_pattern.update() {
                    let body = &mut enemy.body;
                    body.move_to(body.point() + delta);
                }
                path_lines.iter().for_each(|(v1, v2)| root_ui().canvas().line(*v1, *v2, LIME));
                
                // Create rectangles around each waypoints' end and handle for user to click and drag
                if CANVAS.contains(mouse) {                    
                    let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
                    let mut c = LIME;
                    c.a = 0.4;                    
                    
                    for (i, waypoint) in data[current_i].waypoints.iter().enumerate() {
                        if let None = *waypoint { continue }
                        let w = waypoint.unwrap();
                        
                        let e = Rect::new(w.x-10., w.y-10., 20., 20.).offset(*spawn_pos);
                        root_ui().canvas().rect(e, None, c);
                        if mouse_pressed && e.contains(mouse) {
                            *current_waypoint_i = Some((i, "end"));
                        }
                        
                        if let Some((hx, hy)) = w.handle {
                            let h = Rect::new(hx-10., hy-10., 20., 20.).offset(*spawn_pos);
                            root_ui().canvas().rect(h, None, c);
                            if mouse_pressed && h.contains(mouse) {
                                *current_waypoint_i = Some((i, "handle"));
                            }
                        }
                    } 
                
                    if is_mouse_button_released(MouseButton::Left) {
                        *current_waypoint_i = None;
                    }
                    
                    if let Some((i, part)) = *current_waypoint_i {
                        let w = data[current_i].waypoints[i].as_mut().unwrap();
                        let Vec2 { x, y } = mouse - *spawn_pos;
                        match part {
                            "end" => {
                                (w.x, w.y) = (x, y);
                                rebuild = true;
                            },
                            "handle" if w.handle.is_some() => {
                                let (hx, hy) = w.handle.as_mut().unwrap();
                                (*hx, *hy) = (x, y);
                                rebuild = true;
                            },
                            _ => panic!(),
                        };
                    }                    
                } else {
                    *current_waypoint_i = None;
                }
                
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {                    
                    ui.label(None, &format!("Current MovementPattern ID: {current_i}"));
                    
                    // Move spawn_pos.x, but maintain all previous waypoints
                    let spawn_x_old = spawn_pos.x - CANVAS.x;
                    let mut spawn_x = spawn_x_old;
                    ui.slider(hash!(), "Spawn X", 0.0..CANVAS.w, &mut spawn_x);
                    if spawn_x != spawn_x_old {
                        spawn_pos.x += spawn_x - spawn_x_old;
                        rebuild = true;
                    }
                    
                    if ui.button(None, "Preview Movement Pattern") {
                        rebuild = true;
                    }
                    
                    if ui.button(None, "New MovementPattern") {
                        data.push(MovementData::new());
                        current_i = data.len() - 1;
                        rebuild = true;
                    }
                    
                    ui.tree_node(hash!(), "Select MovementPattern:", |ui| {
                        for i in 0..data.len() {
                            if ui.button(None, format!("MovementPattern #{i}")) {
                                current_i = i;
                                rebuild = true;
                            }
                        }
                    });
                    
                    ui.tree_node(hash!(), "Select Enemy Texture", |ui| {
                        for texture_name in SHMUP_ENEMY_TEXTURES.iter() {
                            if ui.button(None, texture_name.to_string()) {
                                enemy.set_texture(texture_name);
                            }
                        }
                    });
                });
                
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {                
                    let waypoints = &mut data[current_i].waypoints;
                    let mut delete_i = None;
                    
                    for (i, waypoint) in waypoints.iter_mut().enumerate() {
                        if waypoint.is_none() { continue }
                        
                        let w_data = waypoint.as_mut().unwrap();
                        ui.label(None, &format!("Waypoint #{i}, ({}, {})", w_data.x, w_data.y));
                        
                        // Toggle Curve or Linear, handle defaults to center of canvas 
                        let is_curve = w_data.handle.is_some();
                        let check = if is_curve { "|X|" } else { "| |" };
                        if ui.button(None, format!("{check} Curve")) {
                            w_data.handle = match is_curve {
                                true => None,
                                false => {
                                    let pos = CANVAS.center() - *spawn_pos;
                                    Some((pos.x, pos.y))
                                },
                            };
                            rebuild = true;
                        }
						
						let mut movespeed = w_data.movespeed;
						ui.drag(id(), "movespeed", None, &mut movespeed);
						if movespeed != w_data.movespeed {
							w_data.movespeed = movespeed;
							rebuild = true;
						}
                        
                        if ui.button(None, "Delete Waypoint") {
                            delete_i = Some(i);
                        }                   
                    }
                    
                    if let Some(i) = delete_i {
                        waypoints[i] = None;
                        rebuild = true;
                    }
                    
                    let waypoint_count = waypoints.iter().filter_map(|w| *w).count();
                    if waypoint_count < MovementData::MAX_WAYPOINT_COUNT {
                        ui.label(None, "-------------------");
                        if ui.button(None, "Add Waypoint") {
                            if let Some(i) = waypoints.iter().position(|w| w.is_none()) {
                                waypoints[i] = Some(WaypointData::new());
                                rebuild = true;
                            }
                        }
                    }
                });
                
                if rebuild { 
                    *current_movement_i = current_i;
                    *movement_pattern = MovementPattern::new(current_i, *spawn_pos, &self.definitions);
                    *path_lines = movement_pattern_lines(&movement_pattern);
                    *enemy = Enemy::new(0, *spawn_pos, &self.definitions);
                }
			}
			
			State::EditEnemies {
                ref mut current_enemy_i,
                ref mut enemy,
                ref mut show_pattern,
                ref mut show_hitboxes,
            } => {
                let enemy_data = &mut self.definitions.enemy_data;
                let mut current_i = *current_enemy_i;
                let mut rebuild = false;
                
                canvas_image(&enemy.texture, &enemy.body, true, &mut draw_counter);
                if *show_hitboxes {
                    for r in enemy.hitboxes.iter() {
                        let mut c = RED;
                        c.a = 0.5;
                        root_ui().canvas().rect(r.offset(CANVAS.center()), RED, c);
                    }                    
                }
                if *show_pattern {
                    enemy.ai.update(&enemy_position, &target, &mut self.bullets);
                }
                
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {                    
                    ui.label(None, &format!("Current Enemy ID: {current_i}"));
                    ui.label(None, "Select Enemy:");
					ui.group(id(), vec2(85., 100.), |ui| {
						for i in 0..enemy_data.len() {
							if ui.button(None, format!("Enemy {i}")) && i != current_i {
                                current_i = i;
                                rebuild = true;
							}
						}
					});
                    
                    if ui.button(None, "New Enemy") {
                        enemy_data.push(EnemyData::new());
                        current_i = enemy_data.len() - 1;
                        rebuild = true;
                    }
                    
                    let show = *show_pattern;
                    let label = format!("Show Bullet Pattern |{}|", if show { "X" } else { " " });
                    if ui.button(None, label) {
                        *show_pattern = !show;
                        self.bullets.clear();
                        rebuild = true;
                    }
                    
                    let show = *show_hitboxes;
                    let label = format!("Show Hitboxes |{}|", if show { "X" } else { " " });
                    if ui.button(None, label) {
                        *show_hitboxes = !show;
                    }
                });
                
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                    let data = &mut enemy_data[current_i];
                    
                    ui.tree_node(id(), &format!("texture_id: {}", data.texture_id), |ui| { 
                        for (i, name) in SHMUP_ENEMY_TEXTURES.iter().enumerate() {
                            if ui.button(None, *name) {
                                data.texture_id = SHMUP_ENEMY_TEXTURES[i];
                                rebuild = true;
                            }
                        }
                    });
                    
                    ui.tree_node(id(), "AI", |ui| { 
                        let checkbox = if data.ai.looping { "|X|" } else { "| |" };
                        if ui.button(None, format!("{checkbox} looping")) {
                            data.ai.looping = !data.ai.looping;
                            rebuild = true;
                        }
                        
                        for (i, opt_cycle) in data.ai.cycles.iter_mut().enumerate() {
                            let mut delete_cycle = false;
                            
                            match opt_cycle {
                                None => if ui.button(None, format!("Add Cycle #{i}")) {
                                    *opt_cycle = AiData::new_cycle();
                                    rebuild = true;
                                },
                                Some((ref mut m_ai, ref mut b_ai)) => {
                                    ui.tree_node(id(), &format!("Cycle #{i}"), |ui| {
                                        let toggle_ai = ui.button(None, format!("{m_ai:?}"));
                                        use MovementAiData as M;
                                        match m_ai {
                                            M::MovementHold(ref mut duration) => {
                                                let prev = *duration;
                                                ui.slider(hash!(), "Duration", 0.0..10.0, duration);
                                                if *duration != prev {
                                                    rebuild = true;
                                                }
                                                
                                                if toggle_ai {
                                                    *m_ai = M::MovementPatternId(0);
                                                    rebuild = true;
                                                }                                                
                                            },
                                            M::MovementPatternId(ref mut id) => {
                                                ui.separator();
                                                ui.group(hash!(), vec2(100., 80.), |ui| {
                                                    for i in 0..self.definitions.movement_data.len() {
                                                        if ui.button(None, format!("Pattern #{i}")) {
                                                            *id = i;
                                                            rebuild = true;
                                                        }
                                                    }
                                                }); 
                                                
                                                if toggle_ai {
                                                    *m_ai = M::MovementHold(1.0);
                                                    rebuild = true;
                                                }
                                            },
                                        };
                                        
                                        let toggle_ai = ui.button(None, format!("{b_ai:?}"));
                                        use BulletAiData as B;
                                        match b_ai {
                                            B::BulletHold => if toggle_ai {
                                                *b_ai = B::BulletPatternId(0);
                                                rebuild = true;
                                            },
                                            B::BulletPatternId(ref mut id) => {
                                                ui.separator();
                                                ui.group(hash!(), vec2(100., 80.), |ui| {
                                                    for i in 0..self.definitions.pattern_data.len() {
                                                        if ui.button(None, format!("Pattern #{i}")) {
                                                            *id = i;
                                                            rebuild = true;
                                                        }
                                                    }
                                                }); 
                                                
                                                if toggle_ai {
                                                    *b_ai = B::BulletHold;
                                                    rebuild = true;
                                                }
                                            },
                                        };
                                        
                                        if ui.button(None, "Delete Cycle") {
                                            delete_cycle = true;
                                        }
                                    });
                                },
                            }
                            
                            if delete_cycle {
                                *opt_cycle = None;
                                rebuild = true;
                            }
                        }
                    });
                    
                    let count = enemy.hitboxes.len();
                    let Vec2 { x: max_w, y: max_h } = enemy.body.size();
                    ui.tree_node(id(), &format!("hitboxes ({})", count), |ui| {
                        let mut delete_i = None;
                        
                        for (i, opt_rect) in data.hitboxes.iter_mut().enumerate() {
                            if let Some(ref mut r) = opt_rect {
                                let Rect { x, y, w, h } = *r;
                                ui.label(None, &format!("hitbox #{i} ------------"));
                                ui.slider(id(), "x-pos", -max_w..max_w, &mut r.x);
                                ui.slider(id(), "y-pos", -max_h..max_h, &mut r.y);
                                ui.slider(id(), "width", 1.0..max_w, &mut r.w);
                                ui.slider(id(), "height", 1.0..max_h, &mut r.h);
                                
                                if r.w != w || r.h != h || r.x != x || r.y != y {
                                    rebuild = true;
                                }
                                
                                if ui.button(None, "Delete") {
                                    delete_i = Some(i);
                                }
                            }
                        }
                        
                        if let Some(i) = delete_i {
                            data.hitboxes[i] = None;
                            rebuild = true;
                        }
                        
                        ui.separator();
                        if count < EnemyData::HITBOX_LIMIT && ui.button(None, "Add Hitbox") {
                            if let Some(i) = data.hitboxes.iter().position(|hb| hb.is_none()) {
                                data.hitboxes[i] = EnemyData::new_hitbox();
                                rebuild = true;
                            }
                        }
                    });
                });
                
                if rebuild {
                    *current_enemy_i = current_i;
                    *enemy = Enemy::new(current_i, enemy_position, &self.definitions);
                    self.bullets.clear();
                }
            }
            
            State::EditSchedule {
                ref mut substate,
                ref mut scroll,
                ref mut enemies,
            } => {
                let (_, scroll_y) = mouse_wheel();
				let scroll_multiplier = if is_key_down(KeyCode::LeftShift) { 10. } else { 1. };
                let scroll_speed = Scheduler::SCROLL_SPEED * scroll_multiplier;
                let scroll_y = scroll_y.clamp(-scroll_speed, scroll_speed);
                *scroll += scroll_y;
				
				let mut rebuild = false;
                
                for Enemy { ref texture, ref mut body, .. } in enemies.iter_mut() {
                    body.y += scroll_y;
                    canvas_image(texture, body, true, &mut draw_counter);
                } 
                
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
                    ui.label(None, &format!("Scroll: {scroll}"));
					ui.label(None, &format!("Enemy Count: {}", enemies.len()));
					
					if ui.button(None, "Stamp Tool") {
                        let mut preview_enemy = Enemy::new(0, Vec2::ZERO, &self.definitions);
                        preview_enemy.set_texture(SHMUP_ENEMY_TEXTURES[0]);
						*substate = EditScheduleState::Stamp(0, preview_enemy);
					}
					
					if ui.button(None, "Selection Tool") {
						*substate = EditScheduleState::Select(None, Vec::new());
					}
                });
				
				match substate {
					EditScheduleState::Stamp(ref mut enemy_i, ref mut preview_enemy) => {
						let texture = &preview_enemy.texture;
						let body = &mut preview_enemy.body;
						body.move_to(mouse - body.size() * 0.5);
						canvas_image(texture, body, true, &mut draw_counter);
						
						root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                            let enemy_data = &mut self.definitions.enemy_data;
                            
							ui.label(None, "Select Enemy to Add");
							for i in 0..enemy_data.len() {
								let checkbox = if i == *enemy_i { "|X|" } else { "| |" };
								if ui.button(None, format!("{checkbox} Enemy ID: {i}")) {
									*enemy_i = i;
                                    preview_enemy.set_texture(enemy_data[i].texture_id);
								}
							}
							
							if canvas_clicked() {
								let new_entry = ScheduleData {
									enemy_id: *enemy_i,
									x: mx - CANVAS.x,
									y: my - *scroll,
								};
								self.definitions.schedule_data.push(new_entry);
								rebuild = true;
							}							
						});
					},
					
					EditScheduleState::Select(ref mut selection_rect, ref mut selected) => {
						if canvas_clicked() {
							match selection_rect {
								// Start a new selection rect 
								None => *selection_rect = Some(Rect::new(mx, my, 1., 1.)),
								
								// Mouse moved outside of canvas while creating selection rect,
								// complete it.
								Some(ref mut r) => {
									let Vec2 { x: w, y: h } = mouse - r.point();
									r.w = w;
									r.h = h;
								},								
							};
						}
						
						if let Some(ref mut r) = *selection_rect {
							root_ui().canvas().rect(*r, Some(LIME), None);
							
							if is_mouse_button_down(MouseButton::Left) {
								let Vec2 { x: w, y: h } = mouse - r.point();
								*r = Rect::new(r.x, r.y, w, h);
							}
							
							// Gather all enemies in selection rect
							if is_mouse_button_released(MouseButton::Left) {
								// Rect::overlaps() won't work with negative dimensions
								if r.w < 0. {
									r.w *= -1.;
									r.x -= r.w;
								}
								if r.h < 0. {
									r.h *= -1.;
									r.y -= r.h;
								}
								
								*selected = enemies
									.iter()
									.enumerate()
									.filter(|(_, e)| r.overlaps(&e.body))
									.map(|(i, _)| i)
									.collect();
								*selection_rect = None;
							}
						}
						
						// Highlight all selected enemies 
						for body in selected.iter().map(|i| enemies[*i].body) {
							root_ui().canvas().rect(body, Some(LIME), None);
						}
						
						root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                            let schedule_data = &mut self.definitions.schedule_data;
                            
							for i in selected.iter() {
								let ScheduleData { enemy_id, x, y } = schedule_data[*i];
								let label = format!("{i}. ID: {enemy_id}, pos: ({x}, {y})");
								ui.label(None, &label);
							}
							
							if selected.len() > 0 && ui.button(None, "Delete All") {
								let mut list: Vec<_> = (0..enemies.len()).map(|_| true).collect();
								selected.iter().for_each(|i| list[*i] = false);
								let mut retain_iter = list.iter();
								schedule_data.retain(|_| *retain_iter.next().unwrap());
								selected.clear();
								rebuild = true;
							}
						});
					}
				}
				
				if rebuild {
					let canvas_enemy = |d: &ScheduleData| Enemy::new(
						d.enemy_id, vec2(d.x + CANVAS.x, d.y + *scroll), &self.definitions
					);
					enemies.clear();
					enemies.extend(self.definitions.schedule_data.iter().map(canvas_enemy));
				}
            },
		
            State::Preview { ref mut enemies, ref mut scheduler, ref mut scroll } => {
                // Update scheduler, move any spawned enemies into enemies vec 
                enemies.append(&mut scheduler.update());
                
                // Update all enemies' movement, remove enemy when it's movement is complete
                enemies.retain_mut(|e| match e.ai.update(&e.body.center(), &target, &mut self.bullets) {
                    Some(delta) => {
                        let body = &mut e.body;
                        body.move_to(body.point() + delta);
                        true
                    },
                    None => false,
                });
                
                for Enemy { ref texture, ref body, .. } in enemies.iter() {
                    canvas_image(texture, &body.offset(CANVAS.point()), true, &mut draw_counter);
                }
				
				*scroll -= Scheduler::SCROLL_SPEED * get_frame_time();
				
				root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
					ui.label(None, &format!("Scroll: {scroll}"));
				});
            }
        }
 
        // Update and draw bullets 
        self.move_bullets(); 
        self.bullets.retain(|b| CANVAS.overlaps(&b.body)); 
        self.draw_bullets(&mut draw_counter);
        
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export_definitions(self) { panic!("{e}") }
		}
		
		if is_key_pressed(KeyCode::Tab) {
			self.state = State::SelectEditor;
		}
		
		None 
	}
    
    fn move_bullets(&mut self) {
        let dt = Vec2::splat(get_frame_time());        
        for Bullet { ref mut body, ref velocity, .. } in self.bullets.iter_mut() {
            let pos = body.point() + *velocity * dt;
            body.move_to(pos);
        }
    }
    
    fn draw_bullets(&self, draw_counter: &mut u16) {        
        for Bullet { ref texture, ref body, .. } in self.bullets.iter() {
            canvas_image(texture, body, false, draw_counter);
        }
    }
}

// Returns lines connecting each point in the movement pattern for drawing
fn movement_pattern_lines(pattern: &MovementPattern) -> Vec<(Vec2, Vec2)> {
    pattern.points.windows(2).map(|w| (w[0].0, w[1].0)).collect()
}

fn canvas_image(t: &Texture2D, bounds: &Rect, flip_y: bool, draw_counter: &mut u16) {
    let mut rect = *bounds;
    if flip_y {
        rect.y += rect.h;
        rect.h *= -1.0;
    }
    root_ui().canvas().image(rect, t);
    
    // issue #724 workaround 
    *draw_counter += 1;
    if *draw_counter > MAX_TEXTURE_DRAWS {
        root_ui().canvas().rect(Rect::new(0., 0., 0., 0.), None, None);
        *draw_counter = 0;
    }
}

// Draw bullet trajectory of all bullets in Emitter
fn draw_bullet_trajectory(
	emitter: &Emitter, 
	emitter_position: Vec2, 
	enemy_position: Vec2, 
	target_position: Vec2
) {
	let dist = CANVAS.w;
	let Vec2 { x: target_x, y: target_y } = target_position - (enemy_position + emitter_position);
	let aim_angle = match emitter.aim {
		Aim::Angle(a) => a,
		Aim::Target => f32::atan2(target_y, target_x),
	};	
	for (_, b_pos, b_angle) in emitter.bullet_data.iter() {
		let Vec2 { x, y } = enemy_position + emitter_position + *b_pos;
		let x2 = x + (aim_angle + b_angle).cos() * dist;
		let y2 = y + (aim_angle + b_angle).sin() * dist;
		root_ui().canvas().line(vec2(x, y), vec2(x2, y2), Color::new(0.00, 0.62, 0.18, 0.3));
	}
}

// Draw bullet trajectory for all Emitters in BulletPattern 
fn draw_pattern_trajectory(pattern: &BulletPattern, enemy_position: Vec2, target_position: Vec2) {
    let BulletPattern(ref entries) = pattern;
    for (ref emitter, pos, _) in entries.iter() {
        draw_bullet_trajectory(emitter, *pos, enemy_position, target_position);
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
fn adjust_angle(ui: &mut Ui, id: u64, angle: f32) -> Option<f32> {
	let mut new_val = angle;	
	ui.label(None, &format!("Angle: {}°", angle.to_degrees()));
	ui.drag(id, "Drag", None, &mut new_val);
	
	match new_val != angle {
		true => Some(new_val),
		false => None,
	}
}

// Helper funciton to adjust the radius for BulletSplit::Circle, BulletSplit::Burst
fn adjust_radius(ui: &mut Ui, id: u64, radius: f32) -> Option<f32> {
	let mut new_val = radius;
	ui.label(None, &format!("Radius: {}", radius));
	ui.slider(id, "[1 .. 50]", 1.0..50.0, &mut new_val);
	
	match new_val != radius {
		true => Some(new_val),
		false => None,
	}
}

fn export_definitions(app: &ShmupConstructionKit) -> io::Result<()> {
    let defs = &app.definitions;
    
	let emitter_data = &defs.emitter_data;
	let emitter_count = emitter_data.len();
	
	let pattern_data = &defs.pattern_data;
	let pattern_count = pattern_data.len();
	
    let movement_data = &defs.movement_data;
    let movement_count = movement_data.len();
	
    let enemy_data = &defs.enemy_data;
    let enemy_count = enemy_data.len();
	
    let schedule_data = &defs.schedule_data;
    let schedule_count = schedule_data.len();
	
	let contents = format!(
"use macroquad::prelude::Rect;
use crate::shmup_construction_kit::{{
	emitter::{{ EmitterData, Aim::*, BulletSplit::* }},
	bullet_pattern::{{ EmitterEntry, PatternData }},
    movement_pattern::{{ MovementData, WaypointData }},
    enemy::{{ EnemyData, AiData, MovementAiData::*, BulletAiData::* }},
    scheduler::ScheduleData,
}};

pub const EMITTERS: [EmitterData; {emitter_count}] = {emitter_data:#?};

pub const BULLET_PATTERNS: [PatternData; {pattern_count}] = {pattern_data:#?};

pub const MOVEMENT: [MovementData; {movement_count}] = {movement_data:#?};

pub const ENEMIES: [EnemyData; {enemy_count}] = {enemy_data:#?};

pub const SCHEDULE: [ScheduleData; {schedule_count}] = {schedule_data:#?};"
	);
	
	let path = "src/shmup_construction_kit/definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully!");
	Ok(())
}