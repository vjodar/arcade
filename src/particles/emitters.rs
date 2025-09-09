use super::{
    *,
    EmissionArea::*,
    Value::*,
    ParticleDrawtype::*,
    ParticleSize::*,
};

pub const EMITTERS: [(&'static str, Emitter); 5] = [
    (
        "test_emitter_0",
        Emitter {
            emission_area: Circle(
                1.0,
            ),
            emission_count: Single(
                255,
            ),
            particle_lifespan: Range(
                1.0,
                2.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: Fixed(
                Single(
                    5.0,
                ),
            ),
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    60.0,
                ),
                direction: Range(
                    0.0,
                    6.283,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Single(
                    0.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_linear_damping: Single(
                0.0,
            ),
        },
    ),
    (
        "test_emitter_1",
        Emitter {
            emission_area: Rect(
                10.0,
                8.0,
            ),
            emission_count: Single(
                255,
            ),
            particle_lifespan: Single(
                3.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: Fixed(
                Single(
                    0.5,
                ),
            ),
            particle_velocity: Vector {
                magnitude: Single(
                    0.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Single(
                    0.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_linear_damping: Single(
                0.0,
            ),
        },
    ),
    (
        "test_emitter_2",
        Emitter {
            emission_area: Point,
            emission_count: Single(
                1,
            ),
            particle_lifespan: Single(
                3.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: Delta {
                start: Range(
                    5.0,
                    10.0,
                ),
                end: Range(
                    0.0,
                    5.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Single(
                    0.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Single(
                    0.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_linear_damping: Single(
                0.0,
            ),
        },
    ),
    (
        "test_emitter_3",
        Emitter {
            emission_area: Point,
            emission_count: Single(
                1,
            ),
            particle_lifespan: Single(
                10.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: Fixed(
                Single(
                    5.0,
                ),
            ),
            particle_velocity: Vector {
                magnitude: Single(
                    100.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Single(
                    0.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_linear_damping: Single(
                3.0,
            ),
        },
    ),
    (
        "test_emitter_4",
        Emitter {
            emission_area: Point,
            emission_count: Single(
                1,
            ),
            particle_lifespan: Single(
                10.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: Fixed(
                Single(
                    5.0,
                ),
            ),
            particle_velocity: Vector {
                magnitude: Single(
                    60.0,
                ),
                direction: Single(
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Single(
                    60.0,
                ),
                direction: Single(
                    1.57075,
                ),
            },
            particle_linear_damping: Single(
                0.0,
            ),
        },
    ),
];