use macroquad::prelude::Rect;
use crate::shmup_construction_kit::{
    ShmupDefinitions,
    emitter::{ EmitterData, Aim::*, BulletSplit::* },
    bullet_pattern::{ EmitterEntry, PatternData },
    ai::{ AiData, AiAction::* },
    enemy::{ EnemyData },
    scheduler::ScheduleData,
};

pub fn get_definitions() -> ShmupDefinitions { ShmupDefinitions {
    emitter_data: vec![
        EmitterData {
            aim: Angle(
                1.5707964,
            ),
            shot_count: 13,
            shot_interval: 0.050000004,
            loop_interval: 0.4999999,
            sweep_angle: 1.5707961,
            bullet_texture: "shmup_bullet_large",
            bullet_speed: 60.0,
            bullet_split: None,
            is_enemy: false,
        },
        EmitterData {
            aim: Target,
            shot_count: 5,
            shot_interval: 0.1,
            loop_interval: 1.5000001,
            sweep_angle: 0.0,
            bullet_texture: "shmup_bullet_medium",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                -1.5707964,
            ),
            shot_count: 8,
            shot_interval: 1.5000001,
            loop_interval: 0.0,
            sweep_angle: 6.2831845,
            bullet_texture: "shmup_bullet_small",
            bullet_speed: 25.0,
            bullet_split: Some(
                Spread {
                    count: 12,
                    angle: 6.283184,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                0.0,
            ),
            shot_count: 29,
            shot_interval: 0.6,
            loop_interval: 0.6,
            sweep_angle: 6.1086516,
            bullet_texture: "shmup_bullet_medium",
            bullet_speed: 100.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                0.0,
            ),
            shot_count: 29,
            shot_interval: 0.6,
            loop_interval: 0.6,
            sweep_angle: -6.1086516,
            bullet_texture: "shmup_bullet_medium",
            bullet_speed: 100.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                1.5707964,
            ),
            shot_count: 5,
            shot_interval: 0.1,
            loop_interval: 0.5,
            sweep_angle: 0.0,
            bullet_texture: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Target,
            shot_count: 6,
            shot_interval: 0.09999997,
            loop_interval: 2.0000002,
            sweep_angle: 1.2217304,
            bullet_texture: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Target,
            shot_count: 6,
            shot_interval: 0.09999997,
            loop_interval: 2.0000002,
            sweep_angle: -1.2217304,
            bullet_texture: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Target,
            shot_count: 4,
            shot_interval: 0.2,
            loop_interval: 2.4999998,
            sweep_angle: 0.5235988,
            bullet_texture: "shmup_bullet_medium",
            bullet_speed: 150.0,
            bullet_split: Some(
                Circle {
                    count: 5,
                    radius: 10.0,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                0.0,
            ),
            shot_count: 21,
            shot_interval: 0.1,
            loop_interval: 100.0,
            sweep_angle: 3.1415923,
            bullet_texture: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                3.1415927,
            ),
            shot_count: 21,
            shot_interval: 0.1,
            loop_interval: 100.0,
            sweep_angle: -3.1415923,
            bullet_texture: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
    ],
    pattern_data: vec![
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 0,
                    x: -2.0,
                    y: 0.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 0,
                    x: -36.0,
                    y: 0.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 0,
                    x: 31.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 2,
                    x: 80.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 2,
                    x: -80.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 1,
                    x: 60.0,
                    y: 20.0,
                    start_time: 5.0,
                },
                EmitterEntry {
                    id: 1,
                    x: -60.0,
                    y: 20.0,
                    start_time: 5.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 3,
                    x: 80.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 4,
                    x: -80.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 5,
                    x: 32.0,
                    y: 20.0,
                    start_time: 26.1,
                },
                EmitterEntry {
                    id: 5,
                    x: -32.0,
                    y: 20.0,
                    start_time: 26.1,
                },
                EmitterEntry {
                    id: 5,
                    x: 80.0,
                    y: 10.0,
                    start_time: 2.1,
                },
                EmitterEntry {
                    id: 5,
                    x: -80.0,
                    y: 10.0,
                    start_time: 2.1,
                },
                EmitterEntry {
                    id: 9,
                    x: 80.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 10,
                    x: -80.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 9,
                    x: 32.0,
                    y: 20.0,
                    start_time: 23.0,
                },
                EmitterEntry {
                    id: 10,
                    x: -32.0,
                    y: 20.0,
                    start_time: 23.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 7,
                    x: 60.0,
                    y: 20.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 6,
                    x: -60.0,
                    y: 20.0,
                    start_time: 1.2000002,
                },
                EmitterEntry {
                    id: 8,
                    x: 0.0,
                    y: 0.0,
                    start_time: 4.0,
                },
            ],
        },
    ],
    ai_data: vec![
        AiData {
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                MoveToDestination {
                    destination: (
                        -100.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                MoveToDestination {
                    destination: (
                        100.0,
                        100.0,
                    ),
                    curve_handle: Some(
                        (
                            0.0,
                            50.0,
                        ),
                    ),
                    movespeed: 120.0,
                },
                MoveToDestination {
                    destination: (
                        -100.0,
                        100.0,
                    ),
                    curve_handle: Some(
                        (
                            0.0,
                            150.0,
                        ),
                    ),
                    movespeed: 120.0,
                },
                PauseMovement(
                    0.5,
                ),
                Loop {
                    jump_i: 2,
                    count: Some(
                        1,
                    ),
                },
                FireBulletPattern(
                    0,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                StopFiring,
                Loop {
                    jump_i: 1,
                    count: Some(
                        1,
                    ),
                },
            ],
        },
        AiData {
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    2,
                ),
                PauseMovement(
                    1.9999999,
                ),
                MoveToDestination {
                    destination: (
                        100.0,
                        125.0,
                    ),
                    curve_handle: Some(
                        (
                            80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        -100.0,
                        125.0,
                    ),
                    curve_handle: Some(
                        (
                            -80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            -80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        100.0,
                        125.0,
                    ),
                    curve_handle: Some(
                        (
                            80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        200.0,
                    ),
                    curve_handle: Some(
                        (
                            80.0,
                            180.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        -100.0,
                        125.0,
                    ),
                    curve_handle: Some(
                        (
                            -80.0,
                            180.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            -80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                Loop {
                    jump_i: 2,
                    count: Some(
                        1,
                    ),
                },
            ],
        },
        AiData {
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                FireBulletPattern(
                    3,
                ),
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        -150.0,
                        100.0,
                    ),
                    curve_handle: Some(
                        (
                            -100.0,
                            160.0,
                        ),
                    ),
                    movespeed: 180.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: Some(
                        (
                            -100.0,
                            40.0,
                        ),
                    ),
                    movespeed: 180.0,
                },
                MoveToDestination {
                    destination: (
                        150.0,
                        100.0,
                    ),
                    curve_handle: Some(
                        (
                            100.0,
                            160.0,
                        ),
                    ),
                    movespeed: 180.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: Some(
                        (
                            100.0,
                            50.0,
                        ),
                    ),
                    movespeed: 180.0,
                },
                Loop {
                    jump_i: 2,
                    count: None,
                },
            ],
        },
    ],
    enemy_data: vec![
        EnemyData {
            texture_id: "shmup_enemy_00",
            hitboxes: vec![
                Rect {
                    x: 20.0,
                    y: -20.0,
                    w: 26.0,
                    h: 20.0,
                },
                Rect {
                    x: -25.0,
                    y: 15.0,
                    w: 26.0,
                    h: 25.0,
                },
            ],
            ai_id: 0,
            health: 10,
        },
        EnemyData {
            texture_id: "shmup_boss",
            hitboxes: vec![
                Rect {
                    x: 0.0,
                    y: -3.0,
                    w: 25.0,
                    h: 73.0,
                },
                Rect {
                    x: 53.0,
                    y: -5.0,
                    w: 80.0,
                    h: 40.0,
                },
                Rect {
                    x: -53.0,
                    y: -5.0,
                    w: 80.0,
                    h: 40.0,
                },
            ],
            ai_id: 1,
            health: 10,
        },
    ],
    schedule_data: vec![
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
    ],
} }