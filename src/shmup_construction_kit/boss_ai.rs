use macroquad::prelude::Vec2;
use crate::shmup_construction_kit::{
	ShmupDefinitions,
	bullet_pattern::BulletPattern,
	movement_pattern:: MovementPattern,
};

// Boss AI is composed of a list of movement and bullet pattern pairs.
// AI cycles are determined by movement patterns as bullet patterns loop. Once a movement
// Pattern is complete, there will be a breif delay before the next AI Pair begins.
pub struct BossAi {
	open: Vec<(MovementPattern, BulletPattern)>,
	closed: Vec<(MovementPattern, BulletPattern)>,
	current: (MovementPattern, BulletPattern),
}

impl BossAi {	
	pub fn new(data: &[(usize, usize)], spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
		let mut ai_pairs = data.iter().rev().map(|&(m_id, b_id)| (
			MovementPattern::new(m_id, spawn, definitions),
			BulletPattern::new(b_id, definitions),	
		));
		let current = ai_pairs.next().unwrap();
		let open: Vec<_> = ai_pairs.collect();
		let closed = Vec::with_capacity(open.len());
		
		Self {
			open,
			closed,
			current,
		}
	}
	
	// pub fn update(&mut self)
}