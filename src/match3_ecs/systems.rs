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
    utils::TimerResult,
    match3_ecs::{
        GRID_W,
        HexGrid,
        entities,
        consts::*,
        components::*,
    },
};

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
    for pos in match_3 {
        let id = grid.get(pos).unwrap();
        let pop_delay = start_pos.distance(pos) * BUBBLE_POP_DELAY_FACTOR;
        entities::to_pop_delay_bubble(&mut ctx.command_buffer, id, pop_delay);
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

/// Add a new top row of bubbles, sets all previous grid bubbles to the PushDown state.
pub fn add_new_top_row(ctx: &mut Context, grid: &mut HexGrid<Entity>) {
    grid.clear();
    
    let query = ctx.world.query_mut::<&mut GridPosition>();
    for (id, grid_pos) in query {
        let GridPosition(gx, gy) = *grid_pos;
        let new_grid_pos = GridPosition(gx, gy + 1);
        *grid_pos = new_grid_pos;
        grid.set(*grid_pos, id); 
        
        let delay = gy as f32 * BUBBLE_PUSH_DOWN_DELAY_FACTOR;
        let position = grid_pos.to_screen_position();
        entities::to_push_down_bubble(&mut ctx.command_buffer, id, delay, position);
    } 
    
    for i in 0..GRID_W as usize {
        let grid_pos = GridPosition::from_index(i);
        let bubble = entities::spawn_bubble(ctx, grid_pos);
        grid.set(grid_pos, bubble);
    }
}

pub fn update_pop_delay_timers(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&mut PopDelay>();
    for (id, PopDelay(ref mut timer)) in query {
        if let TimerResult::Elapsed = timer.update() {
            entities::to_popping_bubble(&mut ctx.command_buffer, id);
        }
    }
}

pub fn update_pop_duration_timers(ctx: &mut Context, grid: &mut HexGrid<Entity>) {
    let query = ctx.world.query_mut::<(&mut Pop, &GridPosition)>();
    for (_, (Pop(ref mut timer), grid_pos)) in query {
        if let TimerResult::Elapsed = timer.update() {
            entities::remove_bubble(&mut ctx.command_buffer, *grid_pos, grid);
        }
    }
}

pub fn update_popping_bubble_scale(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&mut Scale>().with::<&Pop>();
    for (_, Scale(ref mut scale)) in query {
        *scale += BUBBLE_POP_SCALE_INCREASE * get_frame_time();
    }
}

pub fn no_more_popping_bubbles(ctx: &mut Context) -> bool {
    if ctx.world.query_mut::<&PopDelay>().into_iter().next().is_some() { return false }
    if ctx.world.query_mut::<&Pop>().into_iter().next().is_some() { return false }
    true
}

pub fn update_push_down_bubbles(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut Position, &mut PushDown)>();
    for (id, (Position(ref mut pos), PushDown(ref mut delay_timer, ref target_pos))) in query { 
        match delay_timer.update() {
            TimerResult::Running => (),
            TimerResult::Elapsed => delay_timer.stop(),
            TimerResult::Stopped => {
                *pos = pos.move_towards(*target_pos, BUBBLE_PUSH_SPEED * get_frame_time());
                if *pos == *target_pos {
                    entities::to_idle_bubble(&mut ctx.command_buffer, id);
                }
            },
        }
    }
}

pub fn no_more_push_down_bubbles(ctx: &mut Context) -> bool {
    ctx.world.query_mut::<&PushDown>().into_iter().next().is_none()
}