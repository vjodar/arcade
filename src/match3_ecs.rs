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
                    // systems::drop_disconnected_bubbles(ctx, grid);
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
            
            State::PopBubbles => {
                // Wait for delay duration to elapse before popping bubbles 
                systems::update_pop_delay_timers(ctx);
                
                // Pop bubble by increasing its scale
                systems::update_popping_bubble_scale(ctx);
                
                // Once pop duration is complete, remove bubble from game.
                systems::update_pop_duration_timers(ctx, grid);
                
                if systems::no_more_popping_bubbles(ctx) {
                    systems::drop_disconnected_bubbles(ctx, grid);
                    self.state = State::PlayerInput;
                }
            },
            
            State::AddNewTopRow => {
                systems::update_push_down_bubbles(ctx);
                if systems::no_more_push_down_bubbles(ctx) {                    
                    systems::drop_disconnected_bubbles(ctx, grid);
                    self.state = State::PlayerInput;
                }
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
    
    pub struct Bubble;
    pub struct Player;
    pub struct Idle;
    pub struct Scale(pub f32);
    pub struct Move(pub Vec2);
    pub struct Fall(pub Vec2);
    pub struct PopDelay(pub Timer);
    pub struct Pop(pub Timer);
    pub struct PushDown(pub Timer, pub Vec2);
}

mod entities {
    use macroquad::prelude::{ Color, rand, vec2 };
    use hecs::{ CommandBuffer, Entity };
    use crate::{
        Context,
        utils::Timer,
    };
    use super::{
        HexGrid,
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
            Bubble,
            Scale(BUBBLE_DEFAULT_SCALE),
            Position(grid_position.to_screen_position()),
            grid_position,
            rnd_color(),
        );
        
        ctx.world.spawn(bubble)
    }
    
    pub fn spawn_player_bubble(ctx: &mut Context) {
        let player_bubble = (
            Bubble,
            Scale(BUBBLE_DEFAULT_SCALE),
            Player,
            Position(vec2(100.0, 190.0)),
            Idle,
            rnd_color(),
        );
        
        ctx.world.spawn(player_bubble);
    }
    
    /// Converts a Player Bubble entity to a Bubble on the Grid at given position.
    /// Updates the Grid with the newly placed Bubble.
    pub fn to_grid_bubble(
        cmd: &mut CommandBuffer, 
        id: Entity, 
        grid: &mut HexGrid<Entity>, 
        grid_pos: GridPosition
    ) {
        let screen_position = Position(grid_pos.to_screen_position());
        cmd.remove::<(Player, Move)>(id);
        cmd.insert(id, (screen_position, grid_pos));
        grid.set(grid_pos, id);
    }
    
    /// Converts a Grid Bubble to a bubble falling down, removes bubble from grid
    pub fn to_falling_bubble(
        cmd: &mut CommandBuffer, 
        id: Entity, 
        grid: &mut HexGrid<Entity>,
        grid_pos: GridPosition
    ) {
        cmd.remove_one::<GridPosition>(id);
        cmd.insert_one(id, Fall(BUBBLE_DROP_VELOCITY));
        grid.remove(grid_pos);
    }
    
    /// Converts an Idle Grid Bubble to a bubble waiting to pop
    pub fn to_pop_delay_bubble(cmd: &mut CommandBuffer, id: Entity, pop_delay: f32) {
        cmd.remove_one::<Idle>(id);
        cmd.insert_one(id, PopDelay(Timer::new(pop_delay, true)));
    }
    
    /// Converts a bubble waiting to pop to a bubble currently being popped
    pub fn to_popping_bubble(cmd: &mut CommandBuffer, id: Entity) {
        cmd.remove_one::<PopDelay>(id);
        cmd.insert_one(id, Pop(Timer::new(BUBBLE_POP_DURATION, true)));
    }
    
    /// Converts an Idle bubble to PushDown state 
    pub fn to_push_down_bubble(
        cmd: &mut CommandBuffer, 
        id: Entity, 
        delay: f32,
        target_pos: Vec2,
    ) {
        cmd.remove_one::<Idle>(id);
        cmd.insert_one(id, PushDown(Timer::new(delay, true), target_pos));
    }
    
    /// Converts a PushDown Bubble to Idle state 
    pub fn to_idle_bubble(cmd: &mut CommandBuffer, id: Entity) {
        cmd.remove_one::<PushDown>(id);
        cmd.insert_one(id, Idle);
    }
    
    /// Removes Bubble from World and Grid.
    pub fn remove_bubble(
        cmd: &mut CommandBuffer, 
        grid_pos: GridPosition, 
        grid: &mut HexGrid<Entity>,
    ) {
        let id = grid.take(grid_pos).unwrap();
        cmd.despawn(id);
    }
}