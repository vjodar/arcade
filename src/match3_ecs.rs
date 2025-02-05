mod hex_grid;

use macroquad::prelude::*;
use hecs::Entity;
use crate::{
    Context,
    utils::{ Timer, TimerResult },
    match3_ecs::{
        hex_grid::*,
    },
};

const PLAYER_MISS_LIMIT: usize = 3;

struct State {
    PlayerInput,
    PopBubbles,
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
            player_bubble_spawn_timer: Timer::new(1.0, false),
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
                    systems::drop_disconnected_bubbles(ctx, grid);  
                    self.player_miss_counter = 0;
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
                
            }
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
        common::{ Position },
        match3_ecs::{
            hex_grid::GridPosition,
        },
    };
    
    pub struct Bubble;
    pub struct Player;
    pub struct Idle;
    pub struct Scale(f32);
    pub struct Move(pub Vec2);
    pub struct Fall(pub Vec2);
    
    pub struct Pop {
        pub delay: Timer,
    }
}

mod entities {
    use macroquad::prelude::{ Color, rand, vec2 };
    use hecs::{ CommandBuffer, Entity };
    use crate::{
        Context,        
    };
    use super::{
        HexGrid,
        components::*,
    };
    
    pub const BUBBLE_RADIUS: f32 = 7.5;
    const BUBBLE_DEFAULT_SCALE: f32 = 1.0;
    const BUBBLE_DROP_VELOCITY: Vec2 = Vec2 { x: 0.0, y: 4.0 * 60.0 };
    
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
    
    /// Converts a Grid Bubble to a bubble being popped
    pub fn to_popping_bubble(cmd: &mut CommandBuffer, id: Entity, pop_delay: f32) {
        cmd.remove_one::<Idle>(id);
        let delay = Timer::new(pop_delay);
        cmd.insert_one(id, Pop { delay })
    }
}

mod systems {
    use std::collections::HashSet;
    use macroquad::prelude::{
        is_mouse_button_pressed,
        MouseButton,
        vec2,
        get_frame_time,
    };
    use hecs::Entity;
    use crate::{
        SCREEN_RECT,
        Context,
        get_virtual_mouse,
        collision,
        match3_ecs::{
            GRID_W,
            HexGrid,
            entities,
            entities::*,
            components::*,
        },
    };
    
    const BALL_SPEED: f32 = 4.0 * 60.0;
    
    pub fn draw_bubbles(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Scale, &Position, &Color)>().with::<&Bubble>();
        for (_, (Scale(s), Position(pos), color)) in query {
            macroquad::prelude::draw_circle(pos.x, pos.y, BUBBLE_RADIUS * *s, *color, None);
        }
    }
    
    pub fn launch_player_bubble(ctx: &mut Context) -> bool {
        if !is_mouse_button_pressed(MouseButton::Left) { return false }        
        
        let query = ctx.world.query_mut::<&Position>().with::<(&Player, &Idle)>();
        for (id, Position(ref pos)) in query {
            let (mx, my) = get_virtual_mouse();
            let vel = (vec2(mx, my) - *pos).normalize() * BALL_SPEED;
            
            ctx.command_buffer.remove_one::<Idle>(id);
            ctx.command_buffer.insert_one(id, Move(vel));
        }
        
        true
    }
    
    /// Place player bubble in nearest open grid position surrounding the grid bubble 
    /// it collided with, if any. Otherwise just move player bubble according to it's velocity.
    pub fn move_and_resolve_player_bubble(
        ctx: &mut Context, 
        grid: &mut HexGrid<Entity>, 
        landed_positions: &mut Vec<GridPosition>) 
    {
        let grid_bubbles: Vec<_> = ctx.world
            .query_mut::<(&Position, &GridPosition)>()
            .with::<&Bubble>()
            .into_iter()
            .map(|(_, (Position(pos), g_pos))| (Circle::new(pos.x, pos.y, BUBBLE_RADIUS), *g_pos))
            .collect();
        
        let query = ctx.world.query_mut::<(&mut Move, &mut Position)>().with::<&Player>();
        for (id, (Move(ref mut vel), Position(ref mut pos))) in query {
            let player = Circle::new(pos.x, pos.y, BUBBLE_RADIUS);
            let dest = *pos + *vel * get_frame_time();
            
            let others = grid_bubbles.iter().map(|(c, _)| *c);
            let result = match collision::resolve_circle(&player, dest, others) {
                Some(r) => r,
                None => {
                    *pos = dest;
                    continue;
                },
            };
            
            let pos = result.position;
            let (_, grid_pos) = grid_bubbles[result.index];
            let neareset_grid_pos = grid.get_nearest_open_adjacent(grid_pos, pos).unwrap();
            entities::to_grid_bubble(&mut ctx.command_buffer, id, grid, neareset_grid_pos);
            landed_positions.push(neareset_grid_pos);
        }
    }
    
    pub fn bounce_player_bubbles(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&mut Move, &mut Position)>().with::<&Player>();
        for (_, (Move(ref mut vel), Position(ref mut pos))) in query {
            let dl = pos.x - BUBBLE_RADIUS;
            let dr = pos.x + BUBBLE_RADIUS - SCREEN_RECT.right();
            if dl < 0.0 {
                pos.x -= dl;
                vel.x *= -1.0;
            } else if dr > 0.0 {
                pos.x -= dr;
                vel.x *= -1.0;
            }
        }
    }
    
    /// If player bubble contacts ceiling, place it on nearest open grid position in top row.
    pub fn handle_player_ceiling_collisions(
        ctx: &mut Context, 
        grid: &mut HexGrid<Entity>,
        landed_positions: &mut Vec<GridPosition>,
    ) {
        let query = ctx.world.query_mut::<&mut Position>().with::<&Player>();
        for (id, Position(ref mut pos)) in query {
            let dt = pos.y - BUBBLE_RADIUS;
            if dt < 0.0 {                
                let grid_pos = grid.get_nearest_open_top_row(*pos - dt).unwrap();
                entities::to_grid_bubble(&mut ctx.command_buffer, id, grid, grid_pos);
                landed_positions.push(grid_pos);
            }
        }        
    }
    
    
    /// Checks for any and all match 3+ on the board, and removes the grid bubbles involved.
    /// Returns true if at least one match 3+ was found.
    pub fn check_match_3(
        ctx: &mut Context, 
        grid: &mut HexGrid<Entity>, 
        start_pos: GridPosition,
    ) -> bool {
        let start_bubble = grid.get(start_pos).expect(&format!("invalid start pos: {start_pos:?}"));
        let color_1 = *ctx.world.query_one_mut::<&Color>(start_bubble).unwrap();
        
        // Find positions of all matching adjacent bubbles 
        let match_3 = grid.traverse(start_pos, |id| {
            let color_2 = ctx.world.query_one_mut::<&Color>(id).unwrap();
            color_1 == *color_2
        });
        
        if match_3.len() < 3 { return false }
        
        // Set all bubbles in match 3 to the Pop state 
        for (i, pos) in match_3.into_iter().enumerate() {
            let id = grid.get(pos).unwrap();
            let pop_delay = (i as f32) * 0.1;
            entities::to_popping_bubble(&mut ctx.command_buffer, id, pop_delay);
        }
        
        true
    }
    
    pub fn move_falling_bubbles(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&mut Position, &Fall)>();
        for (_, (Position(ref mut pos), Fall(ref vel))) in query {
            *pos += *vel * get_frame_time();
        }
    }
    
    pub fn remove_fallen_bubbles(ctx: &mut Context) {
        let query = ctx.world.query_mut::<&Position>();
        for (id, Position(ref pos)) in query {            
            if pos.y > SCREEN_RECT.bottom() {
                ctx.command_buffer.despawn(id);
            }            
        }
    }
    
    /// Iterate through grid, starting from second row; set all bubbles disconnected from any other
    /// Bubble to the Fall state.
    /// Disconnected bubbles are any bubbles that can't be reached by traversing the grid starting 
    /// at any of the bubbles in the topmost row.
    pub fn drop_disconnected_bubbles(ctx: &mut Context, grid: &mut HexGrid<Entity>) {
        
        // Create a HashSet of all grid bubble id's that are reachable by
        // travsersing the grid starting from any top row bubble.
        let mut connected = HashSet::new();
        for x in 0..GRID_W {
            let start_pos = GridPosition(x, 0);            
            let start_id = match grid.get(start_pos) {
                Some(id) => id,
                None => continue,
            };
            
            connected.insert(start_id);
            grid.traverse(start_pos, |id| connected.insert(id));
        }
        
        // Convert all Grid Bubbles not in connected HashSet to the Fall state.
        let query = ctx.world.query_mut::<&GridPosition>().with::<&Bubble>();
        for (id, grid_pos) in query {
            if connected.contains(&id) { continue }            
            entities::to_falling_bubble(&mut ctx.command_buffer, id, grid, *grid_pos);
        }
    }
    
    /// Moves all existing Grid Bubbles down one GridPosition, then adds a new top row of bubbles.
    pub fn add_new_top_row(ctx: &mut Context, grid: &mut HexGrid<Entity>) {
        grid.clear();
        
        let query = ctx.world.query_mut::<(&mut Position, &mut GridPosition)>();
        for (id, (position, grid_pos)) in query {
            let GridPosition(gx, gy) = *grid_pos;
            let new_grid_pos = GridPosition(gx, gy + 1);
            *grid_pos = new_grid_pos;
            *position = Position(grid_pos.to_screen_position());
            grid.set(*grid_pos, id); 
        } 
        
        for i in 0..GRID_W as usize {
            let grid_pos = GridPosition::from_index(i);
            let bubble = entities::spawn_bubble(ctx, grid_pos);
            grid.set(grid_pos, bubble);
        }
    }
}