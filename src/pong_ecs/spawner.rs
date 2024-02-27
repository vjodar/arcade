use crate::pong_ecs::{
	components::*,
	Entity,
};

// The spawner is an entity responsible for spawning new balls every 10 seconds.
pub fn new_spawner() -> Entity {
	return Entity {
		spawner: Some(Spawner),
		timer: Some(Timer {
			current: 0.0,
			limit: 10.0,
		}),
		..Default::default()
	}
}