use std::fmt::Debug;
use macroquad::prelude::*;
use crate::{
    context::Context,
    draw::{ Drawable, DrawType, DrawOrder },
    common::{
        Position,
        Velocity,
    },
};

const PARTICLE_LAYER: u32 = 0;

// Components
pub struct Lifespan(pub f32);
pub struct Size(pub f32);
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
}

impl EmitterConfig {
    pub fn emit(&self, ctx: &mut Context, position: Vec2) {        
        for _ in 0..self.emission_count.rnd() {
            let draw_order = ctx.unique_draw_order(PARTICLE_LAYER);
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
            let InitialFinal(size_initial_range, size_final_range) = self.size;
            let size = size_initial_range.rnd();
            entity_builder.add(Size(size));
            
            if let Some(range) = size_final_range {
                let size_final = range.rnd();
                let total = size_final - size;
                let delta = total / lifespan;
                entity_builder.add(SizeDelta(delta));
            }
            
            entity_builder.add(Drawable {
                draw_type: match self.particle_type {
                    ParticleType::Rectangle => DrawType::Rectangle(size, size),
                    ParticleType::RectangleBordered => DrawType::RectangleBordered(size, size),
                    ParticleType::Circle => DrawType::Circle(size * 0.5),
                },
                position_offset: Vec2::ZERO,
                draw_order,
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
            emission_count: Range(10, 10),
            particle_type: ParticleType::RectangleBordered,
            lifespan: Range(3.0, 3.0),
            size: InitialFinal(
                Range(20.0, 20.0),
                Some(Range(0.0, 0.0)),
            ),
        };
        
        Self {
            emitter,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = crate::get_virtual_mouse();
            self.emitter.emit(ctx, vec2(mx, my));
            ctx.command_buffer.run_on(&mut ctx.world);
        }
        
        run_lifespan(ctx);
        apply_size_delta(ctx);
        despawn_expired_lifespan(ctx);
        
        ctx.command_buffer.run_on(&mut ctx.world);
        
        None
    }
}

// pub fn draw_particles(ctx: &mut Context) {
    // let draw_buffer = &mut ctx.draw_buffer;
    
    // let query = ctx.world.query_mut::<(&ParticleType, &DrawOrder, &Position, &Size)>();
    // for (_, (particle_type, draw_order, Position(ref pos), Size(ref s))) in query {
        // let Vec2 { x, y } = *pos;
        // let ord = *draw_order;
        
        // match particle_type {
            // ParticleType::Rect => draw_buffer.rectangle(ord, x, y, *s, *s, WHITE),
            // ParticleType::RectBordered => {
                // let bs = *s + 2.0;
                // draw_buffer.rectangle(ord, x, y, bs, bs, WHITE);
                // draw_buffer.rectangle_lines(ord, x, y, bs, bs, 2.0, BLACK);
            // },
            // ParticleType::Circle => draw_buffer.circle(ord, x, y, *s * 0.5, WHITE),
            // ParticleType::CircleBordered => {
                // let r = (*s * 0.5) + 1.0;
                // draw_buffer.circle(ord, x, y, r, WHITE);
                // draw_buffer.circle_lines(ord, x, y, r, 1.0, BLACK);
            // },
        // }
    // }
// }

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
    let query = ctx.world.query_mut::<(&mut Size, &SizeDelta)>();
    for (_, (Size(ref mut s), SizeDelta(ref delta))) in query {
        *s += *delta * get_frame_time();
    }
}