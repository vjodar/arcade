use crate::shmup_construction_kit::{
	emitter::{ EmitterData, Aim::*, BulletSplit::* },
	bullet_pattern::{ EmitterEntry, PatternData },
};

pub const EMITTERS: [EmitterData; 2] = [
    EmitterData {
        aim: Angle(
            1.5707964,
        ),
        shot_count: 3,
        shot_interval: 0.25,
        loop_interval: 1.0,
        sweep_angle: 0.0,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 60.0,
        bullet_split: None,
        is_enemy: false,
    },
    EmitterData {
        aim: Target,
        shot_count: 15,
        shot_interval: 0.0,
        loop_interval: 1.0,
        sweep_angle: 1.5707964,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 60.0,
        bullet_split: Some(
            Circle {
                count: 9,
                radius: 30.0,
            },
        ),
        is_enemy: true,
    },
];

pub const BULLET_PATTERNS: [PatternData; 1] = [
    PatternData {
        emitter_entries: [
            Some(
                EmitterEntry {
                    id: 0,
                    x: -2.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ),
            Some(
                EmitterEntry {
                    id: 0,
                    x: -98.0,
                    y: 95.0,
                    start_time: 1.0,
                },
            ),
            Some(
                EmitterEntry {
                    id: 0,
                    x: 102.0,
                    y: -66.0,
                    start_time: 2.0,
                },
            ),
            Some(
                EmitterEntry {
                    id: 0,
                    x: -57.0,
                    y: -75.0,
                    start_time: 2.2857144,
                },
            ),
            Some(
                EmitterEntry {
                    id: 0,
                    x: 45.0,
                    y: -111.0,
                    start_time: 1.2142857,
                },
            ),
        ],
    },
];