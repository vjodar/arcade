use macroquad::prelude::Rect;
use crate::shmup::{
    emitter::{ EmitterData, Aim::*, BulletSplit::* },
    bullet_pattern::{ EmitterEntry, PatternData },
    ai::{ AiData, AiAction::* },
    enemy::{ EnemyData },
    scheduler::ScheduleData,
};

#[derive(Debug)]
pub struct ShmupDefinitions {
    pub emitter_data: Vec<EmitterData>,
    pub pattern_data: Vec<PatternData>,
    pub ai_data: Vec<AiData>,
    pub enemy_data: Vec<EnemyData>,
    pub schedule_data: Vec<ScheduleData>,
}

pub fn shmup_definitions() -> ShmupDefinitions { ShmupDefinitions {
    emitter_data: vec![
        EmitterData {
            aim: Angle(
                -1.5707964,
            ),
            shot_count: 4,
            shot_interval: 0.0,
            loop_interval: 0.1499999,
            sweep_angle: 0.78539824,
            bullet_sprite: "shmup_bullet_player",
            bullet_speed: 1000.0,
            bullet_split: None,
            is_enemy: false,
        },
        EmitterData {
            aim: Target,
            shot_count: 12,
            shot_interval: 0.06000001,
            loop_interval: 1.5000001,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 200.0,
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
            bullet_sprite: "shmup_bullet_small",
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
            shot_interval: 0.5,
            loop_interval: 0.5,
            sweep_angle: 6.1086516,
            bullet_sprite: "shmup_bullet_medium",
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
            shot_interval: 0.5,
            loop_interval: 0.5,
            sweep_angle: -6.1086516,
            bullet_sprite: "shmup_bullet_medium",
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
                1.8325957,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 0.060000025,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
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
            bullet_sprite: "shmup_bullet_large",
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
            bullet_sprite: "shmup_bullet_large",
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
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 150.0,
            bullet_split: Some(
                Circle {
                    count: 11,
                    radius: 10.0,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                0.2617994,
            ),
            shot_count: 41,
            shot_interval: 0.030000014,
            loop_interval: 100.0,
            sweep_angle: 3.1415923,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                2.8797932,
            ),
            shot_count: 41,
            shot_interval: 0.030000014,
            loop_interval: 100.0,
            sweep_angle: -3.1415923,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                1.3089969,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 0.060000025,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 150.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                1.5707964,
            ),
            shot_count: 56,
            shot_interval: 0.059999995,
            loop_interval: 0.0,
            sweep_angle: 6.2831864,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 60.0,
            bullet_split: Some(
                Line {
                    count: 5,
                    length: 80.0,
                    angle: 0.0,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                1.5707964,
            ),
            shot_count: 3,
            shot_interval: 0.25,
            loop_interval: 2.0000002,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 120.0,
            bullet_split: None,
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                1.7453295,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.0000002,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 90.0,
            bullet_split: Some(
                Line {
                    count: 7,
                    length: 100.0,
                    angle: -0.5235987,
                },
            ),
            is_enemy: true,
        },
        EmitterData {
            aim: Angle(
                1.3962643,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.0000002,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 90.0,
            bullet_split: Some(
                Line {
                    count: 7,
                    length: 100.0,
                    angle: 0.5235987,
                },
            ),
            is_enemy: true,
        },
    ],
    pattern_data: vec![
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 0,
                    x: 0.0,
                    y: -6.0,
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
                    start_time: 1.5000002,
                },
                EmitterEntry {
                    id: 1,
                    x: -60.0,
                    y: 20.0,
                    start_time: 1.5000002,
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
                    x: 80.0,
                    y: 10.0,
                    start_time: 1.3,
                },
                EmitterEntry {
                    id: 11,
                    x: -80.0,
                    y: 10.0,
                    start_time: 1.3,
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
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 12,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 14,
                    x: 44.0,
                    y: 13.0,
                    start_time: 2.0,
                },
                EmitterEntry {
                    id: 15,
                    x: -44.0,
                    y: 13.0,
                    start_time: 1.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 13,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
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
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    1,
                ),
                PauseMovement(
                    1.5000001,
                ),
                MoveToDestination {
                    destination: (
                        -10.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        15.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        -15.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        10.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                Loop {
                    jump_i: 3,
                    count: Some(
                        1,
                    ),
                },
                StopFiring,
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
                    2.0,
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
                    movespeed: 60.0,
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
                        170.0,
                    ),
                    curve_handle: Some(
                        (
                            66.0,
                            160.0,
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
                            -64.0,
                            160.0,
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
                            -80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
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
                    1.0,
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
                    movespeed: 150.0,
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
                    movespeed: 150.0,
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
                    movespeed: 150.0,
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
                    movespeed: 150.0,
                },
                Loop {
                    jump_i: 2,
                    count: Some(
                        3,
                    ),
                },
                StopFiring,
            ],
        },
        AiData {
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                FireBulletPattern(
                    4,
                ),
                PauseMovement(
                    1.0,
                ),
                MoveToDestination {
                    destination: (
                        -115.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                MoveToDestination {
                    destination: (
                        115.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                Loop {
                    jump_i: 3,
                    count: Some(
                        5,
                    ),
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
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
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    1,
                ),
                PauseMovement(
                    1.5000001,
                ),
                MoveToDestination {
                    destination: (
                        -10.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        15.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        -15.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        10.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                Loop {
                    jump_i: 3,
                    count: Some(
                        1,
                    ),
                },
                StopFiring,
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    2,
                ),
                PauseMovement(
                    2.0,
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
                    movespeed: 60.0,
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
                        170.0,
                    ),
                    curve_handle: Some(
                        (
                            66.0,
                            160.0,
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
                            -64.0,
                            160.0,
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
                            -80.0,
                            70.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    3,
                ),
                PauseMovement(
                    1.0,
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
                    movespeed: 150.0,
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
                    movespeed: 150.0,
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
                    movespeed: 150.0,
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
                    movespeed: 150.0,
                },
                Loop {
                    jump_i: 27,
                    count: Some(
                        3,
                    ),
                },
                StopFiring,
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    4,
                ),
                PauseMovement(
                    1.0,
                ),
                MoveToDestination {
                    destination: (
                        -115.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                MoveToDestination {
                    destination: (
                        115.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
                Loop {
                    jump_i: 37,
                    count: Some(
                        5,
                    ),
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                Loop {
                    jump_i: 0,
                    count: None,
                },
            ],
        },
        AiData {
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    5,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        299.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
            ],
        },
    ],
    enemy_data: vec![
        EnemyData {
            sprite_id: "shmup_enemy_05",
            hitbox: Rect {
                x: 1.0,
                y: 0.0,
                w: 28.0,
                h: 19.0,
            },
            ai_id: 0,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_boss",
            hitbox: Rect {
                x: 0.0,
                y: -4.0,
                w: 188.0,
                h: 40.0,
            },
            ai_id: 1,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_enemy_00",
            hitbox: Rect {
                x: 0.0,
                y: 4.0,
                w: 34.0,
                h: 20.0,
            },
            ai_id: 4,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_enemy_04",
            hitbox: Rect {
                x: 0.0,
                y: 5.0,
                w: 40.0,
                h: 20.0,
            },
            ai_id: 0,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_enemy_05",
            hitbox: Rect {
                x: 0.0,
                y: 6.0,
                w: 56.0,
                h: 22.0,
            },
            ai_id: 0,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_enemy_06",
            hitbox: Rect {
                x: 0.0,
                y: 1.0,
                w: 52.0,
                h: 20.0,
            },
            ai_id: 0,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_enemy_07",
            hitbox: Rect {
                x: 0.0,
                y: 0.0,
                w: 60.0,
                h: 24.0,
            },
            ai_id: 0,
            health: 10,
        },
        EnemyData {
            sprite_id: "shmup_enemy_09",
            hitbox: Rect {
                x: 0.0,
                y: -4.0,
                w: 60.0,
                h: 28.0,
            },
            ai_id: 0,
            health: 10,
        },
    ],
    schedule_data: vec![
        ScheduleData {
            enemy_id: 2,
            x: 202.0,
            y: -220.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 242.0,
            y: -180.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 282.0,
            y: -140.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 162.0,
            y: -180.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 202.0,
            y: -140.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 242.0,
            y: -100.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 122.0,
            y: -140.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 162.0,
            y: -100.0,
        },
        ScheduleData {
            enemy_id: 2,
            x: 202.0,
            y: -60.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 82.0,
            y: -235.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 102.0,
            y: -235.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 122.0,
            y: -235.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 62.0,
            y: -195.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 82.0,
            y: -195.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 102.0,
            y: -195.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 279.0,
            y: -241.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 299.0,
            y: -241.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 319.0,
            y: -241.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 299.0,
            y: -201.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 319.0,
            y: -201.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 339.0,
            y: -201.0,
        },
        ScheduleData {
            enemy_id: 0,
            x: 202.0,
            y: -4.0,
        },
        ScheduleData {
            enemy_id: 1,
            x: 128.0,
            y: -23.0,
        },
    ],
} }