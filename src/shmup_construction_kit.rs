mod bullet;
mod emitter;
mod bullet_pattern;
mod movement_pattern;
mod ai;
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
    utils::{ text_ex, TextParams },
	shmup_construction_kit::{
        definitions::get_definitions,
		bullet::{ Bullet, BulletSize },
		emitter::*,
		bullet_pattern::*,
		ai::*,
        enemy::*,
        scheduler::*,
	},
};

const MAX_TEXTURE_DRAWS: u16 = 832; // workaround for issue #724

const LEFT_MENU: Rect = Rect { x: 0., y: 0., w: 200., h: 300. };
const CANVAS: Rect = Rect { x: 200., y: 0., w: SCREEN_RECT.w, h: SCREEN_RECT.h };
const RIGHT_MENU: Rect = Rect { x: 600., y: 0., w: 200., h: 300. };

#[derive(Debug)]
pub struct ShmupDefinitions {
    pub emitter_data: Vec<EmitterData>,
    pub pattern_data: Vec<PatternData>,
    pub ai_data: Vec<AiData>,
    pub enemy_data: Vec<EnemyData>,
    pub schedule_data: Vec<ScheduleData>,
}

impl ShmupDefinitions {
    fn new() -> Self {  
        let mut definitions = get_definitions();
        
        if definitions.emitter_data.is_empty() {
            definitions.emitter_data.push(EmitterData::new());
        }
        
        if definitions.pattern_data.is_empty() {
            definitions.pattern_data.push(PatternData::new());
        }
        
        if definitions.ai_data.is_empty() {
            definitions.ai_data.push(AiData::new());
        }
        
        if definitions.enemy_data.is_empty() {
            definitions.enemy_data.push(EnemyData::new());
        }
        
        definitions
    }
}

struct StampGrid {
    w: usize, 
    h: usize,    
    x_scale: f32,
    y_scale: f32,
    x_sheer: f32,
    y_sheer: f32,
    array: Vec<Vec2>,
}

impl StampGrid {
    fn new() -> Self {
        Self {
            w: 1, 
            h: 1,
            x_scale: 20.0,
            y_scale: 20.0,
            x_sheer: 0.0,
            y_sheer: 0.0,
            array: vec![Vec2::ZERO],
        }
    }
    
    fn rebuild(&mut self) {
        self.array = std::iter::repeat(Vec2::ZERO).take(self.w * self.h).collect();
        
        // Apply transforms
        let h = self.h as f32;
        let w = self.w as f32;
        for y in 0..self.h {
            let y = y as f32;
            let x_sheer = self.x_sheer * ((h - y) / h);
            for x in 0..self.w {
                let x = x as f32;
                let y_sheer = self.y_sheer * ((w - x) / w);
                let sheer = vec2(x_sheer, y_sheer);
                let sheer = sheer - vec2(self.x_sheer, self.y_sheer); // offset to lock top left in grid to mouse.
                let scale = vec2(self.x_scale * x, self.y_scale * y);
                self.array[(y * w + x) as usize] += scale + sheer;
            }
        }
    }
}

enum EditScheduleState {
	Stamp(usize, Enemy, StampGrid),
	Select(Option<Rect>, Vec<usize>),
}

enum NewAction {
    Replace(usize),
    Insert(usize),
    Append,
}

enum EditAiState {
    Edit,
    MoveWaypoint {
        action_i: usize,
        waypoint_part: &'static str,
    },
    NewAction(NewAction),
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
        preview_enemy: Enemy,        
    },
	EditAi {
        current_ai_i: usize,
        enemy: Enemy,
        spawn_pos: Vec2,
        movement_lines: Vec<(Vec2, Vec2)>,
        substate: EditAiState,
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

// Just used to save index of currently selected emitter/bullet pattern/etc. 
// and preview enemy texture between editors
struct Cache {
    emitter: usize,
    pattern: usize,
    ai: usize,
    enemy: usize,
    texture: &'static str,
}

pub struct ShmupConstructionKit {
	state: State,
	bullets: Vec<Bullet>,
	definitions: ShmupDefinitions,
    cache: Cache,
}

impl ShmupConstructionKit {
	pub fn new() -> Self {
		// Increase screen size to allow space for GUI
		request_new_screen_size(800.0, 300.0);
		
		Self {
			state: State::SelectEditor,
			bullets: Vec::new(),
			definitions: ShmupDefinitions::new(),
            cache: Cache {
                emitter: 0,
                pattern: 0,
                ai: 0,
                enemy: 0,
                texture: SHMUP_ENEMY_TEXTURES[0],
            }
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
		
		let mouse_clicked = || is_mouse_button_pressed(MouseButton::Left);
		let canvas_clicked = || mouse_clicked() && CANVAS.contains(mouse);
        
		match self.state {	
            State::SelectEditor => {                
				root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
                    text_ex("Select Editor", TextParams { x: 200., y: 150., size: 32, ..Default::default() });
                    
					if ui.button(None, "Edit Emitters") {
                        let i = self.cache.emitter;
						self.state = State::EditEmitters {
							current_emitter_i: i,
							emitter: Emitter::new(i, &self.definitions),
						};
					}
					
					if ui.button(None, "Edit Bullet Patterns") {
                        let i = self.cache.pattern;
                        let pos = enemy_position - vec2(0.0, CANVAS.h * 0.25);
                        let mut preview_enemy = Enemy::new(0, pos, &self.definitions);
                        preview_enemy.set_texture(self.cache.texture);
						self.state = State::EditBulletPatterns {
							current_pattern_i: i,
							pattern: BulletPattern::new(i, &self.definitions),
							preview_enemy,
						};
					}
                    
                    if ui.button(None, "Edit AI") {
                        let spawn_pos = vec2(CANVAS.center().x, CANVAS.top());
                        let i = self.cache.ai;
                        let mut enemy = Enemy::new(0, spawn_pos, &self.definitions);
                        enemy.set_texture(self.cache.texture);
                        enemy.ai = Ai::new(i, spawn_pos, &self.definitions);
                        let movement_lines = enemy.ai.movement_lines();
                        
                        self.state = State::EditAi {
                            current_ai_i: i,
                            enemy,
                            spawn_pos,
                            movement_lines,
                            substate: EditAiState::Edit,
                        }
                    }
					
					if ui.button(None, "Edit Enemies") {
                        let i = self.cache.enemy;
						self.state = State::EditEnemies {
							current_enemy_i: i,
							enemy: Enemy::new(i, enemy_position, &self.definitions),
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
							substate: EditScheduleState::Stamp(0, preview_enemy, StampGrid::new()),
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
                    
                    if ui.button(None, "New Emitter") {
                        emitter_data.push(EmitterData::new());
                        current_i = emitter_data.len() - 1;
                        rebuild = true;
                    }
                    
                    ui.label(None, "Select Emitter");
                    for i in 0..emitter_data.len() {
                        if ui.button(None, format!("Emitter {i}")) {
                            current_i = i;
                            rebuild = true;
                        }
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
                        if let Some(new_val) = adjust_angle(ui, data.sweep_angle) {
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
                        
                        ui.slider(id(), "[10 .. 300]", 10.0..300.0, &mut new_val);	
                        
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
                let enemy_position = enemy_position - vec2(0.0, CANVAS.h * 0.25);
                let pattern_data = &mut self.definitions.pattern_data;
				let mut current_i = *current_pattern_i;
				let mut rebuild = false;
				
				// Update currently selected bullet pattern and all bullets 
                pattern.update(&enemy_position, &target, &mut self.bullets);
                canvas_image(&preview_enemy.texture, &preview_enemy.body, true, &mut draw_counter);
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
                    
                    ui.tree_node(hash!(), "Select Enemy Texture", |ui| {
                        for texture_id in SHMUP_ENEMY_TEXTURES.into_iter() {
                            if ui.button(None, texture_id) {
                                preview_enemy.set_texture(texture_id);
                                self.cache.texture = texture_id;
                            }
                        }
                    });
				});
                
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                    let emitter_entries = &mut pattern_data[current_i].emitter_entries;
                    let mut delete_i = None;
                    
                    for (i, emitter) in emitter_entries.iter_mut().enumerate() {                        
                        ui.label(None, &format!("---- Emitter Entry #{i} ----"));
                        
                        let (x, y) = (emitter.x, emitter.y);
                        let inc = if is_key_down(KeyCode::LeftShift) { 10. } else { 1. };
                        ui.label(None, &format!("pos:({x:3},{y:3})"));
                        ui.same_line(0.);
                        if ui.button(None, "-x") { emitter.x -= inc };
                        ui.same_line(0.);
                        if ui.button(None, "+x") { emitter.x += inc };
                        ui.same_line(0.);
                        if ui.button(None, "-y") { emitter.y -= inc };
                        ui.same_line(0.);
                        if ui.button(None, "+y") { emitter.y += inc };
                        
                        let eid = emitter.id;
                        let inc = inc as usize;
                        let last_id = self.definitions.emitter_data.len() - 1;
                        ui.label(None, &format!("id: {eid:2}"));
                        ui.same_line(0.);
                        if ui.button(None, "<<") { emitter.id = 0 }
                        ui.same_line(0.);
                        if ui.button(None, " < ") { emitter.id = if inc > eid { 0 } else { eid - inc } }
                        ui.same_line(0.);
                        if ui.button(None, " > ") { emitter.id = (eid + inc).min(last_id) }
                        ui.same_line(0.);
                        if ui.button(None, ">>") { emitter.id = last_id }
                        
                        let st = emitter.start_time;
                        let inc = (inc as f32) * 0.1;
                        ui.label(None, &format!("delay: {st:.1}"));
                        ui.same_line(0.);
                        if ui.button(None, " - ") { emitter.start_time = (st - inc).max(0.) }
                        ui.same_line(0.);
                        if ui.button(None, " + ") { emitter.start_time += inc } 
                        
                        if emitter.x != x || emitter.y != y || emitter.id != eid || emitter.start_time != st { 
                            rebuild = true 
                        }
                        
                        if ui.button(None, "Delete") {
                            delete_i = Some(i);
                        }
                        
                        ui.label(None, &format!("----------------------------")); 
                    }
                    
                    if let Some(i) = delete_i {
                        emitter_entries.remove(i);
                        rebuild = true;
                    }
                    
                    if ui.button(None, "Add Emitter") {
                        emitter_entries.push(EmitterEntry::default());
                        rebuild = true;
                    }		
                });
                
                // Recreate current bullet pattern with updated pattern data 
                if rebuild {
                    *current_pattern_i = current_i;
                    *pattern = BulletPattern::new(current_i, &self.definitions);
                    self.bullets.clear();
                }
			},
		
            State::EditAi {
                ref mut current_ai_i,
                ref mut enemy,
                ref mut spawn_pos,
                ref mut movement_lines,
                ref mut substate,
            } => {                
                movement_lines.iter().for_each(|(v1, v2)| root_ui().canvas().line(*v1, *v2, LIME));
                canvas_image(&enemy.texture, &enemy.body, true, &mut draw_counter);
                enemy.update(target, &self.definitions, &mut self.bullets);
                
                let ai_data =  &mut self.definitions.ai_data;
                let mut current_i = *current_ai_i;
                let mut rebuild = false;
                
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
                    ui.tree_node(hash!(), &format!("Current AI: {current_i}"), |ui| {
                        for i in 0..ai_data.len() {
                            if ui.button(None, format!("AI ID #{i}")) && current_i != i {
                                current_i = i;
                                rebuild = true;
                            }
                        }
                    });
                    
                    if ui.button(None, "New AI") {
                        ai_data.push(AiData::new()); 
                        current_i = ai_data.len() - 1;
                        rebuild = true;
                    }
                    
                    ui.tree_node(hash!(), "Select Enemy Texture", |ui| {
                        for texture_id in SHMUP_ENEMY_TEXTURES.into_iter() {
                            if ui.button(None, texture_id) {
                                enemy.set_texture(texture_id);
                                self.cache.texture = texture_id;
                            }
                        }
                    });
                });
				
				let sequence = &mut ai_data[current_i].sequence;
				
				if CANVAS.contains(mouse) {
					for (i, action) in sequence.iter_mut().enumerate() {
						if let AiAction::MoveToDestination { 
							ref destination, 
							ref curve_handle, 
							.. 
						} = action {
							let Vec2 { x, y } = *spawn_pos;
							let (w, h) = (16.0, 16.0);
							let off = -vec2(w * 0.5, h * 0.5);
							let Color { r, g, b, .. } = LIME;
							let c = Color::new(r, g, b, 0.5);
							
							let (d_x, d_y) = *destination;
							let dest_rect = Rect::new(x + d_x, y + d_y, w, h).offset(off);
							root_ui().canvas().rect(dest_rect, None, c);
							if mouse_clicked() && dest_rect.contains(mouse) {
                                *substate = EditAiState::MoveWaypoint { 
                                    action_i: i,
                                    waypoint_part: "destination",
                                };
							}
							
							if let Some((h_x, h_y)) = *curve_handle {
								let handle_rect = Rect::new(x + h_x, y + h_y, w, h).offset(off);
								root_ui().canvas().rect(handle_rect, None, c);
								if mouse_clicked() && handle_rect.contains(mouse) {
                                    *substate = EditAiState::MoveWaypoint { 
                                        action_i: i,
                                        waypoint_part: "curve_handle",
                                    };
								}
							}
						}
					}
				}
                
                root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
					match substate {
						EditAiState::Edit => {
							let shift_held = is_key_down(KeyCode::LeftShift);
                            let mut delete_i = None;
                            
							for (i, action) in sequence.iter_mut().enumerate() {
								match action {
									AiAction::MoveToDestination { 
										ref destination, ref mut curve_handle, ref mut movespeed 
									} => {
										ui.label(None, &format!("{i}) MoveToDestination"));
										ui.label(None, &format!("- dest: {destination:?}"));
                                        match curve_handle {
                                            Some(ref pos) => if ui.button(None, format!("- curve: {pos:?}")) {
                                                *curve_handle = None;
                                                rebuild = true;
                                            }
                                            None => if ui.button(None, "- linear") {
                                                *curve_handle = Some((0., 0.));
                                                rebuild = true;
                                            }
                                        }
										
										let inc = if shift_held { 10.0 } else { 1.0 };
										ui.label(None, &format!("- movespeed: {movespeed}"));
										ui.same_line(0.);
										if ui.button(None, " - ") {
											*movespeed -= inc;
											*movespeed = movespeed.max(1.0);
											rebuild = true;
										} 
										ui.same_line(0.);
										if ui.button(None, " + ") {
											*movespeed += inc;
											rebuild = true;
										}
									},
									AiAction::PauseMovement(ref mut duration) => {
										ui.label(None, &format!("{i}) PauseMovement"));
										ui.label(None, &format!("- duration: {duration:.1}"));
										ui.same_line(0.);
										let inc = if shift_held { 1.0 } else { 0.1 };
										if ui.button(None, " - ") {
											*duration -= inc;
											*duration = duration.max(0.1);
											rebuild = true;
										}
										ui.same_line(0.);
										if ui.button(None, " + ") {
											*duration += inc;
											rebuild = true;
										}
									},
									AiAction::FireBulletPattern(ref mut pattern_id) => {
										ui.label(None, &format!("{i}) FireBulletPattern"));
										ui.label(None, &format!("pattern_id: {pattern_id}"));
                                        ui.same_line(0.);
                                        if ui.button(None, " < ") && *pattern_id > 0 {
                                            *pattern_id -= 1;
                                        }
                                        ui.same_line(0.);
                                        let max = self.definitions.pattern_data.len() - 1;
                                        if ui.button(None, " > ") && *pattern_id < max {
                                            *pattern_id += 1;
                                        }
									},
									AiAction::StopFiring => {
										ui.label(None, &format!("{i}) StopFiring"));
									},
									AiAction::Loop { ref mut jump_i, ref mut count } => {
										ui.label(None, &format!("{i}) Loop"));
										ui.label(None, &format!("- jump_i: {jump_i}"));
										ui.same_line(0.);
										if ui.button(None, " - ") && *jump_i > 0 {
											*jump_i -= 1;
											rebuild = true;
										}
										ui.same_line(0.);
										if ui.button(None, " + ") {
											*jump_i += 1;
											// Can't loop to itself or any action past itself
											*jump_i = usize::min(*jump_i, i - 1); 
											rebuild = true;
										}
                                        
                                        match count {
                                            Some(ref mut c) => {
                                                let set_to_infinite = ui.button(None, format!("- count: {c:2}"));
                                                ui.same_line(0.);
                                                if ui.button(None, " - ") && *c > 1 {
                                                    *c -= 1;
                                                    rebuild = true;
                                                }
                                                ui.same_line(0.);
                                                if ui.button(None, " + ") {
                                                    *c += 1;
                                                    rebuild = true;
                                                }
                                                if set_to_infinite {
                                                    *count = None;
                                                    rebuild = true;
                                                }
                                            },
                                            None => if ui.button(None, "- Infinite Loop") {
                                                *count = Some(1);
                                                rebuild = true;
                                            }
                                        }
									},
								}
                                
                                if ui.button(None, "- Change this action") {
                                    *substate = EditAiState::NewAction(NewAction::Replace(i));
                                    break;
                                } else if ui.button(None, "- Delete this action") {
                                    delete_i = Some(i);
                                    break;
                                } else if ui.button(None, "- Insert new action above") {
                                    *substate = EditAiState::NewAction(NewAction::Insert(i));
                                    break;
                                }
                                
                                ui.label(None, "--------------------------");
							} 
                            
                            if ui.button(None, "New action") {
                                *substate = EditAiState::NewAction(NewAction::Append); 
                            }
                            
                            if let Some(i) = delete_i {
                                sequence.remove(i);
                                rebuild = true;
                            }
						},
						
						EditAiState::MoveWaypoint { action_i, waypoint_part } => {
							if let AiAction::MoveToDestination { 
								ref mut destination, 
								ref mut curve_handle, 
								..
							} = sequence[*action_i] {
                                ui.label(None, &format!("{action_i}) MoveToDestination"));
                                ui.label(None, &format!("- dest: {destination:?}"));
                                match curve_handle {
                                    Some(ref pos) => ui.label(None, &format!("- curve: {pos:?}")),
                                    None => ui.label(None, "- linear"),
                                }                                
                                ui.label(None, "--------------------------");
                                
								let Vec2 { x, y } = mouse - *spawn_pos;
								match *waypoint_part {
									"destination" => *destination = (x, y),
									"curve_handle" => *curve_handle = Some((x, y)),
									_ => (),
								}
								rebuild = true;
							}
							
							if is_mouse_button_released(MouseButton::Left) {
                                *substate = EditAiState::Edit;
							}
						},
                        
                        EditAiState::NewAction(operation) => {
                            let action_list = [
                                "MoveToDestination",
                                "PauseMovement",
                                "FireBulletPattern",
                                "StopFiring",
                                "Loop",
                            ];                            
                            
                            for (i, action_name) in action_list.iter().enumerate() {
                                if ui.button(None, action_name.to_string()) {
                                    let new_action = match i {
                                        0 => AiAction::MoveToDestination { 
                                            destination: (0., 0.),
                                            curve_handle: None,
                                            movespeed: 120.0,
                                        },
                                        1 => AiAction::PauseMovement(1.0),
                                        2 => AiAction::FireBulletPattern(0),
                                        3 => AiAction::StopFiring,
                                        4 => AiAction::Loop {
                                            jump_i: 0,
                                            count: Some(1),
                                        },
                                        _ => panic!(),
                                    };
                                    
                                    match operation {
                                        NewAction::Replace(i) => sequence[*i] = new_action,
                                        NewAction::Insert(i) => sequence.insert(*i, new_action),
                                        NewAction::Append => sequence.push(new_action),
                                    }
                                    rebuild = true;
                                    *substate = EditAiState::Edit;
                                    break;
                                }
                            }                            
                            
                            ui.label(None, "--------------------------");
                            
                            if ui.button(None, "Back") {
                                *substate = EditAiState::Edit;
                            }
                        },
					} 
                });
                
                if rebuild {
                    *current_ai_i = current_i;
                    enemy.body.move_to(*spawn_pos - enemy.body.size() * 0.5);
                    enemy.ai = Ai::new(current_i, *spawn_pos, &self.definitions);
                    *movement_lines = enemy.ai.movement_lines();
                    self.bullets.clear();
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
                    // enemy.ai.update(&enemy_position, &target, &mut self.bullets); TODO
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
                    
                    ui.tree_node(hash!(), &format!("texture_id: {}", data.texture_id), |ui| { 
                        for (i, name) in SHMUP_ENEMY_TEXTURES.iter().enumerate() {
                            if ui.button(None, *name) {
                                data.texture_id = SHMUP_ENEMY_TEXTURES[i];
                                rebuild = true;
                            }
                        }
                    });
                    
                    ui.tree_node(hash!(), &format!("ai_id: {}", data.ai_id), |ui| {
                        for i in 0..self.definitions.ai_data.len() {
                            if ui.button(None, format!("AI: {}", i)) {
                                data.ai_id = i;
                                rebuild = true;
                            }
                        }
                    });
                    
                    let Vec2 { x: max_w, y: max_h } = enemy.body.size();
                    let mut delete_i = None;
                    let inc = if is_key_down(KeyCode::LeftShift) { 10. } else { 1. };
                    for (i, r) in data.hitboxes.iter_mut().enumerate() {
                        let Rect { x, y, w, h } = *r;
                        ui.label(None, &format!("hitbox #{i} ------------"));
                        ui.label(None, &format!("x/y: ({x:3},{y:3})"));
                        ui.same_line(0.);
                        if ui.button(None, "-x") { r.x = (r.x - inc).max(-max_w) }
                        ui.same_line(0.);
                        if ui.button(None, "+x") { r.x = (r.x + inc).min(max_w) }
                        ui.same_line(0.);
                        if ui.button(None, "-y") { r.y = (r.y - inc).max(-max_h) }
                        ui.same_line(0.);
                        if ui.button(None, "+y") { r.y = (r.y + inc).min(max_h) }
                        
                        ui.label(None, &format!("w/h: ({w:3},{h:3})"));
                        ui.same_line(0.);
                        if ui.button(None, "-w") { r.w = (r.w - inc).max(1.0) }
                        ui.same_line(0.);
                        if ui.button(None, "+w") { r.w = (r.w + inc).min(max_w) }
                        ui.same_line(0.);
                        if ui.button(None, "-h") { r.h = (r.h - inc).max(1.0) }
                        ui.same_line(0.);
                        if ui.button(None, "+h") { r.h = (r.h + inc).min(max_h) }
                        
                        if ui.button(None, "Delete") {
                            delete_i = Some(i);
                            break;
                        }
                        
                        if r.w != w || r.h != h || r.x != x || r.y != y {
                            rebuild = true;
                            break;
                        }
                    }
                    
                    if let Some(i) = delete_i {
                        data.hitboxes.remove(i);
                        rebuild = true;
                    }
                    
                    ui.separator();
                    if ui.button(None, "Add Hitbox") {
                        data.hitboxes.push(EnemyData::new_hitbox());
                        rebuild = true;
                    }  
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
						*substate = EditScheduleState::Stamp(0, preview_enemy, StampGrid::new());
					}
					
					if ui.button(None, "Selection Tool") {
						*substate = EditScheduleState::Select(None, Vec::new());
					}
                });
				
				match substate {
					EditScheduleState::Stamp(ref mut enemy_i, ref mut preview_enemy, ref mut stamp_grid) => {
                        if CANVAS.contains(mouse) {
                            let b = &mut preview_enemy.body;
                            b.move_to(mouse - b.size() * 0.5);
                        }
                        let texture = &preview_enemy.texture;
                        for offset in stamp_grid.array.iter() {
                            let rect = &preview_enemy.body.offset(*offset);
                            canvas_image(texture, rect, true, &mut draw_counter);                            
                        }
						
						root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                            let StampGrid { w, h, x_scale, y_scale, x_sheer, y_sheer, .. } = *stamp_grid;
                            
                            ui.label(None, "Stamp Grid");
                            ui.label(None, &format!("- W/H: ({w}, {h}) [WASD]"));
                            ui.label(None, &format!("- Scale: ({x_scale:.0}, {y_scale:.0}) [Arrows]"));
                            ui.label(None, &format!("- Sheer: ({x_sheer:.0}, {y_sheer:.0}) [IJKL]"));
                            
                            if is_key_pressed(KeyCode::A) && stamp_grid.w > 1 { stamp_grid.w -= 1 } 
                            if is_key_pressed(KeyCode::D) { stamp_grid.w += 1 }
                            if is_key_pressed(KeyCode::W) && stamp_grid.h > 1 { stamp_grid.h -= 1 } 
                            if is_key_pressed(KeyCode::S) { stamp_grid.h += 1 }
                            
                            let inc = if is_key_down(KeyCode::LeftShift) { 50.0 } else { 10.0 };
                            if is_key_pressed(KeyCode::Left) { stamp_grid.x_scale -= inc }
                            if is_key_pressed(KeyCode::Right) { stamp_grid.x_scale += inc }
                            if is_key_pressed(KeyCode::Up) { stamp_grid.y_scale -= inc }
                            if is_key_pressed(KeyCode::Down) { stamp_grid.y_scale += inc }
                            if is_key_pressed(KeyCode::J) { stamp_grid.x_sheer += inc }
                            if is_key_pressed(KeyCode::L) { stamp_grid.x_sheer -= inc }
                            if is_key_pressed(KeyCode::I) { stamp_grid.y_sheer += inc }
                            if is_key_pressed(KeyCode::K) { stamp_grid.y_sheer -= inc }
                            
                            if stamp_grid.w != w || stamp_grid.h != h 
                            || stamp_grid.x_scale != x_scale || stamp_grid.y_scale != y_scale 
                            || stamp_grid.x_sheer != x_sheer || stamp_grid.y_sheer != y_sheer  {
                                stamp_grid.rebuild();
                            }
                            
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
                                for Vec2 { x: ox, y: oy } in stamp_grid.array.iter() {
                                    let new_entry = ScheduleData {
                                        enemy_id: *enemy_i,
                                        x: mx - CANVAS.x + ox,
                                        y: my - *scroll + oy,
                                    };                                    
                                    self.definitions.schedule_data.push(new_entry);
                                }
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
                enemies.retain_mut(|e| e.update(target, &self.definitions, &mut self.bullets));
                
                // TODO
                // // Update all enemies' movement, remove enemy when it's movement is complete
                // enemies.retain_mut(|e| match e.ai.update(&e.body.center(), &target, &mut self.bullets) {
                    // Some(delta) => {
                        // let body = &mut e.body;
                        // body.move_to(body.point() + delta);
                        // true
                    // },
                    // None => false,
                // });
                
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
            match self.state {
                State::EditEmitters { current_emitter_i, .. } => self.cache.emitter = current_emitter_i,
                State::EditBulletPatterns { current_pattern_i, .. } => self.cache.pattern = current_pattern_i,
                State::EditAi { current_ai_i, .. } => self.cache.ai = current_ai_i,
                State::EditEnemies { current_enemy_i, .. } => self.cache.enemy = current_enemy_i,
                _ => (),
            }
			self.state = State::SelectEditor;
            self.bullets.clear();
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
        let large = self.bullets.iter().filter(|e| e.size == BulletSize::Large);
        let medium = self.bullets.iter().filter(|e| e.size == BulletSize::Medium);
        let small = self.bullets.iter().filter(|e| e.size == BulletSize::Small);
        let query = large.chain(medium).chain(small);
        
        for Bullet { ref texture, ref body, .. } in query {
            canvas_image(texture, body, false, draw_counter);
        }
    }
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
fn adjust_angle(ui: &mut Ui, angle: f32) -> Option<f32> {
    ui.label(None, &format!("Angle: {:4.0}°", angle.to_degrees()));
    ui.same_line(0.);
    let inc = f32::to_radians(if is_key_down(KeyCode::LeftShift) { 10.0 } else { 1.0 });
    if ui.button(None, " + ") { return Some(angle + inc) }
    ui.same_line(0.);
    if ui.button(None, " - ") { return Some(angle - inc) }
    ui.same_line(0.);
    if ui.button(None, " 0 ") { return Some(0.) }    
    None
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
	let mut contents = format!(
"use macroquad::prelude::Rect;
use crate::shmup_construction_kit::{{
    ShmupDefinitions,
    emitter::{{ EmitterData, Aim::*, BulletSplit::* }},
    bullet_pattern::{{ EmitterEntry, PatternData }},
    ai::{{ AiData, AiAction::* }},
    enemy::{{ EnemyData }},
    scheduler::ScheduleData,
}};

pub fn get_definitions() -> ShmupDefinitions {{ {defs:#?} }}"
	);
	contents = contents.replace("[", "vec!["); // Turn all slices into full on Vecs
	let path = "src/shmup_construction_kit/definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully!");
	Ok(())
}