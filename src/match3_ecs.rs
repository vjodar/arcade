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

/// Splits a grid row into discrete [start, end] ranges.
/// Used to fill grid row with contiguous runs of bubbles.
pub fn create_ranges() -> impl Iterator<Item=[usize; 2]> {
    let max_range = 3.0;
    let mut l = 0;
    let mut ranges = Vec::new();

    while l < GRID_W as usize {
        let l_f32 = l as f32;
        let r_min = l_f32 + 1.0;
        let r_max = (r_min + max_range).min(GRID_W as f32);
        let r = rand::gen_range(l_f32, r_max) as usize;
        ranges.push([l, r]);
        l = r + 1;
    }
    
    ranges.into_iter()
}

/// Returns a new grid of bubbles, with the last 3 rows empty.
fn new_bubble_grid(ctx: &mut Context) -> HexGrid<Entity> {    
    let max_id = 5;
    
    let ranges = create_ranges();
    let top_row_iter = ranges.flat_map(|[l, r]| {
        let id = rand::gen_range(0.0, max_id as f32 + 1.0) as usize;
        (l..=r).map(move |_| id)
    });
    
    let mut id_grid = HexGrid::from(top_row_iter);
    for y in 1..GRID_H - 3 {
        for [l, r] in create_ranges() {
            let id = match rand::gen_range(0.0, 3.0) < 2.0 {
                true => rand::gen_range(0.0, max_id as f32 + 1.0) as usize,
                false => {
                    let above_center_of_range = GridPosition((l + r) as i32 / 2, y - 1);
                    id_grid.get(above_center_of_range).unwrap()
                },
            };
            (l..=r).for_each(|x| id_grid.set(GridPosition(x as i32, y), id));
        }
    }
    
    let bubble_iter = id_grid.array
        .iter()
        .enumerate()
        .filter_map(|(i, id_opt)| id_opt.map(|id| {
            entities::spawn_bubble(ctx, GridPosition::from_index(i), id)
        }));
    HexGrid::from(bubble_iter)
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {
        let grid = new_bubble_grid(ctx);
        entities::spawn_player_bubble(ctx, &grid);
    
        Self {
            state: State::PlayerInput,
            grid,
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
                        false => entities::spawn_player_bubble(ctx, grid),
                    },
                    _ => (),
                }
                
                // Add miss count this frame to running total.
                self.player_miss_counter += total_launches - match_3s; 
            },
            
            State::PopBubbles => if systems::pop_bubbles(ctx, grid) {
                systems::drop_disconnected_bubbles(ctx, grid);
                entities::spawn_player_bubble(ctx, grid);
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
                systems::move_falling_bubbles(ctx);
                systems::remove_fallen_bubbles(ctx);
                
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
    use macroquad::prelude::rand;
    use hecs::{ Entity };
    use crate::{
        Context,
        match3_ecs::{
            consts::*,
            components::*,
            hex_grid::HexGrid,
        },
    };
    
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
    
    pub fn spawn_player_bubble(ctx: &mut Context, grid: &HexGrid<Entity>) {
        let id = {
            let visible_bubbles = grid.get_bottom_visible_items();            
            let select_i = rand::gen_range(0.0, visible_bubbles.len() as f32 + 1.0) as usize;
            let e_id = visible_bubbles[select_i];
            let BubbleId(b_id) = ctx.world.query_one_mut::<&BubbleId>(e_id)
                .expect(&format!("{:?}", std::backtrace::Backtrace::capture()));
            *b_id
        };
        
        let sprite_names = ctx.assets.get_sprite_names("match3");
        let sprite = ctx.assets.get_sprite(sprite_names[id]);
        
        let player_bubble = (
            sprite,
            BubbleId(id),
            BubbleState::Idle,
            Position(PLAYER_BUBBLE_SPAWN),
        );
        
        ctx.world.spawn(player_bubble);
    }
}