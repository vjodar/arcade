pub mod emitters;
pub mod editor;

use std::{
    cmp::PartialOrd,
    f32::consts::TAU,
    collections::HashMap,
};
use macroquad::prelude::{ 
    Vec2, 
    rand::{ RandomRange, gen_range },
};
use hecs::{ World, Bundle };
use crate::{FRAMERATE, draw::DrawOrder, particles::emitters::EmitterName};
use components::*;

const DAMPING_FACTOR: f32 = 0.005 * FRAMERATE; // 100% damping at 150.0

#[derive(Debug, Clone, PartialEq)]
pub struct Range<T>(T, T);

impl<T: Copy + RandomRange + PartialOrd> Range<T> {
    fn get(&self) -> T {
        let Self(min, max) = *self;
        match min >= max {
            true => min,
            false => gen_range(min, max),
        }
    }
}

#[derive(Debug, Clone)]
pub enum EmissionArea {
    Point,
    Circle(f32),
    Rect(f32, f32),
}

impl EmissionArea {    
    pub fn rnd(&self, center: Vec2) -> Vec2 {
        let offset = match *self {
            Self::Point => Vec2::ZERO,
            Self::Circle(r) => Vec2::from_angle(gen_range(0.0, TAU)) * gen_range(0.0, r),
            Self::Rect(w, h) => Vec2::new(gen_range(-w, w), gen_range(-h, h)) * 0.5,
        };
        
        center + offset
    }
}

#[derive(Debug, Clone)]
pub struct Vector {
    magnitude: Range<f32>,
    direction: Range<f32>,
}

impl Vector {
    pub const fn new() -> Self {
        Self {
            magnitude: Range(0.0, 0.0),
            direction: Range(0.0, 0.0),
        }
    }
    
    pub fn get(&self, direction_offset: f32) -> Vec2 {
        match self.magnitude.get() {
            0.0 => Vec2::ZERO,
            m => m * Vec2::from_angle(self.direction.get().to_radians() + direction_offset),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ParticleSize {    
    start: Range<f32>,
    end: Range<f32>,
}

#[derive(Debug, Clone)]
pub struct Emitter {
    pub emission_area: EmissionArea,
    pub emission_count: Range<u8>,
    pub particle_lifespan: Range<f32>,
    pub particle_drawtype: ParticleDrawtype,
    pub particle_size: ParticleSize,
    pub particle_velocity: Vector,
    pub particle_acceleration: Vector,
    pub particle_linear_damping: Range<f32>,
}

impl Emitter {
    pub const fn new() -> Self {
        Self {
            emission_area: EmissionArea::Point,
            emission_count: Range(1, 1),
            particle_lifespan: Range(1.0, 1.0),
            particle_drawtype: ParticleDrawtype::DrawRect,
            particle_size: ParticleSize { start: Range(1.0, 1.0), end: Range(1.0, 1.0) },
            particle_velocity: Vector::new(),
            particle_acceleration: Vector::new(),
            particle_linear_damping: Range(0.0, 0.0),
        }
    }

    pub fn emit(
        &self,
        pos: Vec2, 
        draw_order: Option<DrawOrder>,
    ) -> impl Iterator<Item = impl Bundle> + use<'_> {
        self.emit_ex(pos, draw_order, EmitParams::default())
    }

    pub fn emit_ex(
        &self,
        pos: Vec2, 
        draw_order: Option<DrawOrder>,
        params: EmitParams,
    ) -> impl Iterator<Item = impl Bundle> + use<'_> {
        (0..self.emission_count.get()).map(move |_| {
            let lifespan = self.particle_lifespan.get();                
            let (size, size_delta) = {
                let ParticleSize { start, end } = &self.particle_size;
                match start == end {
                    true => (start.get(), 0.0),
                    false => {
                        let (s0, s1) = (start.get(), end.get());
                        let size_delta = (s1 - s0) / lifespan;
                        (s0, size_delta)                            
                    }
                }
            };            
            
            (
                Particle,
                self.particle_drawtype,
                draw_order,
                Lifespan(lifespan),
                Position(self.emission_area.rnd(pos)),
                Size(size), 
                SizeDelta(size_delta),
                Velocity(self.particle_velocity.get(params.direction_offset)),
                Acceleration(self.particle_acceleration.get(0.0)),
                LinearDamping(self.particle_linear_damping.get() * DAMPING_FACTOR),                
            )
        }) 
    }
}

#[derive(Default, Debug)]
pub struct EmitParams {
    pub direction_offset: f32,
}

pub struct ParticleEmitter2 {
    definitions: Vec<(&'static str, Emitter)>,
    spawn_queue: Vec<(EmitterName, Vec2, Option<DrawOrder>, EmitParams)>,
}

impl ParticleEmitter2 {
    pub fn new() -> Self {
        Self {
            definitions: Vec::from(emitters::EMITTERS),
            spawn_queue: Vec::new(),
        }
    }

    pub fn emit_ex(
        &mut self, 
        emitter_name: EmitterName,
        pos: Vec2, 
        draw_order: Option<DrawOrder>,
        params: EmitParams,
    ) {
        self.spawn_queue.push((emitter_name, pos, draw_order, params));
    }

    pub fn run_on(&mut self, world: &mut World) {
        let spawn_iter = self.spawn_queue
            .drain(..)
            .flat_map(|(name, pos, draw_order, params)| {
                let (_, emitter) = &self.definitions[name as usize];
                emitter.emit_ex(pos, draw_order, params)
            });
            
        world.spawn_batch(spawn_iter);
    }
}

// Struct to manage particle emission for use in Context
pub struct ParticleEmitter {
    emitter_map: HashMap<&'static str, Emitter>,
    spawn_queue: Vec<(&'static str, Vec2, Option<DrawOrder>, EmitParams)>,
}

impl ParticleEmitter {
    pub fn new() -> Self {
        Self {
            emitter_map: HashMap::from(emitters::EMITTERS),
            spawn_queue: Vec::new(),            
        }
    }

    pub fn emit(
        &mut self, 
        emitter_name: &'static str,
        pos: Vec2, 
        draw_order: Option<DrawOrder>,
    ) {
        self.emit_ex(emitter_name, pos, draw_order, EmitParams::default());
    }

    pub fn emit_ex(
        &mut self, 
        emitter_name: &'static str,
        pos: Vec2, 
        draw_order: Option<DrawOrder>,
        params: EmitParams,
    ) {
        self.spawn_queue.push((emitter_name, pos, draw_order, params));
    }

    pub fn emit_batch_ex(
        &mut self,
        iter: impl Iterator<Item=(&'static str, Vec2, Option<DrawOrder>, EmitParams)>,
    ) {
        self.spawn_queue.extend(iter);
    }
    
    pub fn run_on(&mut self, world: &mut World) {
        let spawn_iter = self.spawn_queue
            .drain(..)
            .flat_map(|(name, pos, draw_order, params)| {
                self.emitter_map
                    .get(name)
                    .expect(&format!("Emitter not found: {name}"))
                    .emit_ex(pos, draw_order, params)
            });
            
        world.spawn_batch(spawn_iter);
    }
}

mod components {
    use macroquad::prelude::Vec2;
    
    pub struct Particle;
    pub struct Lifespan(pub f32);
    pub struct Position(pub Vec2);
    pub struct Size(pub f32);
    pub struct SizeDelta(pub f32);
    pub struct Velocity(pub Vec2);
    pub struct LinearDamping(pub f32);
    pub struct Acceleration(pub Vec2);
    
    #[derive(Copy, Clone, Debug)]
    pub enum ParticleDrawtype {
        DrawCircle,
        DrawCircleOutline,
        DrawCircleBordered,
        DrawRect,
        DrawRectBordered,
    }
}

pub mod systems {
    use macroquad::{
        math::{Rect, Vec2},
        color::{BLACK, WHITE}, 
        time::get_frame_time,
    };
    use crate::{Context, draw::DrawOrder};
    use super::components::*;
    
    pub fn update_particles(ctx: &mut Context) {
        let dt = get_frame_time();
        apply_velocity(ctx, dt);
        apply_size_delta(ctx, dt);
        apply_acceleration(ctx, dt);
        apply_linear_damping(ctx, dt);
        reduce_lifespan(ctx, dt);
        despawn_expired_particles(ctx);
    }
    
    pub fn draw_particles(ctx: &mut Context) {
        type Q<'a> = hecs::With<(&'a ParticleDrawtype, &'a Position, &'a Size, &'a Option<DrawOrder>), &'a Particle>;

        ctx.world 
            .query_mut::<Q>()
            .into_iter()
            .for_each(|(_, (draw_type, &Position(pos), &Size(r), &draw_order))| match draw_type {
                ParticleDrawtype::DrawCircleBordered => {
                    ctx.draw.circle(pos, r + 1.0, BLACK, draw_order);
                },
                ParticleDrawtype::DrawRectBordered => {
                    let border = 2.0;
                    let s = r * 2.0 + border;
                    let Vec2 { x, y } = pos + s * -0.5;
                    ctx.draw.rect(Rect::new(x, y, s, s), BLACK, draw_order);
                },
                ParticleDrawtype::DrawCircle
                | ParticleDrawtype::DrawCircleOutline
                | ParticleDrawtype::DrawRect => (),
            });

        ctx.world
            .query_mut::<Q>()
            .into_iter()
            .for_each(|(_, (draw_type, &Position(pos), &Size(r), &draw_order))| match draw_type {
                ParticleDrawtype::DrawRect | ParticleDrawtype::DrawRectBordered => {
                    let s = r * 2.0;
                    let Vec2 { x, y } = pos + s * -0.5;
                    ctx.draw.rect(Rect::new(x, y, s, s), WHITE, draw_order);
                },
                ParticleDrawtype::DrawCircle | ParticleDrawtype::DrawCircleBordered => {
                    ctx.draw.circle(pos, r, WHITE, draw_order);
                },
                ParticleDrawtype::DrawCircleOutline => {
                    ctx.draw.circle_lines(pos, r, 1.0, WHITE, draw_order);
                },
            });
    }
    
    pub fn clear_particles(ctx: &mut Context) {
        ctx.world
            .query_mut::<&Particle>()
            .into_iter()
            .for_each(|(id, _)| ctx.command_buffer.despawn(id));
        
        ctx.command_buffer.run_on(&mut ctx.world);
    }
    
    fn apply_velocity(ctx: &mut Context, dt: f32) {
        ctx.world 
            .query_mut::<(&mut Position, &Velocity)>()
            .into_iter()
            .for_each(|(_, (Position(pos), &Velocity(vel)))| *pos += vel * dt);
    }
    
    fn apply_acceleration(ctx: &mut Context, dt: f32) {
        ctx.world 
            .query_mut::<(&mut Velocity, &Acceleration)>()
            .into_iter()
            .for_each(|(_, (Velocity(vel), &Acceleration(acc)))| *vel += acc * dt);
    }
    
    fn apply_linear_damping(ctx: &mut Context, dt: f32) {
        ctx.world 
            .query_mut::<(&mut Velocity, &LinearDamping)>()
            .into_iter()
            .for_each(|(_, (Velocity(vel), &LinearDamping(ld)))| *vel -= *vel * ld * dt);
    }
    
    fn apply_size_delta(ctx: &mut Context, dt: f32) {
        ctx.world 
            .query_mut::<(&mut Size, &SizeDelta)>()
            .into_iter()
            .for_each(|(_, (Size(s), &SizeDelta(ds)))| *s += ds * dt);
    }
    
    fn reduce_lifespan(ctx: &mut Context, dt: f32) {
        ctx.world 
            .query_mut::<&mut Lifespan>()
            .into_iter()
            .for_each(|(_, Lifespan(duration))| *duration -= dt);
    }
    
    fn despawn_expired_particles(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&Lifespan>()
            .into_iter()
            .filter_map(|(id, &Lifespan(duration))| match duration <= 0.0 {
                true => Some(id),
                false => None,
            })
            .for_each(|id| ctx.command_buffer.despawn(id));
            
        ctx.command_buffer.run_on(&mut ctx.world);
    }
}