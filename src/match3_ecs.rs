mod hex_grid;
mod systems;

use macroquad::prelude::*;
use hecs::Entity;
use crate::{
    Context,
    match3_ecs::{
        hex_grid::*,
        consts::*,
    },
};


mod consts {
    use macroquad::prelude::Vec2;
    
    pub const PLAYER_BUBBLE_SPAWN: Vec2 = Vec2 { x: 100.0, y: 180.0 };
    pub const PLAYER_MISS_LIMIT: usize = 3;
    pub const BALL_SPEED: f32 = 6.0 * 60.0;
    pub const BUBBLE_POP_DELAY_FACTOR: f32 = 0.005;
    pub const BUBBLE_POP_DURATION: f32 = 0.15;
    pub const BUBBLE_POP_SCALE_INCREASE: f32 = 0.08 * 60.0;
    pub const BUBBLE_RADIUS: f32 = 8.0;
    pub const BUBBLE_DROP_VELOCITY: Vec2 = Vec2 { x: 0.0, y: 4.0 * 60.0 };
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
    player_miss_counter: usize, // Used to track launches that don't result in a match 3
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {        
        entities::spawn_player_bubble(ctx);
        
        // Spawn a bubble in all but last 4 rows
        let range = 0..(GRID_W * (GRID_H - 4)) as usize;
        let spawn_iter = range.map(|i| entities::spawn_bubble(ctx, GridPosition::from_index(i)));
    
        Self {
            state: State::PlayerInput,
            grid: HexGrid::from(spawn_iter),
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
                
                // Launch player bubble if input is pressed
                systems::launch_player_bubble(ctx);
                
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
                let match_3s = landed_positions
                    .iter()
                    .filter(|pos| systems::check_match_3(ctx, grid, **pos))
                    .count();
                    
                // If match3, reset miss counter and transition to PopBubbles state.
                // Otherwise spawn a new ball upon landing on grid.
                match (total_launches > 0, match_3s > 0) {
                    (true, true) => {
                        self.player_miss_counter = 0;
                        self.state = State::PopBubbles;
                    },                    
                    (true, false) => match grid.is_bottom_row_occupied() {
                        true => println!("gameover!"),
                        false => entities::spawn_player_bubble(ctx),
                    },
                    _ => (),
                }
                
                // Add miss count this frame to running total.
                self.player_miss_counter += total_launches - match_3s; 
            },
            
            State::PopBubbles => if systems::pop_bubbles(ctx, grid) {
                systems::drop_disconnected_bubbles(ctx, grid);
                entities::spawn_player_bubble(ctx);
                self.state = State::PlayerInput;
            },
            
            State::AddNewTopRow => if systems::push_down_bubbles(ctx) {
                systems::drop_disconnected_bubbles(ctx, grid);
                self.state = State::PlayerInput;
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
    
    pub struct BubbleId(pub usize);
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
    use macroquad::prelude::{ rand };
    use hecs::{ Entity };
    use crate::{
        draw::Sprite,
        Context,
    };
    use super::{
        consts::*,
        components::*,
    };
    
    fn rnd_bubble(ctx: &Context) -> (usize, Sprite) {
        let sprite_names = ctx.assets.get_sprite_names("match3");
        let i = rand::gen_range(3.0, sprite_names.len() as f32) as usize;
        
        (i, ctx.assets.get_sprite(sprite_names[i]))
    }
    
    pub fn spawn_bubble(ctx: &mut Context, grid_position: GridPosition) -> Entity {   
        let (id, sprite) = rnd_bubble(ctx);
    
        let bubble = (
            sprite,
            BubbleId(id),
            BubbleState::Idle,
            Position(grid_position.to_screen_position()),
            grid_position,
        );
        
        ctx.world.spawn(bubble)
    }
    
    pub fn spawn_player_bubble(ctx: &mut Context) {
        let (id, sprite) = rnd_bubble(ctx);
        
        let player_bubble = (
            sprite,
            BubbleId(id),
            BubbleState::Idle,
            Position(PLAYER_BUBBLE_SPAWN),
        );
        
        ctx.world.spawn(player_bubble);
    }
}