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
    ParticleDrawtype,
    // components::*,
    systems,
    emitters::EMITTERS,
};

enum State {
    SelectEmitter,
    EditEmissionArea,
    EditParticleDrawType,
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
        
        match self.state {
            State::SelectEmitter => {
                ui.tree(&format!("{}", emitter_name), |ui| {
                    if ui.btn_press(K::Q, "Edit emission_area") {
                        self.state = State::EditEmissionArea;
                    }
                    if ui.btn_press(K::W, "Edit emission_count") {}
                    if ui.btn_press(K::E, "Edit particle_lifespan") {}                                
                    if ui.btn_press(K::R, "Edit particle_drawtype") {
                        self.state = State::EditParticleDrawType;
                    }                                
                    if ui.btn_press(K::A, "Edit particle_size") {}                                
                    if ui.btn_press(K::S, "Edit particle_velocity") {} 
                    if ui.btn_press(K::D, "Edit particle_linear_damping") {}
                    if ui.btn_press(K::F, "Edit particle_acceleration") {}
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
                
                if back_btn(ui) {
                    self.state = State::SelectEmitter;
                }
            },
            
            State::EditParticleDrawType => {
                let drawtype = &mut emitter.particle_drawtype;
                
                ui.tree(&format!("ParticleDrawtype::{drawtype:?}"), |ui| {
                    cycle_drawtype(ui, drawtype);
                });
                
                if back_btn(ui) {
                    self.state = State::SelectEmitter;
                }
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

fn adjust_emission_area(ui: &mut Ui, emission_area: &mut EmissionArea) {
    let inc = |ui: &mut Ui| ui.btn_press(K::Up, "Increase Area");
    let dec = |ui: &mut Ui| ui.btn_press(K::Down, "Decrease Area");
    let (only_w, only_h) = (is_key_down(K::Q), is_key_down(K::W));
    
    match emission_area {
        EmissionArea::Point => (),
        EmissionArea::Circle(r) => match (inc(ui), dec(ui)) {
            (true, false) => *r += 1.0,
            (false, true) => *r -= 1.0,
            _ => (),
        },
        EmissionArea::Rect(w, h) => {
            match (inc(ui), dec(ui)) {
                (true, false) => match (only_w, only_h) { 
                    (true, false) => *w += 1.0,
                    (false, true) => *w += 1.0,
                    _ => { *w += 1.0; *h += 1.0; },
                } 
                (false, true) => { *w -= 1.0; *h -= 1.0; },
                _ => (),
            }
        },
    }
}

fn cycle_drawtype(ui: &mut Ui, drawtype: &mut ParticleDrawtype) {
    if ui.btn_press(K::Left, "prev") || ui.btn_press(K::Right, "next") {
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

fn back_btn(ui: &mut Ui) -> bool {
    ui.btn_press(K::LeftAlt, "Back")
}

fn save(emitters: &[(String, Emitter)]) {
    let len = emitters.len();
    let contents = format!(
"use super::{{
    *,
    EmissionArea::*,
    Value::*,
    ParticleDrawtype::*,
    ParticleSize::*,
}};

pub const EMITTERS: [(&'static str, Emitter); {len}] = {emitters:#?};"
    );
    let path = "src/particles/emitters.rs";
	std::fs::write(path, contents).unwrap();
	println!("{path} saved successfully!");
}

fn new_emitter_entry(i: usize) -> (String, Emitter) {
    (format!("emitter_{i}"), Emitter::new())
}