use super::{ *, EmissionArea::*, ParticleDrawtype::*, };
pub const EMITTERS: &[(&'static str, Emitter)] = &[
    (
        "MyTestEmitter",
        Emitter {
            emission_area: Circle(
                1.0,
            ),
            emission_count: Range(
                255,
                255,
            ),
            particle_lifespan: Range(
                1.0,
                2.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    5.0,
                ),
                end: Range(
                    5.0,
                    5.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    20.0,
                    60.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "TestEmitter1",
        Emitter {
            emission_area: Rect(
                20.0,
                12.0,
            ),
            emission_count: Range(
                255,
                255,
            ),
            particle_lifespan: Range(
                3.0,
                3.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    5.0,
                ),
                end: Range(
                    1.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "TestEmitter2",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                3.0,
                3.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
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
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "TestEmitter3",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                10.0,
                10.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    5.0,
                ),
                end: Range(
                    5.0,
                    5.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    100.0,
                    100.0,
                ),
                direction: Range(
                    45.0,
                    45.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                3.0,
                30.0,
            ),
        },
    ),
    (
        "TestEmitter4",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                10.0,
                10.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    5.0,
                ),
                end: Range(
                    5.0,
                    5.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    90.0,
                    90.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    60.0,
                    60.0,
                ),
                direction: Range(
                    90.0,
                    90.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BreakoutBombBig",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                15,
                30,
            ),
            particle_lifespan: Range(
                0.2,
                1.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    4.0,
                    12.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    100.0,
                    200.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    60.0,
                    180.0,
                ),
                direction: Range(
                    240.0,
                    300.0,
                ),
            },
            particle_linear_damping: Range(
                15.0,
                40.0,
            ),
        },
    ),
    (
        "BreakoutBombSmall",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                8,
                13,
            ),
            particle_lifespan: Range(
                0.39999992,
                1.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    7.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    150.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    100.0,
                    140.0,
                ),
                direction: Range(
                    270.0,
                    270.0,
                ),
            },
            particle_linear_damping: Range(
                20.0,
                40.0,
            ),
        },
    ),
    (
        "BreakoutDeathPaddle",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                30,
                30,
            ),
            particle_lifespan: Range(
                0.3,
                0.79999995,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    1.0,
                    3.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    200.0,
                ),
                direction: Range(
                    160.0,
                    400.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    90.0,
                    90.0,
                ),
            },
            particle_linear_damping: Range(
                5.0,
                15.0,
            ),
        },
    ),
    (
        "BreakoutDeathMain",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                10,
                10,
            ),
            particle_lifespan: Range(
                2.0,
                4.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    1.0,
                    2.0,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    200.0,
                ),
                direction: Range(
                    220.0,
                    320.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    400.0,
                    600.0,
                ),
                direction: Range(
                    90.0,
                    90.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BreakoutDeathMini",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                6,
                6,
            ),
            particle_lifespan: Range(
                2.0,
                4.0,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    1.0,
                    1.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    150.0,
                ),
                direction: Range(
                    230.0,
                    310.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    400.0,
                    600.0,
                ),
                direction: Range(
                    90.0,
                    90.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BreakoutDeathBalloon",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                10,
                10,
            ),
            particle_lifespan: Range(
                0.29999992,
                0.4999999,
            ),
            particle_drawtype: DrawCircleOutline,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    7.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    150.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                20.0,
                40.0,
            ),
        },
    ),
    (
        "BreakoutBallMain",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.5,
                0.5,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    2.8,
                    2.8,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BreakoutBallMini",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.1,
                0.1,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    1.0,
                    1.0,
                ),
                end: Range(
                    1.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BreakoutBallBalloon",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.4,
                0.4,
            ),
            particle_drawtype: DrawCircleOutline,
            particle_size: ParticleSize {
                start: Range(
                    2.0,
                    2.0,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BejeweledEffectBomb",
        Emitter {
            emission_area: Circle(
                3.0,
            ),
            emission_count: Range(
                3,
                11,
            ),
            particle_lifespan: Range(
                0.19999993,
                0.79999995,
            ),
            particle_drawtype: DrawCircle,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    7.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    10.0,
                    80.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    200.0,
                    300.0,
                ),
                direction: Range(
                    270.0,
                    270.0,
                ),
            },
            particle_linear_damping: Range(
                15.0,
                40.0,
            ),
        },
    ),
    (
        "BejeweledEffectStar",
        Emitter {
            emission_area: Rect(
                7.0,
                9.0,
            ),
            emission_count: Range(
                4,
                10,
            ),
            particle_lifespan: Range(
                0.5,
                1.0,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    1.0,
                    2.0,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    120.0,
                    170.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                22.0,
                40.0,
            ),
        },
    ),
    (
        "BejeweledEffectAdapt",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.39999992,
                0.39999992,
            ),
            particle_drawtype: DrawRect,
            particle_size: ParticleSize {
                start: Range(
                    2.0,
                    2.0,
                ),
                end: Range(
                    0.3,
                    0.3,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    140.0,
                    140.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                30.0,
                30.0,
            ),
        },
    ),
    (
        "BejeweledAdaptMissile",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.3,
                0.3,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    6.5,
                    6.5,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "BejeweledBombExplosion",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                30,
                30,
            ),
            particle_lifespan: Range(
                0.2,
                0.5999999,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    4.0,
                    12.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    170.0,
                    270.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    100.0,
                    200.0,
                ),
                direction: Range(
                    240.0,
                    300.0,
                ),
            },
            particle_linear_damping: Range(
                15.0,
                30.0,
            ),
        },
    ),
    (
        "ShmupBulletClear",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.4,
                0.4,
            ),
            particle_drawtype: DrawCircleOutline,
            particle_size: ParticleSize {
                start: Range(
                    0.0,
                    0.0,
                ),
                end: Range(
                    7.0,
                    7.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "ShmupBeam",
        Emitter {
            emission_area: Rect(
                12.0,
                5.0,
            ),
            emission_count: Range(
                3,
                6,
            ),
            particle_lifespan: Range(
                0.4,
                0.8,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    8.0,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "ShmupBullet",
        Emitter {
            emission_area: Rect(
                2.0,
                2.0,
            ),
            emission_count: Range(
                1,
                1,
            ),
            particle_lifespan: Range(
                0.4,
                0.8,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    8.0,
                ),
                end: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                0.0,
                0.0,
            ),
        },
    ),
    (
        "ShmupExplosionBig",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                15,
                30,
            ),
            particle_lifespan: Range(
                0.2,
                1.0,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    4.0,
                    12.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    100.0,
                    200.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    60.0,
                    180.0,
                ),
                direction: Range(
                    240.0,
                    300.0,
                ),
            },
            particle_linear_damping: Range(
                15.0,
                40.0,
            ),
        },
    ),
    (
        "ShmupExplosionBoss",
        Emitter {
            emission_area: Circle(
                1.0,
            ),
            emission_count: Range(
                255,
                255,
            ),
            particle_lifespan: Range(
                0.6,
                2.0,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    12.0,
                    17.0,
                ),
                end: Range(
                    2.0,
                    5.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    230.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    0.0,
                    0.0,
                ),
                direction: Range(
                    0.0,
                    0.0,
                ),
            },
            particle_linear_damping: Range(
                3.0,
                14.0,
            ),
        },
    ),
    (
        "ShmupExplosionSmall",
        Emitter {
            emission_area: Point,
            emission_count: Range(
                8,
                13,
            ),
            particle_lifespan: Range(
                0.39999992,
                1.0,
            ),
            particle_drawtype: DrawCircleBordered,
            particle_size: ParticleSize {
                start: Range(
                    5.0,
                    7.0,
                ),
                end: Range(
                    0.0,
                    1.0,
                ),
            },
            particle_velocity: Vector {
                magnitude: Range(
                    50.0,
                    150.0,
                ),
                direction: Range(
                    0.0,
                    360.0,
                ),
            },
            particle_acceleration: Vector {
                magnitude: Range(
                    100.0,
                    140.0,
                ),
                direction: Range(
                    270.0,
                    270.0,
                ),
            },
            particle_linear_damping: Range(
                20.0,
                40.0,
            ),
        },
    ),
];

#[derive(Copy, Clone, Debug)]
#[allow(unused)]
pub enum EmitterName {
    MyTestEmitter,
    TestEmitter1,
    TestEmitter2,
    TestEmitter3,
    TestEmitter4,
    BreakoutBombBig,
    BreakoutBombSmall,
    BreakoutDeathPaddle,
    BreakoutDeathMain,
    BreakoutDeathMini,
    BreakoutDeathBalloon,
    BreakoutBallMain,
    BreakoutBallMini,
    BreakoutBallBalloon,
    BejeweledEffectBomb,
    BejeweledEffectStar,
    BejeweledEffectAdapt,
    BejeweledAdaptMissile,
    BejeweledBombExplosion,
    ShmupBulletClear,
    ShmupBeam,
    ShmupBullet,
    ShmupExplosionBig,
    ShmupExplosionBoss,
    ShmupExplosionSmall,
}