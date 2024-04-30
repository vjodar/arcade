use macroquad::math::vec2;
use crate::bullet_pattern_editor::{
	EmitterData,
	Aim::*,
	BulletSplit::*,
};

pub const DATA: [EmitterData; 5] = [
    EmitterData {
        position: vec2(
            -75.0,
            -111.0,
        ),
        aim: Angle(
            1.2088376,
        ),
        shot_count: 3,
        shot_interval: 0.25,
        loop_interval: 1.0,
        sweep_angle: 0.0,
        bullet_speed: vec2(
            60.0,
            60.0,
        ),
        bullet_split: None,
    },
    EmitterData {
        position: vec2(
            0.0,
            0.0,
        ),
        aim: Target,
        shot_count: 15,
        shot_interval: 0.0,
        loop_interval: 1.0,
        sweep_angle: 6.2831855,
        bullet_speed: vec2(
            60.0,
            60.0,
        ),
        bullet_split: Circle {
            count: 9,
            radius: 30.0,
        },
    },
    EmitterData {
        position: vec2(
            0.0,
            0.0,
        ),
        aim: Target,
        shot_count: 3,
        shot_interval: 0.1,
        loop_interval: 1.0,
        sweep_angle: 3.1415927,
        bullet_speed: vec2(
            120.0,
            120.0,
        ),
        bullet_split: Burst {
            count: 20,
            radius: 30.0,
        },
    },
    EmitterData {
        position: vec2(
            0.0,
            0.0,
        ),
        aim: Target,
        shot_count: 10,
        shot_interval: 0.1,
        loop_interval: 0.5,
        sweep_angle: 0.0,
        bullet_speed: vec2(
            120.0,
            120.0,
        ),
        bullet_split: Spread {
            count: 6,
            angle: 3.1415927,
        },
    },
    EmitterData {
        position: vec2(
            0.0,
            0.0,
        ),
        aim: Target,
        shot_count: 10,
        shot_interval: 0.0,
        loop_interval: 0.5,
        sweep_angle: 3.1415927,
        bullet_speed: vec2(
            120.0,
            120.0,
        ),
        bullet_split: None,
    },
];