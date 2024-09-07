use macroquad::prelude::*;
use hecs::{ World };
use crate::{
    utils::{ Timer },
    physics::{
        Position,
        Velocity,
    },
};

// Components
pub struct Lifespan(pub f32);

#[derive(Debug)]
pub enum EmissionArea {
    Point,
    Circle(f32),
    Rect(f32, f32),
}

#[derive(Debug)]
pub enum ParticleType {
    Rect,
    Cicle,
}

#[derive(Debug)]
pub struct EmitterConfig {
    emission_area: EmissionArea,
    particle_type: ParticleType,
    lifespan: f32,
    velocity: Option<(f32, f32)>,
    acceleration: Option<(f32, f32)>,
}

pub struct ParticleEditor {
    world: World,
}

impl ParticleEditor {
    pub fn new() -> Self {
        let mut world = World::new();
        
        let mut fire_emitter = FireEmitter;
        fire_emitter.emit(&mut world);
        
        Self {
            world,
        }
    }
    
    pub fn update(&mut self) -> Option<&'static str> {
        
        None
    }
}

pub trait Emitter {
    type Particle;
    
    fn emit(&mut self, world: &mut World);
}

pub struct FireEmitter;
impl Emitter for FireEmitter {
    type Particle = (
        String,
        usize,
        bool,
    );
    
    fn emit(&mut self, world: &mut World) {
        let batch_iter = (0..3).map(|i| (String::from("Hello"), i, true));
        world.spawn_batch(batch_iter);
    }
}