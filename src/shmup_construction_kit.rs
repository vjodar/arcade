pub mod bullet;
pub mod emitter;
pub mod bullet_pattern;
pub mod movement_pattern;
pub mod ai;
pub mod enemy;
pub mod scheduler;
pub mod definitions;
mod data_define;

use std::{ io, fs };
use macroquad::{
	prelude::*,
	ui::{ root_ui, hash },
};
use crate::{
    context::Context,
	assets::Sprite,
    utils::{ text_ex, TextParams },
    ui::Ui,
    SCREEN_RECT,
    get_virtual_mouse,
	shmup_construction_kit::{
        data_define::*,
        definitions::get_definitions,
		bullet::{ Bullet, BulletSize },
		emitter::*,
		bullet_pattern::*,
		ai::*,
        enemy::*,
        scheduler::*,
	},
};

const LEFT_MENU: Rect = Rect { x: 0., y: 0., w: 200., h: 300. };
const CANVAS: Rect = Rect { x: 0., y: 0., w: SCREEN_RECT.w, h: SCREEN_RECT.h };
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
    pub fn new() -> Self {  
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

// Just used to save index of currently selected emitter/bullet pattern/etc. 
// and preview enemy sprite between editors
struct Cache {
    emitter: usize,
    pattern: usize,
    ai: usize,
    enemy: usize,
    sprite: &'static str,
}

struct PreviewPlayer {
	sprite: Sprite,
	position: Vec2,
	velocity: Vec2,
}

pub struct ShmupConstructionKit {
	state: State,
    ui: Ui,
	bullets: Vec<Bullet>,
    cache: Cache,
	preview_player: PreviewPlayer,
}

impl ShmupConstructionKit {
	pub fn new(ctx: &Context) -> Self {
		// Increase screen size to allow space for GUI
		request_new_screen_size(800.0, 300.0);
		
		Self {
			state: State::SelectEditor,
            ui: Ui::new(),
			bullets: Vec::new(),
            cache: Cache {
                emitter: 0,
                pattern: 0,
                ai: 0,
                enemy: 0,
                sprite: "shmup_enemy_00",
            },
			preview_player: PreviewPlayer {
				sprite: ctx.assets.get_sprite("shmup_player"),
				position: vec2(200.0, 250.0),
				velocity: vec2(90.0, 0.0),
			},
		}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {        
        let (mx, my) = get_virtual_mouse();
        let mouse = vec2(mx, my);
        let enemy_position = CANVAS.center();
		
		let PreviewPlayer { ref mut position, ref mut velocity, .. } = self.preview_player;
		*position += *velocity * get_frame_time();
		if position.x < 0.0 || position.x > SCREEN_RECT.right() {
			position.x = position.x.clamp(0.0, SCREEN_RECT.right());
			*velocity *= -1.0;
		}
		let target = *position;
        
		let mouse_clicked = || is_mouse_button_pressed(MouseButton::Left);
		let canvas_clicked = || mouse_clicked() && CANVAS.contains(mouse);    
        
        use KeyCode as K;
        
		match self.state {	
            State::SelectEditor => {
                let ui = &mut self.ui;
                text_ex("Select Editor", TextParams { x: 200., y: 150., size: 32, ..Default::default() });
                
                if ui.btn_press(K::Key1, "Edit Emitters") {
                    let i = self.cache.emitter;
                    self.state = State::EditEmitters {
                        substate: EditEmitterState::SelectEmitter,
                        current_emitter_i: i,
                        emitter: Emitter::new(i, ctx),
                    };
                } else if ui.btn_press(K::Key2, "Edit Bullet Patterns") {
                    let i = self.cache.pattern;
                    let pos = enemy_position - vec2(0.0, CANVAS.h * 0.25);
                    let mut preview_enemy = Enemy::new(0, pos, ctx);
                    preview_enemy.set_sprite(ctx.assets.get_sprite(self.cache.sprite));
                    self.state = State::EditBulletPatterns {
                        substate: EditPatternState::SelectPattern,
                        current_pattern_i: i,
                        pattern: BulletPattern::new(i, ctx),
                        preview_enemy,
                    };
                } else if ui.btn_press(K::Key3, "Edit AI") {
                    let spawn_pos = vec2(CANVAS.center().x, CANVAS.top());
                    let i = self.cache.ai;
                    let mut enemy = Enemy::new(0, spawn_pos, ctx);
                    enemy.set_sprite(ctx.assets.get_sprite(self.cache.sprite));
                    enemy.ai = Ai::new(i, spawn_pos, ctx);
                    let movement_lines = enemy.ai.movement_lines();
                    
                    self.state = State::EditAi {
                        current_ai_i: i,
                        enemy,
                        spawn_pos,
                        movement_lines,
                        substate: EditAiState::Edit,
                    }
                } else if ui.btn_press(K::Key4, "Edit Enemies") {
                    let i = self.cache.enemy;
                    self.state = State::EditEnemies {
                        substate: EditEnemyState::SelectEnemy,
                        current_enemy_i: i,
                        enemy: Enemy::new(i, enemy_position, ctx),
                    };
                } else if ui.btn_press(K::Key5, "Edit Enemy Schedule") {
                    let scroll = 300.0;
                    let canvas_enemy = |d: &ScheduleData| Enemy::new(
                        d.enemy_id, vec2(d.x + CANVAS.x, d.y + scroll), ctx
                    );
                    
                    let mut preview_enemy = Enemy::new(0, Vec2::ZERO, ctx);
                    preview_enemy.set_sprite(ctx.assets.get_sprite("shmup_enemy_00"));
                    
                    self.state = State::EditSchedule {
                        substate: EditScheduleState::Stamp(0, preview_enemy, StampGrid::new()),
                        scroll,
                        enemies: ctx.shmup_definitions.schedule_data.iter().map(canvas_enemy).collect(),
                    };
                }
			},
        
            State::EditEmitters {
                ref mut substate,
                ref mut current_emitter_i,
                ref mut emitter,
            } => {
                let emitter_data = &mut ctx.shmup_definitions.emitter_data;
                let mut current_i = *current_emitter_i;
                let mut rebuild = false;
                let ui = &mut self.ui;
                
                emitter.update(&enemy_position, &target, &mut self.bullets);
				self.preview_player.sprite.draw(target, false);
                draw_bullet_trajectory(emitter, Vec2::ZERO, enemy_position, target);
                
                use EditEmitterState as S;
                match substate {
                    S::SelectEmitter => {
                        ui.tree("Select Emitter", |ui| {
                            let max_i = emitter_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) { rebuild = true }
                        });
                        ui.tree(&format!("Edit Emitter #{current_i}"), |ui| {
                            if ui.btn_press(K::Key1, "Edit aim") { *substate = S::EditAim }
                            if ui.btn_press(K::Key2, "Edit shot_count") { *substate = S::EditShotCount }
                            if ui.btn_press(K::Key3, "Edit shot_interval") { *substate = S::EditShotInterval }                                
                            if ui.btn_press(K::Key4, "Edit loop_interval") { *substate = S::EditLoopInterval }                                
                            if ui.btn_press(K::Key5, "Edit sweep_angle") { *substate = S::EditSweepAngle }                                
                            if ui.btn_press(K::Key7, "Edit bullet_speed") { *substate = S::EditBulletSpeed } 
                            if ui.btn_press(K::Key6, "Edit bullet_sprite") { *substate = S::EditBulletSprite }
                            if ui.btn_press(K::Key8, "Edit bullet_split") { 
                                *substate = S::EditBulletSplit(EditBulletSplitState::SelectSplit);
                            }
                            if ui.btn_press(K::Key9, "Edit is_enemy") { *substate = S::EditIsEnemy }
                        });
                        if ui.btn_press(K::N, "Create New Emitter") {
                            emitter_data.push(EmitterData::new());
                            current_i = emitter_data.len() - 1;
                            rebuild = true;
                        }
                    },
                    S::EditAim => {
                        let aim = &mut emitter_data[current_i].aim;
                        ui.tree(&format!("aim: {aim:?}"), |ui| {
                            if ui.btn_press(K::Space, "Toggle Aim Type") {
                                *aim = match aim {
                                    Aim::Target => Aim::Angle(0.0),
                                    Aim::Angle(..) => Aim::Target,
                                };
                                rebuild = true;
                            }
                        });
                        if let Aim::Angle(ref mut a) = aim {
                            if adjust_angle(ui, "aim", a) { rebuild = true }
                        }
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }
                    },
                    S::EditShotCount => {                        
                        let shot_count = &mut emitter_data[current_i].shot_count;
                        if adjust_bounded_i32(ui, "shot_count", shot_count, 1, 1) { rebuild = true }                     
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }                        
                    },
                    S::EditShotInterval => {                        
                        let shot_interval = &mut emitter_data[current_i].shot_interval;
                        if adjust_bounded_f32(ui, "shot_interval", shot_interval, 0.01, 0.0) { rebuild = true }
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }  
                    },
                    S::EditLoopInterval => {
                        let loop_interval = &mut emitter_data[current_i].loop_interval;
                        if adjust_bounded_f32(ui, "loop_interval", loop_interval, 0.01, 0.0) { rebuild = true }
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }  
                    },
                    S::EditSweepAngle => {                        
                        let sweep_angle = &mut emitter_data[current_i].sweep_angle;
                        if adjust_angle(ui, "sweep_angle", sweep_angle) { rebuild = true }
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }  
                    },
                    S::EditBulletSpeed => {
                        let bullet_speed = &mut emitter_data[current_i].bullet_speed;
                        if adjust_bounded_f32(ui, "bullet_speed", bullet_speed, 1.0, 10.0) { rebuild = true }
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }  
                    },
                    S::EditBulletSprite => {
                        let bullet_sprite = &mut emitter_data[current_i].bullet_sprite;
                        ui.tree(&format!("bullet_sprite: {bullet_sprite}"), |ui| {
                            let sprite_names = ctx.assets.get_sprite_names("shmup_bullet");
                            let spr_i = &mut sprite_names.iter().position(|n| n == bullet_sprite).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, spr_i, max_i) {
                                *bullet_sprite = sprite_names[*spr_i];
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }
                    },
                    S::EditBulletSplit(ref mut edit_bullet_split_state) => {
                        let bullet_split = &mut emitter_data[current_i].bullet_split;
						ui.label(&format!("bullet_split: {bullet_split:?}"));
                        use EditBulletSplitState as ES;
                        use BulletSplit as BS;
                        match edit_bullet_split_state {
                            ES::SelectSplit => {
								if ui.btn_press(K::Left, "Prev") {
									*bullet_split = match bullet_split {
										None => Some(BS::new("Line")),
										Some(BS::Spread {..}) => None,
										Some(BS::Circle {..}) => Some(BS::new("Spread")),
										Some(BS::Burst {..}) => Some(BS::new("Circle")),
										Some(BS::Line {..}) => Some(BS::new("Burst")),
									};
									rebuild = true;
								}
								if ui.btn_press(K::Right, "Next") {
									*bullet_split = match bullet_split {
										None => Some(BS::new("Spread")),
										Some(BS::Spread {..}) => Some(BS::new("Circle")),
										Some(BS::Circle {..}) => Some(BS::new("Burst")),
										Some(BS::Burst {..}) => Some(BS::new("Line")),
										Some(BS::Line {..}) => None,
									};
									rebuild = true;
								}
                                let s = edit_bullet_split_state;
                                match bullet_split {
                                    Some(BS::Spread {..}) => {
                                        if ui.btn_press(K::Key1, "Edit Spread Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::Key2, "Edit Spread Angle") { *s = ES::EditAngle }
                                    },
                                    Some(BS::Circle {..}) => {
                                        if ui.btn_press(K::Key1, "Edit Circle Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::Key2, "Edit Circle Radius") { *s = ES::EditRadius }
                                    },
                                    Some(BS::Burst {..}) => {
                                        if ui.btn_press(K::Key1, "Edit Burst Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::Key2, "Edit Burst Radius") { *s = ES::EditRadius }
                                    },
                                    Some(BS::Line {..}) => {
                                        if ui.btn_press(K::Key1, "Edit Line Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::Key2, "Edit Line Length") { *s = ES::EditLength }
                                        if ui.btn_press(K::Key3, "Edit Line Angle") { *s = ES::EditAngle }
                                    },
                                    None => (),
                                }
                                if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }  
                            },
                            ES::EditCount => if let Some(count) = bullet_split.as_mut().map(|b| match b {
								BS::Spread { ref mut count, .. } => count,
								BS::Circle { ref mut count, .. } => count,
								BS::Burst { ref mut count, .. } => count,
								BS::Line { ref mut count, .. } => count,
							}) {
								if adjust_bounded_i32(ui, "count", count, 1, 1) { rebuild = true }
								if ui.btn_press(K::LeftAlt, "Back") {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                            ES::EditAngle => if let Some(angle) = bullet_split.as_mut().map(|b| match b {
								BS::Spread { ref mut angle, .. } => angle,
								BS::Line { ref mut angle, .. } => angle,
								_ => panic!(),
							}) {
								if adjust_angle(ui, "angle", angle) { rebuild = true }
                                if ui.btn_press(K::LeftAlt, "Back") {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                            ES::EditRadius => if let Some(radius) = bullet_split.as_mut().map(|b| match b {
								BS::Circle { ref mut radius, .. } => radius,
								BS::Burst { ref mut radius, .. } => radius,
								_ => panic!(),
							}) {
								if adjust_bounded_f32(ui, "radius", radius, 1.0, 1.0) { rebuild = true }
								if ui.btn_press(K::LeftAlt, "Back") {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                            ES::EditLength => if let Some(BS::Line { ref mut length, .. }) = bullet_split {
								if adjust_bounded_f32(ui, "length", length, 1.0, 1.0) { rebuild = true }
                                if ui.btn_press(K::LeftAlt, "Back") {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                        }
                    },
                    S::EditIsEnemy => {
                        let is_enemy = &mut emitter_data[current_i].is_enemy;
                        ui.tree(&format!("is_enemy: {is_enemy}"), |ui| {
                            if ui.btn_press(K::Space, "Toggle") {
                                *is_enemy = !*is_enemy;
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEmitter }
                    },
                }
                
                if rebuild {
                    *current_emitter_i = current_i;
                    *emitter = Emitter::new(current_i, ctx);
                    self.bullets.clear();
                }
                
                // Helper functions to edit emitter/bullet_split properties 
                fn adjust_angle(ui: &mut Ui, prop_name: &str, angle: &mut f32) -> bool {
                    let mut adjusted = false;
                    ui.tree(&format!("Edit {prop_name}: {:.1}°", angle.to_degrees()), |ui| {
                        let old = *angle;
                        let inc: f32 = if is_key_down(KeyCode::LeftShift) { 10.0 } else { 1.0 };
                        if ui.btn_down(K::Up, &format!("+{inc}°")) { *angle += inc.to_radians() }
                        if ui.btn_down(K::Down, &format!("-{inc}°")) { *angle -= inc.to_radians() }
                        adjusted = *angle != old;
                    });
                    adjusted 
                }                
                fn adjust_bounded_f32(ui: &mut Ui, prop_name: &str, val: &mut f32, inc: f32, min: f32) -> bool {
                    let mut adjusted = false;
                    ui.tree(&format!("Edit {prop_name}: {val}"), |ui| {
                        let old = *val;
                        let inc = if is_key_down(KeyCode::LeftShift) { inc * 10.0 } else { inc };
                        if ui.btn_press(K::Up, &format!("+{inc}")) { *val += inc }
                        if ui.btn_press(K::Down, &format!("-{inc}")) { 
                            *val = (*val - inc).max(min);
                        }
                        if *val != old { adjusted = true }
                    });
                    adjusted
                }
                fn adjust_bounded_i32(ui: &mut Ui, prop_name: &str, val: &mut i32, inc: i32, min: i32) -> bool {
                    let mut val_f32 = *val as f32;
                    let inc_f32 = inc as f32;
                    let min_f32 = min as f32;
                    if adjust_bounded_f32(ui, prop_name, &mut val_f32, inc_f32, min_f32) {
                        *val = val_f32 as i32;
                        true
                    } else {
                        false                         
                    }
                }
            },
        	
            State::EditBulletPatterns {
                ref mut substate,
                ref mut current_pattern_i,
                ref mut pattern,
                ref mut preview_enemy,
            } => { 
                let enemy_position = enemy_position - vec2(0.0, CANVAS.h * 0.25);
                let pattern_data = &mut ctx.shmup_definitions.pattern_data;
				let mut current_i = *current_pattern_i;
				let mut rebuild = false;
				
				// Update currently selected bullet pattern and all bullets 
                pattern.update(&enemy_position, &target, &mut self.bullets);
                preview_enemy.sprite.draw(preview_enemy.body.center(), true);
				self.preview_player.sprite.draw(target, false);
                
                let ui = &mut self.ui;
                use EditPatternState as S;
                match substate {
                    S::SelectPattern => {
                        if ui.btn_press(K::Space, &format!("Edit Bullet Pattern #{current_i}")) { 
                            *substate = S::EditEmitterEntry {
								entry_i: 0,
								edit_emitter_entry_state: EditEmitterEntryState::Select,
							}; 
                        }
                        ui.tree("Select Bullet Pattern", |ui| {
                            let max_i = pattern_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) {
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::S, "Change Enemy Sprite") { 
                            *substate = S::EditEnemySprite;
                        }
                        if ui.btn_press(K::N, "Create New Bullet Pattern") {
                            pattern_data.push(PatternData::new());
                            current_i = pattern_data.len() - 1;
                            rebuild = true;
                        }
                        
                        draw_pattern_trajectory(pattern, enemy_position, target);
                    },
                    S::EditEnemySprite => { 
                        let sprite_id = &mut self.cache.sprite;
                        ui.tree(&format!("Current sprite_id: {sprite_id}"), |ui| {                            
                            let sprite_names = ctx.assets.get_sprite_names("shmup_enemy");
                            let mut spr_i = sprite_names.iter().position(|id| id == sprite_id).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, &mut spr_i, max_i) {
                                preview_enemy.set_sprite(ctx.assets.get_sprite(sprite_names[spr_i]));
                                *sprite_id = sprite_names[spr_i];
                            }
                        });
						if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectPattern }
                    },
					S::EditEmitterEntry { ref mut entry_i, ref mut edit_emitter_entry_state } => {
                        let emitter_entries = &mut pattern_data[current_i].emitter_entries;
                        let entry = &mut emitter_entries[*entry_i];
                        let emitter = &pattern.0[*entry_i].0;
                        draw_bullet_trajectory(emitter, vec2(entry.x, entry.y), enemy_position, target);
						
						use EditEmitterEntryState as ES;
						match edit_emitter_entry_state {
							ES::Select => {
								ui.tree(&format!("Entry #{entry_i}"), |ui| {
									let max_i = emitter_entries.len() - 1;
									if cycle_index(ui, entry_i, max_i) { rebuild = true }
								});
								
								let e_i = *entry_i;
								let mut next_state = None;
								ui.tree("Edit Entry Properties", |ui| {
									if ui.btn_press(K::Key1, "Edit id") { 
										next_state = Some(ES::EditId);
									}
									if ui.btn_press(K::Key2, "Edit x/y") { 
										next_state = Some(ES::EditPosition);
									}
									if ui.btn_press(K::Key3, "Edit start_time") { 
										next_state = Some(ES::EditStartTime);
									}
								});
								
								if emitter_entries.len() > 1 && ui.btn_press(K::B, "Delete Emitter Entry") {
									emitter_entries.remove(e_i);
									*entry_i -= 1;
									rebuild = true;
								}
								
								if ui.btn_press(K::N, "New Emitter Entry") {
									emitter_entries.push(EmitterEntry::default());
									*entry_i = emitter_entries.len() - 1;
									rebuild = true;
								}
								
								if let Some(s) = next_state {
									*edit_emitter_entry_state = s;
								}
								
								if ui.btn_press(K::LeftAlt, "Back") {
									*substate = S::SelectPattern;
								}								
							},							
							ES::EditId => {
								let id = &mut entry.id;
								ui.tree(&format!("Id: {id}"), |ui| {
									let max_i = ctx.shmup_definitions.emitter_data.len() - 1;
									if cycle_index(ui, id, max_i) {
										rebuild = true;
									} 				
								});
								if ui.btn_press(K::LeftAlt, "Back") { *edit_emitter_entry_state = ES::Select }
							},
							ES::EditPosition => {
								let (x, y) = (entry.x, entry.y);
								ui.tree(&format!("Position: ({x}, {y})"), |ui| {
									let inc = if is_key_down(K::LeftShift) { 10. } else { 1.0 };
									if ui.btn_press(K::Left, "-x") { entry.x -= inc }
									if ui.btn_press(K::Right, "+x") { entry.x += inc }
									if ui.btn_press(K::Up, "-y") { entry.y -= inc }
									if ui.btn_press(K::Down, "+y") { entry.y += inc }
									if (x, y) != (entry.x, entry.y) { rebuild = true }
								});
								if ui.btn_press(K::LeftAlt, "Back") { *edit_emitter_entry_state = ES::Select }
							},
							ES::EditStartTime => {
								let start_time = entry.start_time;
								ui.tree(&format!("Start Time: {start_time:.1}"), |ui| {									
									let inc = if is_key_down(K::LeftShift) { 1.0 } else { 0.1 };
									if ui.btn_press(K::Up, "+") { entry.start_time += inc }
									if ui.btn_press(K::Down, "-") { 
										entry.start_time = (start_time - inc).max(0.0);
									}
									if start_time != entry.start_time { rebuild = true }
								});
								if ui.btn_press(K::LeftAlt, "Back") { *edit_emitter_entry_state = ES::Select }
							},
						}						
					},
                }
                
                // Recreate current bullet pattern with updated pattern data 
                if rebuild {
                    *current_pattern_i = current_i;
                    *pattern = BulletPattern::new(current_i, ctx);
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
                movement_lines.iter().for_each(|(v1, v2)| draw_line(v1.x, v1.y, v2.x, v2.y, 1.0, LIME));
                enemy.update(target, ctx, &mut self.bullets);
                enemy.sprite.draw(enemy.body.center(), true);
				self.preview_player.sprite.draw(target, false);
                
                let ai_data =  &mut ctx.shmup_definitions.ai_data;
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
                        for spr in ctx.assets.get_sprite_names("shmup_enemy").into_iter() {
                            if ui.button(None, *spr) {
                                enemy.set_sprite(ctx.assets.get_sprite(spr));
                                self.cache.sprite = spr;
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
							let r = Rect::new(x + d_x, y + d_y, w, h).offset(off);
                            draw_rectangle(r.x, r.y, r.w, r.h, c);
							if mouse_clicked() && r.contains(mouse) {
                                *substate = EditAiState::MoveWaypoint { 
                                    action_i: i,
                                    waypoint_part: "destination",
                                };
							}
							
							if let Some((h_x, h_y)) = *curve_handle {
								let r = Rect::new(x + h_x, y + h_y, w, h).offset(off);
                                draw_rectangle(r.x, r.y, r.w, r.h, c);
								if mouse_clicked() && r.contains(mouse) {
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
                                            rebuild = true;
                                        }
                                        ui.same_line(0.);
                                        let max = ctx.shmup_definitions.pattern_data.len() - 1;
                                        if ui.button(None, " > ") && *pattern_id < max {
                                            *pattern_id += 1;
                                            rebuild = true;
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
                    enemy.ai = Ai::new(current_i, *spawn_pos, ctx);
                    *movement_lines = enemy.ai.movement_lines();
                    self.bullets.clear();
                }
            }
			
			State::EditEnemies {
                ref mut substate,
                ref mut current_enemy_i,
                ref mut enemy,
            } => {
                let enemy_data = &mut ctx.shmup_definitions.enemy_data;
                let mut current_i = *current_enemy_i;
                let mut rebuild = false;
                
                enemy.sprite.draw(enemy.body.center(), true);
                let Rect { x, y, w, h } = enemy.hitbox;
                let Color { r, g, b, .. } = RED;
                draw_rectangle(x, y, w, h, Color::new(r, g, b, 0.5));
                
                let ui = &mut self.ui;
                use EditEnemyState as S;
                match substate {
                    S::SelectEnemy => {
                        ui.tree(&format!("Edit Enemy #{current_i}"), |ui| {
                            if ui.btn_press(K::Key1, "Edit sprite_id") { *substate = S::EditSpriteId }
                            if ui.btn_press(K::Key2, "Edit ai_id") { *substate = S::EditAiId }
                            if ui.btn_press(K::Key3, "Edit hitbox") { *substate = S::EditHitbox }
                        });
                        ui.tree("Change Enemy", |ui| {
                            let max_i = enemy_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) {
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::N, "Create New Enemy") {
                            enemy_data.push(EnemyData::new());
                            current_i = enemy_data.len() - 1;
                            rebuild = true;
                        }
                    },              
                    S::EditSpriteId => {
                        let sprite_id = &mut enemy_data[current_i].sprite_id;
                        ui.tree(&format!("Current sprite_id: {sprite_id}"), |ui| {                            
                            let sprite_names = ctx.assets.get_sprite_names("shmup_enemy");
                            let mut spr_i = sprite_names.iter().position(|id| id == sprite_id).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, &mut spr_i, max_i) {
                                *sprite_id = sprite_names[spr_i];
                                rebuild = true;
                            }
                        });                        
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEnemy }
                    },              
                    S::EditAiId => {
                        let ai_id = &mut enemy_data[current_i].ai_id;
                        ui.tree(&format!("Current ai_id: {ai_id}"), |ui| {
                            let max_i = ctx.shmup_definitions.ai_data.len() - 1;
                            if cycle_index(ui, ai_id, max_i) {
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEnemy }
                    },                    
                    S::EditHitbox => {
                        let Vec2 { x: max_w, y: max_h } = enemy.body.size();
                        let inc = if is_key_down(KeyCode::LeftShift) { 10. } else { 1. };
                        let r = &mut enemy_data[current_i].hitbox;
                        let old = *r;
                        ui.tree(&format!("Hitbox: {r:?}"), |ui| {
                            if ui.btn_press(K::Left, "-x") { r.x = (r.x - inc).max(-max_w) }
                            if ui.btn_press(K::Right, "+x") { r.x = (r.x + inc).min(max_w) }
                            if ui.btn_press(K::Up, "-y") { r.y = (r.y - inc).max(-max_h) }
                            if ui.btn_press(K::Down, "+y") { r.y = (r.y + inc).min(max_h) }
                            if ui.btn_press(K::A, "-w") { r.w = (r.w - inc).max(1.0) }
                            if ui.btn_press(K::D, "+w") { r.w = (r.w + inc).min(max_w) }
                            if ui.btn_press(K::W, "-h") { r.h = (r.h - inc).max(1.0) }
                            if ui.btn_press(K::S, "+h") { r.h = (r.h + inc).min(max_h) }
                            if *r != old { rebuild = true }
                        });
                        if ui.btn_press(K::LeftAlt, "Back") { *substate = S::SelectEnemy }
                    },
                }
                
                if rebuild {
                    *current_enemy_i = current_i;
                    *enemy = Enemy::new(current_i, enemy_position, ctx);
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
                
                for Enemy { ref sprite, ref mut body, .. } in enemies.iter_mut() {
                    body.y += scroll_y;
                    sprite.draw(body.center(), true);
                } 
                
                root_ui().window(hash!(), LEFT_MENU.point(), LEFT_MENU.size(), |ui| {
                    ui.label(None, &format!("Scroll: {scroll}"));
					ui.label(None, &format!("Enemy Count: {}", enemies.len()));
					
					if ui.button(None, "Stamp Tool") {
                        let mut preview_enemy = Enemy::new(0, Vec2::ZERO, ctx);
                        preview_enemy.set_sprite(ctx.assets.get_sprite("shmup_enemy_00"));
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
                        let sprite = &preview_enemy.sprite;
                        for offset in stamp_grid.array.iter() {
                            let rect = &preview_enemy.body.offset(*offset);
                            sprite.draw(rect.center(), true);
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
                            if is_key_pressed(KeyCode::S) && !is_key_down(KeyCode::LeftShift) { stamp_grid.h += 1 }
                            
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
                            
                            let enemy_data = &mut ctx.shmup_definitions.enemy_data;
                            
							ui.label(None, "Select Enemy to Add");
							for i in 0..enemy_data.len() {
								let checkbox = if i == *enemy_i { "|X|" } else { "| |" };
								if ui.button(None, format!("{checkbox} Enemy ID: {i}")) {
									*enemy_i = i;
                                    preview_enemy.set_sprite(ctx.assets.get_sprite(enemy_data[i].sprite_id));
								}
							}
							
							if canvas_clicked() {
                                for Vec2 { x: ox, y: oy } in stamp_grid.array.iter() {
                                    let new_entry = ScheduleData {
                                        enemy_id: *enemy_i,
                                        x: mx - CANVAS.x + ox,
                                        y: my - *scroll + oy,
                                    };                                    
                                    ctx.shmup_definitions.schedule_data.push(new_entry);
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
                            draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, LIME);
							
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
						for Rect { x, y, w, h } in selected.iter().map(|i| enemies[*i].body) {
                            draw_rectangle_lines(x, y, w, h, 1.5, LIME);
						}
						
						root_ui().window(hash!(), RIGHT_MENU.point(), RIGHT_MENU.size(), |ui| {
                            let schedule_data = &mut ctx.shmup_definitions.schedule_data;
                            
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
						d.enemy_id, vec2(d.x + CANVAS.x, d.y + *scroll), ctx
					);
					enemies.clear();
					enemies.extend(ctx.shmup_definitions.schedule_data.iter().map(canvas_enemy));
				}
            },
        }
 
        // Update and draw bullets 
        self.move_bullets(); 
        self.bullets.retain(|b| CANVAS.overlaps(&b.body)); 
        self.bullets.iter_mut().for_each(|e| e.sprite.update());
        self.draw_bullets();
        
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export_definitions(&ctx.shmup_definitions) { panic!("{e}") }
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
        
        // Draw UI 
        self.ui.draw();
		
		match is_key_pressed(KeyCode::Backspace) {
            true => Some("Shmup"),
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
    
    fn draw_bullets(&self) {
        let p = self.bullets.iter().filter(|e| e.size == BulletSize::Player);
        let l = self.bullets.iter().filter(|e| e.size == BulletSize::Large);
        let m = self.bullets.iter().filter(|e| e.size == BulletSize::Medium);
        let s = self.bullets.iter().filter(|e| e.size == BulletSize::Small);
        let query = p.chain(l).chain(m).chain(s).map(|e| (&e.sprite, e.body.center()));
        
        for (sprite, position) in query {
            sprite.draw(position, false);
        }
    }
}

// Helper function to cycle through array indexes given a current and maximum index.
fn cycle_index(ui: &mut Ui, current_i: &mut usize, max_i: usize) -> bool {
    let curr_i = *current_i;
    let mut new_i = curr_i;
    if ui.btn_press(KeyCode::Up, "First") { new_i = 0 } 
    if ui.btn_press(KeyCode::Down, "Last") { new_i = max_i } 
    if ui.btn_press(KeyCode::Left, "Prev") && curr_i > 0 { new_i -= 1 }
    if ui.btn_press(KeyCode::Right, "Next") && curr_i < max_i { new_i += 1}
    if curr_i != new_i { 
        *current_i = new_i;
        true 
    } else {
        false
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
        draw_line(x, y, x2, y2, 1.0, Color::new(0.00, 0.62, 0.18, 0.3));
	}
}

// Draw bullet trajectory for all Emitters in BulletPattern 
fn draw_pattern_trajectory(pattern: &BulletPattern, enemy_position: Vec2, target_position: Vec2) {
    let BulletPattern(ref entries) = pattern;
    for (ref emitter, pos, _) in entries.iter() {
        draw_bullet_trajectory(emitter, *pos, enemy_position, target_position);
    }
}

fn export_definitions(defs: &ShmupDefinitions) -> io::Result<()> {    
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