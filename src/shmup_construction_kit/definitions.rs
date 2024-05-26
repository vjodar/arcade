use macroquad::prelude::Rect;
use crate::shmup_construction_kit::{
	emitter::{ EmitterData, Aim::*, BulletSplit::* },
	bullet_pattern::{ EmitterEntry, PatternData },
    enemy::EnemyData,
    scheduler::ScheduleData,
};

pub const EMITTERS: [EmitterData; 2] = [
    EmitterData {
        aim: Angle(
            1.5707964,
        ),
        shot_count: 13,
        shot_interval: 0.050000004,
        loop_interval: 0.4999999,
        sweep_angle: 1.8000001,
        bullet_texture: "shmup_bullet_large",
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

pub const ENEMIES: [EnemyData; 4] = [
    EnemyData {
        texture_id: "shmup_enemy_04",
        bullet_pattern_id: 0,
        hitboxes: [
            Some(
                Rect {
                    x: 0.0,
                    y: 2.0,
                    w: 40.0,
                    h: 15.53,
                },
            ),
            Some(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 15.625,
                    h: 32.0,
                },
            ),
            None,
            None,
            None,
        ],
        health: 10,
    },
    EnemyData {
        texture_id: "shmup_enemy_01",
        bullet_pattern_id: 0,
        hitboxes: [
            Some(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 10.0,
                    h: 10.0,
                },
            ),
            None,
            None,
            None,
            None,
        ],
        health: 10,
    },
    EnemyData {
        texture_id: "shmup_enemy_00",
        bullet_pattern_id: 0,
        hitboxes: [
            Some(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 10.0,
                    h: 10.0,
                },
            ),
            None,
            None,
            None,
            None,
        ],
        health: 10,
    },
    EnemyData {
        texture_id: "shmup_enemy_00",
        bullet_pattern_id: 0,
        hitboxes: [
            Some(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 10.0,
                    h: 10.0,
                },
            ),
            None,
            None,
            None,
            None,
        ],
        health: 10,
    },
];

pub const SCHEDULE: [ScheduleData; 6] = [
    ScheduleData {
        enemy_id: 0,
        x: 200.0,
        y: 150.0,
    },
    ScheduleData {
        enemy_id: 1,
        x: 0.0,
        y: 0.0,
    },
    ScheduleData {
        enemy_id: 3,
        x: 400.0,
        y: 300.0,
    },
    ScheduleData {
        enemy_id: 3,
        x: 197.0,
        y: -86.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 199.0,
        y: 32.0,
    },
    ScheduleData {
        enemy_id: 3,
        x: 199.0,
        y: -996.0,
    },
];