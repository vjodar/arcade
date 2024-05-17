use crate::shmup_construction_kit::bullet_pattern_editor::*;

pub const DEFINITIONS: [[Option<EmitterEntry>; 5]; 3] = [
    [
        Some(
            EmitterEntry {
                id: 0,
                x: 0.0,
                y: 0.0,
                start_time: 0.0,
            },
        ),
        Some(
            EmitterEntry {
                id: 1,
                x: -100.0,
                y: -100.0,
                start_time: 1.0,
            },
        ),
        Some(
            EmitterEntry {
                id: 2,
                x: 100.0,
                y: 100.0,
                start_time: 2.0,
            },
        ),
        None,
        None,
    ],
    [
        Some(
            EmitterEntry {
                id: 0,
                x: 0.0,
                y: 0.0,
                start_time: 0.0,
            },
        ),
        Some(
            EmitterEntry {
                id: 3,
                x: -100.0,
                y: -100.0,
                start_time: 1.0,
            },
        ),
        Some(
            EmitterEntry {
                id: 4,
                x: 100.0,
                y: 100.0,
                start_time: 2.0,
            },
        ),
        None,
        None,
    ],
    [
        Some(
            EmitterEntry {
                id: 0,
                x: 0.0,
                y: 0.0,
                start_time: 0.0,
            },
        ),
        None,
        None,
        None,
        None,
    ],
];