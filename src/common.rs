//! Common components and systems shared among different entities/games.

use macroquad::prelude::*;
use crate::assets::Sprite;
use hecs::World;

// Components
pub struct Position(pub Vec2);
pub struct Velocity(pub Vec2);
pub struct Acceleration(pub Vec2);

pub enum DrawType {
    Rectangle(f32, f32, Color),
    Circle(f32, Color),
    Sprite(Sprite),
}

/// Entities with a Drawable and Position component will be automatically drawn at the end of frame
pub struct Drawable {
    pub draw_type: DrawType,
    pub position_offset: Vec2,
    pub draw_order: DrawOrder,
}

/// Sub-component of Drawable used to sort draw calls in the DrawBuffer.
/// First u32 is what layer entity belongs to, second is the order within it's layer.
#[derive(Debug, Copy, Clone)]
pub struct DrawOrder(pub u32, pub u32);

// Systems
pub fn apply_velocity(world: &mut World) {
    let query = world.query_mut::<(&mut Position, &Velocity)>();
    for (_, (Position(ref mut pos), Velocity(ref vel))) in query {
        *pos += *vel * get_frame_time();
    }
}

pub fn apply_acceleration(world: &mut World) {
    let query = world.query_mut::<(&mut Velocity, &Acceleration)>();
    for (_, (Velocity(ref mut vel), Acceleration(ref acc))) in query {
        *vel += *acc * get_frame_time();
    }
}