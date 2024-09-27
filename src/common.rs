//! Common components and systems shared among different entities/games.

use macroquad::prelude::*;
use crate::context::Context;

// Components
pub struct Position(pub Vec2);
pub struct Hitbox(pub Rect);
pub struct Velocity(pub Vec2);
// pub struct Acceleration(pub Vec2);

// Systems
pub fn apply_velocity(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut Position, &Velocity)>();
    for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
        *pos += *vel * get_frame_time();
    }
}

// pub fn apply_acceleration(world: &mut World) {
    // let query = world.query_mut::<(&mut Velocity, &Acceleration)>();
    // for (_, (Velocity(ref mut vel), Acceleration(ref acc))) in query {
        // *vel += *acc * get_frame_time();
    // }
// }