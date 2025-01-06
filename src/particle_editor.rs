use std::{
    fmt::Debug,
    cmp::PartialOrd,
};
use macroquad::prelude::*;
use crate::{
    context::Context,
    draw::{
        Shape,
        ShapeType,
        draw_shapes,
    },
    common::{
        Position,
        // Velocity,
    },
};

// Components
pub struct Lifespan(pub f32);
pub struct SizeDelta(pub f32);

#[derive(Debug)]
pub enum EmissionArea {
    Point,
    Circle(f32),
    Rect(f32, f32),
}

#[derive(Debug, Copy, Clone)]
enum ParticleType {
    Rectangle,
    RectangleBordered,
    Circle,
    CircleBordered,
}

/// Initial value and Optional Change amount (final value or delta).
#[derive(Debug)]
pub struct InitialFinal<T: Debug>(T, Option<Change<T>>);

#[derive(Debug)]
pub enum Change<T: Debug> {
    Final(T),
    Delta(T),
}

/// (min, max) Range. Range::rnd() will return a random value with range.
/// If min >= max, just return min.
#[derive(Debug, Copy, Clone)]
pub struct Range<T: Debug>(T, T);
impl<T: Copy + Debug + rand::RandomRange + PartialOrd> Range<T> {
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
}

impl EmitterConfig {
    pub fn emit(&self, ctx: &mut Context, position: Vec2, draw_layer: i32) {
        for _ in 0..self.emission_count.rnd() {
            let entity_builder = &mut ctx.entity_builder;
            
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
            
            entity_builder.add_bundle(
                (
                    Position(position),
                    Lifespan(lifespan),
                )
            );
            
            // Size / SizeDelta
            let InitialFinal(size_initial_range, size_final_range) = &self.size;
            let size = size_initial_range.rnd();
            
            if let Some(change) = size_final_range {
                let delta = match change {
                    Change::Delta(delta_range) => delta_range.rnd(),
                    Change::Final(final_range) => (final_range.rnd() - size) / lifespan,
                };
                entity_builder.add(SizeDelta(delta));
            }
            
            entity_builder.add(Shape {
                shape: match self.particle_type {
                    ParticleType::Rectangle => ShapeType::Rectangle(
                        Rect::new(size * -0.5, size * -0.5, size, size)
                    ),
                    ParticleType::RectangleBordered => ShapeType::RectangleBordered(
                        Rect::new(size * -0.5, size * -0.5, size, size)
                    ),
                    ParticleType::Circle => ShapeType::Circle(Circle::new(0.0, 0.0, size)),
                    ParticleType::CircleBordered => ShapeType::CircleBordered(Circle::new(0.0, 0.0, size)),
                },
                draw_order: Some(DrawOrder(draw_layer, ctx.counter.next())),
            });
            
            ctx.command_buffer.spawn(entity_builder.build()); 
        }
    }
}

pub struct ParticleEditor {
    emitter: EmitterConfig,
}

impl ParticleEditor {
    pub fn new() -> Self {        
        let emitter = EmitterConfig {
            // emission_area: EmissionArea::Rect(40.0, 20.0),
            emission_area: EmissionArea::Circle(40.0),
            // emission_area: EmissionArea::Point,
            emission_count: Range(5, 5),
            particle_type: ParticleType::CircleBordered,
            lifespan: Range(3.0, 3.0),
            size: InitialFinal(
                Range(20.0, 20.0),
                // Some(Change::Final(Range(0.0, 0.0))),
                Some(Change::Delta(Range(-5.0, -5.0))),
            ),
        };
        
        // Construct all variants to prevent compiler warnings
        let _compiler_warnings = [
            EmitterConfig {
                emission_area: EmissionArea::Rect(40.0, 20.0),
                emission_count: Range(5, 5),
                particle_type: ParticleType::Rectangle,
                lifespan: Range(3.0, 3.0),
                size: InitialFinal(
                    Range(20.0, 20.0),
                    Some(Change::Final(Range(0.0, 0.0))),
                ),
            },
            
            EmitterConfig {
                emission_area: EmissionArea::Point,
                emission_count: Range(5, 5),
                particle_type: ParticleType::RectangleBordered,
                lifespan: Range(3.0, 3.0),
                size: InitialFinal(
                    Range(20.0, 20.0),
                    Some(Change::Delta(Range(-5.0, -5.0))),
                ),
            },
            
            EmitterConfig {
                emission_area: EmissionArea::Point,
                emission_count: Range(5, 5),
                particle_type: ParticleType::Circle,
                lifespan: Range(3.0, 3.0),
                size: InitialFinal(
                    Range(20.0, 20.0),
                    Some(Change::Delta(Range(-5.0, -5.0))),
                ),
            },        
        ];
        
        Self {
            emitter,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = crate::get_virtual_mouse();
            self.emitter.emit(ctx, vec2(mx, my), 0);
            ctx.command_buffer.run_on(&mut ctx.world);
        }
        
        run_lifespan(ctx);
        apply_size_delta(ctx);
        despawn_expired_lifespan(ctx);
        draw_shapes(ctx);
        
        ctx.command_buffer.run_on(&mut ctx.world);
        
        None
    }
}

pub fn run_lifespan(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&mut Lifespan>();
    for (_, Lifespan(ref mut life)) in query {
        *life -= get_frame_time();
    }
}

pub fn despawn_expired_lifespan(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&Lifespan>();
    for (id, Lifespan(ref life)) in query {
        if *life < 0.0 {
            ctx.command_buffer.despawn(id);
        }
    }
}

pub fn apply_size_delta(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut Shape, &SizeDelta)>();
    for (_, (Shape { ref mut shape, .. }, SizeDelta(ref delta))) in query {
        let ds = *delta * get_frame_time();
        let hds = ds * 0.5;
        
        use ShapeType as S;
        match shape {
            S::Rectangle(ref mut rect) | S::RectangleBordered(ref mut rect) => {
                let Rect { x, y, w, h } = *rect;
                *rect = Rect::new(x - hds, y - hds, w + ds, h + ds);
            },
            S::Circle(ref mut circ) | S::CircleBordered(ref mut circ) => circ.r += ds,
        }
    }
}