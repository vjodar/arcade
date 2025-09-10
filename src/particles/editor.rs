use macroquad::prelude::{ 
    request_new_screen_size,
    is_key_pressed, 
    is_key_down,
    vec2,
    KeyCode as K,
};
use crate::{ 
    ui::Ui,
    Context, 
};
use super::{
    Emitter,
    EmissionArea,
    Range,
    Vector,
    ParticleDrawtype,
    ParticleSize,
    // components::*,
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
}

pub struct ParticleEditor {
    state: State,
    ui: Ui,
    current_i: usize, // Index of currently selected editor
    emitters: Vec<(String, Emitter)>,
}

impl ParticleEditor {
    pub fn new(ctx: &mut Context) -> Self {
        request_new_screen_size(800.0, 800.0);
        
        let custom_font = (
            ctx.assets.get_font("small"),
            ctx.assets.get_font_base_size("small"),
        );        
        let emitters = match EMITTERS.len() {
            0 => Vec::from([new_emitter_entry(0)]),
            _ => Vec::from(EMITTERS).into_iter().map(|(n, e)| (n.into(), e)).collect(),
        };
        
        Self {
            state: State::SelectEmitter,
            ui: Ui::new(Some(custom_font)),
            current_i: 0,
            emitters,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let ui = &mut self.ui;
        let (emitter_name, emitter) = &mut self.emitters[self.current_i];

        if is_key_pressed(K::Space) {
            emitter.emit(vec2(100.0, 100.0), &mut ctx.command_buffer);
        }
        ctx.command_buffer.run_on(&mut ctx.world);        
        systems::update_particles(ctx);            
        systems::draw_particles(ctx);
        ui.reset();
        
        match &mut self.state {
            State::SelectEmitter => {
                ui.tree(&format!("{emitter_name}"), |ui| {
                    select_next_state(ui).map(|s| self.state = s);
                });
                if ui.btn_press(K::N, "Create New Emitter") {
                    self.emitters.insert(self.current_i, new_emitter_entry(self.current_i));
                }
                if is_key_pressed(K::Left) && self.current_i > 0 {
                    self.current_i -= 1;
                }
                if is_key_pressed(K::Right) && self.current_i < self.emitters.len() - 1 {
                    self.current_i += 1;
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
        }
        
        if is_key_pressed(K::S) && is_key_down(K::LeftControl) {
            save(&self.emitters);
        }
        
        match is_key_pressed(K::Backspace) {
            true => Some("MainMenu"),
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

fn adjust_range<T: Adjust>(ui: &mut Ui, range: &mut Range<T>) {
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
    if prev || next {
        *drawtype = match &drawtype {
            ParticleDrawtype::DrawRect => ParticleDrawtype::DrawCircle,
            ParticleDrawtype::DrawCircle => ParticleDrawtype::DrawRect,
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

fn select_next_state(ui: &mut Ui) -> Option<State> {
    if ui.btn_press(K::Q, "Edit emission_area") { 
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
    } else { 
        None
    }
}

fn back_btn(ui: &mut Ui) -> bool {
    ui.btn_press(K::LeftAlt, "Back")
}

fn save(emitters: &[(String, Emitter)]) {
    let len = emitters.len();
    let contents = format!(
"use super::{{ *, EmissionArea::*, ParticleDrawtype::*, }};
pub const EMITTERS: [(&'static str, Emitter); {len}] = {emitters:#?};"
    );
    let path = "src/particles/emitters.rs";
	std::fs::write(path, contents).unwrap();
	println!("{path} saved successfully!");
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
        }
    }
    
    fn dec(&mut self) {
        let n = match is_key_down(K::LeftShift) {
            true => 10,
            false => 1,
        };
        
        *self = match *self > n {
            true => *self - n,
            false => 0
        }
    }
}

impl Adjust for f32 {
    fn inc(&mut self) {
        let n = match is_key_down(K::LeftShift) {
            true => 10.0,
            false => 1.0,
        };
        
        *self = match *self < f32::MAX - n {
            true => *self + n,
            false => f32::MAX,
        }
    }
    
    fn dec(&mut self) {
        let n = match is_key_down(K::LeftShift) {
            true => 10.0,
            false => 1.0,
        };
        
        *self = match *self > n {
            true => *self - n,
            false => 0.0
        }
    }
}