mod bullet;
mod emitter;
mod bullet_pattern;
mod definitions;

use std::{ io, fs };
use macroquad::{
	prelude::*,
	ui::{ root_ui, hash },
};
use crate::{
	SCREEN_RECT,
	TEXTURE_SCALE,
	shmup_construction_kit::{
		bullet::Bullet,
		emitter::*,
		bullet_pattern::*,
	},
};

const MAX_TEXTURE_DRAWS: u16 = 832; // workaround for issue #724

// (400x300) offset by 200px to leave space for left hand menu
const CANVAS_RECT: Rect = Rect { x: 200., y: 0., w: 400., h: 300. };

enum PatternEditorState {
	EditEntries,
	EditId(usize),
	EditPosition(usize),
	EditStartTime(usize),
}

enum State {
	EditBulletPatterns(usize, PatternEditorState),
}

pub struct ShmupConstructionKit {
	state: State,
	emitter_data: Vec<EmitterData>,
	emitters: Vec<Emitter>,
	pattern_data: Vec<PatternData>,
	patterns: Vec<BulletPattern>,
	bullets: Vec<Bullet>,
}

impl ShmupConstructionKit {
	pub fn new() -> Self {
		// Increase screen size to allow space for GUI
		request_new_screen_size(800.0, 300.0);
		
		let emitter_definitions = definitions::EMITTERS;
		let emitter_data = match emitter_definitions.len() {
			0 => vec![EmitterData::new()],
			_ => emitter_definitions.to_vec(),
		};
		let emitters = emitter_data.iter().map(Emitter::new).collect();
		
		let pattern_definitions = definitions::BULLET_PATTERNS;
		let pattern_data = match pattern_definitions.len() > 0 {
			true => pattern_definitions.to_vec(),
			false => vec![PatternData::new()],
		};
		let patterns = pattern_data.iter().map(BulletPattern::new).collect();
		
		Self {
			state: State::EditBulletPatterns(0, PatternEditorState::EditEntries),
			emitter_data,
			emitters,
			pattern_data,
			patterns,
			bullets: Vec::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		self.bullets.iter_mut().for_each(update_bullet);
		self.bullets.retain(|b| CANVAS_RECT.overlaps(&b.body));        
        self.draw();
		
		match self.state {	
			State::EditBulletPatterns(ref mut current_pattern_i, ref mut substate) => {
				let (mx, my) = mouse_position();
				let enemy_position = CANVAS_RECT.center();
				let target = vec2(mx, my);
				let mut current_i = *current_pattern_i;
				let mut rebuild = false;
				
				// Update currently selected bullet pattern and all bullets 
				let pattern = &mut self.patterns[current_i];
				self.bullets.append(&mut pattern.update(&enemy_position, &target));				
				for (ref emitter, pos, _) in pattern.0.iter() {
					draw_bullet_trajectory(emitter, *pos, enemy_position, target);
				}
				
				// Left panel: General info, Select or Add Bullet Pattern
				root_ui().window(hash!(), vec2(0., 0.), vec2(200., 300.), |ui| {
					ui.label(None, &format!("Pattern ID: {}", current_i));
					ui.label(None, &format!("FPS: {}", get_fps()));
					ui.label(None, &format!("Bullets: {}", self.bullets.len()));
					
					ui.label(None, "Select Pattern");
					ui.group(hash!(), vec2(85., 100.), |ui| {
						for i in 0..self.pattern_data.len() {
							if ui.button(None, format!("Pattern {i}")) {
								current_i = i;
							}
						}
					});
					
					if ui.button(None, "New Pattern") {
						let new_data = PatternData::new();
						self.patterns.push(BulletPattern::new(&new_data));
						self.pattern_data.push(new_data);
						current_i = self.patterns.len() - 1;
					}
				});
				
				// Clear bullets and reset emitters when switching to different emitter 
				if *current_pattern_i != current_i {
					*current_pattern_i = current_i;
					self.bullets.clear();
					for BulletPattern(ref mut emitter_entries) in self.patterns.iter_mut() {
						for (emitter, _, timer) in emitter_entries.iter_mut() {
							emitter.reset();
							timer.reset();
							timer.start();
						}
					}
				}
                
                root_ui().window(hash!(), vec2(600., 0.), vec2(200., 300.), |ui| {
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
                            if self.patterns[current_i].0.len() < 5 && ui.button(None, "Add Emitter") {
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
                    self.patterns[current_i] = BulletPattern::new(&self.pattern_data[current_i]);
                    self.bullets.clear();
                }
			},
		}
		
		if is_key_pressed(KeyCode::S) && is_key_down(KeyCode::LeftControl) {
			if let Err(e) = export_definitions(self) { panic!("{e}") }
		}
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
			false => None,
		}
	}
    
    fn draw(&self) {
        let mut draw_count = 0;
        let mut issue_724_workaround = || {
            draw_count += 1;
            if draw_count > MAX_TEXTURE_DRAWS {
                root_ui().canvas().rect(Rect::new(0., 0., 0., 0.), None, None);
                draw_count = 0;
            }
        };
        
        for b in self.bullets.iter() {
            canvas_image(&b.texture, b.body.center(), false);
            issue_724_workaround();
        }
    }
}

fn update_bullet(bullet: &mut Bullet) {
	let pos = bullet.body.point() + bullet.velocity * Vec2::splat(get_frame_time());
	bullet.body.move_to(pos);
}

fn canvas_image(texture: &Texture2D, position: Vec2, flip_y: bool) {
    let size = texture.size() * TEXTURE_SCALE;
    let [w, mut h] = size.to_array();
    let Vec2 { x, mut y } = position - size * vec2(0.5, 0.5);
    if flip_y { 
        (y, h) = (y + h, -h);
    }
    root_ui().canvas().image(Rect::new(x, y, w, h), texture);
}

fn draw_bullet_trajectory(
	emitter: &Emitter, 
	emitter_position: Vec2, 
	enemy_position: Vec2, 
	target_position: Vec2
) {
	let dist = CANVAS_RECT.w;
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
	
fn export_definitions(app: &ShmupConstructionKit) -> io::Result<()> {
	let emitters = &app.emitter_data;
	let emitter_count = emitters.len();
	let patterns = &app.pattern_data;
	let pattern_count = patterns.len();
	
	let contents = format!(
"use crate::shmup_construction_kit::{{
	emitter::{{ EmitterData, Aim::*, BulletSplit::* }},
	bullet_pattern::{{ EmitterEntry, PatternData }},
}};

pub const EMITTERS: [EmitterData; {emitter_count}] = {emitters:#?};

pub const BULLET_PATTERNS: [PatternData; {pattern_count}] = {patterns:#?};"
	);
	
	let path = "src/shmup_construction_kit/definitions.rs";
	fs::write(path, contents)?;
	println!("{path} saved successfully!");
	Ok(())
}