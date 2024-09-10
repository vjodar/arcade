use std::fmt::Debug;
use macroquad::prelude::*;
use hecs::{ World, EntityBuilder, CommandBuffer };
use crate::{
    SCREEN_RECT,
    physics::{
        Position,
        Velocity,
    },
};

// Components
pub struct Lifespan(pub f32);
pub struct Size(pub f32);
pub struct SizeDelta(pub f32);
pub struct LineThickness(pub f32);
pub struct DrawRect;
pub struct DrawCircle;

#[derive(Debug)]
pub enum EmissionArea {
    Point,
    Circle(f32),
    Rect(f32, f32),
}

#[derive(Debug)]
pub enum ParticleType {
    Rect,
    Circle,
}

/// Initial and Optional Final values.
/// If Final is specified, Entity will get a corresponding 'Delta' component.
#[derive(Debug)]
pub struct InitialFinal<T: Debug>(T, Option<T>);

/// (min, max) Range. Range::rnd() will return a random value with range.
/// If min >= max, just return min.
#[derive(Debug, Copy, Clone)]
pub struct Range<T: Debug>(T, T);
impl<T: Copy + Debug + rand::RandomRange + std::cmp::PartialOrd> Range<T> {
    fn rnd(&self) -> T {
        let Range(min, max) = *self;
        match min >= max {
            true => min,
            false => rand::gen_range(min, max),
        }
    }
}

#[derive(Debug)]
pub struct EmitterConfig {
    emission_area: EmissionArea,
    emission_count: Range<u32>,
    particle_type: ParticleType,
    lifespan: Range<f32>,                              
    size: InitialFinal<Range<f32>>,                
    // velocity: Option<InitialFinal<(f32, f32)>>, 
    // line_thickness: Option<InitialFinal<f32>>,    // Optionally draw as outlined circle/rect 
}

impl EmitterConfig {
    pub fn emit(
        &self, 
        position: Vec2, 
        builder: &mut EntityBuilder, 
        buffer: &mut CommandBuffer
    ) {
        for _ in 0..self.emission_count.rnd() {
            let position = match self.emission_area {
                EmissionArea::Point => position,
                EmissionArea::Circle(r) => {
                    let rand_normal = || rand::gen_range(-1.0, 1.0);
                    let angle = vec2(rand_normal(), rand_normal()).normalize();
                    let dist = rand::gen_range(0.0, r);
                    position + angle * dist
                },
                EmissionArea::Rect(w, h) => {
                    let x_variance = rand::gen_range(-w * 0.5, w * 0.5);
                    let y_variance = rand::gen_range(-h * 0.5, h * 0.5);
                    position + vec2(x_variance, y_variance)
                },
            };
            
            let lifespan = self.lifespan.rnd();
            
            builder.add(Position(position));
            builder.add(Lifespan(lifespan));
            
            // Draw Shape        
            match self.particle_type {
                ParticleType::Rect => builder.add(DrawRect),
                ParticleType::Circle => builder.add(DrawCircle),
            };
            
            // Size / SizeDelta
            let InitialFinal(size_initial_range, size_final_range) = self.size;
            let size_initial = size_initial_range.rnd();
            builder.add(Size(size_initial));
            
            if let Some(range) = size_final_range {
                let size_final = range.rnd();
                let total = size_final - size_initial;
                let delta = total / lifespan;
                builder.add(SizeDelta(delta));
            }
            
            buffer.spawn(builder.build());            
        }
    }
}

pub struct ParticleEditor {
    world: World,
    builder: EntityBuilder,
    buffer: CommandBuffer,
    emitter: EmitterConfig,
}

impl ParticleEditor {
    pub fn new() -> Self {
        let world = World::new();
        let builder = EntityBuilder::new();
        let buffer = CommandBuffer::new();
        
        let emitter = EmitterConfig {
            // emission_area: EmissionArea::Rect(40.0, 20.0),
            emission_area: EmissionArea::Circle(40.0),
            emission_count: Range(100, 100),
            particle_type: ParticleType::Circle,
            lifespan: Range(1.0, 3.0),
            size: InitialFinal(
                Range(10.0, 20.0),
                Some(Range(0.0, 0.0)),
            ),
        };
        
        Self {
            world,
            builder,
            buffer,
            emitter,
        }
    }
    
    pub fn update(&mut self) -> Option<&'static str> {
        let world = &mut self.world;
        let builder = &mut self.builder;
        let buffer = &mut self.buffer;
        
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = crate::get_virtual_mouse();
            self.emitter.emit(vec2(mx, my), builder, buffer);
            buffer.run_on(world);
        }
        
        run_lifespan(world);
        apply_size_delta(world);
        despawn_expired_lifespan(world, buffer);
        draw_circles(world);
        draw_rects(world);
        buffer.run_on(world);
        
        None
    }
}

pub fn draw_circles(world: &mut World) {
    let query = world.query_mut::<(&Position, &Size)>().with::<&DrawCircle>();
    for (_, (Position(ref pos), Size(ref s))) in query {
        draw_circle(pos.x, pos.y, *s * 0.5, WHITE);
    }
}

pub fn draw_rects(world: &mut World) {
    let query = world.query_mut::<(&Position, &Size)>().with::<&DrawRect>();
    for (_, (Position(ref pos), Size(ref s))) in query {
        let hs = *s * 0.5;
        draw_rectangle(pos.x - hs, pos.y - hs, *s, *s, WHITE);
    }
}

pub fn run_lifespan(world: &mut World) {
    let query = world.query_mut::<&mut Lifespan>();
    for (_, Lifespan(ref mut life)) in query {
        *life -= get_frame_time();
    }
}

pub fn despawn_expired_lifespan(world: &mut World, cmd: &mut CommandBuffer) {
    let query = world.query_mut::<&Lifespan>();
    for (id, Lifespan(ref life)) in query {
        if *life < 0.0 {
            cmd.despawn(id);
        }
    }
}

pub fn apply_size_delta(world: &mut World) {
    let query = world.query_mut::<(&mut Size, &SizeDelta)>();
    for (_, (Size(ref mut s), SizeDelta(ref delta))) in query {
        *s += *delta * get_frame_time();
    }
}