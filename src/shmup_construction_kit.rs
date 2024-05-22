mod bullet;
mod emitter;
mod bullet_pattern;
mod enemy;
mod definitions;

use std::{ io, fs };
use macroquad::{
	prelude::*,
	ui::{ root_ui, hash, Ui },
};
use crate::{
    assets::*,
	shmup_construction_kit::{
		bullet::Bullet,
		emitter::*,
		bullet_pattern::*,
        enemy::*,
	},
};

const MAX_TEXTURE_DRAWS: u16 = 832; // workaround for issue #724

const LEFT_MENU: Rect = Rect { x: 0., y: 0., w: 200., h: 300. };
const CANVAS: Rect = Rect { x: 200., y: 0., w: 400., h: 300. };
const RIGHT_MENU: Rect = Rect { x: 600., y: 0., w: 200., h: 300. };

enum PatternEditorState {
	EditEntries,
	EditId(usize),
	EditPosition(usize),
	EditStartTime(usize),
}

enum State {
    SelectEditor,
    EditEmitters {
        current_emitter_i: usize,
        emitter: Emitter,
        enemy: Option<Enemy>,
    },
	EditBulletPatterns {
        substate: PatternEditorState,
        current_pattern_i: usize,
        pattern: BulletPattern,
        enemy: Option<Enemy>,
    },
    EditEnemies {
        current_enemy_i: usize,
        enemy: Enemy,
        show_pattern: bool,
        show_hitboxes: bool,
    },
}

pub struct ShmupConstructionKit {
	state: State,
	emitter_data: Vec<EmitterData>,
	pattern_data: Vec<PatternData>,
    enemy_data: Vec<EnemyData>,
	bullets: Vec<Bullet>,
}

impl ShmupConstructionKit {
	pub fn new() -> Self {
		// Increase screen size to allow space for GUI
		request_new_screen_size(800.0, 300.0);
        
        let emitter_data = match definitions::EMITTERS.is_empty() {
            true => vec![EmitterData::new()],
            false => definitions::EMITTERS.to_vec(),
        };
        
        let pattern_data = match definitions::BULLET_PATTERNS.is_empty() {
            true => vec![PatternData::new()],
            false => definitions::BULLET_PATTERNS.to_vec(),
        };
        
        let enemy_data = match definitions::ENEMIES.is_empty() {
            true => vec![EnemyData::new()],
            false => definitions::ENEMIES.to_vec(),
        };
		
		Self {
			state: State::SelectEditor,
			emitter_data,
			pattern_data,
            enemy_data,
			bullets: Vec::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
        let (mx, my) = mouse_position();
        let enemy_position = CANVAS.center();
        let target = vec2(mx, my);
        let mut draw_counter = 0; // issue #724 
        
        // Update systems
        self.move_bullets(); 
        self.clear_offscreen_bullets();
		
		match self.state {	
            State::SelectEditor => {
                if is_key_pressed(KeyCode::Key1) {
                    self.state = State::EditEmitters {
                        current_emitter_i: 0,
                        emitter: Emitter::new(&self.emitter_data[0]),
                        enemy: None,
                    };
                }
                
                if is_key_pressed(KeyCode::Key2) {
                    self.state = State::EditBulletPatterns {
                        substate: PatternEditorState::EditEntries,
                        current_pattern_i: 0,
                        pattern: BulletPattern::new(&self.pattern_data[0]),
                        enemy: None,
                    };
                }
                
                if is_key_pressed(KeyCode::Key3) {
                    self.state = State::EditEnemies {
                        current_enemy_i: 0,
                        enemy: Enemy::new(&self.enemy_data[0], CANVAS.center()),
                        show_pattern: false,
                        show_hitboxes: true,
                    };
                }
            }
        
            State::EditEmitters {
                ref mut current_emitter_i,
                ref mut emitter,
                ref mut enemy,
            } => {
                let mut current_i = *current_emitter_i;
                let mut rebuild = false;
                
                self.bullets.append(&mut emitter.update(&enemy_position, &target));	
                if let Some(ref e) = *enemy { 
                    canvas_image(&e.texture, &e.body, true, &mut draw_counter);
                }
                draw_bullet_trajectory(emitter, Vec2::ZERO, enemy_position, target);
                
                // Left side pane: General info, select emitter to edit 
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
                    ui.label(None, &format!("Emitter ID: {}", current_i));
                    ui.label(None, &format!("FPS: {}", get_fps()));
                    ui.label(None, &format!("Bullets: {}", self.bullets.len().to_string()));
                    
                    ui.label(None, "Select Emitter");
                    ui.group(hash!(), vec2(87., 100.), |ui| {
                        for i in 0..self.emitter_data.len() {
                            if ui.button(None, format!("Emitter {i}")) {
                                current_i = i;
                                rebuild = true;
                            }
                        }
                    });
                    
                    if ui.button(None, "New Emitter") {
                        self.emitter_data.push(EmitterData::new());
                        current_i = self.emitter_data.len() - 1;
                        rebuild = true;
                    }
                    
                    ui.separator();
                    ui.label(None, "Select Enemy Texture");
                    ui.separator();
                    ui.group(hash!(), vec2(150., 80.), |ui| {
                        let options = ["None"].into_iter().chain(SHMUP_ENEMY_TEXTURES);
                        for (i, name) in options.enumerate() {
                            if ui.button(None, name) {
                                *enemy = match i == 0 {
                                    true => None,
                                    false => Some(
                                        test_enemy(SHMUP_ENEMY_TEXTURES[i - 1], enemy_position)
                                    ),
                                }
                            }
                        }
                    });
                });
                
                // Right side pane: Editable Properties of currently selected emitter
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                    let data = &mut self.emitter_data[current_i];
                    
                    ui.tree_node(hash!(), "Aim", |ui| {
                        let aim = match data.aim {
                            Aim::Angle(_) => 0,
                            Aim::Target => 1,
                        };
                        
                        let mut new_val = aim;				
                        ui.combo_box(hash!(), "Aim Type", &["Angle", "Target"], &mut new_val);
                        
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
                            if is_mouse_button_pressed(MouseButton::Left) {
                                if !ui.is_mouse_over(vec2(mx, my)) {
                                    let Vec2 { x, y } = enemy_position;
                                    *a = f32::atan2(my - y, mx - x);                                    
                                    rebuild = true;
                                }
                            }
                        }
                    });
                    
                    ui.tree_node(hash!(), "Shot Count", |ui| {
                        if let Some(new_val) = adjust_count(ui, data.shot_count) {
                            data.shot_count = new_val;
                            rebuild = true;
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
                            rebuild = true;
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
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(hash!(), "Sweep Angle", |ui| {
                        if let Some(new_val) = adjust_angle(ui, data.sweep_angle) {
                            data.sweep_angle = new_val;
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(hash!(), "Bullet Texture", |ui| {				
                        ui.label(None, data.bullet_texture);
                        ui.separator();
                        ui.group(hash!(), vec2(150., 70.), |ui| {
                            for (i, name) in SHMUP_BULLET_TEXTURES.into_iter().enumerate() {
                                if ui.button(None, name) {
                                    data.bullet_texture = SHMUP_BULLET_TEXTURES[i];
                                    rebuild = true;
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
                            rebuild = true;
                        }
                    });
                    
                    ui.tree_node(hash!(), "Bullet Split", |ui| {                        
                        let options = ["None", "Spread", "Circle", "Burst"];
                        ui.separator();
                        ui.group(hash!(), vec2(90., 90.), |ui| {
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
                                    
                                    if let Some(new_val) = adjust_angle(ui, *angle) {
                                        *angle = new_val;
                                        rebuild = true;
                                    }
                                },
                                BulletSplit::Circle { ref mut count, ref mut radius } => {
                                    if let Some(new_val) = adjust_count(ui, *count) {
                                        *count = new_val;
                                        rebuild = true;
                                    }
                                    
                                    if let Some(new_val) = adjust_radius(ui, *radius) {
                                        *radius = new_val;
                                        rebuild =  true;
                                    }
                                },
                                BulletSplit::Burst { ref mut count, ref mut radius } => {
                                    if let Some(new_val) = adjust_count(ui, *count) {
                                        *count = new_val;
                                        rebuild = true;
                                    }
                                    
                                    if let Some(new_val) = adjust_radius(ui, *radius) {
                                        *radius = new_val;
                                        rebuild =  true;
                                    }
                                },
                            }
                        }
                    });
                
                    ui.tree_node(hash!(), "Bullet Class", |ui| {
                        let is_enemy = data.is_enemy;
                        let mut new_val = is_enemy;
                        
                        let label = if is_enemy { "Enemy Bullet" } else { "Player Bullet" };
                        ui.checkbox(hash!(), label, &mut new_val);
                        
                        if new_val != is_enemy {
                            data.is_enemy = new_val;
                            rebuild = true;
                        }
                    });
                });
                
                if rebuild {
                    *current_emitter_i = current_i;
                    *emitter = Emitter::new(&self.emitter_data[current_i]);
                    self.bullets.clear();
                }
            },
        	
            State::EditBulletPatterns {
                ref mut substate,
                ref mut current_pattern_i,
                ref mut pattern,
                ref mut enemy,
            } => { 
				let mut current_i = *current_pattern_i;
				let mut rebuild = false;
				
				// Update currently selected bullet pattern and all bullets 
				self.bullets.append(&mut pattern.update(&enemy_position, &target));	
                if let Some(ref e) = *enemy {
                    canvas_image(&e.texture, &e.body, true, &mut draw_counter);
                }
				draw_pattern_trajectory(pattern, enemy_position, target);
				
				// Left panel: General info, Select or Add Bullet Pattern
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
					ui.label(None, &format!("Pattern ID: {}", current_i));
					ui.label(None, &format!("FPS: {}", get_fps()));
					ui.label(None, &format!("Bullets: {}", self.bullets.len()));
					
					ui.label(None, "Select Pattern");
					ui.group(hash!(), vec2(85., 100.), |ui| {
						for i in 0..self.pattern_data.len() {
							if ui.button(None, format!("Pattern {i}")) {
								current_i = i;
                                rebuild = true;
							}
						}
					});
					
					if ui.button(None, "New Pattern") {
						self.pattern_data.push(PatternData::new());
						current_i = self.pattern_data.len() - 1;
                        rebuild = true;
					}
                    
                    ui.separator();
                    ui.label(None, "Select Enemy Texture");
                    ui.separator();
                    ui.group(hash!(), vec2(150., 80.), |ui| {
                        let options = ["None"].into_iter().chain(SHMUP_ENEMY_TEXTURES);
                        for (i, name) in options.enumerate() {
                            if ui.button(None, name) {
                                *enemy = match i == 0 {
                                    true => None,
                                    false => Some(
                                        test_enemy(SHMUP_ENEMY_TEXTURES[i - 1], enemy_position)
                                    ),
                                }
                            }
                        }
                    });
				});
                
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                    let emitter_entries = &mut self.pattern_data[current_i].emitter_entries;
                    
                    match *substate {
                        PatternEditorState::EditEntries => {
                            for (i, entry) in emitter_entries.iter_mut().enumerate() {
                                if let Some(emitter) = entry {
                                    ui.label(None, &format!("Emitter Entry #{i}"));
                                    
                                    let EmitterEntry { id, x, y, start_time } = emitter;
                                    let next_state = if ui.button(None, format!("Emitter ID: {id}")) {
                                        Some(PatternEditorState::EditId(i))
                                    } else if ui.button(None, format!("Position: ({x}, {y})")) {
                                        Some(PatternEditorState::EditPosition(i))
                                    } else if ui.button(None, format!("Start Time: {start_time:.2}")) {
                                        Some(PatternEditorState::EditStartTime(i))
                                    } else {
                                        None
                                    };
                                    
                                    if let Some(s) = next_state {
                                        *substate = s;
                                    }
                                }
                            }
                            
                            // Add a new emitter if there's space
                            if pattern.0.len() < 5 && ui.button(None, "Add Emitter") {
                                if let Some(i) = emitter_entries.iter().position(|e| e.is_none()) {
                                    emitter_entries[i] = Some(EmitterEntry::default());
                                    rebuild = true;
                                }	
                            }
                        },
                        
                        PatternEditorState::EditId(entry_i) => {
                            ui.label(None, "Select Emitter ID");
                            ui.label(None, "SPACE to confirm selection");
                            
                            for i in 0..definitions::EMITTERS.len() {
                                if ui.button(None, format!("Emitter ID: {i}")) {
                                    if let Some(ref mut emitter) = emitter_entries[entry_i] {
                                        emitter.id = i;
                                        rebuild = true;
                                    }
                                }
                            }	

                            if is_key_pressed(KeyCode::Space) {
                                *substate = PatternEditorState::EditEntries;
                            }
                        },
                        
                        PatternEditorState::EditPosition(entry_i) => {
                            ui.label(None, "Click to position emitter");
                            ui.label(None, "SPACE to confirm position");
                            
                            if is_mouse_button_pressed(MouseButton::Left) {
                                if let Some(ref mut emitter) = emitter_entries[entry_i] {
                                    [emitter.x, emitter.y] = (target - enemy_position).to_array();
                                    rebuild = true;
                                }
                            }

                            if is_key_pressed(KeyCode::Space) {
                                *substate = PatternEditorState::EditEntries;
                            }
                        },
                        
                        PatternEditorState::EditStartTime(entry_i) => {
                            ui.label(None, "Adjust start delay");
                            ui.label(None, "SPACE to confirm");
                            if let Some(ref mut emitter) = emitter_entries[entry_i] {
                                let prev = emitter.start_time;
                                ui.slider(hash!(), "[1 .. 10]", 1.0..10.0, &mut emitter.start_time);
                                if prev != emitter.start_time {
                                    rebuild = true;
                                }
                            }
                            
                            if is_key_pressed(KeyCode::Space) {
                                *substate = PatternEditorState::EditEntries;
                            }
                        },
                    }			
                });
                
                // Recreate current bullet pattern with updated pattern data 
                if rebuild {
                    *current_pattern_i = current_i;
                    *pattern = BulletPattern::new(&self.pattern_data[current_i]);
                    self.bullets.clear();
                }
			},
		
            State::EditEnemies {
                ref mut current_enemy_i,
                ref mut enemy,
                ref mut show_pattern,
                ref mut show_hitboxes,
            } => {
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
                    let (pattern, pos) = (&mut enemy.bullet_pattern, enemy_position);
                    self.bullets.append(&mut pattern.update(&pos, &target));
                    draw_pattern_trajectory(pattern, pos, target);
                }
                
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
                    ui.label(None, &format!("Current Enemy ID: {current_i}"));
                    ui.label(None, "Select Enemy:");
					ui.group(hash!(), vec2(85., 100.), |ui| {
						for i in 0..self.enemy_data.len() {
							if ui.button(None, format!("Enemy {i}")) && i != current_i {
                                current_i = i;
                                rebuild = true;
							}
						}
					});
                    
                    if ui.button(None, "New Enemy") {
                        self.enemy_data.push(EnemyData::new());
                        current_i = self.enemy_data.len() - 1;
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
                    let data = &mut self.enemy_data[current_i];
                    
                    ui.tree_node(hash!(), &format!("texture_id: {}", data.texture_id), |ui| {
                        ui.separator();
                        ui.group(hash!(), vec2(150., 150.), |ui| {
                            for (i, name) in SHMUP_ENEMY_TEXTURES.iter().enumerate() {
                                if ui.button(None, *name) {
                                    data.texture_id = SHMUP_ENEMY_TEXTURES[i];
                                    rebuild = true;
                                }
                            }
                        });
                    });
                    
                    let label = format!("bullet_pattern_id: {}", data.bullet_pattern_id);
                    ui.tree_node(hash!(), &label, |ui| {                        
                        ui.separator();
                        ui.group(hash!(), vec2(150., 150.), |ui| {
                            for i in 0..self.pattern_data.len() {
                                if ui.button(None, format!("Pattern {i}")) {
                                    data.bullet_pattern_id = i;
                                    rebuild = true;
                                }
                            }
                        });
                    });
                    
                    let count = enemy.hitboxes.len();
                    ui.tree_node(hash!(), &format!("hitboxes ({})", count), |ui| {
                        let Vec2 { x: max_w, y: max_h } = enemy.body.size();
                        let mut delete_i = None;
                        let mut c = 0_u64;
                        let mut hash = || {
                            c += 1;
                            hash!(c)
                        };
                        
                        for (i, opt_rect) in data.hitboxes.iter_mut().enumerate() {
                            if let Some(ref mut r) = opt_rect {
                                let Rect { x, y, w, h } = *r;
                                
                                ui.tree_node(hash(), &format!("hitbox #{i}"), |ui| {
                                    ui.slider(hash(), "x-pos", -max_w..max_w, &mut r.x);
                                    ui.slider(hash(), "y-pos", -max_h..max_h, &mut r.y);
                                    ui.slider(hash(), "width", 1.0..max_w, &mut r.w);
                                    ui.slider(hash(), "height", 1.0..max_h, &mut r.h);
                                    
                                    if r.w != w || r.h != h || r.x != x || r.y != y {
                                        rebuild = true;
                                    }
                                    
                                    if ui.button(None, "Delete") {
                                        delete_i = Some(i);
                                    }
                                });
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
                    *enemy = Enemy::new(&self.enemy_data[current_i], enemy_position);
                    self.bullets.clear();
                }
            }
        }
 
        // Draw systems
        self.draw_bullets(&mut draw_counter);
        
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export_definitions(self) { panic!("{e}") }
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
    
    fn move_bullets(&mut self) {
        let dt = Vec2::splat(get_frame_time());        
        for Bullet { ref mut body, ref velocity, .. } in self.bullets.iter_mut() {
            let pos = body.point() + *velocity * dt;
            body.move_to(pos);
        }
    }
    
    fn clear_offscreen_bullets(&mut self) {
		self.bullets.retain(|b| CANVAS.overlaps(&b.body)); 
    }
    
    fn draw_bullets(&self, draw_counter: &mut u16) {        
        for Bullet { ref texture, ref body, .. } in self.bullets.iter() {
            canvas_image(texture, body, false, draw_counter);
        }
    }
}

// Create a test enemy with specified texture for display purposes in editors
fn test_enemy(texture_id: &'static str, position: Vec2) -> Enemy {
    let mut test_data = EnemyData::new();
    test_data.texture_id = texture_id;    
    Enemy::new(&test_data, position)
}

fn canvas_image(texture: &Texture2D, bounds: &Rect, flip_y: bool, draw_counter: &mut u16) {
    let mut rect = *bounds;
    if flip_y {
        rect.y += rect.h;
        rect.h *= -1.0;
    }
    root_ui().canvas().image(rect, texture);
    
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

fn export_definitions(app: &ShmupConstructionKit) -> io::Result<()> {
	let emitter_data = &app.emitter_data;
	let emitter_count = emitter_data.len();
	let pattern_data = &app.pattern_data;
	let pattern_count = pattern_data.len();
    let enemy_data = &app.enemy_data;
    let enemy_count = enemy_data.len();
	
	let contents = format!(
"use macroquad::prelude::Rect;
use crate::shmup_construction_kit::{{
	emitter::{{ EmitterData, Aim::*, BulletSplit::* }},
	bullet_pattern::{{ EmitterEntry, PatternData }},
    enemy::EnemyData,
}};

pub const EMITTERS: [EmitterData; {emitter_count}] = {emitter_data:#?};

pub const BULLET_PATTERNS: [PatternData; {pattern_count}] = {pattern_data:#?};

pub const ENEMIES: [EnemyData; {enemy_count}] = {enemy_data:#?};"
	);
	
	let path = "src/shmup_construction_kit/definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully!");
	Ok(())
}