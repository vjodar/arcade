mod data_define;

use std::{ cmp::Ordering, fs, io, ops::{AddAssign, SubAssign} };
use hecs::{ World, Entity, CommandBuffer };
use data_define::*;
use macroquad::{
    color::{Color, LIME, RED}, 
    input::{KeyCode, is_key_down, is_key_pressed}, 
    math::{Rect, Vec2, vec2}, 
    time::get_frame_time,
};
use crate::{
    SCREEN_RECT, 
    context::Context, 
    draw::{DrawOrder, Sprite, TextBox, draw_buffer::{DrawBuffer, Text}}, 
    particles::emitters::EmitterName,
    shmup::{
        DrawLayers, ai::*, bullet::{BulletSize, TunnelingVelocity,}, bullet_pattern::*, components::{Hitbox, Position, Velocity}, definitions::ShmupDefinitions, emitter::*, enemy::*, scheduler::* 
	}, 
    ui::Ui,
};

const LINE_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(1, 0));

// Just used to save index of currently selected emitter/bullet pattern/etc. 
// and preview enemy sprite between editors
struct Cache {
    emitter: usize,
    pattern: usize,
    ai: usize,
    enemy_base: usize,
    enemy: usize,
    sprite: &'static str,
}

struct PreviewPlayer;
fn spawn_preview_player(ctx: &mut Context) -> Entity {
    ctx.world.spawn(
        (
            PreviewPlayer,
            ctx.assets.get_sprite("shmup_player"),
            DrawLayers::Player.order(0),
            Position(vec2(SCREEN_RECT.center().x, SCREEN_RECT.bottom() * 0.9)),
            Velocity(vec2(45.0, 0.0)),
        )
    )
}

pub struct ShmupConstructionKit {
	state: State,
    ui: Ui,
    cache: Cache,
	preview_player: Entity,
    camera_offset: Vec2,
}

impl ShmupConstructionKit {
	pub fn new(ctx: &mut Context) -> Self {
		Self {
			state: State::SelectEditor,
            ui: Ui::new(ctx),
            cache: Cache {
                emitter: 0,
                pattern: 0,
                ai: 0,
                enemy_base: 0,
                enemy: 0,
                sprite: "shmup_enemy_00",
            },
			preview_player: spawn_preview_player(ctx),
            camera_offset: Vec2::ZERO,
		}
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {		
        let Context { world, shmup_definitions, assets, command_buffer, draw, .. } = ctx;
        
        let query = world.query_one_mut::<(&mut Position, &mut Velocity)>(self.preview_player);
		let (Position(ref mut pos), Velocity(ref mut vel)) = query.unwrap();
		if pos.x < 0.0 || pos.x > SCREEN_RECT.right() {
			pos.x = pos.x.clamp(0.0, SCREEN_RECT.right());
			*vel *= -1.0;
		}
		let target = *pos; 
        let enemy_position = SCREEN_RECT.center();
        let camera_offset = &mut self.camera_offset;
        
        use KeyCode as K;
        
		match self.state {	
            State::SelectEditor => {
                let ui = &mut self.ui;
                ctx.draw.text(&TextBox::new(), &Text::Str("Select Editor"), SCREEN_RECT.center());
                
                if ui.btn_press(K::Q, "Edit Emitters") {
                    let i = self.cache.emitter;
                    self.state = State::EditEmitters {
                        substate: EditEmitterState::SelectEmitter,
                        current_emitter_i: i,
                        emitter: Emitter::new(i, shmup_definitions, assets),
                    };
                } else if ui.btn_press(K::W, "Edit Bullet Patterns") {
                    let i = self.cache.pattern;
                    let pos = enemy_position - vec2(0.0, SCREEN_RECT.h * 0.25);
                    let preview_enemy_bundle = Enemy::new(0, pos, shmup_definitions, assets, 0);
					let preview_enemy = world.spawn(preview_enemy_bundle);
					let sprite = assets.get_sprite(self.cache.sprite);
                    Systems::set_enemy_sprite(world, &preview_enemy, sprite);
                    let (_, enemy_pos) = Systems::get_enemy_ai(world, &preview_enemy);
                    *enemy_pos = pos;
					
                    self.state = State::EditBulletPatterns {
                        substate: EditPatternState::SelectPattern,
                        current_pattern_i: i,
                        pattern: BulletPattern::new(i, shmup_definitions, assets),
                        preview_enemy,
                    };
                } else if ui.btn_press(K::E, "Edit AI") {
                    let spawn_pos = vec2(SCREEN_RECT.center().x, SCREEN_RECT.top());
                    let i = self.cache.ai;
                    let enemy_bundle = Enemy::new(0, spawn_pos, shmup_definitions, assets, 0);
					let enemy = world.spawn(enemy_bundle);
					let sprite = assets.get_sprite(self.cache.sprite);
                    Systems::set_enemy_sprite(world, &enemy, sprite);
					let (enemy_ai, pos) = Systems::get_enemy_ai(world, &enemy);
                    *enemy_ai = Ai::new(i, spawn_pos, shmup_definitions);
                    *pos = spawn_pos + enemy_ai.spawn_offset;
                    let movement_lines = create_movement_lines(enemy_ai, spawn_pos);
                    
                    self.state = State::EditAi {
                        current_ai_i: i,
                        enemy,
                        spawn_pos,
                        movement_lines,
                        substate: EditAiState::SelectAi,
                    }
                } else if ui.btn_press(K::R, "Edit Enemy Bases") {
                    let i = self.cache.enemy_base;
                    let enemy = world.spawn(Enemy::from_base_data(i, enemy_position, shmup_definitions, assets));
                    self.state = State::EditEnemyBases {
                        substate: EditEnemyBaseState::SelectEnemyBase,
                        current_enemy_i: i,
                        enemy,
                    };
                } else if ui.btn_press(K::T, "Edit Enemies") {
                    let top_center = vec2(SCREEN_RECT.center().x, SCREEN_RECT.top());
                    let i = self.cache.enemy;
                    let enemy = world.spawn(Enemy::new(i, top_center, shmup_definitions, assets, 0));
                    let (ai, _) = Systems::get_enemy_ai(world, &enemy);
                    self.state = State::EditEnemies {
                        current_enemy_i: i,
                        enemy,
                        movement_lines: create_movement_lines(ai, top_center),
                    };
                } else if ui.btn_press(K::Y, "Edit Enemy Schedule") {
                    let scroll = SCREEN_RECT.h;
                    let canvas_enemy = |d: &ScheduleData| world.spawn(
						Enemy::new(
                            d.enemy_id, 
                            vec2(d.x + SCREEN_RECT.x, d.y + scroll),
                            shmup_definitions,
                            assets,
                            0,
                        )
					);
                    
                    self.state = State::EditSchedule {
                        substate: EditScheduleState::Scroll,
                        scroll,
                        enemies: shmup_definitions.schedule_data.iter().map(canvas_enemy).collect(),
                        stamp_grid: StampGrid::new(0, shmup_definitions, assets),
                        selected_ids: Vec::new(),
                    };
                }
			},
        
            State::EditEmitters {
                ref mut substate,
                ref mut current_emitter_i,
                ref mut emitter,
            } => {
                let emitter_data = &mut shmup_definitions.emitter_data;
                let pattern_data = &mut shmup_definitions.pattern_data;
                let mut current_i = *current_emitter_i;
                let mut rebuild = false;
                let ui = &mut self.ui;
                
                emitter.update(enemy_position, target, command_buffer);
                draw_bullet_trajectory(draw, emitter, Vec2::ZERO, enemy_position, target, *camera_offset);
                
                use EditEmitterState as S;
                match substate {
                    S::SelectEmitter => {
                        ui.tree("Select Emitter", |ui| {
                            let max_i = emitter_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) { rebuild = true }
                        });
                        ui.tree(&format!("Edit Emitter #{current_i}"), |ui| {
                            if ui.btn_press(K::Q, "Edit aim") { *substate = S::EditAim }
                            if ui.btn_press(K::W, "Edit shot_count") { *substate = S::EditShotCount }
                            if ui.btn_press(K::E, "Edit shot_interval") { *substate = S::EditShotInterval }                                
                            if ui.btn_press(K::R, "Edit loop_interval") { *substate = S::EditLoopInterval }                                
                            if ui.btn_press(K::A, "Edit sweep_angle") { *substate = S::EditSweepAngle }                                
                            if ui.btn_press(K::S, "Edit bullet_speed") { *substate = S::EditBulletSpeed } 
                            if ui.btn_press(K::D, "Edit bullet_sprite") { *substate = S::EditBulletSprite }
                            if ui.btn_press(K::F, "Edit bullet_split") { 
                                *substate = S::EditBulletSplit(EditBulletSplitState::SelectSplit);
                            }
                        });
                        if ui.btn_press(K::N, "Create New Emitter") {
                            emitter_data.push(EmitterData::new());
                            current_i = emitter_data.len() - 1;
                            rebuild = true;
                        }
                        if ui.btn_press(K::M, "Duplicate Emitter") {
                            let duplicate = emitter_data[current_i].clone();
                            emitter_data.insert(current_i, duplicate);
                            IndexAction::Insert.shift_emitter(current_i, pattern_data);
                            current_i += 1;
                            rebuild = true;
                        }
                        if emitter_data.len() > 1 && ui.btn_press(K::B, "Delete Emitter") {
                            emitter_data.remove(current_i);
                            IndexAction::Delete.shift_emitter(current_i, pattern_data);
                            if current_i > 0 {
                                current_i -= 1;
                            }
                            rebuild = true;
                        }
                    },
                    S::EditAim => {
                        let aim = &mut emitter_data[current_i].aim;
                        ui.tree(&format!("aim: {aim:?}"), |ui| {
                            if ui.btn_press(K::Space, "Toggle Aim Type") {
                                *aim = match aim {
                                    Aim::Target => Aim::Follow,
                                    Aim::Follow => Aim::Angle(0.0),
                                    Aim::Angle(..) => Aim::fixed_angles_default(),
                                    Aim::FixedAngles {..} => Aim::Target,
                                };
                                rebuild = true;
                            }
                        });
                        match aim {
                            Aim::Angle(a) => if adjust_angle(ui, "aim", a) { rebuild = true },
                            Aim::Target | Aim::Follow => (),
                            Aim::FixedAngles { angle, range, count } => {
                                match (is_key_down(K::Q), is_key_down(K::W), is_key_down(K::E)) {
                                    (true, _, _) => ui.tree(&format!("Initial Angle: {angle:?}"), |ui| {
                                        if adjust_angle(ui, "angle", angle) { rebuild = true };
                                    }),
                                    (_, true, _) => ui.tree(&format!("Angle Range: {range:?}"), |ui| {
                                        if adjust_angle(ui, "range", range) { rebuild = true };
                                    }),
                                    (_, _, true) => ui.tree(&format!("Angle Count: {count:?}"), |ui| {
                                        if adjust_bounded_u8(ui, "count", count, 1, 2) { rebuild = true };
                                    }),
                                    _ => {
                                        ui.btn_down(K::Q, "Edit Initial Angle");
                                        ui.btn_down(K::W, "Edit Angle Range");
                                        ui.btn_down(K::E, "Edit Angle Count");
                                    },
                                }
                            },
                        }
                        if back_btn(ui) { *substate = S::SelectEmitter }
                    },
                    S::EditShotCount => {                        
                        let shot_count = &mut emitter_data[current_i].shot_count;
                        if adjust_bounded_i32(ui, "shot_count", shot_count, 1, 1) { rebuild = true }                     
                        if back_btn(ui) { *substate = S::SelectEmitter }                        
                    },
                    S::EditShotInterval => {                        
                        let shot_interval = &mut emitter_data[current_i].shot_interval;
                        if adjust_bounded_f32(ui, "shot_interval", shot_interval, 0.01, 0.0) { rebuild = true }
                        if back_btn(ui) { *substate = S::SelectEmitter }  
                    },
                    S::EditLoopInterval => {
                        let loop_interval = &mut emitter_data[current_i].loop_interval;
                        if adjust_bounded_f32(ui, "loop_interval", loop_interval, 0.01, 0.0) { rebuild = true }
                        if back_btn(ui) { *substate = S::SelectEmitter }  
                    },
                    S::EditSweepAngle => {                        
                        let sweep_angle = &mut emitter_data[current_i].sweep_angle;
                        if adjust_angle(ui, "sweep_angle", sweep_angle) { rebuild = true }
                        if back_btn(ui) { *substate = S::SelectEmitter }  
                    },
                    S::EditBulletSpeed => {
                        let bullet_speed = &mut emitter_data[current_i].bullet_speed;
                        if adjust_bounded_f32(ui, "bullet_speed", bullet_speed, 1.0, 10.0) { rebuild = true }
                        if back_btn(ui) { *substate = S::SelectEmitter }  
                    },
                    S::EditBulletSprite => {
                        let bullet_sprite = &mut emitter_data[current_i].bullet_sprite;
                        ui.tree(&format!("bullet_sprite: {bullet_sprite}"), |ui| {
                            let sprite_names = assets.get_sprite_names("shmup_bullet");
                            let spr_i = &mut sprite_names.iter().position(|n| n == bullet_sprite).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, spr_i, max_i) {
                                *bullet_sprite = sprite_names[*spr_i];
                                rebuild = true;
                            }
                        });
                        if back_btn(ui) { *substate = S::SelectEmitter }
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
                                        if ui.btn_press(K::Q, "Edit Spread Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::W, "Edit Spread Angle") { *s = ES::EditAngle }
                                    },
                                    Some(BS::Circle {..}) => {
                                        if ui.btn_press(K::Q, "Edit Circle Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::W, "Edit Circle Radius") { *s = ES::EditRadius }
                                    },
                                    Some(BS::Burst {..}) => {
                                        if ui.btn_press(K::Q, "Edit Burst Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::W, "Edit Burst Radius") { *s = ES::EditRadius }
                                    },
                                    Some(BS::Line {..}) => {
                                        if ui.btn_press(K::Q, "Edit Line Count") { *s = ES::EditCount }
                                        if ui.btn_press(K::W, "Edit Line Length") { *s = ES::EditLength }
                                        if ui.btn_press(K::E, "Edit Line Angle") { *s = ES::EditAngle }
                                    },
                                    None => (),
                                }
                                if back_btn(ui) { *substate = S::SelectEmitter }  
                            },
                            ES::EditCount => if let Some(count) = bullet_split.as_mut().map(|b| match b {
								BS::Spread { ref mut count, .. } => count,
								BS::Circle { ref mut count, .. } => count,
								BS::Burst { ref mut count, .. } => count,
								BS::Line { ref mut count, .. } => count,
							}) {
								if adjust_bounded_i32(ui, "count", count, 1, 1) { rebuild = true }
								if back_btn(ui) {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                            ES::EditAngle => if let Some(angle) = bullet_split.as_mut().map(|b| match b {
								BS::Spread { ref mut angle, .. } => angle,
								BS::Line { ref mut angle, .. } => angle,
								_ => panic!(),
							}) {
								if adjust_angle(ui, "angle", angle) { rebuild = true }
                                if back_btn(ui) {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                            ES::EditRadius => if let Some(radius) = bullet_split.as_mut().map(|b| match b {
								BS::Circle { ref mut radius, .. } => radius,
								BS::Burst { ref mut radius, .. } => radius,
								_ => panic!(),
							}) {
								if adjust_bounded_f32(ui, "radius", radius, 1.0, 1.0) { rebuild = true }
								if back_btn(ui) {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                            ES::EditLength => if let Some(BS::Line { ref mut length, .. }) = bullet_split {
								if adjust_bounded_f32(ui, "length", length, 1.0, 1.0) { rebuild = true }
                                if back_btn(ui) {
									*substate = S::EditBulletSplit(ES::SelectSplit);
								} 
							},
                        }
                    },
                }
                
                if rebuild {
                    *current_emitter_i = current_i;
                    *emitter = Emitter::new(current_i, shmup_definitions, assets);
                    Systems::clear_bullets(world, command_buffer);
                }
            },
        	
            State::EditBulletPatterns {
                ref mut substate,
                ref mut current_pattern_i,
                ref mut pattern,
                ref mut preview_enemy,
            } => { 
                let enemy_position = enemy_position - vec2(0.0, SCREEN_RECT.h * 0.25);
                let pattern_data = &mut shmup_definitions.pattern_data;
                let ai_data = &mut shmup_definitions.ai_data;
				let mut current_i = *current_pattern_i;
				let mut rebuild = false;
				
				// Update currently selected bullet pattern and all bullets 
                pattern.update(enemy_position, target, command_buffer);
                
                let ui = &mut self.ui;
                use EditPatternState as S;
                match substate {
                    S::SelectPattern => {
                        ui.tree("Select Bullet Pattern", |ui| {
                            let max_i = pattern_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) {
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::Space, &format!("Edit Bullet Pattern #{current_i}")) { 
                            *substate = S::EditEmitterEntry {
								entry_i: 0,
								edit_emitter_entry_state: EditEmitterEntryState::Select,
							}; 
                        }
                        if ui.btn_press(K::S, "Change Enemy Sprite") { 
                            *substate = S::EditEnemySprite;
                        }
                        if ui.btn_press(K::N, "Create New Bullet Pattern") {
                            pattern_data.push(PatternData::new());
                            current_i = pattern_data.len() - 1;
                            rebuild = true;
                        }
                        if ui.btn_press(K::M, "Duplicate Bullet Pattern") {
                            let duplicate = pattern_data[current_i].clone();
                            pattern_data.insert(current_i, duplicate);
                            IndexAction::Insert.shift_bullet_pattern_ai(current_i, ai_data);
                            current_i += 1;
                            rebuild = true;
                        }
                        if pattern_data.len() > 1 && ui.btn_press(K::B, "Delete Bullet Pattern") {
                            pattern_data.remove(current_i);
                            IndexAction::Delete.shift_bullet_pattern_ai(current_i, ai_data);
                            if current_i > 0 {
                                current_i -= 1;
                            }
                            rebuild = true;
                        }
                        
                        draw_pattern_trajectory(draw, pattern, enemy_position, target, *camera_offset);
                    },
                    S::EditEnemySprite => { 
                        let sprite_id = &mut self.cache.sprite;
                        ui.tree(&format!("Current sprite_id: {sprite_id}"), |ui| {                            
                            let sprite_names = assets.get_sprite_names("shmup_enemy");
                            let mut spr_i = sprite_names.iter().position(|id| id == sprite_id).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, &mut spr_i, max_i) {
                                let sprite = assets.get_sprite(sprite_names[spr_i]);
								Systems::set_enemy_sprite(world, preview_enemy, sprite);
                                *sprite_id = sprite_names[spr_i];
                            }
                        });
						if back_btn(ui) { *substate = S::SelectPattern }
                    },
					S::EditEmitterEntry { ref mut entry_i, ref mut edit_emitter_entry_state } => {
                        let emitter_entries = &mut pattern_data[current_i].emitter_entries;
                        let entry = &mut emitter_entries[*entry_i];
                        let emitter = &pattern.0[*entry_i].0;
                        draw_bullet_trajectory(draw, emitter, vec2(entry.x, entry.y), enemy_position, target, *camera_offset);
						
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
									if ui.btn_press(K::Q, "Edit id") { 
										next_state = Some(ES::EditId);
									}
									if ui.btn_press(K::W, "Edit x/y") { 
										next_state = Some(ES::EditPosition);
									}
									if ui.btn_press(K::E, "Edit start_time") { 
										next_state = Some(ES::EditStartTime);
									}
								});
								
								if emitter_entries.len() > 1 && ui.btn_press(K::B, "Delete Emitter Entry") {
									emitter_entries.remove(e_i);
									if *entry_i > 0 {
										*entry_i -= 1;
									}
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
								
								if back_btn(ui) {
									*substate = S::SelectPattern;
								}								
							},							
							ES::EditId => {
								let id = &mut entry.id;
								ui.tree(&format!("Id: {id}"), |ui| {
									let max_i = shmup_definitions.emitter_data.len() - 1;
									if cycle_index(ui, id, max_i) {
										rebuild = true;
									} 				
								});
								if back_btn(ui) { *edit_emitter_entry_state = ES::Select }
							},
							ES::EditPosition => {
                                let title = &format!("Position: ({}, {})", entry.x, entry.y);
								let (x, y) = (&mut entry.x, &mut entry.y);
                                if adjust_position(ui, title, x, y, None) { rebuild = true }
								if back_btn(ui) { *edit_emitter_entry_state = ES::Select }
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
								if back_btn(ui) { *edit_emitter_entry_state = ES::Select }
							},
						}						
					},
                }
                
                // Recreate current bullet pattern with updated pattern data 
                if rebuild {
                    *current_pattern_i = current_i;
                    *pattern = BulletPattern::new(current_i, shmup_definitions, assets);
                    Systems::clear_bullets(world, command_buffer);
                }
			},
		
            State::EditAi {
                ref mut current_ai_i,
                ref mut enemy,
                ref mut spawn_pos,
                ref mut movement_lines,
                ref mut substate,
            } => {
                Systems::draw_movement_lines(draw, movement_lines, *camera_offset);
				let (ai, pos) = Systems::get_enemy_ai(world, enemy);
				ai.update(pos, target, command_buffer, shmup_definitions, assets);
                
                let ShmupDefinitions { ai_data, enemy_data, .. } =  shmup_definitions;
                let mut current_i = *current_ai_i;
                let mut rebuild = false;
				let ui = &mut self.ui;
				
				use EditAiState as S;
                use EditSequenceState as ES;
                use EditActionState as EAS;
				match substate {
					S::SelectAi => {
                        ui.tree("Select AI", |ui| {
                            let max_i = ai_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) {  rebuild = true }							
                        });
                        if ui.btn_press(K::Q, "Edit spawn_y_offset") {
                            *substate = S::EditSpawnOffsetY;
                        }
                        if ui.btn_press(K::Space, &format!("Edit AI #{current_i}")) { 
                            *substate = S::EditSequence {
                                sequence_i: 0,
                                edit_substate: EditSequenceState::SelectAction,
                            }; 
                        }
                        if ui.btn_press(K::S, "Change Enemy Sprite") { 
                            *substate = S::EditEnemySprite;
                        }
                        if ui.btn_press(K::N, "Create New AI") {
                            ai_data.push(AiData::new());
                            current_i = ai_data.len() - 1;
                            rebuild = true;
                        }
                        if ui.btn_press(K::M, "Duplicate Current AI") {
                            let duplicate = ai_data[current_i].clone();
                            ai_data.insert(current_i, duplicate);
                            IndexAction::Insert.shift_enemy_ai_id(current_i, enemy_data);
                            current_i += 1;
                            rebuild = true;
                        }
                        if ai_data.len() > 1 && ui.btn_press(K::B, "Delete AI") {
                            ai_data.remove(current_i);
                            IndexAction::Delete.shift_enemy_ai_id(current_i, enemy_data);
                            if current_i > 0 {
                                current_i -= 1;
                            }
                            rebuild = true;
                        }
					},
                    S::EditSpawnOffsetY => {
                        let spawn_offset_y = &mut ai_data[current_i].spawn_offset_y;
                        ui.tree(&format!("spawn_offset_y: {spawn_offset_y}"), |ui| {
                            if adjust_bounded_f32(ui, "spawn_offset_y", spawn_offset_y, 1.0, 0.0) {
                                rebuild = true;
                            }
                        });
                        if back_btn(ui) { *substate = S::SelectAi }
                    },
					S::EditEnemySprite => {
						let sprite_id = &mut self.cache.sprite;
                        ui.tree(&format!("Current sprite_id: {sprite_id}"), |ui| {                            
                            let sprite_names = assets.get_sprite_names("shmup_enemy");
                            let mut spr_i = sprite_names.iter().position(|id| id == sprite_id).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, &mut spr_i, max_i) {
                                let sprite = assets.get_sprite(sprite_names[spr_i]);
								Systems::set_enemy_sprite(world, enemy, sprite);
                                *sprite_id = sprite_names[spr_i];
                            }
                        });
						if back_btn(ui) { *substate = S::SelectAi }
					},
					S::EditSequence { ref mut sequence_i, ref mut edit_substate } => match edit_substate {
                        ES::SelectAction => {
                            let sequence = &mut ai_data[current_i].sequence;
                            
                            ui.tree("Select Action", |ui| {
                                cycle_index(ui, sequence_i, sequence.len() - 1);
                            });
                            ui.tree(&format!("Action #{sequence_i}: {:?}", sequence[*sequence_i]), |ui| {
                                if let AiAction::StopFiring = sequence[*sequence_i] {
                                    // StopFiring has nothing to edit 
                                } else if ui.btn_press(K::Space, "Edit Action") {
                                    *edit_substate = ES::EditAction(EAS::SelectProperty);                                       
                                }
                                if ui.btn_press(K::Q, "Change Action") {
                                    *edit_substate = ES::NewAction(NewAction::Change);
                                }
                                if ui.btn_press(K::W, "Insert Action After") {
                                    *edit_substate = ES::NewAction(NewAction::Insert);
                                }
                                if sequence.len() > 1 && ui.btn_press(K::T, "Remove Action") {
                                    let i = *sequence_i;
                                    sequence.remove(i);
                                    recalculate_jump_i(sequence, i, UsizeOp::Sub(1));
                                    if i > 0 { *sequence_i -= 1 }                                    
                                    
                                    rebuild = true;
                                } 
                                if ui.btn_press(K::A, "Insert AI Sequence") {
                                    *edit_substate = ES::InsertAI(0);
                                }
                            });
                            if back_btn(ui) { *substate = S::SelectAi }
                        },
                        ES::NewAction(ref operation) => {
                            let sequence = &mut ai_data[current_i].sequence;                            
                            let mut action = None;
                            let mut back_to_selection = false;
                            
                            ui.tree("Select New Action", |ui| {
                                if ui.btn_press(K::Q, "MoveToDestination") {
                                    action = Some(AiAction::MoveToDestination {
                                        destination: (0.0, 0.0),
                                        curve_handle: None,
                                        movespeed: 120.0,
                                    });
                                }
                                if ui.btn_press(K::W, "PauseMovement") {
                                    action = Some(AiAction::PauseMovement(1.0));
                                }
                                if ui.btn_press(K::E, "FireBulletPattern") {
                                    action = Some(AiAction::FireBulletPattern(0));
                                }
                                if ui.btn_press(K::R, "StopFiring") {
                                    action = Some(AiAction::StopFiring);
                                    back_to_selection = true;
                                }
                                if ui.btn_press(K::T, "Loop") {
                                    action = Some(AiAction::Loop {
                                        jump_i: 0,
                                        count: Some(1),
                                    });
                                }
                            });
                            
                            if let Some(a) = action {
                                match operation {
                                    NewAction::Change => sequence[*sequence_i] = a,
                                    NewAction::Insert => {
                                        *sequence_i += 1;
                                        sequence.insert(*sequence_i, a);
                                        recalculate_jump_i(sequence, *sequence_i + 1, UsizeOp::Add(1));
                                    },
                                }
                                rebuild = true;
                                *edit_substate = ES::EditAction(EAS::SelectProperty); 
                            }
                            
                            if back_to_selection || back_btn(ui) {
                                *edit_substate = ES::SelectAction;
                            }
                        },
                        ES::EditAction(ref mut ea_state) => match ai_data[current_i].sequence[*sequence_i] {
                            AiAction::MoveToDestination { 
                                ref mut destination, 
                                ref mut curve_handle, 
                                ref mut movespeed 
                            } => {
                                ui.tree(&format!("Action #{sequence_i}: MoveToDestination"), |ui| match ea_state {
                                    EAS::SelectProperty =>  {
                                        if ui.btn_press(K::Q, &format!("Edit destination: {destination:?}")) {
                                            *ea_state = EAS::MovementDestination;
                                        }
                                        if ui.btn_press(K::W, &format!("Edit curve_handle: {curve_handle:?}")) {
                                            *ea_state = EAS::MovementCurveHandle;
                                        }
                                        if ui.btn_press(K::E, &format!("Edit movespeed: {movespeed:?}")) {
                                            *ea_state = EAS::MovementMovespeed;
                                        }
                                    },
                                    EAS::MovementDestination => {
                                        if ui.btn_press(K::Q, "Edit Curve Handle") {
                                            *ea_state = EAS::MovementCurveHandle;
                                        }
                                        let title = &format!("Destination: {destination:?}");
                                        let (x, y) = destination;
                                        if adjust_position(ui, title, x, y, None) { rebuild = true }
                                        draw.circle(*spawn_pos + *camera_offset + vec2(*x, *y), 5.0, LIME, None);
                                    },
                                    EAS::MovementCurveHandle => { 
                                        ui.tree(&format!("Curve Handle: {curve_handle:?}"), |ui| {
                                            if ui.btn_press(K::Q, "Edit Destination") {
                                                *ea_state = EAS::MovementDestination;
                                            }
                                            if ui.btn_press(K::W, "Toggle On/Off") {
                                                *curve_handle = match curve_handle {
                                                    None => Some((0.0, 0.0)),
                                                    Some(..) => None,
                                                };
                                                rebuild = true;
                                            }                             
                                            if let Some(ref mut handle_pos) = curve_handle {
                                                let (x, y) = handle_pos;
                                                if adjust_position(ui, "Handle Position", x, y, None) { 
                                                    rebuild = true 
                                                }
                                                draw.circle(*spawn_pos + *camera_offset + vec2(*x, *y), 5.0, LIME, None);
                                            }
                                        });
                                    },
                                    EAS::MovementMovespeed => { 
                                        if adjust_bounded_f32(ui, "Movespeed", movespeed, 1.0, 1.0) {
                                            rebuild = true;
                                        }
                                    },
                                    _ => unreachable!(),
                                });
                                
                                if back_btn(ui) {
                                    if let EAS::SelectProperty = ea_state {
                                        *edit_substate = ES::SelectAction;
                                    } else {
                                        *ea_state = EAS::SelectProperty;
                                    }
                                }
                            },
                            AiAction::PauseMovement(ref mut duration) => match ea_state {
                                EAS::SelectProperty => *ea_state = EAS::PauseDuration,
                                EAS::PauseDuration => {
                                    ui.tree(&format!("Action #{sequence_i}: PauseMovement"), |ui| {
                                        if adjust_bounded_f32(ui, "Pause Duration", duration, 0.1, 0.0) {
                                            rebuild = true;
                                        }                                            
                                    });
                                    if back_btn(ui) { *edit_substate = ES::SelectAction }
                                },
                                _ => unreachable!(),
                            },
                            AiAction::FireBulletPattern(ref mut pattern_i) => match ea_state {
                                EAS::SelectProperty => *ea_state = EAS::FireBulletPatternIndex,
                                EAS::FireBulletPatternIndex => {
                                    ui.tree(&format!("Action #{sequence_i}: FireBulletPattern"), |ui| {
                                        ui.tree(&format!("Edit Bullet Pattern Index: {pattern_i}"), |ui| {
                                            let max_i = shmup_definitions.pattern_data.len() - 1;
                                            if cycle_index(ui, pattern_i, max_i) { rebuild = true }
                                        });                                            
                                    });
                                    if back_btn(ui) { *edit_substate = ES::SelectAction }
                                },
                                _ => unreachable!(),
                            },
                            AiAction::Loop { ref mut jump_i, ref mut count } => {
                                ui.tree(&format!("Action #{sequence_i}: Loop"), |ui| match ea_state {
                                    EAS::SelectProperty => {
                                        if ui.btn_press(K::Q, &format!("Edit Loop jump_i: {jump_i:?}")) {
                                            *ea_state = EAS::LoopIndex;
                                        }
                                        if ui.btn_press(K::W, &format!("Edit Loop count: {count:?}")) {
                                            *ea_state = EAS::LoopCount;
                                        }
                                    },
                                    EAS::LoopIndex => {
                                        ui.tree(&format!("Edit Loop Jump Index: {jump_i}"), |ui| {
                                            let max_i = *sequence_i - 1; // Can't only jump back
                                            if cycle_index(ui, jump_i, max_i) { rebuild = true }
                                        }); 
                                    },
                                    EAS::LoopCount => {
                                        ui.tree(&format!("Edit Loop Count: {count:?}"), |ui| {
                                            if ui.btn_press(K::Q, "Toggle Finite/Infinite") {
                                                *count = match count {
                                                    Some(..) => None,
                                                    None => Some(1),
                                                };
                                                rebuild = true;
                                            }
                                            if let Some(ref mut c) = count {
                                                let mut c_i32 = *c as i32;
                                                if adjust_bounded_i32(ui, "Amount", &mut c_i32, 1, 1) {
                                                    *c = (c_i32 as u8).max(1);
                                                    rebuild = true;
                                                }
                                            }
                                        });
                                    },
                                    _ => unreachable!(),
                                });
                                
                                if back_btn(ui) {
                                    if let EAS::SelectProperty = ea_state {
                                        *edit_substate = ES::SelectAction;
                                    } else {
                                        *ea_state = EAS::SelectProperty;
                                    }
                                }
                            },
                            AiAction::StopFiring => unreachable!(),
                        },
                        ES::InsertAI(ref mut other_ai_i) => {
                            ui.tree(&format!("Insert AI #{other_ai_i}"), |ui| {
                                let max_i = ai_data.len() - 1;
                                cycle_index(ui, other_ai_i, max_i);
                            });
                            
                            let mut back_to_selection = back_btn(ui);
                            
                            // Insert entire AI into current sequence, update any loop jump_i's
                            // past newly added actions
                            if ui.btn_press(K::Space, "Insert into current sequence") {
                                let insert_i = *sequence_i + 1;
                                let mut middle = ai_data[*other_ai_i].sequence.clone();
                                let offset = middle.len();
                                let mut left = ai_data[current_i].sequence.clone();
                                let mut right = left.split_off(insert_i);
                                
                                recalculate_jump_i(&mut middle, 0, UsizeOp::Add(insert_i));
                                recalculate_jump_i(&mut right, 0, UsizeOp::Add(offset));
                                
                                ai_data[current_i].sequence = vec![left, middle, right]
                                    .into_iter()
                                    .flatten()
                                    .collect();
                                    
                                
                                rebuild = true;
                                back_to_selection = true;
                            }
                            
                            if back_to_selection {
                                *edit_substate = ES::SelectAction;
                            }
                        }
                    },
				}
                
                if rebuild {
                    *current_ai_i = current_i;
					let (ai, pos) = Systems::get_enemy_ai(world, enemy);
                    *ai = Ai::new(current_i, *spawn_pos, shmup_definitions);
					*pos = *spawn_pos + ai.spawn_offset;
                    *movement_lines = create_movement_lines(ai, *spawn_pos);
                    Systems::clear_bullets(world, command_buffer);
                }
                
                enum UsizeOp {
                    Add(usize),
                    Sub(usize),
                }
                fn recalculate_jump_i(sequence: &mut [AiAction], skip: usize, offset: UsizeOp) {
                    for action in sequence.iter_mut().skip(skip) {
                        if let AiAction::Loop { ref mut jump_i, .. } = action {
                            match offset {
                                UsizeOp::Add(n) => *jump_i += n,
                                UsizeOp::Sub(n) => *jump_i = match *jump_i < n {
                                    true => 0,
                                    false => *jump_i - n,
                                },
                            };
                        }                        
                    }
                }
            }
			
			State::EditEnemyBases {
                ref mut substate,
                ref mut current_enemy_i,
                ref mut enemy,
            } => {
                Systems::draw_hitbox(draw, world, enemy, *camera_offset);
                
                let enemy_base_data = &mut shmup_definitions.enemy_base_data;
                let mut current_i = *current_enemy_i;
                let mut rebuild = false;                
                
                let ui = &mut self.ui;
                use EditEnemyBaseState as S;
                match substate {
                    S::SelectEnemyBase => {
                        ui.tree(&format!("Edit Enemy #{current_i}"), |ui| {
                            if ui.btn_press(K::Q, "Edit sprite_id") { *substate = S::EditSpriteId }
                            if ui.btn_press(K::W, "Edit Hitbox") { *substate = S::EditHitbox }
                            if ui.btn_press(K::E, "Edit Health") { *substate = S::EditHealth }
                            if ui.btn_press(K::R, "Edit Final Explosion") { *substate = S::EditFinalExplosion }
                            if ui.btn_press(K::T, "Edit Dying Explosions") { *substate = S::EditDyingExplosions }
                            if ui.btn_press(K::Y, "Edit Death Score") { *substate = S::EditDeathScore }
                        });
                        ui.tree("Change Enemy", |ui| {
                            let max_i = enemy_base_data.len() - 1;
                            if cycle_index(ui, &mut current_i, max_i) {
                                rebuild = true;
                            }
                        });
                        if ui.btn_press(K::N, "Create New Enemy") {
                            enemy_base_data.push(EnemyBaseData::new());
                            current_i = enemy_base_data.len() - 1;
                            rebuild = true;
                        }
                    },              
                    S::EditSpriteId => {
                        let sprite_id = &mut enemy_base_data[current_i].sprite_id;
                        ui.tree(&format!("Current sprite_id: {sprite_id}"), |ui| {                            
                            let sprite_names = assets.get_sprite_names("shmup_enemy");
                            let mut spr_i = sprite_names.iter().position(|id| id == sprite_id).unwrap();
                            let max_i = sprite_names.len() - 1;
                            if cycle_index(ui, &mut spr_i, max_i) {
                                *sprite_id = sprite_names[spr_i];
                                rebuild = true;
                            }
                        });                        
                        if back_btn(ui) { *substate = S::SelectEnemyBase }
                    },
                    S::EditHitbox => {
                        let inc = if is_key_down(KeyCode::LeftShift) { 10. } else { 1. };
                        let r = &mut enemy_base_data[current_i].hitbox;
                        ui.tree(&format!("Hitbox: {r:?}"), |ui| {
                            let old = *r;
                            if ui.btn_press(K::Left, "-x") { r.x -= inc }
                            if ui.btn_press(K::Right, "+x") { r.x += inc }
                            if ui.btn_press(K::Up, "-y") { r.y -= inc }
                            if ui.btn_press(K::Down, "+y") { r.y += inc }
                            if ui.btn_press(K::A, "-w") { r.w = (r.w - inc).max(1.0) }
                            if ui.btn_press(K::D, "+w") { r.w += inc }
                            if ui.btn_press(K::W, "-h") { r.h = (r.h - inc).max(1.0) }
                            if ui.btn_press(K::S, "+h") { r.h += inc }
                            if old != *r { rebuild = true }
                        });
                        if back_btn(ui) { *substate = S::SelectEnemyBase }
                    },
                    S::EditHealth => {
                        let health = &mut enemy_base_data[current_i].health;
                        adjust_bounded_f32(ui, "Health", health, 0.1, 0.1);
                        if back_btn(ui) { *substate = S::SelectEnemyBase }
                    },
                    S::EditFinalExplosion => {
                        let final_explosion = &mut enemy_base_data[current_i].final_explosion;
                        ui.tree(&format!("Final Explosion: {final_explosion:?}"), |ui| {
                            if cycle_emitter(ui, final_explosion) {
                                rebuild = true;
                            }
                        });
                        if back_btn(ui) { *substate = S::SelectEnemyBase }
                    },
                    S::EditDyingExplosions => {
                        let dying_explosions = &mut enemy_base_data[current_i].dying_explosions;
                        ui.tree(&format!("Dying Explosions: {dying_explosions:?}"), |ui| {
                            let min = f32::recip(60.0);
                            match dying_explosions {
                                Some(DyingExplosionsData { emitter, interval, duration }) => {
                                    let btns = (K::Q, K::W, K::E);
                                    if is_key_down(btns.0) {
                                        ui.tree(&format!("Emitter: {emitter:?}"), |ui| {
                                            if cycle_emitter(ui, emitter) {
                                                rebuild = true;
                                            }                                            
                                        });
                                    } else if is_key_down(btns.1) {
                                        if adjust_bounded_f32(ui, "Interval", interval, 0.1, min) {
                                            rebuild = true;
                                        }
                                    } else if is_key_down(btns.2) {
                                        if adjust_bounded_f32(ui, "Duration", duration, 0.1, min) {
                                            rebuild = true;
                                        }
                                    } else {
                                        ui.btn_down(btns.0, "Edit Emitter");
                                        ui.btn_down(btns.1, "Edit Interval");
                                        ui.btn_down(btns.2, "Edit Duration");
                                    }
                                }
                                None => (),
                            }
                            if ui.btn_press(K::Space, "Toggle on/off") {
                                *dying_explosions = match dying_explosions.is_some() {
                                    true => None,
                                    false => Some(DyingExplosionsData::new()),
                                }
                            }
                        });
                        if back_btn(ui) { *substate = S::SelectEnemyBase }
                    }
                    S::EditDeathScore => {
                        let death_score = &mut enemy_base_data[current_i].death_score;
                        adjust_bounded_u16(ui, "Death Score", death_score, 1, 1);
                        if back_btn(ui) { *substate = S::SelectEnemyBase }
                    },
                }

                fn cycle_emitter(ui: &mut Ui, emitter: &mut EmitterName) -> bool {
                    use EmitterName as EN;
                    let left = ui.btn_press(K::Left, "prev emitter");
                    let right = ui.btn_press(K::Right, "next emitter");
                    let next = match (*emitter, left, right) {
                        (EN::ShmupExplosionSmall, true, false) => Some(EN::ShmupExplosionBig),
                        (EN::ShmupExplosionSmall, false, true) => Some(EN::ShmupExplosionBig),
                        (EN::ShmupExplosionBig, true, false) => Some(EN::ShmupExplosionSmall),
                        (EN::ShmupExplosionBig, false, true) => Some(EN::ShmupExplosionBoss),
                        (EN::ShmupExplosionBoss, true, false) => Some(EN::ShmupExplosionBig),
                        (EN::ShmupExplosionBoss, false, true) => Some(EN::ShmupExplosionSmall),
                        _ => None,
                    };
                    match next { 
                        Some(new) => {
                            *emitter = new;
                            true
                        },
                        None => false,
                    }
                }
                
                if rebuild {
                    Systems::clear_world(world, command_buffer);
                    *current_enemy_i = current_i;
                    *enemy = world.spawn(Enemy::from_base_data(current_i, enemy_position, shmup_definitions, assets))
                }
            }
            
            State::EditEnemies { 
                ref mut current_enemy_i, 
                ref mut enemy,
                ref mut movement_lines,
            } => {                
                Systems::draw_movement_lines(draw, movement_lines, *camera_offset);
                let (ai, pos) = Systems::get_enemy_ai(world, enemy);
                ai.update(pos, target, command_buffer, shmup_definitions, assets);

                let enemy_data = &mut shmup_definitions.enemy_data;
                let ui = &mut self.ui;
                let mut current_i = *current_enemy_i;
                let mut rebuild = false;

                match (is_key_down(K::Q), is_key_down(K::W)) {
                    (true, _) => {
                        let enemy_base_id = &mut enemy_data[current_i].enemy_base_id;
                        let max_i = shmup_definitions.enemy_base_data.len() - 1;
                        ui.tree(&format!("enemy_base_id #{enemy_base_id}"), |ui| {
                            if cycle_index(ui, enemy_base_id, max_i) {
                                rebuild = true;
                            }
                        });
                    },
                    (_, true) => {
                        let ai_id = &mut enemy_data[current_i].ai_id;
                        let max_i = shmup_definitions.ai_data.len() - 1;
                        ui.tree(&format!("ai_id #{ai_id}"), |ui| {
                            if cycle_index(ui, ai_id, max_i) {
                                rebuild = true;
                            }
                        })
                    },
                    (false, false) => {
                        let schedule_data = &mut shmup_definitions.schedule_data;
                        ui.tree(&format!("Edit EnemyData #{current_i}"), |ui| {
                            if cycle_index(ui, &mut current_i, enemy_data.len() - 1) {
                                rebuild = true;
                            }
                        });
                        ui.btn_down(K::Q, "Edit Enemy Base");
                        ui.btn_down(K::W, "Edit Enemy AI");
                        if ui.btn_press(K::N, "Create New Enemy") {
                            enemy_data.push(EnemyData::default());
                            current_i = enemy_data.len() - 1;
                            rebuild = true;
                        }
                        if ui.btn_press(K::M, "Duplicate Enemy") {
                            let duplicate = enemy_data[current_i].clone();
                            enemy_data.insert(current_i, duplicate);
                            IndexAction::Insert.shift_enemy(current_i, schedule_data);
                            current_i += 1;
                            rebuild = true;
                        }
                        if enemy_data.len() > 1 && ui.btn_press(K::B, "Delete Enemy") {
                            enemy_data.remove(current_i);
                            IndexAction::Delete.shift_enemy(current_i, schedule_data);
                            if current_i > 0 {
                                current_i -= 1;
                            }
                            rebuild = true;
                        }
                    },
                }

                if rebuild {
                    let top_center = vec2(SCREEN_RECT.center().x, SCREEN_RECT.top());
                    Systems::clear_world(world, command_buffer);
                    *current_enemy_i = current_i;
                    *enemy = world.spawn(Enemy::new(current_i, top_center, shmup_definitions, assets, 0));
                    let (ai, _) = Systems::get_enemy_ai(world, enemy);
                    *movement_lines = create_movement_lines(ai, top_center);
                }
            },

            State::EditSchedule {
                ref mut substate,
                ref mut scroll,
                ref mut enemies,
                ref mut stamp_grid,
                ref mut selected_ids,
            } => {
				let mut rebuild = false;
                let ui = &mut self.ui;
                
                use EditScheduleState as ESS;
                use SelectState as SS;
                use EditSelectionRectState as ESRS;
                match substate {
                    ESS::Scroll => {                        
                        ui.tree(&format!("Scroll: {scroll}"), |ui| {
                            let inc = if is_key_down(K::LeftShift) { 30.0 } else { 1.0 };
                            let mut scroll_inc = None;
                            if ui.btn_down(K::Up, "Scroll Up") { scroll_inc = Some(inc) };
                            if ui.btn_down(K::Down, "Scroll Down") { scroll_inc = Some(-inc) };
                            if let Some(dy) = scroll_inc {
                                *scroll += dy;
								let delta = vec2(0.0, dy);
                                enemies.iter_mut().for_each(|id| move_enemy(world, id, delta));
                            }
                        });                        
                        if ui.btn_press(K::Q, "Selection Tool") {
                            *substate = ESS::Select(SS::EditSelectionRect(ESRS::RectTopLeft(SCREEN_RECT.center())));
                        }
                        if ui.btn_press(K::W, "Stamp Tool") {
                            let lines = enemy_id_to_movement_lines(shmup_definitions, stamp_grid.enemy_i);
                            *substate = ESS::Stamp(StampState::Position, lines);
                        }
                    },
                    ESS::Select(ref mut select_state) => {
                        match select_state {
                            SS::EditSelectionRect(ref mut esrs) => {
                                match esrs {
                                    ESRS::RectTopLeft(ref mut p1) => {
                                        let Vec2 { x, y } = *p1;
                                        draw.line(vec2(x, y), vec2(x + 8.0, y), 1.0, LIME, LINE_DRAW_ORDER);
                                        draw.line(vec2(x, y), vec2(x, y + 8.0), 1.0, LIME, LINE_DRAW_ORDER);
                                        
                                        let (x, y) = (&mut p1.x, &mut p1.y);
                                        adjust_position(ui, "Move Cursor", x, y, Some(5.0));
                                        scroll_clamp(world, x, y, scroll, enemies);                                        
                                        
                                        if ui.btn_press(K::Space, "Create Selection Area") { 
                                            *esrs = ESRS::RectBottomRight(*p1, *p1 + vec2(1.0, 1.0));
                                        }
                                    },
                                    ESRS::RectBottomRight(ref mut p1, ref mut p2) => {
                                        let (x, y) = (&mut p2.x, &mut p2.y);
                                        adjust_position(ui, "Draw Selection Area", x, y, Some(5.0));
                                        p1.y += scroll_clamp(world, x, y, scroll, enemies);
                                        
                                        let [w, h] = (*p2 - *p1).to_array();
                                        let r = Rect::new(p1.x, p1.y, w, h);
                                        draw.rect_lines(r, 2.0, LIME, LINE_DRAW_ORDER);
                                        
                                        if ui.btn_press(K::Space, "Confirm") {
                                            let mut r = Rect::new(p1.x, p1.y, w, h);
                                            if r.w <= 0.0 {
                                                r.w *= -1.0;
                                                r.x -= r.w;
                                            }
                                            if r.h <= 0.0 {
                                                r.h *= -1.0;
                                                r.y -= r.h;
                                            }
                                            selected_ids.clear();
                                            selected_ids.extend(enemies.iter().enumerate().filter_map(|(i, e)| {
                                                if r.overlaps(&enemy_body(world, e)) { Some(i) } else { None }
                                            }));
                                            match selected_ids.len() > 0 {
                                                true => *select_state = SS::EditSelectedEnemies,
                                                false => *esrs = ESRS::RectTopLeft(vec2(r.x, r.y)),
                                            }
                                        }
                                    },
                                }
                                
                                fn scroll_clamp(
									world: &mut World,
                                    x: &mut f32, 
                                    y: &mut f32, 
                                    scroll: &mut f32, 
                                    enemies: &mut [Entity]
                                ) -> f32 {
                                    let sr = SCREEN_RECT;
                                    let y_prev = *y;
                                    *x = x.clamp(sr.left(), sr.right());
                                    *y = y.clamp(sr.top(), sr.bottom());
                                    let dy = *y - y_prev;
                                    if dy != 0.0 {  
                                        *scroll += dy;
                                        enemies.iter_mut().for_each(|id| move_enemy(world, id, vec2(0.0, dy)));
                                    }
                                    
                                    dy
                                }
                            },
                            SS::EditSelectedEnemies => {
                                // Highlight all selected enemies 
                                for rect in selected_ids.iter().map(|i| enemy_body(world, &enemies[*i])) {
                                    draw.rect_lines(rect, 2.0, LIME, LINE_DRAW_ORDER);
                                }
                                
								ui.label(&format!("Scroll: {scroll}"));
                                ui.tree("Edit Selected Enemies", |ui| {
									let schedule_data = &mut shmup_definitions.schedule_data;
									
                                    let (mut dx, mut dy) = (0.0, 0.0);
                                    if adjust_position(ui, "Move Enemies", &mut dx, &mut dy, None) {                                        
										for id in selected_ids.iter() {
                                            let data = &mut schedule_data[*id];
                                            data.x += dx;
                                            data.y += dy;
                                        }
										*scroll -= dy;
										rebuild = true;
                                    }
                                    
                                    let delete_title = &format!("Delete {} Enemies", selected_ids.len());
                                    if ui.btn_press(K::T, delete_title) {
										let mut list: Vec<_> = (0..enemies.len()).map(|_| true).collect();
                                        selected_ids.iter().for_each(|i| list[*i] = false);
                                        let mut retain_iter = list.iter();
                                        schedule_data.retain(|_| *retain_iter.next().unwrap());
                                        selected_ids.clear();
										*substate = ESS::Scroll;
										rebuild = true;
                                    }
                                });
                            }
                        }
                        
                        if back_btn(ui) { *substate = ESS::Scroll }
                    },
                    ESS::Stamp(ref mut stamp_state, movement_lines) => {
                        stamp_grid.position_iter().for_each(|pos| Systems::draw_movement_lines(draw, movement_lines, pos));
                        stamp_grid.draw(&mut ctx.draw);
                        
                        use StampState as SS;
                        ui.tree("Stamp Grid", |ui| {
                            // Default Menu items
                            let menu_items = [
                                |ui: &mut Ui, s: &mut SS| if ui.btn_press(K::Q, "Edit Position") { *s = SS::Position },
                                |ui: &mut Ui, s: &mut SS| if ui.btn_press(K::W, "Edit Size") { *s = SS::Size },
                                |ui: &mut Ui, s: &mut SS| if ui.btn_press(K::E, "Edit Scale") { *s = SS::Scale },
                                |ui: &mut Ui, s: &mut SS| if ui.btn_press(K::R, "Edit Sheer") { *s = SS::Sheer },
                                |ui: &mut Ui, s: &mut SS| if ui.btn_press(K::T, "Change Enemy") { *s = SS::EnemyIndex },
                            ];
                            
                            for (i, default) in menu_items.iter().enumerate() {
                                match (i, &stamp_state) {
                                    (0, SS::Position) => {
                                        let Vec2 { x, y } = &mut stamp_grid.position;
                                        adjust_position(ui, &format!("Stamp Position: [{x}, {y}]"), x, y, None);
                                    },
                                    (1, SS::Size) => ui.tree(&format!("Stamp Size: {:?}", stamp_grid.size), |ui| {
                                        let [w, h] = &mut stamp_grid.size;
                                        let old = [*w, *h];
                                        if ui.btn_press(K::Left, "-w") && *w > 1 { *w -= 1 }
                                        if ui.btn_press(K::Right, "+w") { *w += 1 }
                                        if ui.btn_press(K::Up, "-h") && *h > 1 { *h -= 1 }
                                        if ui.btn_press(K::Down, "+h") { *h += 1 }
                                        if [*w, *h] != old { stamp_grid.rebuild() }
                                    }),
                                    (2, SS::Scale) => {
                                        let Vec2 { x, y } = &mut stamp_grid.scale;
                                        if adjust_position(ui, &format!("Stamp Scale: [{x}, {y}]"), x, y, None) {
                                            stamp_grid.rebuild();
                                        }
                                    },
                                    (3, SS::Sheer) => {
                                        let Vec2 { x, y } = &mut stamp_grid.sheer;
                                        if adjust_position(ui, &format!("Stamp Sheer: [{x}, {y}]"), x, y, None) {
                                            stamp_grid.rebuild();
                                        }
                                    },
                                    (4, SS::EnemyIndex) => {
                                        let mut enemy_i = stamp_grid.enemy_i;
                                        let max_i = shmup_definitions.enemy_data.len() - 1;
                                        ui.tree(&format!("Enemy #{enemy_i}"), |ui| {
                                            if cycle_index(ui, &mut enemy_i, max_i) {
                                                stamp_grid.set_enemy_i(
                                                    enemy_i, shmup_definitions, assets,
                                                );
                                                *movement_lines = enemy_id_to_movement_lines(shmup_definitions, enemy_i);
                                            }
                                        });
                                    },
                                    _ => default(ui, stamp_state),
                                }
                            }
                        });
                        
                        if ui.btn_press(K::Space, &format!("Insert {} Enemies", stamp_grid.array.len())) {
                            let enemy_id = stamp_grid.enemy_i;
                            let position = stamp_grid.position;
                            for offset in stamp_grid.array.iter() {
                                let pos = position + *offset;
                                let new_entry = ScheduleData {
                                    enemy_id,
                                    x: pos.x,
                                    y: pos.y - *scroll,
                                };               
                                shmup_definitions.schedule_data.push(new_entry);
                            }
                            rebuild = true;
                        }
                        if back_btn(ui) { *substate = ESS::Scroll } 
                    },
                }
				
				if rebuild {
                    Systems::clear_world(world, command_buffer);
					enemies.clear();
					let canvas_enemy = |d: &ScheduleData| world.spawn(
						Enemy::new(
                            d.enemy_id, 
                            vec2(d.x + SCREEN_RECT.x, d.y + *scroll),
                            shmup_definitions,
                            assets,
                            0,
                        )
					);
					enemies.extend(shmup_definitions.schedule_data.iter().map(canvas_enemy));
				}
				
				fn move_enemy(world: &mut World, enemy: &Entity, delta: Vec2) {
					let query = world.query_one_mut::<&mut Position>(*enemy);
					let Position(ref mut pos) = query.unwrap();
					*pos += delta;
				}
				
				fn enemy_body(world: &mut World, enemy: &Entity) -> Rect {
					let query = world.query_one_mut::<(&Position, &Sprite)>(*enemy);
					let (Position(ref pos), spr) = query.unwrap();
					let size = spr.size();
					Rect::new(pos.x, pos.y, size.x, size.y).offset(size * -0.5)					
				}
            },
        }
        
        if self.ui.btn_press(K::Z, "Pan Camera Left/Right/Center") {
            let left = SCREEN_RECT.left();
            let inc = SCREEN_RECT.w * 0.5;
            camera_offset.x = match camera_offset.x.total_cmp(&0.0) {
                Ordering::Equal => left - inc,
                Ordering::Less => left + inc,
                Ordering::Greater => left,
            };
        }

		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export_definitions(shmup_definitions) { println!("{e}") }
		}
		
		if is_key_pressed(KeyCode::Tab) {
            match self.state {
                State::EditEmitters { current_emitter_i, .. } => self.cache.emitter = current_emitter_i,
                State::EditBulletPatterns { current_pattern_i, .. } => self.cache.pattern = current_pattern_i,
                State::EditAi { current_ai_i, .. } => self.cache.ai = current_ai_i,
                State::EditEnemyBases { current_enemy_i, .. } => self.cache.enemy_base = current_enemy_i,
                State::EditEnemies { current_enemy_i, .. } => self.cache.enemy = current_enemy_i,
                State::SelectEditor | State::EditSchedule { .. } => (),
            }
			self.state = State::SelectEditor;
            Systems::clear_world(world, command_buffer);
		}
 
		Systems::update_positions(ctx);
		Systems::update_sprites(ctx);
		Systems::despawn_offscreen_bullets(ctx);
        ctx.command_buffer.run_on(&mut ctx.world);
		Systems::draw_sprites(ctx, *camera_offset);
        
        // Flush all draw calls, reset UI
        match is_key_down(K::H) {
            true => self.ui.clear(),
            false => self.ui.flush(&mut ctx.draw),
        }
		
		match is_key_pressed(KeyCode::Backspace) {
            true => Some("Shmup"),
            false => None,
        }
	}
}

struct Systems;
impl Systems {
    fn draw_movement_lines(draw: &mut DrawBuffer, movement_lines: &[(Vec2, Vec2)], offset: Vec2) {
        movement_lines.iter().for_each(|&(v1, v2)| draw.line(v1 + offset, v2 + offset, 1.0, LIME, None));
    }

    fn draw_sprites(ctx: &mut Context, offset: Vec2) {
        ctx.world 
            .query_mut::<(&Position, &Sprite, &Option<DrawOrder>)>()
            .into_iter()
            .for_each(|(_, (&Position(pos), spr, &ord))| ctx.draw.sprite(spr, pos + offset, ord));
    }

	fn draw_hitbox(draw: &mut DrawBuffer, world: &mut World, enemy: &Entity, offset: Vec2) {
        let query = world.query_one_mut::<(&Hitbox, &Position)>(*enemy);
        let (Hitbox(ref rect), Position(ref pos)) = query.expect(&format!("unwrap failed for {enemy:?}"));
        let Color { r, g, b, .. } = RED;
        draw.rect(rect.offset(*pos + offset), Color::new(r, g, b, 0.5), LINE_DRAW_ORDER);
	}
	
	fn get_enemy_ai<'a>(world: &'a mut World, enemy: &'a Entity) -> (&'a mut Ai, &'a mut Vec2) {
		let query = world.query_one_mut::<(&mut Ai, &mut Position)>(*enemy);
		let (ai, Position(ref mut pos)) = query.unwrap();
		(ai, pos)
	}
	
	fn set_enemy_sprite(world: &mut World, enemy: &Entity, sprite: Sprite) {
		let query = world.query_one_mut::<&mut Sprite>(*enemy);
		let spr = query.unwrap();
		*spr = sprite.flip_y(true);
	}
	
	fn update_positions(ctx: &mut Context) {
		let query = ctx.world.query_mut::<(&mut Position, &Velocity)>();
		for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
			*pos += *vel * get_frame_time();
		}
        
        let query = ctx.world.query_mut::<(&mut Position, &TunnelingVelocity)>();
        for (_, (Position(ref mut pos), TunnelingVelocity(ref vel))) in query {
            *pos += *vel * get_frame_time();
        }
	}
	
	fn update_sprites(ctx: &mut Context) {
		ctx.world.query_mut::<&mut Sprite>().into_iter().for_each(|(_, spr)| spr.update());
	}
	
	fn despawn_offscreen_bullets(ctx: &mut Context) {
        let Rect { x, y, w, h } = SCREEN_RECT;
        let screen_with_camera = Rect::new(x - w, y, w * 3.0, h);
        let query = ctx.world.query_mut::<&Position>().with::<&BulletSize>();
        for (id, Position(ref pos)) in query {
            if screen_with_camera.contains(*pos) == false {
                ctx.command_buffer.despawn(id);
            }
        }
	}
    
    fn clear_bullets(world: &mut World, cmd: &mut CommandBuffer) {
        for (id, _) in world.query_mut::<&BulletSize>(){
            cmd.despawn(id);
        }
    }
    
    // Clears all entities except for PreviewPlayer
    fn clear_world(world: &mut World, cmd: &mut CommandBuffer) {
        for (id, _) in world.query_mut::<&Position>().without::<&PreviewPlayer>() {
            cmd.despawn(id);
        }
    }
}

#[derive(Copy, Clone)]
enum IndexAction {
    Insert,
    Delete,
}

impl IndexAction {
    /// Inserting or deleting at i=n means i=>n need to be modified 
    fn shift_indexes<'a>(self, current_i: usize, iter: impl Iterator<Item=&'a mut usize>) {
        iter.filter_map(|i| match (self, current_i.cmp(i)) {
                (Self::Insert, Ordering::Less) => Some(i),
                (Self::Delete, Ordering::Less | Ordering::Equal) => Some(i),
                _ => None,
            })
            .for_each(|i| match self {
                Self::Insert => i.add_assign(1),
                Self::Delete => if *i > 0 { i.sub_assign(1) },
            });
    }

    /// Upon insert/delete of Emitter, all BulletPattern EmitterEntry.id needs to be adjusted as necessary. 
    fn shift_emitter(self, current_i: usize, pattern_data: &mut [PatternData]) {
        let entry_id_iter = pattern_data
            .iter_mut()
            .flat_map(|p| p.emitter_entries.iter_mut())
            .map(|EmitterEntry { id, .. }| id);
        self.shift_indexes(current_i, entry_id_iter);
    }

    /// Upon deleting or inserting an AI, EnemyData.ai_id needs to be adjusted as necessary.
    fn shift_enemy_ai_id(self, current_i: usize, enemy_data: &mut [EnemyData]) {
        let ai_id_iter = enemy_data.iter_mut().map(|EnemyData { ai_id, .. }| ai_id);
        self.shift_indexes(current_i, ai_id_iter);
    }

    /// Upon insert/delete of BulletPattern, all AiAction::FireBulletPattern in
    /// AiData sequences needs to be adjusted as necessary.
    fn shift_bullet_pattern_ai(self, current_i: usize, ai_data: &mut [AiData]) {
        let pattern_id_iter = ai_data
            .iter_mut()
            .flat_map(|ai_data| ai_data.sequence.iter_mut())
            .filter_map(|ai_action| match ai_action {
                AiAction::FireBulletPattern(id) => Some(id),
                _ => None,
            });
        self.shift_indexes(current_i, pattern_id_iter);
    }

    /// Upon insert/delete of EnemyData, ScheduleData.enemy_id needs to be adjusted as necessary.
    fn shift_enemy(self, current_i: usize, schedule_data: &mut [ScheduleData]) {
        let enemy_id_iter = schedule_data. iter_mut().map(|data| &mut data.enemy_id);
        self.shift_indexes(current_i, enemy_id_iter);
    }
}

// Returns a vec of lines representing all movement patterns in AI
pub fn create_movement_lines(ai: &mut Ai, position: Vec2) -> Vec<(Vec2, Vec2)> {
	let mut current = position + ai.spawn_offset;
	let mut prev_point = current;
	let mut lines = Vec::new();
		
	for action in ai.sequence.iter() {
		if let AiState::MoveToDestination(pattern) = AiState::from(action, position, current) {
			for next_point in pattern.points {
				lines.push((prev_point, next_point));
				prev_point = next_point;
			}
			let (_, last_in_pattern) = lines.last().unwrap();
			current = *last_in_pattern;
		}
	}
	
	lines
}

fn enemy_id_to_movement_lines(shmup_definitions: &ShmupDefinitions, enemy_id: usize) -> Vec<(Vec2, Vec2)> {
    let ai_id = shmup_definitions.enemy_data[enemy_id].ai_id;
    let mut ai = Ai::new(ai_id, Vec2::ZERO, shmup_definitions);
    create_movement_lines(&mut ai, Vec2::ZERO)
}

fn back_btn(ui: &mut Ui) -> bool {
    ui.btn_press(KeyCode::LeftAlt, "Back")
}

// Helper function to cycle through array indexes given a current and maximum index.
fn cycle_index(ui: &mut Ui, current_i: &mut usize, max_i: usize) -> bool {
    let prev_i = *current_i;
    if ui.btn_press(KeyCode::Up, "First") { *current_i = 0 } 
    if ui.btn_press(KeyCode::Down, "Last") { *current_i = max_i } 
    if ui.btn_press(KeyCode::Left, "Prev") && prev_i > 0 { *current_i -= 1 }
    if ui.btn_press(KeyCode::Right, "Next") && prev_i < max_i { *current_i += 1}
    prev_i != *current_i
}    

// Helper functions to edit data properties
fn adjust_angle(ui: &mut Ui, prop_name: &str, angle: &mut f32) -> bool {
    let mut adjusted = false;
    ui.tree(&format!("Edit {prop_name}: {:.1}", angle.to_degrees()), |ui| {
        let old = *angle;
        let inc: f32 = if is_key_down(KeyCode::LeftShift) { 10.0 } else { 1.0 };
        if ui.btn_down(KeyCode::Up, &format!("+{inc}")) { *angle += inc.to_radians() }
        if ui.btn_down(KeyCode::Down, &format!("-{inc}")) { *angle -= inc.to_radians() }
        adjusted = *angle != old;
    });
    adjusted 
}                
fn adjust_bounded_f32(ui: &mut Ui, prop_name: &str, val: &mut f32, inc: f32, min: f32) -> bool {
    let mut adjusted = false;
    ui.tree(&format!("Edit {prop_name}: {val}"), |ui| {
        let old = *val;
        let inc = if is_key_down(KeyCode::LeftShift) { inc * 10.0 } else { inc };
        if ui.btn_press(KeyCode::Up, &format!("+{inc}")) { *val += inc }
        if ui.btn_press(KeyCode::Down, &format!("-{inc}")) { 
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
fn adjust_bounded_u16(ui: &mut Ui, prop_name: &str, val: &mut u16, inc: u16, min: u16) -> bool {
    let mut val_f32 = *val as f32;
    let inc_f32 = inc as f32;
    let min_f32 = min as f32;
    if adjust_bounded_f32(ui, prop_name, &mut val_f32, inc_f32, min_f32) {
        *val = val_f32 as u16;
        true
    } else {
        false                         
    }
}
fn adjust_bounded_u8(ui: &mut Ui, prop_name: &str, val: &mut u8, inc: u8, min: u8) -> bool {
    let mut val_f32 = *val as f32;
    let inc_f32 = inc as f32;
    let min_f32 = min as f32;
    if adjust_bounded_f32(ui, prop_name, &mut val_f32, inc_f32, min_f32) {
        *val = val_f32 as u8;
        true
    } else {
        false                         
    }
}        
fn adjust_position(ui: &mut Ui, title: &str, x: &mut f32, y: &mut f32, inc: Option<f32>) -> bool {
    let (prev_x, prev_y) = (*x, *y);
    let inc = inc.unwrap_or(1.0) * if is_key_down(KeyCode::LeftShift) { 10.0 } else { 1.0 };
    ui.tree(title, |ui| {
        if ui.btn_press(KeyCode::Left, "-x") { *x -= inc }
        if ui.btn_press(KeyCode::Right, "+x") { *x += inc }
        if ui.btn_press(KeyCode::Up, "-y") { *y -= inc }
        if ui.btn_press(KeyCode::Down, "+y") { *y += inc }
    });
    (prev_x, prev_y) != (*x, *y)
}

// Draw bullet trajectory of all bullets in Emitter
fn draw_bullet_trajectory(
    draw: &mut DrawBuffer,
	emitter: &Emitter, 
	emitter_position: Vec2, 
	enemy_position: Vec2, 
	target_position: Vec2,
    offset: Vec2,
) {
	let length = SCREEN_RECT.w;
    let Color { r, g, b, .. } = LIME;
    let c1 = Color::new(r, g, b, 0.4);
    let c2 = Color::new(r, g, b, 0.2);
    let position = emitter_position + enemy_position;

    if let Aim::FixedAngles { angle, range, count } = emitter.aim {
        Aim::get_all_angles(angle, range, count)
            .map(|a| (position, position + Vec2::from_angle(a) * length))
            .for_each(|(p0, p1)| draw.line(p0 + offset, p1 + offset, 1.0, c2, LINE_DRAW_ORDER));
    }

	let aim_angle = emitter.aim.get_angle(position, target_position);
	for &(_, b_pos, b_angle) in emitter.bullet_data.iter() {
		let p0 = position + b_pos;
        let p1 = p0 + Vec2::from_angle(aim_angle + b_angle) * length;        
        draw.line(p0 + offset, p1 + offset, 1.0, c1, LINE_DRAW_ORDER);
	}
}

// Draw bullet trajectory for all Emitters in BulletPattern 
fn draw_pattern_trajectory(
    draw: &mut DrawBuffer, 
    pattern: &BulletPattern, 
    enemy_position: Vec2, 
    target_position: Vec2,
    offset: Vec2,
) {
    let BulletPattern(ref entries) = pattern;
    for (ref emitter, pos, _) in entries.iter() {
        draw_bullet_trajectory(draw, emitter, *pos, enemy_position, target_position, offset);
    }
}

fn export_definitions(defs: &ShmupDefinitions) -> io::Result<()> {    
	let mut contents = format!(
"use macroquad::math::Rect;
use crate::particles::emitters::EmitterName::*;
use super::{{
    emitter::{{ EmitterData, Aim::*, BulletSplit::* }},
    bullet_pattern::{{ EmitterEntry, PatternData }},
    ai::{{ AiData, AiAction::* }},
    enemy::{{ EnemyBaseData, EnemyData, DyingExplosionsData }},
    scheduler::ScheduleData,
}};

#[derive(Debug)]
pub struct ShmupDefinitions {{
    pub emitter_data: Vec<EmitterData>,
    pub pattern_data: Vec<PatternData>,
    pub ai_data: Vec<AiData>,
    pub enemy_base_data: Vec<EnemyBaseData>,
    pub enemy_data: Vec<EnemyData>,
    pub schedule_data: Vec<ScheduleData>,
}}

pub fn shmup_definitions() -> ShmupDefinitions {{ {defs:#?} }}"
	);
	contents = contents.replace(": [", ": vec!["); // Turn all slices into full on Vecs
	let path = "src/shmup/definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully!");
	Ok(())
}