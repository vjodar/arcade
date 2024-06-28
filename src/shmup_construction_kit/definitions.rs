use macroquad::prelude::Rect;
use crate::shmup_construction_kit::{
	emitter::{ EmitterData, Aim::*, BulletSplit::* },
	bullet_pattern::{ EmitterEntry, PatternData },
    ai::{ AiData, AiAction::* },
    enemy::{ EnemyData },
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

pub const AI: [AiData; 1] = [
    AiData {
        sequence: [
            Some(
                FireBulletPattern(0),
            ),
            Some(
                MoveToDestination {
                    destination: (100.0, 300.0), 
                    curve_handle: Some((-200., 150.)),
                    movespeed: 120.0,
                },
            ),
            Some(
                FireBulletPattern(0),
            ),
            Some(
                MoveToDestination {
                    destination: (-100.0, 100.0), 
                    curve_handle: Some((200., 200.)),
                    movespeed: 120.0,
                },
            ),
            Some(
                PauseMovement(1.0), 
            ),
            Some(
                StopFiring,
            ),
            Some(
                MoveToDestination {
                    destination: (-200.0, 0.0), 
                    curve_handle: None,
                    movespeed: 60.0,
                },
            ),
            Some(
                MoveToDestination {
                    destination: (200.0, 300.0), 
                    curve_handle: Some((200., 50.)),
                    movespeed: 60.0,
                },
            ),
            None,
            None,
        ],
    },
];

pub const ENEMIES: [EnemyData; 1] = [
    EnemyData {
        texture_id: "shmup_enemy_00",
        hitboxes: [
            Some(
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 20.0,
                    h: 20.0,
                },
            ),
            None,
            None,
            None,
            None,
        ],
        ai_id: 0,
        health: 10,
    },
];

pub const SCHEDULE: [ScheduleData; 13] = [
    ScheduleData {
        enemy_id: 0,
        x: 193.0,
        y: 15.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 308.0,
        y: -233.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 209.0,
        y: -230.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 87.0,
        y: -229.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 123.0,
        y: 15.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 270.0,
        y: 12.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 156.0,
        y: -56.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 232.0,
        y: -57.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 156.0,
        y: -12.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 232.0,
        y: -13.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 196.0,
        y: -30.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 51.0,
        y: -13.0,
    },
    ScheduleData {
        enemy_id: 0,
        x: 335.0,
        y: -20.0,
    },
];