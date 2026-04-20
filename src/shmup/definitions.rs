use macroquad::math::Rect;
use crate::particles::emitters::EmitterName::*;
use super::{
    emitter::{ EmitterData, Aim::*, BulletSplit::* },
    bullet_pattern::{ EmitterEntry, PatternData },
    ai::{ AiData, AiAction::* },
    enemy::{ EnemyBaseData, EnemyData },
    scheduler::ScheduleData,
};

#[derive(Debug)]
pub struct ShmupDefinitions {
    pub emitter_data: Vec<EmitterData>,
    pub pattern_data: Vec<PatternData>,
    pub ai_data: Vec<AiData>,
    pub enemy_base_data: Vec<EnemyBaseData>,
    pub enemy_data: Vec<EnemyData>,
    pub schedule_data: Vec<ScheduleData>,
}

pub fn shmup_definitions() -> ShmupDefinitions { ShmupDefinitions {
    emitter_data: vec![
        EmitterData {
            aim: Angle(
                -1.5707964,
            ),
            shot_count: 2,
            shot_interval: 0.0,
            loop_interval: 0.12,
            sweep_angle: 0.13962619,
            bullet_sprite: "shmup_bullet_player",
            bullet_speed: 500.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                -1.7453295,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 0.18999997,
            sweep_angle: 0.52359855,
            bullet_sprite: "shmup_bullet_player",
            bullet_speed: 500.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                -1.3962632,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 0.18999997,
            sweep_angle: 0.54105186,
            bullet_sprite: "shmup_bullet_player",
            bullet_speed: 500.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 13,
            shot_interval: 0.06000001,
            loop_interval: 1.5000001,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 100.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                -1.5707964,
            ),
            shot_count: 16,
            shot_interval: 0.29999995,
            loop_interval: 0.0,
            sweep_angle: 6.2831845,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 20.5,
            bullet_split: Some(
                Spread {
                    count: 12,
                    angle: 6.283184,
                },
            ),
        },
        EmitterData {
            aim: Angle(
                0.0,
            ),
            shot_count: 29,
            shot_interval: 0.5,
            loop_interval: 0.5,
            sweep_angle: 6.1086516,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 50.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
        },
        EmitterData {
            aim: Angle(
                0.0,
            ),
            shot_count: 29,
            shot_interval: 0.5,
            loop_interval: 0.5,
            sweep_angle: -6.1086516,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 50.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
        },
        EmitterData {
            aim: Angle(
                1.8325957,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 0.060000025,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 75.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 12,
            shot_interval: 0.049999997,
            loop_interval: 2.0000002,
            sweep_angle: 1.2217304,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 75.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
        },
        EmitterData {
            aim: Target,
            shot_count: 12,
            shot_interval: 0.049999997,
            loop_interval: 2.0000002,
            sweep_angle: -1.2217304,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 75.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 4.712388,
                },
            ),
        },
        EmitterData {
            aim: Target,
            shot_count: 4,
            shot_interval: 0.2,
            loop_interval: 2.4999998,
            sweep_angle: 1.5707966,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 45.0,
            bullet_split: Some(
                Circle {
                    count: 11,
                    radius: 10.0,
                },
            ),
        },
        EmitterData {
            aim: Angle(
                0.2617994,
            ),
            shot_count: 41,
            shot_interval: 0.030000014,
            loop_interval: 100.0,
            sweep_angle: 3.1415923,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 75.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                2.8797932,
            ),
            shot_count: 41,
            shot_interval: 0.030000014,
            loop_interval: 100.0,
            sweep_angle: -3.1415923,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 75.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                1.3089969,
            ),
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 0.060000025,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 75.0,
            bullet_split: None,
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
            bullet_speed: 30.0,
            bullet_split: Some(
                Line {
                    count: 3,
                    length: 20.0,
                    angle: -4.3846667e-6,
                },
            ),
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
            bullet_speed: 60.0,
            bullet_split: None,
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
            bullet_speed: 45.0,
            bullet_split: Some(
                Line {
                    count: 7,
                    length: 50.0,
                    angle: -0.5235987,
                },
            ),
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
            bullet_speed: 45.0,
            bullet_split: Some(
                Line {
                    count: 7,
                    length: 50.0,
                    angle: 0.5235987,
                },
            ),
        },
        EmitterData {
            aim: Target,
            shot_count: 1,
            shot_interval: 1.5,
            loop_interval: 5.0,
            sweep_angle: 2.4177134e-6,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 2,
            shot_interval: 0.13,
            loop_interval: 2.0,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 3,
            shot_interval: 0.13,
            loop_interval: 4.999997,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Follow,
            shot_count: 3,
            shot_interval: 0.13,
            loop_interval: 4.999997,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Follow,
            shot_count: 4,
            shot_interval: 0.080000006,
            loop_interval: 4.999997,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 3,
            shot_interval: 0.25000006,
            loop_interval: 2.0,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 40.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Follow,
            shot_count: 3,
            shot_interval: 0.1,
            loop_interval: 2.0,
            sweep_angle: 0.52359855,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                1.5707974,
            ),
            shot_count: 40,
            shot_interval: 0.03,
            loop_interval: 2.0,
            sweep_angle: 31.223925,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 30.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                0.3926991,
            ),
            shot_count: 8,
            shot_interval: 0.0,
            loop_interval: 4.999997,
            sweep_angle: 5.497769,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 30.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Angle(
                0.0,
            ),
            shot_count: 8,
            shot_interval: 0.0,
            loop_interval: 4.999997,
            sweep_angle: 5.497769,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 30.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 1,
            shot_interval: 0.25,
            loop_interval: 2.9999993,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_medium",
            bullet_speed: 60.0,
            bullet_split: Some(
                Circle {
                    count: 9,
                    radius: 20.0,
                },
            ),
        },
        EmitterData {
            aim: Target,
            shot_count: 2,
            shot_interval: 0.14999995,
            loop_interval: 1.0,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 70.0,
            bullet_split: Some(
                Spread {
                    count: 2,
                    angle: 0.34906563,
                },
            ),
        },
        EmitterData {
            aim: Target,
            shot_count: 4,
            shot_interval: 0.10999994,
            loop_interval: 2.0000002,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 70.0,
            bullet_split: Some(
                Spread {
                    count: 2,
                    angle: 0.5235985,
                },
            ),
        },
        EmitterData {
            aim: Follow,
            shot_count: 10,
            shot_interval: 0.089999944,
            loop_interval: 2.0000002,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 100.0,
            bullet_split: Some(
                Burst {
                    count: 2,
                    radius: 10.0,
                },
            ),
        },
        EmitterData {
            aim: Target,
            shot_count: 5,
            shot_interval: 0.25,
            loop_interval: 1.7000002,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 60.0,
            bullet_split: Some(
                Spread {
                    count: 4,
                    angle: 2.6179917,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.0,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 80.0,
            bullet_split: Some(
                Circle {
                    count: 8,
                    radius: 6.0,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.999999,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 40.0,
            bullet_split: Some(
                Circle {
                    count: 12,
                    radius: 15.0,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.999999,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 48.0,
            bullet_split: Some(
                Circle {
                    count: 10,
                    radius: 13.0,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.999999,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 56.0,
            bullet_split: Some(
                Circle {
                    count: 8,
                    radius: 11.0,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.999999,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 64.0,
            bullet_split: Some(
                Circle {
                    count: 6,
                    radius: 9.0,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.999999,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 72.0,
            bullet_split: Some(
                Circle {
                    count: 4,
                    radius: 7.0,
                },
            ),
        },
        EmitterData {
            aim: FixedAngles {
                angle: 0.7853984,
                range: 1.5708023,
                count: 5,
            },
            shot_count: 1,
            shot_interval: 0.0,
            loop_interval: 2.999999,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 80.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Target,
            shot_count: 1,
            shot_interval: 0.25,
            loop_interval: 1.5000001,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_small",
            bullet_speed: 60.0,
            bullet_split: None,
        },
        EmitterData {
            aim: Follow,
            shot_count: 3,
            shot_interval: 0.79999995,
            loop_interval: 4.9999976,
            sweep_angle: 0.0,
            bullet_sprite: "shmup_bullet_large",
            bullet_speed: 90.0,
            bullet_split: None,
        },
    ],
    pattern_data: vec![
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 0,
                    x: 0.0,
                    y: -10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 1,
                    x: -7.5,
                    y: -8.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 2,
                    x: 7.5,
                    y: -8.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 4,
                    x: 40.0,
                    y: 5.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 4,
                    x: -40.0,
                    y: 5.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 3,
                    x: 30.0,
                    y: 10.0,
                    start_time: 1.5000002,
                },
                EmitterEntry {
                    id: 3,
                    x: -30.0,
                    y: 10.0,
                    start_time: 1.5000002,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 5,
                    x: 40.0,
                    y: 5.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 6,
                    x: -40.0,
                    y: 5.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 7,
                    x: 40.0,
                    y: 5.0,
                    start_time: 1.3,
                },
                EmitterEntry {
                    id: 13,
                    x: -40.0,
                    y: 5.0,
                    start_time: 1.3,
                },
                EmitterEntry {
                    id: 11,
                    x: 40.0,
                    y: 5.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 12,
                    x: -40.0,
                    y: 5.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 9,
                    x: 30.0,
                    y: 10.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 8,
                    x: -30.0,
                    y: 10.0,
                    start_time: 1.2000002,
                },
                EmitterEntry {
                    id: 10,
                    x: 0.0,
                    y: 0.0,
                    start_time: 4.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 14,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 16,
                    x: 22.0,
                    y: 6.5,
                    start_time: 2.0,
                },
                EmitterEntry {
                    id: 17,
                    x: -22.0,
                    y: 6.5,
                    start_time: 1.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 15,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 18,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 19,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 20,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 22,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 23,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 24,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 24,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.5,
                },
                EmitterEntry {
                    id: 21,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.5000001,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 25,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 26,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
                EmitterEntry {
                    id: 27,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.3,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 26,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
                EmitterEntry {
                    id: 27,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 29,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 30,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 31,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 32,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 33,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 34,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
                EmitterEntry {
                    id: 35,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
                EmitterEntry {
                    id: 36,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
                EmitterEntry {
                    id: 37,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
                EmitterEntry {
                    id: 38,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
                EmitterEntry {
                    id: 39,
                    x: 0.0,
                    y: 0.0,
                    start_time: 1.0,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 40,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.29999992,
                },
            ],
        },
        PatternData {
            emitter_entries: vec![
                EmitterEntry {
                    id: 41,
                    x: 0.0,
                    y: 0.0,
                    start_time: 0.4999999,
                },
            ],
        },
    ],
    ai_data: vec![
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    1,
                ),
                PauseMovement(
                    1.5000001,
                ),
                MoveToDestination {
                    destination: (
                        -5.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        7.5,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        -7.5,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        5.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                Loop {
                    jump_i: 3,
                    count: Some(
                        1,
                    ),
                },
                StopFiring,
                PauseMovement(
                    3.0,
                ),
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    2,
                ),
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        20.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        20.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        140.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        140.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                StopFiring,
                PauseMovement(
                    2.0,
                ),
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    3,
                ),
                PauseMovement(
                    1.0,
                ),
                MoveToDestination {
                    destination: (
                        -70.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            -50.0,
                            100.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -50.0,
                            25.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                MoveToDestination {
                    destination: (
                        70.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            50.0,
                            100.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            50.0,
                            25.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                Loop {
                    jump_i: 2,
                    count: Some(
                        3,
                    ),
                },
                StopFiring,
                PauseMovement(
                    2.0,
                ),
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    4,
                ),
                PauseMovement(
                    1.0,
                ),
                MoveToDestination {
                    destination: (
                        -57.5,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        57.5,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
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
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    2.0,
                ),
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    1,
                ),
                PauseMovement(
                    1.5000001,
                ),
                MoveToDestination {
                    destination: (
                        -5.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        7.5,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        -7.5,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        5.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                Loop {
                    jump_i: 3,
                    count: Some(
                        1,
                    ),
                },
                StopFiring,
                PauseMovement(
                    3.0,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    2,
                ),
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        20.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        20.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        50.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            30.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            70.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        140.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        140.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -50.0,
                        110.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            130.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            90.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                StopFiring,
                PauseMovement(
                    2.0,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    3,
                ),
                PauseMovement(
                    1.0,
                ),
                MoveToDestination {
                    destination: (
                        -70.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            -50.0,
                            100.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -50.0,
                            25.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                MoveToDestination {
                    destination: (
                        70.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            50.0,
                            100.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            50.0,
                            25.0,
                        ),
                    ),
                    movespeed: 75.0,
                },
                Loop {
                    jump_i: 34,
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
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    4,
                ),
                PauseMovement(
                    1.0,
                ),
                MoveToDestination {
                    destination: (
                        -57.5,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                MoveToDestination {
                    destination: (
                        57.5,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                Loop {
                    jump_i: 45,
                    count: Some(
                        5,
                    ),
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    2.0,
                ),
                Loop {
                    jump_i: 0,
                    count: None,
                },
            ],
        },
        AiData {
            spawn_offset_y: 15.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                FireBulletPattern(
                    5,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        150.0,
                    ),
                    curve_handle: None,
                    movespeed: 20.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        20.0,
                        80.0,
                    ),
                    curve_handle: Some(
                        (
                            -15.0,
                            50.0,
                        ),
                    ),
                    movespeed: 150.0,
                },
                MoveToDestination {
                    destination: (
                        30.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                FireBulletPattern(
                    6,
                ),
                MoveToDestination {
                    destination: (
                        50.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: Some(
                        (
                            60.0,
                            25.0,
                        ),
                    ),
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        20.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -15.0,
                            30.0,
                        ),
                    ),
                    movespeed: 130.0,
                },
                MoveToDestination {
                    destination: (
                        30.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                FireBulletPattern(
                    6,
                ),
                MoveToDestination {
                    destination: (
                        50.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: Some(
                        (
                            60.0,
                            10.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        20.0,
                        40.0,
                    ),
                    curve_handle: Some(
                        (
                            -15.0,
                            20.0,
                        ),
                    ),
                    movespeed: 110.0,
                },
                MoveToDestination {
                    destination: (
                        30.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                FireBulletPattern(
                    6,
                ),
                MoveToDestination {
                    destination: (
                        50.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 10.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: Some(
                        (
                            60.0,
                            10.0,
                        ),
                    ),
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 70.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        40.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    1.0,
                ),
                FireBulletPattern(
                    13,
                ),
                PauseMovement(
                    2.4999995,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            10.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 70.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -40.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    1.0,
                ),
                FireBulletPattern(
                    13,
                ),
                PauseMovement(
                    2.4999995,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: Some(
                        (
                            -40.0,
                            10.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 70.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        40.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    1.0,
                ),
                FireBulletPattern(
                    14,
                ),
                PauseMovement(
                    2.4999995,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: Some(
                        (
                            40.0,
                            10.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 70.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        60.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    1.0,
                ),
                FireBulletPattern(
                    14,
                ),
                PauseMovement(
                    2.4999995,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        20.0,
                        -30.0,
                    ),
                    curve_handle: Some(
                        (
                            60.0,
                            20.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 40.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        60.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                PauseMovement(
                    1.0,
                ),
                FireBulletPattern(
                    14,
                ),
                PauseMovement(
                    2.4999995,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        20.0,
                        -30.0,
                    ),
                    curve_handle: Some(
                        (
                            60.0,
                            10.0,
                        ),
                    ),
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 60.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        70.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                FireBulletPattern(
                    11,
                ),
                MoveToDestination {
                    destination: (
                        140.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        230.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            178.0,
                            79.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 60.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -70.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                FireBulletPattern(
                    11,
                ),
                MoveToDestination {
                    destination: (
                        -140.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        -230.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -178.0,
                            79.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 30.0,
            sequence: vec![
                FireBulletPattern(
                    12,
                ),
                MoveToDestination {
                    destination: (
                        -70.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                MoveToDestination {
                    destination: (
                        -140.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        -230.0,
                        30.0,
                    ),
                    curve_handle: Some(
                        (
                            -178.0,
                            49.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 60.0,
            sequence: vec![
                FireBulletPattern(
                    12,
                ),
                MoveToDestination {
                    destination: (
                        -70.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                MoveToDestination {
                    destination: (
                        -140.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        -230.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -178.0,
                            79.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 90.0,
            sequence: vec![
                FireBulletPattern(
                    12,
                ),
                MoveToDestination {
                    destination: (
                        -70.0,
                        100.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                MoveToDestination {
                    destination: (
                        -140.0,
                        110.0,
                    ),
                    curve_handle: None,
                    movespeed: 70.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        -230.0,
                        90.0,
                    ),
                    curve_handle: Some(
                        (
                            -178.0,
                            109.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -6.0,
                        90.0,
                    ),
                    curve_handle: Some(
                        (
                            -30.0,
                            45.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                FireBulletPattern(
                    6,
                ),
                MoveToDestination {
                    destination: (
                        6.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        0.0,
                    ),
                    curve_handle: Some(
                        (
                            30.0,
                            45.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -6.0,
                        90.0,
                    ),
                    curve_handle: Some(
                        (
                            -30.0,
                            45.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                FireBulletPattern(
                    7,
                ),
                MoveToDestination {
                    destination: (
                        6.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        0.0,
                    ),
                    curve_handle: Some(
                        (
                            30.0,
                            45.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -6.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -30.0,
                            30.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                FireBulletPattern(
                    6,
                ),
                MoveToDestination {
                    destination: (
                        6.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        0.0,
                    ),
                    curve_handle: Some(
                        (
                            30.0,
                            30.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -6.0,
                        60.0,
                    ),
                    curve_handle: Some(
                        (
                            -30.0,
                            30.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                FireBulletPattern(
                    7,
                ),
                MoveToDestination {
                    destination: (
                        6.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        0.0,
                    ),
                    curve_handle: Some(
                        (
                            30.0,
                            30.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -6.0,
                        40.0,
                    ),
                    curve_handle: Some(
                        (
                            -30.0,
                            20.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                FireBulletPattern(
                    6,
                ),
                MoveToDestination {
                    destination: (
                        6.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        0.0,
                    ),
                    curve_handle: Some(
                        (
                            30.0,
                            20.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -6.0,
                        40.0,
                    ),
                    curve_handle: Some(
                        (
                            -30.0,
                            20.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                FireBulletPattern(
                    7,
                ),
                MoveToDestination {
                    destination: (
                        6.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        0.0,
                    ),
                    curve_handle: Some(
                        (
                            30.0,
                            20.0,
                        ),
                    ),
                    movespeed: 100.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 120.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 40.0,
                },
                FireBulletPattern(
                    6,
                ),
                PauseMovement(
                    0.39999992,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 40.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        20.0,
                    ),
                    curve_handle: None,
                    movespeed: 40.0,
                },
                FireBulletPattern(
                    6,
                ),
                PauseMovement(
                    0.39999992,
                ),
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -30.0,
                    ),
                    curve_handle: None,
                    movespeed: 40.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        10.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        75.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        10.0,
                        65.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        10.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        -10.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        75.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        -10.0,
                        65.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        -10.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                FireBulletPattern(
                    20,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        140.0,
                    ),
                    curve_handle: None,
                    movespeed: 20.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        240.0,
                    ),
                    curve_handle: None,
                    movespeed: 20.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 90.0,
            sequence: vec![
                FireBulletPattern(
                    22,
                ),
                MoveToDestination {
                    destination: (
                        -230.0,
                        110.0,
                    ),
                    curve_handle: None,
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 60.0,
            sequence: vec![
                FireBulletPattern(
                    22,
                ),
                MoveToDestination {
                    destination: (
                        -230.0,
                        80.0,
                    ),
                    curve_handle: None,
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 30.0,
            sequence: vec![
                FireBulletPattern(
                    22,
                ),
                MoveToDestination {
                    destination: (
                        -230.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                FireBulletPattern(
                    15,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        250.0,
                    ),
                    curve_handle: None,
                    movespeed: 20.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                FireBulletPattern(
                    21,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        20.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        0.0,
                        150.0,
                    ),
                    curve_handle: None,
                    movespeed: 15.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        250.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 60.0,
            sequence: vec![
                FireBulletPattern(
                    23,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        230.0,
                    ),
                    curve_handle: Some(
                        (
                            -80.0,
                            140.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 40.0,
                },
                FireBulletPattern(
                    16,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        35.0,
                    ),
                    curve_handle: None,
                    movespeed: 5.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -40.0,
                    ),
                    curve_handle: None,
                    movespeed: 50.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 20.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -20.0,
                        20.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    18,
                ),
                MoveToDestination {
                    destination: (
                        -40.0,
                        40.0,
                    ),
                    curve_handle: Some(
                        (
                            -36.0,
                            28.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -40.0,
                        140.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        -40.0,
                        250.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 20.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        20.0,
                        20.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                FireBulletPattern(
                    18,
                ),
                MoveToDestination {
                    destination: (
                        40.0,
                        40.0,
                    ),
                    curve_handle: Some(
                        (
                            34.0,
                            28.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        40.0,
                        140.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        40.0,
                        250.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -20.0,
                        30.0,
                    ),
                    curve_handle: Some(
                        (
                            -5.0,
                            20.0,
                        ),
                    ),
                    movespeed: 70.0,
                },
                FireBulletPattern(
                    19,
                ),
                MoveToDestination {
                    destination: (
                        -50.0,
                        30.0,
                    ),
                    curve_handle: None,
                    movespeed: 20.0,
                },
                MoveToDestination {
                    destination: (
                        -70.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            -65.0,
                            44.0,
                        ),
                    ),
                    movespeed: 30.0,
                },
                MoveToDestination {
                    destination: (
                        -70.0,
                        130.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        -70.0,
                        250.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        0.0,
                        40.0,
                    ),
                    curve_handle: None,
                    movespeed: 50.0,
                },
                FireBulletPattern(
                    19,
                ),
                MoveToDestination {
                    destination: (
                        0.0,
                        140.0,
                    ),
                    curve_handle: None,
                    movespeed: 20.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        250.0,
                    ),
                    curve_handle: None,
                    movespeed: 30.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 90.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        110.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            120.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 90.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        110.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    9,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        70.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            120.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 70.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            100.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 70.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    9,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        50.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            100.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 50.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        30.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            80.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 50.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        70.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    9,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        30.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            80.0,
                        ),
                    ),
                    movespeed: 60.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 30.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    8,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        10.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            70.0,
                        ),
                    ),
                    movespeed: 40.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 30.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        50.0,
                        50.0,
                    ),
                    curve_handle: None,
                    movespeed: 60.0,
                },
                FireBulletPattern(
                    9,
                ),
                MoveToDestination {
                    destination: (
                        230.0,
                        10.0,
                    ),
                    curve_handle: Some(
                        (
                            150.0,
                            70.0,
                        ),
                    ),
                    movespeed: 40.0,
                },
                StopFiring,
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        105.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        8.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        8.0,
                        75.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        75.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        8.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        8.0,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        10.0,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        8.0,
                        30.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        105.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        -8.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        90.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        -8.0,
                        75.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        75.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        -8.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        60.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        -8.0,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
        AiData {
            spawn_offset_y: 0.0,
            sequence: vec![
                MoveToDestination {
                    destination: (
                        -10.0,
                        45.0,
                    ),
                    curve_handle: None,
                    movespeed: 90.0,
                },
                FireBulletPattern(
                    10,
                ),
                MoveToDestination {
                    destination: (
                        -8.0,
                        30.0,
                    ),
                    curve_handle: None,
                    movespeed: 4.0,
                },
                StopFiring,
                MoveToDestination {
                    destination: (
                        0.0,
                        -10.0,
                    ),
                    curve_handle: None,
                    movespeed: 80.0,
                },
            ],
        },
    ],
    enemy_base_data: vec![
        EnemyBaseData {
            sprite_id: "shmup_enemy_03",
            hitbox: Rect {
                x: -10.5,
                y: -7.5,
                w: 22.0,
                h: 15.5,
            },
            health: 10.0,
            death_particle: ShmupExplosionSmall,
        },
        EnemyBaseData {
            sprite_id: "shmup_boss",
            hitbox: Rect {
                x: -47.5,
                y: -12.5,
                w: 95.0,
                h: 20.5,
            },
            // health: 120.0,
            health: 1.0,
            death_particle: ShmupExplosionBig,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_00",
            hitbox: Rect {
                x: -8.0,
                y: -4.5,
                w: 16.0,
                h: 10.5,
            },
            health: 0.08,
            death_particle: ShmupExplosionSmall,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_04",
            hitbox: Rect {
                x: -10.0,
                y: -2.5,
                w: 20.0,
                h: 10.5,
            },
            health: 10.0,
            death_particle: ShmupExplosionSmall,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_05",
            hitbox: Rect {
                x: -14.0,
                y: -3.0,
                w: 28.0,
                h: 8.5,
            },
            health: 0.3,
            death_particle: ShmupExplosionBig,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_06",
            hitbox: Rect {
                x: -12.0,
                y: -4.5,
                w: 24.0,
                h: 10.0,
            },
            health: 0.8,
            death_particle: ShmupExplosionBig,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_07",
            hitbox: Rect {
                x: -14.0,
                y: -6.5,
                w: 28.0,
                h: 11.0,
            },
            health: 0.8,
            death_particle: ShmupExplosionBig,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_09",
            hitbox: Rect {
                x: -14.0,
                y: -9.0,
                w: 28.0,
                h: 13.0,
            },
            health: 1.0,
            death_particle: ShmupExplosionBig,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_11",
            hitbox: Rect {
                x: -13.0,
                y: -8.0,
                w: 26.0,
                h: 15.0,
            },
            health: 3.0,
            death_particle: ShmupExplosionBig,
        },
        EnemyBaseData {
            sprite_id: "shmup_enemy_12",
            hitbox: Rect {
                x: -25.0,
                y: -12.0,
                w: 50.0,
                h: 17.0,
            },
            health: 2.5,
            death_particle: ShmupExplosionBig,
        },
    ],
    enemy_data: vec![
        EnemyData {
            enemy_base_id: 2,
            ai_id: 5,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 1,
            ai_id: 4,
            is_boss: true,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 4,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 3,
            ai_id: 0,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 0,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 5,
            ai_id: 3,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 2,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 7,
            ai_id: 1,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 6,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 7,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 8,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 9,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 10,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 12,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 13,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 11,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 14,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 15,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 16,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 17,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 18,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 19,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 20,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 21,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 22,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 23,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 24,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 25,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 26,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 27,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 28,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 29,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 30,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 31,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 32,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 7,
            ai_id: 33,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 34,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 35,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 36,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 37,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 9,
            ai_id: 38,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 39,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 40,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 41,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 6,
            ai_id: 42,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 5,
            ai_id: 43,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 5,
            ai_id: 44,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 45,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 46,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 47,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 48,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 49,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 50,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 51,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 4,
            ai_id: 52,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 53,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 54,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 55,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 56,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 57,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 58,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 59,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 60,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 61,
            is_boss: false,
        },
        EnemyData {
            enemy_base_id: 2,
            ai_id: 62,
            is_boss: false,
        },
    ],
    schedule_data: vec![
        ScheduleData {
            enemy_id: 10,
            x: 20.0,
            y: -14.0,
        },
        ScheduleData {
            enemy_id: 10,
            x: 50.0,
            y: -10.666672,
        },
        ScheduleData {
            enemy_id: 10,
            x: 80.0,
            y: -7.3333282,
        },
        ScheduleData {
            enemy_id: 9,
            x: 60.0,
            y: -24.0,
        },
        ScheduleData {
            enemy_id: 9,
            x: 90.0,
            y: -20.666664,
        },
        ScheduleData {
            enemy_id: 9,
            x: 120.0,
            y: -17.333336,
        },
        ScheduleData {
            enemy_id: 8,
            x: 44.0,
            y: -40.0,
        },
        ScheduleData {
            enemy_id: 8,
            x: 74.0,
            y: -36.666664,
        },
        ScheduleData {
            enemy_id: 8,
            x: 104.0,
            y: -33.333336,
        },
        ScheduleData {
            enemy_id: 11,
            x: 0.0,
            y: -58.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 50.0,
            y: -93.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 74.0,
            y: -89.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 98.0,
            y: -85.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 122.0,
            y: -81.0,
        },
        ScheduleData {
            enemy_id: 16,
            x: 0.0,
            y: -139.0,
        },
        ScheduleData {
            enemy_id: 16,
            x: 0.0,
            y: -129.0,
        },
        ScheduleData {
            enemy_id: 16,
            x: 0.0,
            y: -119.0,
        },
        ScheduleData {
            enemy_id: 8,
            x: 50.0,
            y: -164.0,
        },
        ScheduleData {
            enemy_id: 8,
            x: 74.0,
            y: -162.0,
        },
        ScheduleData {
            enemy_id: 8,
            x: 98.0,
            y: -160.0,
        },
        ScheduleData {
            enemy_id: 10,
            x: 0.0,
            y: -178.0,
        },
        ScheduleData {
            enemy_id: 10,
            x: 24.0,
            y: -176.0,
        },
        ScheduleData {
            enemy_id: 10,
            x: 48.0,
            y: -174.0,
        },
        ScheduleData {
            enemy_id: 9,
            x: 80.0,
            y: -185.0,
        },
        ScheduleData {
            enemy_id: 9,
            x: 104.0,
            y: -183.0,
        },
        ScheduleData {
            enemy_id: 9,
            x: 128.0,
            y: -181.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 44.0,
            y: -200.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 68.0,
            y: -202.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 92.0,
            y: -204.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 116.0,
            y: -206.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 140.0,
            y: -208.0,
        },
        ScheduleData {
            enemy_id: 17,
            x: 200.0,
            y: -273.0,
        },
        ScheduleData {
            enemy_id: 17,
            x: 200.0,
            y: -263.0,
        },
        ScheduleData {
            enemy_id: 17,
            x: 200.0,
            y: -253.0,
        },
        ScheduleData {
            enemy_id: 15,
            x: 0.0,
            y: -232.0,
        },
        ScheduleData {
            enemy_id: 14,
            x: 0.0,
            y: -235.0,
        },
        ScheduleData {
            enemy_id: 26,
            x: 99.0,
            y: -303.0,
        },
        ScheduleData {
            enemy_id: 26,
            x: 125.0,
            y: -300.33334,
        },
        ScheduleData {
            enemy_id: 26,
            x: 151.0,
            y: -297.66666,
        },
        ScheduleData {
            enemy_id: 24,
            x: 88.0,
            y: -326.0,
        },
        ScheduleData {
            enemy_id: 24,
            x: 114.0,
            y: -322.66666,
        },
        ScheduleData {
            enemy_id: 24,
            x: 140.0,
            y: -319.33334,
        },
        ScheduleData {
            enemy_id: 22,
            x: 78.0,
            y: -348.0,
        },
        ScheduleData {
            enemy_id: 22,
            x: 104.0,
            y: -344.66666,
        },
        ScheduleData {
            enemy_id: 22,
            x: 130.0,
            y: -341.33334,
        },
        ScheduleData {
            enemy_id: 11,
            x: 0.0,
            y: -336.0,
        },
        ScheduleData {
            enemy_id: 18,
            x: 200.0,
            y: -391.0,
        },
        ScheduleData {
            enemy_id: 19,
            x: 200.0,
            y: -401.0,
        },
        ScheduleData {
            enemy_id: 20,
            x: 200.0,
            y: -411.0,
        },
        ScheduleData {
            enemy_id: 56,
            x: 30.0,
            y: -445.0,
        },
        ScheduleData {
            enemy_id: 57,
            x: 30.0,
            y: -453.0,
        },
        ScheduleData {
            enemy_id: 58,
            x: 30.0,
            y: -461.0,
        },
        ScheduleData {
            enemy_id: 61,
            x: 170.0,
            y: -450.0,
        },
        ScheduleData {
            enemy_id: 62,
            x: 170.0,
            y: -457.0,
        },
        ScheduleData {
            enemy_id: 63,
            x: 170.0,
            y: -465.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 70.0,
            y: -479.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 130.0,
            y: -479.0,
        },
        ScheduleData {
            enemy_id: 39,
            x: 40.0,
            y: -537.0,
        },
        ScheduleData {
            enemy_id: 39,
            x: 160.0,
            y: -527.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 100.0,
            y: -577.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 50.0,
            y: -607.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 150.0,
            y: -617.0,
        },
        ScheduleData {
            enemy_id: 11,
            x: 0.0,
            y: -660.0,
        },
        ScheduleData {
            enemy_id: 18,
            x: 200.0,
            y: -700.0,
        },
        ScheduleData {
            enemy_id: 19,
            x: 200.0,
            y: -710.0,
        },
        ScheduleData {
            enemy_id: 20,
            x: 200.0,
            y: -720.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 51.0,
            y: -735.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 76.0,
            y: -733.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 101.0,
            y: -731.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 126.0,
            y: -729.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 151.0,
            y: -727.0,
        },
        ScheduleData {
            enemy_id: 12,
            x: 200.0,
            y: -751.0,
        },
        ScheduleData {
            enemy_id: 15,
            x: 0.0,
            y: -770.0,
        },
        ScheduleData {
            enemy_id: 14,
            x: 0.0,
            y: -780.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 30.0,
            y: -747.0,
        },
        ScheduleData {
            enemy_id: 36,
            x: 200.0,
            y: -865.0,
        },
        ScheduleData {
            enemy_id: 36,
            x: 200.0,
            y: -856.0,
        },
        ScheduleData {
            enemy_id: 36,
            x: 200.0,
            y: -847.0,
        },
        ScheduleData {
            enemy_id: 36,
            x: 200.0,
            y: -838.0,
        },
        ScheduleData {
            enemy_id: 36,
            x: 200.0,
            y: -829.0,
        },
        ScheduleData {
            enemy_id: 36,
            x: 200.0,
            y: -820.0,
        },
        ScheduleData {
            enemy_id: 38,
            x: 200.0,
            y: -868.0,
        },
        ScheduleData {
            enemy_id: 38,
            x: 200.0,
            y: -859.0,
        },
        ScheduleData {
            enemy_id: 38,
            x: 200.0,
            y: -850.0,
        },
        ScheduleData {
            enemy_id: 38,
            x: 200.0,
            y: -841.0,
        },
        ScheduleData {
            enemy_id: 38,
            x: 200.0,
            y: -832.0,
        },
        ScheduleData {
            enemy_id: 38,
            x: 200.0,
            y: -823.0,
        },
        ScheduleData {
            enemy_id: 37,
            x: 200.0,
            y: -871.0,
        },
        ScheduleData {
            enemy_id: 37,
            x: 200.0,
            y: -862.0,
        },
        ScheduleData {
            enemy_id: 37,
            x: 200.0,
            y: -853.0,
        },
        ScheduleData {
            enemy_id: 37,
            x: 200.0,
            y: -844.0,
        },
        ScheduleData {
            enemy_id: 37,
            x: 200.0,
            y: -835.0,
        },
        ScheduleData {
            enemy_id: 37,
            x: 200.0,
            y: -826.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 65.0,
            y: -888.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 101.0,
            y: -878.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 137.0,
            y: -868.0,
        },
        ScheduleData {
            enemy_id: 39,
            x: 100.0,
            y: -930.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 51.0,
            y: -970.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 101.0,
            y: -970.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 151.0,
            y: -970.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 75.0,
            y: -1073.0,
        },
        ScheduleData {
            enemy_id: 15,
            x: 1.0,
            y: -1133.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 150.0,
            y: -1173.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 50.0,
            y: -1229.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1295.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1290.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1285.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1280.0,
        },
        ScheduleData {
            enemy_id: 42,
            x: 80.0,
            y: -1310.0,
        },
        ScheduleData {
            enemy_id: 42,
            x: 114.0,
            y: -1313.3334,
        },
        ScheduleData {
            enemy_id: 42,
            x: 148.0,
            y: -1316.6666,
        },
        ScheduleData {
            enemy_id: 15,
            x: 0.0,
            y: -1320.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1381.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1373.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1365.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 50.0,
            y: -1360.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 150.0,
            y: -1380.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 100.0,
            y: -1420.0,
        },
        ScheduleData {
            enemy_id: 43,
            x: 200.0,
            y: -1470.0,
        },
        ScheduleData {
            enemy_id: 44,
            x: 0.0,
            y: -1490.0,
        },
        ScheduleData {
            enemy_id: 43,
            x: 200.0,
            y: -1512.0,
        },
        ScheduleData {
            enemy_id: 45,
            x: 150.0,
            y: -1530.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 50.0,
            y: -1588.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 100.0,
            y: -1588.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 150.0,
            y: -1588.0,
        },
        ScheduleData {
            enemy_id: 44,
            x: 0.0,
            y: -1629.0,
        },
        ScheduleData {
            enemy_id: 43,
            x: 200.0,
            y: -1639.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 75.0,
            y: -1646.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 125.0,
            y: -1646.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1715.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1712.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1709.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1706.0,
        },
        ScheduleData {
            enemy_id: 45,
            x: 170.0,
            y: -1710.0,
        },
        ScheduleData {
            enemy_id: 45,
            x: 100.0,
            y: -1720.0,
        },
        ScheduleData {
            enemy_id: 52,
            x: 0.0,
            y: -1738.0,
        },
        ScheduleData {
            enemy_id: 54,
            x: 0.0,
            y: -1743.0,
        },
        ScheduleData {
            enemy_id: 54,
            x: 0.0,
            y: -1749.0,
        },
        ScheduleData {
            enemy_id: 52,
            x: 0.0,
            y: -1754.0,
        },
        ScheduleData {
            enemy_id: 50,
            x: 0.0,
            y: -1759.0,
        },
        ScheduleData {
            enemy_id: 48,
            x: 0.0,
            y: -1764.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 100.0,
            y: -1796.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 40.0,
            y: -1811.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 160.0,
            y: -1821.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 100.0,
            y: -1879.0,
        },
        ScheduleData {
            enemy_id: 54,
            x: 0.0,
            y: -1918.0,
        },
        ScheduleData {
            enemy_id: 48,
            x: 0.0,
            y: -1922.0,
        },
        ScheduleData {
            enemy_id: 50,
            x: 0.0,
            y: -1926.0,
        },
        ScheduleData {
            enemy_id: 52,
            x: 0.0,
            y: -1930.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1939.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1945.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1951.0,
        },
        ScheduleData {
            enemy_id: 41,
            x: 200.0,
            y: -1957.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 50.0,
            y: -1960.0,
        },
        ScheduleData {
            enemy_id: 48,
            x: 0.0,
            y: -1981.0,
        },
        ScheduleData {
            enemy_id: 50,
            x: 0.0,
            y: -1973.0,
        },
        ScheduleData {
            enemy_id: 52,
            x: 0.0,
            y: -1985.0,
        },
        ScheduleData {
            enemy_id: 54,
            x: 0.0,
            y: -1977.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 100.0,
            y: -1995.0,
        },
        ScheduleData {
            enemy_id: 44,
            x: 0.0,
            y: -2063.0,
        },
        ScheduleData {
            enemy_id: 43,
            x: 200.0,
            y: -2000.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 50.0,
            y: -2036.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 150.0,
            y: -2051.0,
        },
        ScheduleData {
            enemy_id: 43,
            x: 200.0,
            y: -2097.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 100.0,
            y: -2026.0,
        },
        ScheduleData {
            enemy_id: 39,
            x: 100.0,
            y: -2107.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 60.0,
            y: -2137.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 80.0,
            y: -2139.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 100.0,
            y: -2141.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 120.0,
            y: -2143.0,
        },
        ScheduleData {
            enemy_id: 28,
            x: 140.0,
            y: -2145.0,
        },
        ScheduleData {
            enemy_id: 59,
            x: 15.0,
            y: -2173.0,
        },
        ScheduleData {
            enemy_id: 58,
            x: 20.0,
            y: -2169.0,
        },
        ScheduleData {
            enemy_id: 57,
            x: 25.0,
            y: -2166.0,
        },
        ScheduleData {
            enemy_id: 56,
            x: 30.0,
            y: -2163.0,
        },
        ScheduleData {
            enemy_id: 55,
            x: 35.0,
            y: -2160.0,
        },
        ScheduleData {
            enemy_id: 60,
            x: 160.0,
            y: -2160.0,
        },
        ScheduleData {
            enemy_id: 61,
            x: 165.0,
            y: -2163.0,
        },
        ScheduleData {
            enemy_id: 62,
            x: 170.0,
            y: -2166.0,
        },
        ScheduleData {
            enemy_id: 63,
            x: 175.0,
            y: -2169.0,
        },
        ScheduleData {
            enemy_id: 64,
            x: 180.0,
            y: -2172.0,
        },
        ScheduleData {
            enemy_id: 40,
            x: 100.0,
            y: -2181.0,
        },
        ScheduleData {
            enemy_id: 1,
            x: 100.0,
            y: -2313.0,
        },
        ScheduleData {
            enemy_id: 46,
            x: 70.0,
            y: -2084.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 70.0,
            y: -2158.0,
        },
        ScheduleData {
            enemy_id: 35,
            x: 130.0,
            y: -2158.0,
        },
        ScheduleData {
            enemy_id: 12,
            x: 200.0,
            y: -1105.0,
        },
    ],
} }