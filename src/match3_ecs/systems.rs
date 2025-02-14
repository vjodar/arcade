use std::collections::HashSet;
use macroquad::prelude::{
    draw_rectangle_lines,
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
    draw::Sprite,
    match3_ecs::{
        GRID_W,
        HexGrid,
        entities,
        consts::*,
        components::*,
        create_ranges,
    },
};

pub fn draw_bubbles(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Sprite, &Position)>();
    for (_, (spr, Position(ref pos))) in query {
        spr.draw(*pos, None);
    }
}

pub fn draw_ceiling_blocks(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&CeilingBlock, &Position)>();
    for (_, (CeilingBlock(ref rect), Position(ref pos))) in query {
        let Rect { x, y, w, h } = rect.offset(*pos);
        draw_rectangle_lines(x, y, w, h, 1.0, WHITE, None);
    }
}

pub fn launch_player_bubble(ctx: &mut Context) {
    if !is_mouse_button_pressed(MouseButton::Left) { return }        
    
    let query = ctx.world.query_mut::<(&Position, &mut BubbleState)>().without::<&GridPosition>();
    for (_, (Position(ref pos), state)) in query {
        let BubbleState::Idle = state else { continue };
        
        let (mx, my) = get_virtual_mouse();
        let vel = (vec2(mx, my) - *pos).normalize() * BALL_SPEED;
        *state = BubbleState::Move(vel);
    }
}

/// Place player bubble in nearest open grid position surrounding the grid bubble 
/// it collided with, if any. Otherwise just move player bubble according to it's velocity.
pub fn move_and_resolve_player_bubble(
    ctx: &mut Context, 
    grid: &mut HexGrid<Entity>, 
    landed_positions: &mut Vec<GridPosition>) 
{
    let grid_bubbles: Vec<_> = ctx.world
        .query_mut::<&GridPosition>()
        .into_iter()
        .map(|(_, g_pos)| {
            let pos = g_pos.to_screen_position();
            (Circle::new(pos.x, pos.y, BUBBLE_RADIUS), *g_pos)
        })
        .collect();
    
    let query = ctx.world.query_mut::<(&mut Position, &mut BubbleState)>().without::<&GridPosition>();
    for (id, (Position(ref mut pos), state)) in query {
        let BubbleState::Move(ref vel) = state else { continue };
        
        let player = Circle::new(pos.x, pos.y, BUBBLE_RADIUS);
        let dest = *pos + *vel * get_frame_time();
        
        let others = grid_bubbles.iter().map(|(c, _)| *c);        
        let Some(result) = collision::resolve_circle(&player, dest, others) else {
            *pos = dest;
            continue;
        };
        
        let (_, grid_pos) = grid_bubbles[result.index];
        let grid_pos = grid.get_nearest_open_adjacent(grid_pos, result.position).unwrap();
        
        *pos = grid_pos.to_screen_position();
        *state = BubbleState::Idle;
        ctx.command_buffer.insert_one(id, grid_pos);
        grid.set(grid_pos, id);
        
        landed_positions.push(grid_pos);
    }
}

/// Bounce player bubble off bottom and side walls.
pub fn bounce_player_bubbles(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut BubbleState, &mut Position)>().without::<&GridPosition>();
    for (_, (state, Position(ref mut pos))) in query {
        let BubbleState::Move(ref mut vel) = state else { continue };
        
        let dl = pos.x - BUBBLE_RADIUS;
        let dr = pos.x + BUBBLE_RADIUS - SCREEN_RECT.right();
        if dl < 0.0 {
            pos.x -= dl;
            vel.x *= -1.0;
        } else if dr > 0.0 {
            pos.x -= dr;
            vel.x *= -1.0;
        }
        
        let db = pos.y + BUBBLE_RADIUS - SCREEN_RECT.bottom();
        if db > 0.0 {
            pos.y -= db;
            vel.y *= -1.0;
        }
    }
}

/// If player bubble contacts a ceiling block, place it on nearest open grid position in top row.
pub fn handle_player_ceiling_collisions(
    ctx: &mut Context, 
    grid: &mut HexGrid<Entity>,
    landed_positions: &mut Vec<GridPosition>,
) {
    let ceiling_blocks: Vec<_> = ctx.world 
        .query_mut::<(&CeilingBlock, &Position)>()
        .into_iter()
        .map(|(_, (CeilingBlock(ref rect), Position(ref pos)))| rect.offset(*pos))
        .collect();
        
    let player_bubble_collider = {
        let s = BUBBLE_RADIUS;
        Rect::new(s * -0.5, s * -0.5, s, s)
    };
    
    let query = ctx.world.query_mut::<(&mut Position, &mut BubbleState)>().without::<&GridPosition>();
    for (id, (Position(ref mut pos), state)) in query {
        let BubbleState::Move(_) = state else { continue };
        
        let player_bubble = player_bubble_collider.offset(*pos);
        if ceiling_blocks.iter().any(|b| player_bubble.overlaps(b)) {
            let grid_pos = grid.get_nearest_open_top_row(*pos).unwrap();
            *pos = grid_pos.to_screen_position();
            *state = BubbleState::Idle;
            ctx.command_buffer.insert_one(id, grid_pos);
            grid.set(grid_pos, id);        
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
    let BubbleId(id_1) = *ctx.world.query_one_mut::<&BubbleId>(start_bubble).unwrap();
    
    // Find positions of all matching adjacent bubbles 
    let match_3 = grid.traverse(start_pos, |id| {
        let BubbleId(id_2) = *ctx.world.query_one_mut::<&BubbleId>(id).unwrap();
        id_1 == id_2
    });
    
    if match_3.len() < 3 { return false }
    
    // Set all bubbles in match 3 to the Pop state 
    for pos in match_3 {
        let id = grid.get(pos).unwrap();
        let state = ctx.world.query_one_mut::<&mut BubbleState>(id).unwrap();
        *state = BubbleState::Pop {
            delay: Timer::new(start_pos.distance(pos) * BUBBLE_POP_DELAY_FACTOR, true),
            duration: Timer::new(BUBBLE_POP_DURATION, false),
        };
    }
    
    true
}

pub fn move_falling_bubbles(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut Position, &BubbleState)>();
    for (_, (Position(ref mut pos), state)) in query {
        let BubbleState::Fall(ref vel) = state else { continue };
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
        let Some(start_id) = grid.get(start_pos) else { continue };        
        connected.insert(start_id);
        grid.traverse(start_pos, |id| connected.insert(id));
    }
    
    // Convert all Grid Bubbles not in connected HashSet to the Fall state.
    let query = ctx.world.query_mut::<(&GridPosition, &mut BubbleState)>();
    for (id, (grid_pos, state)) in query {
        if connected.contains(&id) { continue }
        *state = BubbleState::Fall(BUBBLE_DROP_VELOCITY);
        ctx.command_buffer.remove_one::<GridPosition>(id);
        grid.remove(*grid_pos);
    }
}

/// Add a new top row of bubbles, sets all previous grid bubbles to the PushDown state.
pub fn add_new_top_row(ctx: &mut Context, grid: &mut HexGrid<Entity>) {
    grid.clear();
    
    let query = ctx.world.query_mut::<(&mut GridPosition, &mut BubbleState)>();
    for (id, (grid_pos, state)) in query {
        let GridPosition(gx, gy) = *grid_pos;
        let new_grid_pos = GridPosition(gx, gy + 1);
        *grid_pos = new_grid_pos;
        grid.set(*grid_pos, id);         
        *state = BubbleState::PushDown {
            delay: Timer::new(gy as f32 * BUBBLE_PUSH_DOWN_DELAY_FACTOR, true),
            target: grid_pos.to_screen_position(),
        }
    } 
    
    let id_count = ctx.assets.get_sprite_names("match3").len();
    for [l, r] in create_ranges() {
        let below_center_of_range = GridPosition((l + r) as i32 / 2, 1);
        let id = grid
            .get(below_center_of_range)
            .map(|id| ctx.world.query_one_mut::<&BubbleId>(id).ok())
            .flatten()
            .map(|BubbleId(id)| *id)
            .unwrap_or_else(|| rand::gen_range(0, id_count));
        
        for x in l..r {
            let grid_pos = GridPosition(x as i32, 0);
            let bubble = entities::spawn_bubble(ctx, grid_pos, id);
            grid.set(grid_pos, bubble);
        }
    }
}

/// Pops bubbles, returns true when all bubbles are popped
pub fn pop_bubbles(ctx: &mut Context, grid: &mut HexGrid<Entity>) -> bool {
    let mut done = true;
    
    let query = ctx.world.query_mut::<(&mut BubbleState, &mut Sprite, &GridPosition)>();
    for (id, (state, spr, grid_pos)) in query {
        let BubbleState::Pop { ref mut delay, ref mut duration } = state else { continue };
        
        match (delay.update(), duration.update()) {
            (TimerResult::Elapsed, _) => {
                delay.stop();
                duration.start();
            },            
            (_, TimerResult::Running) => {
                spr.set_scale(spr.get_scale() + BUBBLE_POP_SCALE_INCREASE * get_frame_time());
            },            
            (_, TimerResult::Elapsed) => {
                ctx.command_buffer.despawn(id);
                grid.remove(*grid_pos);
            },            
            _ => (),
        };
        
        done = false;
    }
    
    done
}

/// Pushes down all Bubbles in the PushDown state. Returns true when complete
pub fn push_down_bubbles(ctx: &mut Context) -> bool {
    let mut done = true;
    
    let query = ctx.world.query_mut::<(&mut Position, &mut BubbleState)>().with::<&GridPosition>();
    for (_, (Position(ref mut pos), state)) in query {
        let BubbleState::PushDown { ref mut delay, ref target } = state else { continue };
        
        match delay.update() {
            TimerResult::Running => (),
            TimerResult::Elapsed => delay.stop(),
            TimerResult::Stopped => {
                *pos = pos.move_towards(*target, BUBBLE_PUSH_SPEED * get_frame_time());
                if *pos == *target {
                    *state = BubbleState::Idle;
                }
            },
        } 
        
        done = false;
    }
    
    done
}