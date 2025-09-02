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

pub struct ParticleMovement {
    pub speed: Value<f32>,
    pub angle: Value<f32>,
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
    pub particle_movement: Option<ParticleMovement>,
}

impl EmitterConfig {
    pub fn emit(&self, pos: Vec2, cmd: &mut CommandBuffer) {
        (0..self.emission_count.get())
            .map(|_| {
                let lifespan = self.particle_lifespan.get();
                let (size, size_delta) = match &self.particle_size {
                    ParticleSize::Fixed(val) => (Size(val.get()), None),
                    ParticleSize::Delta { start, end } => {
                        let (s0, s1) = (start.get(), end.get());
                        let size_delta = match (s1 - s0) / lifespan {
                            0.0 => None,
                            d => Some(SizeDelta(d)),
                        };
                        (Size(s0), size_delta)
                    }
                };
                
                (
                    self.particle_drawtype,
                    Lifespan(lifespan),
                    Position(self.emission_area.rnd(pos)),
                    size, 
                    size_delta,
                    self.particle_movement.as_ref().map(|m| {
                        Movement(m.speed.get(), Vec2::from_angle(m.angle.get()))
                    }),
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
    pub struct Movement(pub f32, pub Vec2);
    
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
        reduce_lifespan(ctx);
        move_particles(ctx);
        apply_size_delta(ctx);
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
    
    fn reduce_lifespan(ctx: &mut Context) {
        let dt = get_frame_time();
        
        ctx.world 
            .query_mut::<&mut Lifespan>()
            .into_iter()
            .for_each(|(_, Lifespan(duration))| *duration -= dt);
    }
    
    fn move_particles(ctx: &mut Context) {
        let dt = get_frame_time();
        
        ctx.world 
            .query_mut::<(&mut Position, &Option<Movement>)>()
            .into_iter()
            .filter_map(|(_, (Position(pos), o))| o.as_ref().map(|mov| (pos, mov)))
            .for_each(|(pos, &Movement(spd, dir))| *pos += spd * dir * dt);
    }
    
    fn apply_size_delta(ctx: &mut Context) {
        let dt = get_frame_time();
        
        ctx.world 
            .query_mut::<(&mut Size, &Option<SizeDelta>)>()
            .into_iter()
            .filter_map(|(_, (Size(s), o))| o.as_ref().map(|&SizeDelta(ds)| (s, ds)))
            .for_each(|(s, ds)| *s += ds * dt);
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
        emitters: &'static [EmitterConfig],
    }

    impl ParticleTest {
        pub fn new() -> Self {
            Self {
                emitters: &[
                    EmitterConfig {
                        emission_area: EmissionArea::Point,
                        emission_count: Value::Static(u8::MAX),
                        particle_lifespan: Value::Static(3.0),
                        particle_drawtype: ParticleDrawtype::Circle,
                        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
                        particle_movement: Some(
                            ParticleMovement {
                                speed: Value::Range(50.0, 60.0),
                                angle: Value::Range(0.0, TAU),
                            }
                        ),
                    },
                    EmitterConfig {
                        emission_area: EmissionArea::Rect(10.0, 8.0),
                        emission_count: Value::Static(u8::MAX),
                        particle_lifespan: Value::Static(3.0),
                        particle_drawtype: ParticleDrawtype::Rect,
                        particle_size: ParticleSize::Fixed(Value::Static(0.5)),
                        particle_movement: None,
                    },
                    EmitterConfig {
                        emission_area: EmissionArea::Point,
                        emission_count: Value::Static(1),
                        particle_lifespan: Value::Static(3.0),
                        particle_drawtype: ParticleDrawtype::Circle,
                        particle_size: ParticleSize::Delta {
                            start: Value::Range(5.0, 10.0),
                            end: Value::Range(0.0, 5.0),
                        },
                        particle_movement: None,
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