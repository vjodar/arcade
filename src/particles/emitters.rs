use super::*;

pub const EMITTERS: [Emitter; 5] = [
    Emitter {
        emission_area: EmissionArea::Circle(1.0),
        emission_count: Value::Static(u8::MAX),
        particle_lifespan: Value::Static(3.0),
        particle_drawtype: ParticleDrawtype::Circle,
        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
        particle_velocity: Some(
            Vector {
                magnitude: Value::Range(50.0, 60.0),
                direction: Value::Range(0.0, 3.1415 * 2.0),
            }
        ),
        ..Emitter::DEFAULT
    },
    Emitter {
        emission_area: EmissionArea::Rect(10.0, 8.0),
        emission_count: Value::Static(u8::MAX),
        particle_lifespan: Value::Static(3.0),
        particle_size: ParticleSize::Fixed(Value::Static(0.5)),
        ..Emitter::DEFAULT
    },
    Emitter {
        particle_lifespan: Value::Static(3.0),
        particle_drawtype: ParticleDrawtype::Circle,
        particle_size: ParticleSize::Delta {
            start: Value::Range(5.0, 10.0),
            end: Value::Range(0.0, 5.0),
        },
        ..Emitter::DEFAULT
    },
    Emitter {
        particle_lifespan: Value::Static(10.0),
        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
        particle_velocity: Some(
            Vector {
                magnitude: Value::Static(100.0),
                direction: Value::Static(0.0),
            }
        ),
        particle_linear_damping: Some(Value::Static(0.01)),
        ..Emitter::DEFAULT
    },
    Emitter {
        particle_lifespan: Value::Static(10.0),
        particle_size: ParticleSize::Fixed(Value::Static(5.0)),
        particle_velocity: Some(Vector {
            magnitude: Value::Static(60.0),
            direction: Value::Static(0.0),
        }),
        particle_acceleration: Some(Vector {
            magnitude: Value::Static(60.0),
            direction: Value::Static(3.1415 * 0.5),
        }),
        ..Emitter::DEFAULT
    },
];