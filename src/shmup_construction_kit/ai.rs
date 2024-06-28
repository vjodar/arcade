use macroquad::prelude::{ Vec2, vec2 };
use crate::{
    utils::{ Timer, TimerResult },
    shmup_construction_kit::{
        ShmupDefinitions,
        movement_pattern::MovementPattern,
        bullet::Bullet,
        bullet_pattern::BulletPattern,
    }
};

#[derive(Debug, Clone, Copy)]
pub enum AiAction {
    MoveToDestination {
        destination: (f32, f32),            // Position to move to 
        curve_handle: Option<(f32, f32)>,   // Bezier curve handle (None for Linear movement)
        movespeed: f32,                     // Movement speed
    },
    PauseMovement(f32), 
    FireBulletPattern(usize),
    StopFiring,
    // LoopAction {
        // action_i: usize,        // Index in sequence of actions to jump to 
        // loop_count: Option<u8>, // How many times to loop (None for infinite)
    // }
}

#[derive(Debug, Clone, Default)]
pub struct AiData {
    pub sequence: [Option<AiAction>; Self::MAX_ACTION_COUNT],
}

impl AiData {
    const MAX_ACTION_COUNT: usize = 10;
}

enum AiState {
    MoveToDestination(MovementPattern),
    PauseMovement(Timer),
    FireBulletPattern(usize),
    StopFiring,
}

impl AiState {
    fn from(action: &AiAction, spawn_position: Vec2, current_position: Vec2) -> Self {
        match action {
            AiAction::MoveToDestination { destination, curve_handle, movespeed } => {
                let (dest_x, dest_y) = *destination;
                let (start, end) = (current_position, spawn_position + vec2(dest_x, dest_y));
                let handle = curve_handle.map(|(x, y)| spawn_position + vec2(x, y));
                AiState::MoveToDestination(MovementPattern::new(start, end, handle, *movespeed))
            },
            AiAction::PauseMovement(t) => AiState::PauseMovement(Timer::new(*t, true)),
            AiAction::FireBulletPattern(pattern_id) => AiState::FireBulletPattern(*pattern_id),
            AiAction::StopFiring => AiState::StopFiring,
        }
    }
}

pub struct Ai {
    sequence: Vec<AiAction>,
    current_i: usize,
    state: Option<AiState>,
    bullet_pattern: Option<BulletPattern>,
    spawn_position: Vec2,
}

impl Ai {
    pub fn new(id: usize, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let sequence: Vec<_> = definitions.ai_data[id].sequence.iter().filter_map(|a| *a).collect();
        let current_i = 0;
        let state = sequence.get(current_i).map(|a| AiState::from(a, spawn, spawn));
        
        Self {
            sequence,
            current_i,
            state,
            bullet_pattern: None,
            spawn_position: spawn,
        }
    }
    
    pub fn update(
        &mut self, 
        current_position: Vec2, 
        player_position: Vec2,
        definitions: &ShmupDefinitions,
        bullets_vec: &mut Vec<Bullet>
    ) -> Option<Vec2> {
        if let Some(ref mut b_pattern) = self.bullet_pattern {
            b_pattern.update(&current_position, &player_position, bullets_vec);
        }
        
        // Continue through sequence until next action.
        while self.state.is_none() { 
            self.current_i += 1; 
            
            // AI complete, just return None. Might change to a AiState::Complete later
            if self.current_i >= self.sequence.len() { return None }
            
            self.state = self.sequence
                .get(self.current_i)
                .map(|a| AiState::from(a, self.spawn_position, current_position));
        }
        
        match self.state.as_mut().unwrap() {
            AiState::MoveToDestination(ref mut m_pattern) => { 
                let new_state = m_pattern.update(current_position);
                if new_state.is_none() {
                    self.state = None;
                }
                new_state
            },
            AiState::PauseMovement(timer) => { 
                if let TimerResult::Elapsed = timer.update() { 
                    self.state = None;
                }
                None 
            },
            AiState::FireBulletPattern(pattern_id) => { 
                self.bullet_pattern = Some(BulletPattern::new(*pattern_id, definitions));
                self.state = None;
                None
            }
            AiState::StopFiring => { 
                self.bullet_pattern = None;
                self.state = None;
                None 
            }
        }
    }

    // Returns a vec of lines representing all movement patterns in AI (for drawing in ShmupConstructionKit)
    pub fn movement_lines(&self) -> Vec<(Vec2, Vec2)> {
        let spawn = self.spawn_position;
        let mut current = spawn;
        let mut prev_point = spawn;
        let mut lines = Vec::new();
            
        for action in self.sequence.iter() {
            if let AiState::MoveToDestination(pattern) = AiState::from(action, spawn, current) {
                for next_point in pattern.points {
                    lines.push((prev_point, next_point));
                    prev_point = next_point;
                }
                let (_, last_in_pattern) = lines.last().unwrap();
                current = *last_in_pattern;
            }
        }
        
        lines
    }
}