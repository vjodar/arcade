mod hex_grid;

use macroquad::prelude::*;
use crate::{
    Context,
    match3_ecs::{
        hex_grid::*,
    },
};

pub struct Match3 {
    grid: HexGrid,
}

impl Match3 {
    pub fn new(ctx: &mut Context) -> Self {     
        let mut grid = HexGrid::new();
        for i in 0..50 {
            // if i % 12 != 0 { continue }
            let grid_position = GridPosition::from_index(i);
            let bubble = entities::spawn_bubble(ctx, grid_position);
            grid.set(grid_position, bubble);
        }
        
        entities::spawn_player_bubble(ctx);
        entities::spawn_walls(ctx);
    
        Self {
            grid,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        
        let grid = &mut self.grid;
        let mut player_bubble_grid_positions = Vec::new();
        
        systems::launch_player_bubble(ctx);
        systems::move_and_resolve_player_bubble(ctx, grid, &mut player_bubble_grid_positions);
        // systems::bounce_player_bubble(ctx);
        // systems::handle_bubble_collisions(ctx, grid, &mut player_bubble_grid_positions);
        // systems::handle_player_bubble_ceiling_collisions(ctx, grid, &mut player_bubble_grid_positions);
        
        for pos in player_bubble_grid_positions.iter() {
            systems::check_match_3(ctx, grid, *pos);
        }
        
        systems::draw_bubbles(ctx);
        
        systems::_draw_colliders(ctx);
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
    pub struct Move(pub Vec2);
    pub struct Collider(pub Rect);
    
    #[derive(Copy, Clone)]
    pub enum PlayerCollidable {
        Wall,
        Bubble(GridPosition),
    }
}

mod entities {
    use macroquad::prelude::{ Color, rand, vec2 };
    use hecs::{ CommandBuffer, Entity };
    use crate::{
        SCREEN_RECT,
        Context,
    };
    use super::components::*;
    
    pub const BUBBLE_RADIUS: f32 = 7.5;
    pub const BUBBLE_COLLIDER: Rect = Rect { 
        x: -BUBBLE_RADIUS,
        y: -BUBBLE_RADIUS,
        w: BUBBLE_RADIUS * 2.0,
        h: BUBBLE_RADIUS * 2.0
    };
    
    fn rnd_color() -> Color {
        let colors = [WHITE, RED, BLUE, GREEN, YELLOW, PURPLE];
        colors[rand::gen_range(0.0, colors.len() as f32) as usize]
    }
    
    pub fn spawn_bubble(ctx: &mut Context, grid_position: GridPosition) -> Entity {        
        let bubble = (
            Bubble,
            Position(grid_position.to_screen_position()),
            Collider(BUBBLE_COLLIDER),
            PlayerCollidable::Bubble(grid_position),
            rnd_color(),
        );
        
        ctx.world.spawn(bubble)
    }
    
    pub fn spawn_player_bubble(ctx: &mut Context) {
        let player_bubble = (
            Bubble,
            Player,
            Position(vec2(100.0, 190.0)),
            Collider(BUBBLE_COLLIDER),
            Idle,
            rnd_color(),
        );
        
        ctx.world.spawn(player_bubble);
    }
    
    /// Converts a Player Bubble entity to a Bubble on the Grid at given position.
    pub fn to_grid_bubble(cmd: &mut CommandBuffer, id: Entity, grid_pos: GridPosition) {
        let screen_position = Position(grid_pos.to_screen_position());
        cmd.remove::<(Player, Move)>(id);
        cmd.insert(id, (screen_position, PlayerCollidable::Bubble(grid_pos)));
    }
    
    pub fn spawn_walls(ctx: &mut Context) {
        let walls = [
            (Vec2::ZERO, 1.0, SCREEN_RECT.h),
            (vec2(SCREEN_RECT.w, 0.0), 1.0, SCREEN_RECT.h),
            (Vec2::ZERO, SCREEN_RECT.w, 1.0),
            (vec2(0.0, SCREEN_RECT.h), SCREEN_RECT.w, 1.0),
        ];
        
        let entities = walls 
            .into_iter()
            .map(|(pos, w, h)| (
                Position(pos),
                Collider(Rect::new(0.0, 0.0, w, h)),
                PlayerCollidable::Wall,
            ));
            
        ctx.world.spawn_batch(entities);
    }
}

mod systems {
    use macroquad::prelude::{
        is_mouse_button_pressed,
        MouseButton,
        vec2,
        get_frame_time,
    };
    use crate::{
        SCREEN_RECT,
        Context,
        get_virtual_mouse,
        collision,
        match3_ecs::{
            HexGrid,
            entities,
            entities::*,
            components::*,
        },
    };
    
    const BALL_SPEED: f32 = 4.0 * 60.0;
    
    pub fn draw_bubbles(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Position, &Color)>().with::<&Bubble>();
        for (_, (Position(pos), color)) in query {
            macroquad::prelude::draw_circle(pos.x, pos.y, BUBBLE_RADIUS, *color, None);
        }
    }
    
    pub fn launch_player_bubble(ctx: &mut Context) {
        if !is_mouse_button_pressed(MouseButton::Left) { return }        
        
        let query = ctx.world.query_mut::<&Position>().with::<(&Player, &Idle)>();
        for (id, Position(ref pos)) in query {
            let (mx, my) = get_virtual_mouse();
            let vel = (vec2(mx, my) - *pos).normalize() * BALL_SPEED;
            
            ctx.command_buffer.remove_one::<Idle>(id);
            ctx.command_buffer.insert_one(id, Move(vel));
        }
    }
    
    pub fn move_and_resolve_player_bubble(
        ctx: &mut Context, 
        grid: &mut HexGrid, 
        landed_positions: &mut Vec<GridPosition>) 
    {
        let player_collidables: Vec<_> = ctx.world
            .query_mut::<(&Position, &Collider, &PlayerCollidable)>()
            .into_iter()
            .map(|(_, (Position(pos), Collider(rect), p_collidable))| (rect.offset(*pos), *p_collidable))
            .collect();
        
        let query = ctx.world.query_mut::<(&mut Move, &mut Position, &Collider)>().with::<&Player>();
        for (player_bubble_id, (Move(ref mut vel), Position(ref mut pos), Collider(ref rect))) in query {
            let player_rect = rect.offset(*pos);
            let dest = player_rect.point() + *vel * get_frame_time();
            
            let others = player_collidables.iter().map(|(r, _)| *r);
            if let Some(result) = collision::resolve(&player_rect, dest, others) {
                *pos += result.position - player_rect.point();
                
                let (_, collidable) = player_collidables[result.index];
                match collidable {
                    PlayerCollidable::Wall => {
                        let dir = &result.direction;
                        if dir.x != 0.0 { vel.x = vel.x.copysign(dir.x) }
                        if dir.y != 0.0 { vel.y = vel.y.copysign(dir.y) }
                    },
                    PlayerCollidable::Bubble(grid_pos) => {
                        let neareset_grid_pos = grid.get_nearest_open_adjacent(grid_pos, *pos).unwrap();
                        entities::to_grid_bubble(&mut ctx.command_buffer, player_bubble_id, neareset_grid_pos);
                        grid.set(neareset_grid_pos, player_bubble_id);
                        landed_positions.push(neareset_grid_pos);
                    }
                }
            } else {
                *pos += dest - player_rect.point();
            }
        }
    }
    
    // /// When player bubble collides with a bubble on the grid, place player bubble in closest
    // /// available adjacent grid position.
    // pub fn handle_bubble_collisions(
        // ctx: &mut Context, 
        // grid: &mut HexGrid, 
        // landed_positions: &mut Vec<GridPosition>,
    // ) {      
        // let bubbles_on_grid: Vec<_> = ctx.world
            // .query_mut::<&GridPosition>()
            // .into_iter()
            // .map(|(_, grid_pos)| (
                // BUBBLE_COLLIDER.offset(grid_pos.to_screen_position()), 
                // *grid_pos
            // ))
            // .collect();
            
        // let query = ctx.world.query_mut::<&Position>().with::<(&Move, &Player)>();
        // for (player_bubble_id, Position(ref pos)) in query {
            // let player_bubble = BUBBLE_COLLIDER.offset(*pos);
            
            // for (grid_bubble, grid_pos) in bubbles_on_grid.iter() {
                // if player_bubble.overlaps(grid_bubble) {
                    // let neareset_grid_pos = grid.get_nearest_open_adjacent(*grid_pos, *pos).unwrap();
                    // entities::to_grid_bubble(&mut ctx.command_buffer, player_bubble_id, neareset_grid_pos);
                    // grid.set(neareset_grid_pos, player_bubble_id);
                    // landed_positions.push(neareset_grid_pos);
                    // break; // This player bubble has collided, break to continue to next player bubble
                // }
            // }
        // }
    // }
    
    // /// When player bubble hits the ceiling, snap to nearest open grid position in top row of grid.
    // pub fn handle_player_bubble_ceiling_collisions(
        // ctx: &mut Context, 
        // grid: &mut HexGrid,
        // landed_positions: &mut Vec<GridPosition>,
    // ) {
        // let query = ctx.world.query_mut::<&Position>().with::<(&Move, &Player)>();
        // for (id, Position(ref pos)) in query {
            // if pos.y - BUBBLE_RADIUS < 0.0 {
                // let grid_pos = grid.get_nearest_open_top_row(*pos).unwrap();
                // entities::to_grid_bubble(&mut ctx.command_buffer, id, grid_pos);
                // grid.set(grid_pos, id);
                // landed_positions.push(grid_pos);
            // }
        // }
    // }
    
    pub fn check_match_3(ctx: &mut Context, grid: &mut HexGrid, start_pos: GridPosition) {
        let start_bubble = grid.get(start_pos).expect(&format!("invalid start pos: {start_pos:?}"));
        let color_1 = *ctx.world.query_one_mut::<&Color>(start_bubble).unwrap();
        
        // Find positions of all matching adjacent bubbles 
        let match_3 = grid.check_match_3(start_pos, |id| {
            let color_2 = ctx.world.query_one_mut::<&Color>(id).unwrap();
            color_1 == *color_2
        });
        
        // Remove all bubbles from grid and world 
        for pos in match_3 {
            let id = grid.take(pos).unwrap();
            ctx.command_buffer.despawn(id);
        }
    }
    
    pub fn _draw_colliders(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Position, &Collider)>();
        for (_, (Position(pos), Collider(rect))) in query {
            let Rect { x, y, w, h } = rect.offset(*pos);
            draw_rectangle_lines(x, y, w, h, 1.0, RED, None);
        }
    }
}