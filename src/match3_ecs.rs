mod hex_grid;
mod systems;

use macroquad::prelude::*;
use hecs::Entity;
use crate::{
    Context,
    SCREEN_RECT,
    draw::TextParams,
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
    GameOver,
}

pub struct Match3 {
    state: State,
    grid: HexGrid<Entity>,
    player_miss_counter: usize, // Used to track launches that don't result in a match 3
}

fn new_bubble_grid(ctx: &mut Context) -> HexGrid<Entity> {    
    let max_id = 5;
    
    let mut top_row = Vec::new();
    let gw = GRID_W as usize;
    let range_max = gw / 3;
    for _ in 0..GRID_W {
        let id = rand::gen_range(0.0, max_id as f32 + 1.0) as usize;
        let range = match top_row.len() + range_max > gw {
            true => gw - top_row.len(),
            false => rand::gen_range(1.0, range_max as f32) as usize,
        };
        top_row.extend((0..range).map(|_| id));
        if top_row.len() >= gw { break }
    }
    
    // Create a HexGrid of ids from top_row vec.
    // Then fill out the rest of the grid by 
    let mut id_grid = HexGrid::from(top_row.iter().map(|id| *id));    
    for y in 1..GRID_H {
        for x in 0..GRID_W {
            
        }
    }
    
    HexGrid::new()
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {        
        entities::spawn_player_bubble(ctx);
    
        Self {
            state: State::PlayerInput,
            grid: new_bubble_grid(ctx),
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
                systems::launch_player_bubble(ctx);
                systems::move_and_resolve_player_bubble(ctx, grid, landed_positions);
                systems::bounce_player_bubbles(ctx);
                systems::handle_player_ceiling_collisions(ctx, grid, landed_positions);
                systems::move_falling_bubbles(ctx);
                systems::remove_fallen_bubbles(ctx);
                
                // Upon player bubble landing on the grid, check for any match 3 and remove bubbles 
                // a part of the match 3. Count how many successful launches and misses this frame.
                let total_launches = landed_positions.len();
                let match_3s = landed_positions
                    .into_iter()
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
                        true => self.state = State::GameOver,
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
                self.state = match grid.is_clear() {
                    true => State::GameOver,
                    false => State::PlayerInput,
                };
            },
            
            State::AddNewTopRow => if systems::push_down_bubbles(ctx) {
                systems::drop_disconnected_bubbles(ctx, grid);
                self.state = match grid.is_bottom_row_occupied() {
                    true => State::GameOver,
                    false => State::PlayerInput,
                };
            },
            
            State::GameOver => {
                TextParams::new().draw("Game Over!", SCREEN_RECT.center(), None);
                if is_key_pressed(KeyCode::Space) {
                    return Some("Match3");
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
        let i = rand::gen_range(0.0, sprite_names.len() as f32) as usize;
        
        (i, ctx.assets.get_sprite(sprite_names[i]))
    }
    
    pub fn spawn_bubble(ctx: &mut Context, grid_pos: GridPosition, id: usize) -> Entity {
        let sprite_names = ctx.assets.get_sprite_names("match3");
        let sprite = ctx.assets.get_sprite(sprite_names[id]);
    
        let bubble = (
            sprite,
            BubbleId(id),
            BubbleState::Idle,
            Position(grid_pos.to_screen_position()),
            grid_pos,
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