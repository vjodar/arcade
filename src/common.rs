//! Common components and systems shared among different entities/games.

use macroquad::prelude::*;
use crate::{context::Context, draw::Sprite};

// Components
pub struct Position(pub Vec2);
pub struct Velocity(pub Vec2);

// Systems
pub fn apply_velocity(ctx: &mut Context) {
    let dt = get_frame_time();

    ctx.world 
        .query_mut::<(&mut Position, &Velocity)>()
        .into_iter()
        .for_each(|(Position(pos), &Velocity(vel))| *pos += vel * dt);
}

pub fn update_sprites(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut Sprite>()
        .into_iter()
        .for_each(Sprite::update);
}