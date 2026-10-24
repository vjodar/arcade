mod consts;
mod levels;
mod collision;
mod components;
mod entities;
mod systems;
mod drop_rate;

use hecs::Entity;
use crate::{ 
    Context, draw::draw_buffer::Text, physics, utils::Timer,
};
use consts::*;
use drop_rate::DropRate;
use levels::Levels;

pub type PhysicsWorld = physics::PhysicsWorld<Entity, collision::CollisionType>;

enum State {
    Title,
    Init,
    SpawnPaddle(Timer),
    Play,
    DeathPause(Timer),
    LevelTransition(Timer, &'static str),
    GameOver {
        msg: Text,
        final_score: Text,
        levels_completed: Text,
    },
}

impl State {
    fn spawn_paddle() -> Self {
        Self::SpawnPaddle(SPAWN_PADDLE_TIMER)
    }
    
    fn death_pause() -> Self {
        Self::DeathPause(DEATH_PAUSE_TIMER)
    }
    
    fn level_transition(lvl: &'static str) -> Self {
        Self::LevelTransition(LEVEL_TRANSITION_PAUSE_TIMER, lvl)
    }
    
    fn game_over(final_score: i32, levels: &Levels) -> Self {
        let lvls = levels.levels_completed();
        
        Self::GameOver {
            msg: Text::Str("Game Over!"),
            final_score: Text::string(format!("Score: {final_score}")),
            levels_completed: Text::string(format!("Levels Completed: {lvls}")),
        }
    }
}

pub struct Breakout {
    levels: Levels,
    state: State,
    physics_world: PhysicsWorld,
    ball_speed_modifier: f32,
    powerup_display_stack: Vec<Entity>,
    enemy_spawn_timer: Timer,
    drop_rate: DropRate,
}

impl Breakout {
	pub fn new(ctx: &mut Context) -> Self {        
        entities::spawn_default_title_screen_entities(ctx, "Breakout", "instructions_breakout");    
        
		Self { 
            levels: Levels::new(),
            state: State::Title,
            physics_world: PhysicsWorld::new(), 
            ball_speed_modifier: 1.0,
            powerup_display_stack: Vec::new(),
            enemy_spawn_timer: Timer::new(ENEMY_SPAWN_TIMER_INTERVAL, true),
            drop_rate: DropRate::default(),
        }
	}
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
        let update_res = systems::update(self, ctx);        
        systems::draw(self, ctx);

        update_res
	}
}