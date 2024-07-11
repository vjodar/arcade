use macroquad::prelude::{ Vec2, vec2, Rect };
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
    Loop {
        jump_i: usize,      // Index in sequence of action to jump to 
        count: Option<u8>,  // How many times to loop (None for infinite)
    }
}

#[derive(Debug, Clone, Default)]
pub struct AiData {
    pub sequence: Vec<AiAction>,
}

impl AiData {
    pub fn new() -> Self {
        Self {
            sequence: vec![AiAction::PauseMovement(1.0)],
        }
    }
}

pub enum AiState {
    MoveToDestination(MovementPattern),
    PauseMovement(Timer),
    FireBulletPattern(usize),
    StopFiring,
    Loop(usize, Option<u8>),
    Complete,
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
            AiAction::Loop { jump_i, count } => AiState::Loop(*jump_i, *count),
        }
    }
}

struct LoopData {
    loop_i: usize,      // Where in sequence loop originates
    count: Option<u8>,  // Remaining amount of loops (None for infinite)
}

pub struct Ai {
    pub state: AiState,
    sequence: Vec<AiAction>,
    current_i: usize,
    bullet_pattern: Option<BulletPattern>,
    spawn_position: Vec2,
    loop_stack: Vec<LoopData>,
}

impl Ai {
    pub fn new(id: usize, spawn: Vec2, definitions: &ShmupDefinitions) -> Self {
        let sequence: Vec<_> = definitions.ai_data[id].sequence.clone();
        let current_i = 0;
        let state = sequence.get(current_i).map(|a| AiState::from(a, spawn, spawn)).unwrap();
        
        Self {
            sequence,
            current_i,
            state,
            bullet_pattern: None,
            spawn_position: spawn,
            loop_stack: Vec::new(),
        }
    }
    
    pub fn update(
        &mut self, 
        body: &mut Rect, 
        player_position: Vec2,
        definitions: &ShmupDefinitions,
        bullets_vec: &mut Vec<Bullet>
    ) {
        let current_position = body.center();
        
        if let Some(ref mut b_pattern) = self.bullet_pattern {
            b_pattern.update(&current_position, &player_position, bullets_vec);
        }
        
        match self.state {
            AiState::MoveToDestination(ref mut m_pattern) => {
                match m_pattern.update(current_position) {
                    Some(pos) => body.move_to(pos - body.size() * 0.5),
                    None => self.state = self.get_next_state(current_position, None),
                }
            },
            AiState::PauseMovement(ref mut timer) => { 
                if let TimerResult::Elapsed = timer.update() { 
                    self.state = self.get_next_state(current_position, None);
                }
            },
            AiState::FireBulletPattern(pattern_id) => { 
                self.bullet_pattern = Some(BulletPattern::new(pattern_id, definitions));
                self.state = self.get_next_state(current_position, None);
            },
            AiState::StopFiring => { 
                self.bullet_pattern = None;
                self.state = self.get_next_state(current_position, None);
            },
            AiState::Loop(jump_i, count) => {
                let mut start_new_loop = false;
                let mut finished_loop = false;
                let mut next_i = Some(jump_i);
                
                match self.loop_stack.last_mut() {
                    None => start_new_loop = true,
                    Some(loop_data) => match loop_data.loop_i == self.current_i {
                        false => start_new_loop = true, // New 'inner' loop
                        true => if let Some(ref mut count) = loop_data.count {
                            match *count == 0 {
                                false => *count -= 1, 
                                true => finished_loop = true,
                            }
                        }
                    }
                };
                
                if start_new_loop {
                    self.loop_stack.push(LoopData { loop_i: self.current_i, count });
                } else if finished_loop {
                    self.loop_stack.pop();
                    next_i = None;
                }
                self.state = self.get_next_state(current_position, next_i);
            },
            AiState::Complete => (),
        }
    }
    
    fn get_next_state(&mut self, current_position: Vec2, next_i: Option<usize>) -> AiState {
        self.current_i = next_i.unwrap_or(self.current_i + 1);
        match self.sequence.get(self.current_i) {
            None => AiState::Complete,
            Some(a) => AiState::from(a, self.spawn_position, current_position),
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