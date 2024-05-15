use crate::{
	shmup::bullet::Class::*,
	shmup_construction_kit::emitter_editor::{
		EmitterData,
		Aim::*,
		BulletSplit::*,
	},
};

pub const DEFINITIONS: [EmitterData; 5] = [
    EmitterData {
        aim: Angle(
            -1.5707964,
        ),
        shot_count: 3,
        shot_interval: 0.25,
        loop_interval: 1.0,
        sweep_angle: 0.0,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 60.0,
        bullet_split: None,
        bullet_class: Player,
    },
    EmitterData {
        aim: Target,
        shot_count: 15,
        shot_interval: 0.0,
        loop_interval: 1.0,
        sweep_angle: 1.5707964,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 60.0,
        bullet_split: Circle {
            count: 9,
            radius: 30.0,
        },
        bullet_class: Enemy,
    },
    EmitterData {
        aim: Target,
        shot_count: 3,
        shot_interval: 0.1,
        loop_interval: 1.0,
        sweep_angle: 3.1415927,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 120.0,
        bullet_split: Burst {
            count: 20,
            radius: 30.0,
        },
        bullet_class: Enemy,
    },
    EmitterData {
        aim: Target,
        shot_count: 10,
        shot_interval: 0.1,
        loop_interval: 0.5,
        sweep_angle: 0.0,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 120.0,
        bullet_split: Spread {
            count: 6,
            angle: 3.1415927,
        },
        bullet_class: Enemy,
    },
    EmitterData {
        aim: Target,
        shot_count: 10,
        shot_interval: 0.0,
        loop_interval: 0.5,
        sweep_angle: 3.1415927,
        bullet_texture: "shmup_bullet_small",
        bullet_speed: 120.0,
        bullet_split: None,
        bullet_class: Enemy,
    },
];