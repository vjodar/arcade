use macroquad::{
    color::WHITE, 
    math::vec2,
    input::{ 
        KeyCode as K, get_last_key_pressed, is_key_down, is_key_pressed, 
    },
};
use crate::{ 
    Context, SCREEN_RECT, ui::Ui 
};
use super::{
    Emitter,
    EmissionArea,
    Range,
    Vector,
    ParticleDrawtype,
    ParticleSize,
    systems,
    emitters::EMITTERS,
};

enum EditVectorState {
    Main,
    Magnitude,
    Direction,
}

enum EditSizeState {
    Main,
    Start,
    End,
}

enum State {
    SelectEmitter,
    EditEmissionArea,
    EditEmissionCount,
    EditParticleLifespan,
    EditParticleDrawType,
    EditParticleSize(EditSizeState),
    EditParticleVelocity(EditVectorState),
    EditParticleAcceleration(EditVectorState),
    EditParticleLinearDamping,
    RenameEmitter(String),
}

pub struct ParticleEditor {
    state: State,
    ui: Ui,
    current_i: usize, // Index of currently selected editor
    emitters: Vec<(String, Emitter)>,
}

impl ParticleEditor {
    pub fn new(ctx: &Context) -> Self {
        macroquad::window::request_new_screen_size(600.0, 600.0);
    
        let emitters = match EMITTERS.len() {
            0 => Vec::from([new_emitter_entry(0)]),
            _ => Vec::from(EMITTERS).into_iter().map(|(n, e)| (n.into(), e)).collect(),
        };
        
        Self {
            state: State::SelectEmitter,
            ui: Ui::new(ctx),
            current_i: 0,
            emitters,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let ui = &mut self.ui;
        let emitters_len = self.emitters.len();
        let (emitter_name, emitter) = &mut self.emitters[self.current_i];

        if is_key_pressed(K::Space) {
            ctx.world.spawn_batch(emitter.emit(vec2(100.0, 100.0), None));
        }

        if is_key_down(K::RightShift) {
            ctx.draw.rect(SCREEN_RECT, WHITE, None)
        }

        ctx.command_buffer.run_on(&mut ctx.world);        
        systems::update_particles(ctx);            
        systems::draw_particles(ctx);
        
        match &mut self.state {
            State::SelectEmitter => {
                ui.tree(&format!("{emitter_name}"), |ui| {
                    let next_state = if ui.btn_press(K::Q, "Edit emission_area") { 
                        Some(State::EditEmissionArea)
                    } else if ui.btn_press(K::W, "Edit emission_count") { 
                        Some(State::EditEmissionCount)
                    } else if ui.btn_press(K::E, "Edit particle_lifespan") { 
                        Some(State::EditParticleLifespan)
                    } else if ui.btn_press(K::R, "Edit particle_drawtype") { 
                        Some(State::EditParticleDrawType)
                    } else if ui.btn_press(K::A, "Edit particle_size") { 
                        Some(State::EditParticleSize(EditSizeState::Main))
                    } else if ui.btn_press(K::S, "Edit particle_velocity") { 
                        Some(State::EditParticleVelocity(EditVectorState::Main))
                    } else if ui.btn_press(K::D, "Edit particle_acceleration") { 
                        Some(State::EditParticleAcceleration(EditVectorState::Main))
                    } else if ui.btn_press(K::F, "Edit particle_linear_damping") { 
                        Some(State::EditParticleLinearDamping)
                    } else if ui.btn_press(K::Z, "Rename Emitter") { 
                        Some(State::RenameEmitter(emitter_name.clone()))
                    } else { 
                        None
                    };
                    
                    next_state.map(|s| self.state = s);
                });
                
                let left = ui.btn_press(K::Left, "Prev Emitter");
                let right = ui.btn_press(K::Right, "Next Emitter");
                let new = ui.btn_press(K::N, "Create New Emitter");
                let duplicate = ui.btn_press(K::M, "Duplicate Emitter");
                let delete = ui.btn_press(K::Comma, "Delete Emitter");
                
                if left {
                    self.current_i = match self.current_i > 0 {
                        true => self.current_i - 1,
                        false => emitters_len - 1,
                    };
                    
                } else if right {
                    self.current_i = match self.current_i < emitters_len - 1 {
                        true => self.current_i + 1,
                        false => 0,
                    };
                } else if new {
                    self.current_i = emitters_len;
                    self.emitters.push(new_emitter_entry(self.current_i));
                    
                } else if duplicate {
                    self.current_i += 1;
                    let duplicate = (format!("{emitter_name}_copy"), emitter.clone());
                    self.emitters.insert(self.current_i, duplicate);
                    
                } else if emitters_len > 1 && delete {
                    self.emitters.remove(self.current_i);
                    if self.current_i > 0 {
                        self.current_i -= 1;
                    }
                }
            },
            
            State::EditEmissionArea => {
                let emission_area = &mut emitter.emission_area;                
                ui.tree(&format!("EmissionArea::{emission_area:?}"), |ui| {
                    cycle_emission_area(ui, emission_area);
                    adjust_emission_area(ui, emission_area);
                });                
                if back_btn(ui) { self.state = State::SelectEmitter }
            },
            
            State::EditEmissionCount => {
                let emission_count = &mut emitter.emission_count;                
                ui.tree("EmissionCount", |ui| {
                    ui.label(&format!("{emission_count:?}"));
                    adjust_range(ui, emission_count);
                });                
                if back_btn(ui) { self.state = State::SelectEmitter }
            },
            
            State::EditParticleLifespan => {
                let particle_lifespan = &mut emitter.particle_lifespan;                
                ui.tree("ParticleLifespan", |ui| {
                    ui.label(&format!("{particle_lifespan:?}"));
                    adjust_range(ui, particle_lifespan);
                });                
                if back_btn(ui) { self.state = State::SelectEmitter }
            },
            
            State::EditParticleDrawType => {
                let drawtype = &mut emitter.particle_drawtype;                
                ui.tree(&format!("ParticleDrawtype::{drawtype:?}"), |ui| {
                    cycle_drawtype(ui, drawtype);
                });                
                if back_btn(ui) { self.state = State::SelectEmitter }
            },
            
            State::EditParticleSize(substate) => {
                let back = edit_particle_size(&mut emitter.particle_size, ui, substate);
                if back { self.state = State::SelectEmitter }
            },
            
            State::EditParticleVelocity(substate) => {
                let vector = &mut emitter.particle_velocity;
                let back = edit_vector("ParticleVelocity", vector, ui, substate);
                if back { self.state = State::SelectEmitter }
            },
            
            State::EditParticleAcceleration(substate) => {
                let vector = &mut emitter.particle_acceleration;
                let back = edit_vector("ParticleAcceleration", vector, ui, substate);
                if back { self.state = State::SelectEmitter }
            },
            
            State::EditParticleLinearDamping => {
                let particle_linear_damping = &mut emitter.particle_linear_damping;                
                ui.tree("ParticleLinearDamping (100% at 150.0)", |ui| {
                    ui.label(&format!("{particle_linear_damping:?}"));
                    adjust_range(ui, particle_linear_damping);
                });                
                if back_btn(ui) { self.state = State::SelectEmitter }
            },
            
            State::RenameEmitter(name) => {
                let mut back = back_btn(ui);
                ui.tree("Rename Emitter", |ui| {
                    ui.label(&format!("New Name: {name}"));                    
                    match get_last_key_pressed() {
                        Some(K::A) => name.push('a'),
                        Some(K::B) => name.push('b'),
                        Some(K::C) => name.push('c'),
                        Some(K::D) => name.push('d'),
                        Some(K::E) => name.push('e'),
                        Some(K::F) => name.push('f'),
                        Some(K::G) => name.push('g'),
                        Some(K::H) => name.push('h'),
                        Some(K::I) => name.push('i'),
                        Some(K::J) => name.push('j'),
                        Some(K::K) => name.push('k'),
                        Some(K::L) => name.push('l'),
                        Some(K::M) => name.push('m'),
                        Some(K::N) => name.push('n'),
                        Some(K::O) => name.push('o'),
                        Some(K::P) => name.push('p'),
                        Some(K::Q) => name.push('q'),
                        Some(K::R) => name.push('r'),
                        Some(K::S) => name.push('s'),
                        Some(K::T) => name.push('t'),
                        Some(K::U) => name.push('u'),
                        Some(K::V) => name.push('v'),
                        Some(K::W) => name.push('w'),
                        Some(K::X) => name.push('x'),
                        Some(K::Y) => name.push('y'),
                        Some(K::Z) => name.push('z'),
                        Some(K::Key1) => name.push('1'),
                        Some(K::Key2) => name.push('2'),
                        Some(K::Key3) => name.push('3'),
                        Some(K::Key4) => name.push('4'),
                        Some(K::Key5) => name.push('5'),
                        Some(K::Key6) => name.push('6'),
                        Some(K::Key7) => name.push('7'),
                        Some(K::Key8) => name.push('8'),
                        Some(K::Key9) => name.push('9'),
                        Some(K::Key0) => name.push('0'),
                        Some(K::Minus) if is_key_down(K::LeftShift) => name.push('_'),
                        Some(K::Backspace) => { name.pop(); },
                        Some(K::Enter) => {
                            *emitter_name = name.to_string();
                            back = true;
                        },
                        _ => (),
                    }
                });
                if back { self.state = State::SelectEmitter }
            }
        }

        ui.flush(&mut ctx.draw);
        
        if is_key_pressed(K::S) && is_control_down() {
            save(&self.emitters);
        }
        
        match is_key_pressed(K::Delete) {
            true => Some("Breakout"),
            false => None,
        }
    }
}

fn edit_particle_size(size: &mut ParticleSize, ui: &mut Ui, substate: &mut EditSizeState) -> bool {
    let ParticleSize { start, end } = size;
    let mut back_to_select = false;
    
    ui.tree("ParticleSize", |ui| match substate {
        EditSizeState::Main => if ui.btn_press(K::Q, "Edit Start Size") {
            *substate = EditSizeState::Start;
        } else if ui.btn_press(K::W, "Edit End Size") {
            *substate = EditSizeState::End;
        } else if back_btn(ui) {
            back_to_select = true;
        },
        
        EditSizeState::Start => {
            ui.tree(&format!("Start Size: {start:?}"), |ui| {
                adjust_range(ui, start);
            });
            if back_btn(ui) { *substate = EditSizeState::Main }
        },
        
        EditSizeState::End => {
            ui.tree(&format!("End Size: {end:?}"), |ui| {
                adjust_range(ui, end);
            });
            if back_btn(ui) { *substate = EditSizeState::Main }
        },
    });
    
    back_to_select
}

fn edit_vector(
    name: &str, 
    vector: &mut Vector, 
    ui: &mut Ui, 
    substate: &mut EditVectorState,
) -> bool {
    let Vector { magnitude, direction } = vector;
    let mut back_to_select = false;
    
    ui.tree(name, |ui| match substate {
        EditVectorState::Main => if ui.btn_press(K::Q, "Edit Magnitude") {
            *substate = EditVectorState::Magnitude;
        } else if ui.btn_press(K::W, "Edit Direction") {
            *substate = EditVectorState::Direction;
        } else if back_btn(ui) {
            back_to_select = true;
        },
        
        EditVectorState::Magnitude => {
            ui.tree(&format!("Magnitude: {magnitude:?}"), |ui| {
                adjust_range(ui, magnitude);
            });
            if back_btn(ui) { *substate = EditVectorState::Main }
        },
        
        EditVectorState::Direction => {
            ui.tree(&format!("Direction: {direction:?}"), |ui| {
                adjust_range(ui, direction);
            });
            if back_btn(ui) { *substate = EditVectorState::Main }
        },
    });
    
    back_to_select
}

fn adjust_range<T: Adjust + Default>(ui: &mut Ui, range: &mut Range<T>) {
    let Range(min, max) = range;
    let (inc, dec) = (ui.btn_press(K::Up, "Increase"), ui.btn_press(K::Down, "Decrease"));
    let (only_l, only_r) = (is_key_down(K::Q), is_key_down(K::W));
    
    match (inc, dec, only_l, only_r) {
        (true, _, false, false) => { min.inc(); max.inc(); },
        (_, true, false, false) => { min.dec(); max.dec(); },
        (true, _, true, _) => min.inc(),
        (true, _, _, true) => max.inc(),
        (_, true, true, _) => min.dec(),
        (_, true, _, true) => max.dec(),
        _ => (),
    }
    
    match (ui.btn_press(K::R, "Reset"), only_l, only_r) {
        (true, true, _) => *min = T::default(),
        (true, _, true) => *max = T::default(),
        (true, ..) => {
            *min = T::default();
            *max = T::default();            
        },
        _ => (),
    }
}

fn adjust_emission_area(ui: &mut Ui, emission_area: &mut EmissionArea) {
    let inc = ui.btn_press(K::Up, "Increase Area");
    let dec = ui.btn_press(K::Down, "Decrease Area");
    let (only_w, only_h) = (is_key_down(K::Q), is_key_down(K::W));
    
    match emission_area {
        EmissionArea::Point => (),
        EmissionArea::Circle(r) => match (inc, dec) {
            (true, false) => r.inc(),
            (false, true) => r.dec(),
            _ => (),
        },
        EmissionArea::Rect(w, h) => {
            match (inc, dec, only_w, only_h) {
                (true, _, false, false) => { w.inc(); h.inc(); },
                (_, true, false, false) => { w.dec(); h.dec(); },
                (true, _, true, _) => w.inc(),
                (_, true, true, _) => w.dec(),
                (true, _, _, true) => h.inc(),
                (_, true, _, true) => h.dec(),
                _ => (),
            }
        },
    }
}

fn cycle_drawtype(ui: &mut Ui, drawtype: &mut ParticleDrawtype) {
    let (prev, next) = (ui.btn_press(K::Left, "prev"), ui.btn_press(K::Right, "next"));
    if next {
        *drawtype = match &drawtype {
            ParticleDrawtype::DrawRect => ParticleDrawtype::DrawRectBordered,
            ParticleDrawtype::DrawRectBordered => ParticleDrawtype::DrawCircle,
            ParticleDrawtype::DrawCircle => ParticleDrawtype::DrawCircleOutline,
            ParticleDrawtype::DrawCircleOutline => ParticleDrawtype::DrawCircleBordered,
            ParticleDrawtype::DrawCircleBordered => ParticleDrawtype::DrawRect,
        };
    } else if prev {
        *drawtype = match &drawtype {
            ParticleDrawtype::DrawRect => ParticleDrawtype::DrawCircleBordered,
            ParticleDrawtype::DrawCircleBordered => ParticleDrawtype::DrawCircleOutline,
            ParticleDrawtype::DrawCircleOutline => ParticleDrawtype::DrawCircle,
            ParticleDrawtype::DrawCircle => ParticleDrawtype::DrawRectBordered,
            ParticleDrawtype::DrawRectBordered => ParticleDrawtype::DrawRect,
        };
    }
}

fn cycle_emission_area(ui: &mut Ui, emission_area: &mut EmissionArea) {
    match (ui.btn_press(K::Left, "prev"), ui.btn_press(K::Right, "next"), &emission_area) {
        (false, false, _) => None,
        (true, _, EmissionArea::Point) => Some(EmissionArea::Rect(1.0, 1.0)),
        (true, _, EmissionArea::Circle(..)) => Some(EmissionArea::Point),
        (true, _, EmissionArea::Rect(..)) => Some(EmissionArea::Circle(1.0)),
        (_, true, EmissionArea::Point) => Some(EmissionArea::Circle(1.0)),
        (_, true, EmissionArea::Circle(..)) => Some(EmissionArea::Rect(1.0, 1.0)),
        (_, true, EmissionArea::Rect(..)) => Some(EmissionArea::Point),
    }.map(|new| *emission_area = new);
}

fn back_btn(ui: &mut Ui) -> bool {
    ui.btn_press(K::LeftAlt, "Back")
}

fn save(emitters: &[(String, Emitter)]) {
    let len = emitters.len();
    let mut contents = format!(
"use super::{{ *, EmissionArea::*, ParticleDrawtype::*, }};
pub const EMITTERS: [(&'static str, Emitter); {len}] = {emitters:#?};");
    write_emitter_name_enum(&mut contents, emitters);
    let path = "src/particles/emitters.rs";
	match std::fs::write(path, &contents).is_ok() {
        true => println!("{path} saved successfully!"),
        false => println!("{path} write failed! Output: {contents}"),
    };	
}

// Create the Enum
fn write_emitter_name_enum(src: &mut String, emitters: &[(String, Emitter)]) {
    src.push_str("\n");
    src.push_str("\n#[derive(Copy, Clone)]");
    src.push_str("\npub enum EmitterName {");
    emitters.iter().for_each(|(n, _)| src.push_str(&format!("\n    {n},")));
    src.push_str("\n}");
}

fn new_emitter_entry(i: usize) -> (String, Emitter) {
    (format!("emitter_{i}"), Emitter::new())
}

trait Adjust {
    fn inc(&mut self);
    fn dec(&mut self);
}

impl Adjust for u8 {
    fn inc(&mut self) {
        let n = match is_key_down(K::LeftShift) {
            true => 10,
            false => 1,
        };
        
        *self = match *self < u8::MAX - n {
            true => *self + n,
            false => u8::MAX,
        };
    }
    
    fn dec(&mut self) {
        let n = match is_key_down(K::LeftShift) {
            true => 10,
            false => 1,
        };
        
        *self = match *self > n {
            true => *self - n,
            false => 0
        };
    }
}

impl Adjust for f32 {
    fn inc(&mut self) {
        *self += match (is_key_down(K::LeftShift), is_control_down()) {
            (true, false) => 10.0,
            (false, true) => 0.1,
            _ => 1.0,
        };
    }
    
    fn dec(&mut self) {
        let n = match (is_key_down(K::LeftShift), is_control_down()) {
            (true, false) => 10.0,
            (false, true) => 0.1,
            _ => 1.0,
        };
        *self = f32::max(*self - n, 0.0);
    }
}

// KeyCode::LeftControl on Windows is KeyCode::LeftSuper on Mac
fn is_control_down() -> bool {
    use macroquad::prelude::KeyCode::{ LeftControl, LeftSuper };
    is_key_down(LeftControl) || is_key_down(LeftSuper)
}