use std::{
    cmp::PartialOrd,
    f32::consts::TAU,
};
use macroquad::prelude::{ 
    Vec2, 
    rand::{ RandomRange, gen_range },
};
use hecs::CommandBuffer;
use components::*;

pub enum Value<T> {
    Static(T),
    Range(T, T),
}

impl<T: Copy + RandomRange + PartialOrd> Value<T> {
    fn get(&self) -> T {
        match *self {
            Self::Static(n) => n,
            Self::Range(min, max) => match min >= max {
                true => min,
                false => gen_range(min, max),
            },
        }
    }
}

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
            Self::Rect(w, h) => Vec2::new(gen_range(-w, w), gen_range(-h, h))
        };
        
        center + offset
    }
}

pub struct Vector {
    pub magnitude: Value<f32>,
    pub direction: Value<f32>,
}

impl Vector {
    pub fn get(&self) -> Vec2 {
        self.magnitude.get() * Vec2::from_angle(self.direction.get())
    }
}

pub enum ParticleSize {    
    Fixed(Value<f32>),
    Delta {
        start: Value<f32>,
        end: Value<f32>,
    },
}

pub struct EmitterConfig {
    pub emission_area: EmissionArea,
    pub emission_count: Value<u8>,
    pub particle_lifespan: Value<f32>,
    pub particle_drawtype: ParticleDrawtype,
    pub particle_size: ParticleSize,
    pub particle_velocity: Option<Vector>,
    pub particle_linear_damping: Option<Value<f32>>,
    pub particle_acceleration: Option<Vector>,
}

impl Default for EmitterConfig {
    fn default() -> Self {
        Self {
            emission_area: EmissionArea::Point,
            emission_count: Value::Static(1),
            particle_lifespan: Value::Static(1.0),
            particle_drawtype: ParticleDrawtype::Rect,
            particle_size: ParticleSize::Fixed(Value::Static(1.0)),
            particle_velocity: None,
            particle_linear_damping: None,
            particle_acceleration: None,
        }        
    }
}

impl EmitterConfig {
    pub fn emit(&self, pos: Vec2, cmd: &mut CommandBuffer) {        
        (0..self.emission_count.get())
            .map(|_| {
                let lifespan = self.particle_lifespan.get();
                let (size, size_delta) = match &self.particle_size {
                    ParticleSize::Fixed(val) => (val.get(), 0.0),
                    ParticleSize::Delta { start, end } => {
                        let (s0, s1) = (start.get(), end.get());
                        let size_delta = (s1 - s0) / lifespan;
                        (s0, size_delta)
                    }
                };
                let vel = match &self.particle_velocity {
                    Some(val) => val.get(),
                    None => Vec2::ZERO,
                };
                let linear_damping = match &self.particle_linear_damping {
                    Some(val) => val.get() * crate::FRAMERATE,
                    None => 0.0,
                };
                let acceleration = match &self.particle_acceleration {
                    Some(val) => val.get(),
                    None => Vec2::ZERO,
                };
                
                (
                    self.particle_drawtype,
                    Lifespan(lifespan),
                    Position(self.emission_area.rnd(pos)),
                    Size(size), 
                    SizeDelta(size_delta),
                    Velocity(vel),
                    LinearDamping(linear_damping),
                    Acceleration(acceleration),
                )
            })
            .for_each(|p| cmd.spawn(p));
        
    }
}

mod components {
    use macroquad::prelude::Vec2;
    
    pub struct Lifespan(pub f32);
    pub struct Position(pub Vec2);
    pub struct Size(pub f32);
    pub struct SizeDelta(pub f32);
    pub struct Velocity(pub Vec2);
    pub struct LinearDamping(pub f32);
    pub struct Acceleration(pub Vec2);
    
    #[derive(Copy, Clone, Debug)]
    pub enum ParticleDrawtype {
        Circle,
        Rect,
    }
}

mod systems {
    use macroquad::prelude::{
        draw_rectangle,
        draw_poly,
        get_frame_time,
        WHITE,
        Vec2,
    };
    use crate::Context;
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
        ctx.world
            .query_mut::<(&ParticleDrawtype, &Position, &Size)>()
            .into_iter()
            .for_each(|(_, (draw_type, &Position(pos), &Size(r)))| match draw_type {
                ParticleDrawtype::Rect => {
                    let s = r * 2.0;
                    let Vec2 { x, y } = pos + s * -0.5;
                    draw_rectangle(x, y, s, s, WHITE, None);
                },
                ParticleDrawtype::Circle => draw_poly(pos.x, pos.y, 10, r, 0.0, WHITE, None),
            })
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

pub mod test {
    use macroquad::prelude::{ is_key_pressed, KeyCode };
    use crate::{ Context, get_virtual_mouse };
    use super::*;
    
    pub struct ParticleTest {
        emitters: Vec<EmitterConfig>,
    }

    impl ParticleTest {
        pub fn new() -> Self {
            Self {
                emitters: vec![
                    EmitterConfig {
                        emission_area: EmissionArea::Circle(1.0),
                        emission_count: Value::Static(u8::MAX),
                        particle_lifespan: Value::Static(3.0),
                        particle_drawtype: ParticleDrawtype::Circle,
                        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
                        particle_velocity: Some(
                            Vector {
                                magnitude: Value::Range(50.0, 60.0),
                                direction: Value::Range(0.0, TAU),
                            }
                        ),
                        ..Default::default()
                    },
                    EmitterConfig {
                        emission_area: EmissionArea::Rect(10.0, 8.0),
                        emission_count: Value::Static(u8::MAX),
                        particle_lifespan: Value::Static(3.0),
                        particle_size: ParticleSize::Fixed(Value::Static(0.5)),
                        ..Default::default()
                    },
                    EmitterConfig {
                        particle_lifespan: Value::Static(3.0),
                        particle_drawtype: ParticleDrawtype::Circle,
                        particle_size: ParticleSize::Delta {
                            start: Value::Range(5.0, 10.0),
                            end: Value::Range(0.0, 5.0),
                        },
                        ..Default::default()
                    },
                    EmitterConfig {
                        particle_lifespan: Value::Static(10.0),
                        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
                        particle_velocity: Some(
                            Vector {
                                magnitude: Value::Static(100.0),
                                direction: Value::Static(0.0),
                            }
                        ),
                        particle_linear_damping: Some(Value::Static(0.01)),
                        ..Default::default()
                    },
                    EmitterConfig {
                        particle_lifespan: Value::Static(10.0),
                        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
                        particle_velocity: Some(Vector {
                            magnitude: Value::Static(60.0),
                            direction: Value::Static(0.0),
                        }),
                        particle_acceleration: Some(Vector {
                            magnitude: Value::Static(60.0),
                            direction: Value::Static(TAU * 0.25),
                        }),
                        ..Default::default()
                    },
                ]
            }
        }
        
        pub fn update(&self, ctx: &mut Context) -> Option<&'static str> {
            let mouse = get_virtual_mouse();
            let mapping = [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
            ];
            
            self.emitters
                .iter()
                .zip(mapping.iter())
                .find(|(_, k)| is_key_pressed(**k))
                .map(|(e, _)| e.emit(mouse, &mut ctx.command_buffer));

            ctx.command_buffer.run_on(&mut ctx.world);
            
            systems::update_particles(ctx);            
            systems::draw_particles(ctx);
            
            match is_key_pressed(KeyCode::Backspace) {
                true => Some("MainMenu"),
                false => None,
            }
        }
    }    
}