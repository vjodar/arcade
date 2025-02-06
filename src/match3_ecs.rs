mod hex_grid;
mod systems;

use macroquad::prelude::*;
use hecs::Entity;
use crate::{
    Context,
    utils::{ Timer, TimerResult },
    match3_ecs::{
        hex_grid::*,
        consts::*,
    },
};


mod consts {
    use macroquad::prelude::Vec2;
    
    pub const PLAYER_MISS_LIMIT: usize = 3;
    pub const BALL_SPEED: f32 = 4.0 * 60.0;
    pub const BUBBLE_POP_SCALE_INCREASE: f32 = 0.1 * 60.0;
    pub const BUBBLE_POP_DELAY_FACTOR: f32 = 0.005;
    pub const BUBBLE_RADIUS: f32 = 7.5;
    pub const BUBBLE_DEFAULT_SCALE: f32 = 1.0;
    pub const BUBBLE_DROP_VELOCITY: Vec2 = Vec2 { x: 0.0, y: 4.0 * 60.0 };
    pub const BUBBLE_POP_DURATION: f32 = 0.1;
    pub const PLAYER_LAUNCH_RESPAWN: f32 = 0.5;
    pub const BUBBLE_PUSH_SPEED: f32 = 1.0 * 60.0;
    pub const BUBBLE_PUSH_DOWN_DELAY_FACTOR: f32 = 0.08;
}

enum State {
    PlayerInput,
    PopBubbles,
    AddNewTopRow,
}

pub struct Match3 {
    state: State,
    grid: HexGrid<Entity>,
    player_bubble_spawn_timer: Timer,   // Time between launching a bubble and another respawning
    player_miss_counter: usize,         // Used to track launches that don't result in a match 3
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {     
        let mut grid = HexGrid::new();
        for i in 0..70 {
            // if i % 12 != 0 { continue }
            let grid_position = GridPosition::from_index(i);
            let bubble = entities::spawn_bubble(ctx, grid_position);
            grid.set(grid_position, bubble);
        }
        
        entities::spawn_player_bubble(ctx);
    
        Self {
            state: State::PlayerInput,
            grid,
            player_bubble_spawn_timer: Timer::new(PLAYER_LAUNCH_RESPAWN, false),
            player_miss_counter: 0,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {        
        let grid = &mut self.grid;
        
        match self.state {
            State::PlayerInput => {
                let mut player_bubble_grid_positions = Vec::new();
                let landed_positions = &mut player_bubble_grid_positions;
                
                // Add new top row if player consecutive miss limit is exceeded.
                if self.player_miss_counter >= PLAYER_MISS_LIMIT {
                    systems::add_new_top_row(ctx, grid); 
                    self.player_miss_counter = 0;
                    self.state = State::AddNewTopRow;
                }
                
                // Launch player bubble if input is pressed, start timer to spawn another bubble.
                if systems::launch_player_bubble(ctx) 
                && !self.player_bubble_spawn_timer.is_running() 
                {
                    self.player_bubble_spawn_timer.restart();
                }
                
                // Update player bubble position, land on grid upon collision with grid bubble.
                systems::move_and_resolve_player_bubble(ctx, grid, landed_positions);
                
                // Ricochet ball off side walls 
                systems::bounce_player_bubbles(ctx);
                
                // Land on closest topmost row upon colliding with ceiling.
                systems::handle_player_ceiling_collisions(ctx, grid, landed_positions);
                
                // Update falling bubbles' position
                systems::move_falling_bubbles(ctx);
                
                // Despawn fallen bubbles once offscreen.
                systems::remove_fallen_bubbles(ctx);
                
                // Upon player bubble landing on the grid, check for any match 3 and remove bubbles 
                // a part of the match 3. Count how many successful launches and misses this frame.
                let total_launches = landed_positions.len();
                let successful_launches = landed_positions
                    .iter()
                    .filter(|pos| systems::check_match_3(ctx, grid, **pos))
                    .count();
                    
                // Upon a match 3, check for and drop all disconnected bubbles. Reset miss counter.
                // Add miss count this frame to running total.
                if successful_launches > 0 {
                    self.state = State::PopBubbles;
                    self.player_miss_counter = 0;
                }
                self.player_miss_counter += total_launches - successful_launches;
                
                // Spawn new player bubble when timer elapses
                if let TimerResult::Elapsed = self.player_bubble_spawn_timer.update() {
                    entities::spawn_player_bubble(ctx);
                    self.player_bubble_spawn_timer.stop();
                }                
            },
            
            State::PopBubbles => match systems::pop_bubbles(ctx, grid) {
                true => {
                    systems::drop_disconnected_bubbles(ctx, grid);
                    self.state = State::PlayerInput;
                },
                false => (),
            },
            
            State::AddNewTopRow => match systems::push_down_bubbles(ctx) {
                true => {
                    systems::drop_disconnected_bubbles(ctx, grid);
                    self.state = State::PlayerInput;
                },
                false => (),
            },
        }
        
        systems::draw_bubbles(ctx);
        
        // self.grid._debug_draw();
        
        ctx.command_buffer.run_on(&mut ctx.world);
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod components {
    pub use macroquad::prelude::*;
    pub use crate::{
        utils::Timer,
        common::{ Position },
        match3_ecs::{
            hex_grid::GridPosition,
        },
    };
    
    pub struct Scale(pub f32);    
    pub enum BubbleState {
        Idle,
        Move(Vec2),
        Fall(Vec2),
        Pop {
            delay: Timer,
            duration: Timer,
        },
        PushDown {
            delay: Timer,
            target: Vec2,
        },
    }
}

mod entities {
    use macroquad::prelude::{ Color, rand, vec2 };
    use hecs::{ Entity };
    use crate::{
        Context,
    };
    use super::{
        consts::*,
        components::*,
    };
    
    fn rnd_color() -> Color {
        // let colors = [WHITE, RED, BLUE, GREEN, YELLOW, PURPLE];
        // let colors = [WHITE, RED, BLUE, GREEN, YELLOW];
        let colors = [WHITE, RED, BLUE];
        colors[rand::gen_range(0.0, colors.len() as f32) as usize]
    }
    
    pub fn spawn_bubble(ctx: &mut Context, grid_position: GridPosition) -> Entity {        
        let bubble = (
            BubbleState::Idle,
            Scale(BUBBLE_DEFAULT_SCALE),
            Position(grid_position.to_screen_position()),
            grid_position,
            rnd_color(),
        );
        
        ctx.world.spawn(bubble)
    }
    
    pub fn spawn_player_bubble(ctx: &mut Context) {
        let player_bubble = (
            BubbleState::Idle,
            Scale(BUBBLE_DEFAULT_SCALE),
            Position(vec2(100.0, 190.0)),
            rnd_color(),
        );
        
        ctx.world.spawn(player_bubble);
    }
}