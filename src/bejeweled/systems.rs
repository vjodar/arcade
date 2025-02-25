use std::collections::HashSet;
use macroquad::prelude::{
    is_mouse_button_pressed,
    MouseButton,
    get_frame_time,
};
use hecs::{ Entity, CommandBuffer };
use crate::{
    Context,
    get_virtual_mouse,
};
use super::{
    consts::*,
    components::*,
    entities::spawn_falling_piece,
    grid::Grid,
    match_3::Match3,
};

pub fn draw_sprites(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&Position, &Sprite)>()
        .into_iter()
        .for_each(|(_, (&Position(pos), spr))| spr.draw(pos, None))
}

pub fn draw_select_icon(ctx: &mut Context, select_icon: &Sprite) {
    ctx.world 
        .query_mut::<&Position>()
        .with::<&SelectedState>()
        .into_iter()
        .for_each(|(_, &Position(pos))| select_icon.draw(pos, None));
}

pub fn get_clicked_idle_piece(ctx: &mut Context) -> Option<(Entity, GridPosition)> {
    if !is_mouse_button_pressed(MouseButton::Left) { return None }
    
    let mouse = get_virtual_mouse();
    
    ctx.world 
        .query_mut::<&GridPosition>()
        .with::<&IdleState>()
        .into_iter()
        .filter_map(|(id, &g_pos)| match PIECE_RECT.offset(g_pos.into()).contains(mouse) {
           true => Some((id, g_pos)),
           false => None,
        })
        .next()
}

pub fn select_new_piece(
    ctx: &mut Context, 
    cur_piece: &mut Option<(Entity, GridPosition)>,
    new_piece: Option<(Entity, GridPosition)>,
) {
    let (None, Some((id, _))) = (*cur_piece, new_piece) else { return };
    ctx.command_buffer.idle_to_selected(id);
    ctx.command_buffer.run_on(&mut ctx.world);
    *cur_piece = new_piece;
}

pub fn switch_to_new_selected_piece(
    ctx: &mut Context, 
    cur_piece: &mut Option<(Entity, GridPosition)>,
    new_piece: Option<(Entity, GridPosition)>,
) {
    let (Some((id_a, pos_a)), Some((id_b, pos_b))) = (*cur_piece, new_piece) else { return };
    if pos_a.is_adjacent(pos_b) { return }
    ctx.command_buffer.selected_to_idle(id_a);
    ctx.command_buffer.idle_to_selected(id_b);
    ctx.command_buffer.run_on(&mut ctx.world);
    *cur_piece = new_piece;
}

pub fn swap_selected_pieces(
    ctx: &mut Context, 
    cur_piece: &mut Option<(Entity, GridPosition)>,
    new_piece: Option<(Entity, GridPosition)>,
) {
    let (Some((id_a, pos_a)), Some((id_b, pos_b))) = (*cur_piece, new_piece) else { return };
    if pos_a.is_adjacent(pos_b) == false { return }
    ctx.command_buffer.selected_to_swap(id_a, pos_b, id_b);
    ctx.command_buffer.idle_to_swap(id_b, pos_a, id_a);
    ctx.command_buffer.run_on(&mut ctx.world);
    *cur_piece = None;
}

// Updates Position based on Move component, removes Move once movement is complete.
pub fn move_pieces(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world
        .query_mut::<(&mut Position, &Move)>()
        .into_iter()
        .filter_map(|(id, (Position(ref mut pos), &Move { target, speed }))| {
            *pos = pos.move_towards(target, speed * dt);
            match *pos == target {
                true => Some(id),
                false => None,
            }
        })
        .for_each(|id| ctx.command_buffer.stop_movement(id));
}

pub fn transition_swap_pieces_to_check(ctx: &mut Context, grid: &mut Grid<Entity>) {        
        ctx.world 
            .query_mut::<(&SwapState, &mut GridPosition)>()
            .without::<&Move>()
            .into_iter()
            .for_each(|(id, (&SwapState { target, swap_partner }, g_pos))| {
                ctx.command_buffer.swap_to_check(id, *g_pos, swap_partner);
                *g_pos = target;
                grid.set(target, id);
            });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

// Find all pairs of CheckState::Swap pieces, 
// using a HashSet to ensure swap_partners are also in CheckState::Swap.
pub fn get_swapped_pairs(ctx: &mut Context) -> Vec<[Entity; 2]> {
    let mut ready = HashSet::new();
    
    ctx.world 
        .query_mut::<&CheckState>()
        .into_iter()
        .filter_map(|(id, state)| match state {
            &CheckState::Swap { swap_partner, .. } => Some((id, swap_partner)),
            _ => None,
        })
        .filter_map(|(id_a, id_b)| match (ready.insert(id_a), ready.insert(id_b)) {
            (_, true) => None,
            (_, false) => Some([id_a, id_b]),
        })
        .collect()
}

// Check both pieces in each pair for match_3s, transition all match_3s pieces to SkrinkState.
// Any piece that doesn't result in a match_3 will either swap back if their parter also didn't
// result in a match_3, otherwise it will remain in place.
pub fn check_swapped_pieces(
    swapped_pairs: &[[Entity; 2]],
    ctx: &mut Context, 
    grid: &mut Grid<Entity>,
) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    swapped_pairs.into_iter().for_each(|pair| {
        let mut found_match_3 = false;
        
        pair.iter().for_each(|&id| if let Ok(match3) = get_match_3(id, world, grid) {
            found_match_3 = true;
            transition_match3_pieces(match3, cmd, grid);
            cmd.run_on(world);
        });
        
        pair.iter()
            .filter_map(|&id| match world.query_one_mut::<(&CheckState, &GridPosition)>(id) {
                Ok((&CheckState::Swap { prev_position, .. }, &g_pos)) => {
                    Some((id, prev_position, g_pos))
                },
                _ => None,
            })
            .for_each(|(id, prev_pos, curr_pos)| match found_match_3 {
                true => {
                    cmd.check_to_idle(id);
                    grid.set(curr_pos, id);
                },
                false => cmd.check_to_swapback(id, prev_pos),
            });
        cmd.run_on(world);
    })
}

pub fn transition_swapback_pieces_to_idle(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(&SwapBackState, &mut GridPosition)>()
        .without::<&Move>()
        .into_iter()
        .for_each(|(id, (&SwapBackState { target }, g_pos))| {
            ctx.command_buffer.swapback_to_idle(id);
            *g_pos = target;
            grid.set(target, id);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn resize_pieces(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<(&mut Sprite, &Resize)>()
        .into_iter()
        .filter_map(|(id, (spr, &Resize { target, speed }))| {
            spr.set_scale(spr.get_scale().move_towards(target, speed * dt));
            match spr.get_scale() == target {
                true => Some(id),
                false => None,
            }
        })
        .for_each(|id| ctx.command_buffer.stop_resize(id));
}

pub fn transition_grow_pieces(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&GrowState>()
        .without::<&Resize>()
        .into_iter()
        .for_each(|(id, _)| ctx.command_buffer.grow_to_shrink(id));
}

pub fn despawn_shrunk_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<&GridPosition>()
        .with::<&ShrinkState>()
        .without::<&Resize>()
        .into_iter()        
        .for_each(|(_, &g_pos)| ctx.command_buffer.despawn(grid.remove(g_pos)));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn transition_idle_pieces_to_fall(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world
        .query_mut::<&GridPosition>()
        .with::<&IdleState>()
        .into_iter()
        .map(|(id, &g_pos)| (id, g_pos, g_pos.below()))
        .for_each(|(id, pos, below)| if let Ok(None) = grid.try_get(below) {
            ctx.command_buffer.idle_to_fall(id, below);
            grid.swap(pos, below);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

// This system might leave a fallen piece completely ignored, but this is necessary to work 
// around the arbitrary iteration order of ECS.
pub fn transition_fallen_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    world 
        .query::<&mut FallState>()
        .without::<&Move>()
        .into_iter()
        .map(|(id, state)| (id, state.target.below(), state))
        .for_each(|(id, below, state)| match grid.try_get(below) {
            Err(_) => cmd.fall_to_check(id, state.target),
            Ok(None) => {
                grid.swap(state.target, below);
                state.target = below;
                cmd.start_movement(id, below.into(), PIECE_FALL_SPEED);
            },
            Ok(Some(other)) => if world.query_one::<&IdleState>(other).is_ok() {
                cmd.fall_to_check(id, state.target);
            },
        });
        
    cmd.run_on(world);
}

pub fn check_fallen_pieces(ctx: &mut Context, grid: &Grid<Entity>) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    world
        .query_mut::<&CheckState>()
        .into_iter()
        .filter_map(|(id, state)| match state {
            CheckState::Fall => Some(id),
            _ => None,
        })
        .collect::<Vec<_>>()
        .iter()
        .for_each(|&id_a| {
            match get_match_3(id_a, world, grid) {
                Ok(match3) => transition_match3_pieces(match3, cmd, grid),
                Err(_) => cmd.check_to_idle(id_a),
            }
            
            cmd.run_on(world);
        });   
}

pub fn spawn_new_top_row_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    (0..GRID_W as usize)
        .map(|i| GridPosition::from(i))
        .for_each(|g_pos| if let None = grid.get(g_pos) {
            let piece = spawn_falling_piece(ctx, g_pos, None);
            grid.set(g_pos, piece);
        });
}

fn get_match_3(id: Entity, world: &mut hecs::World, grid: &Grid<Entity>) -> Result<Match3, ()> {
    let (&PieceId(a), &start) = world.query_one_mut::<(&PieceId, &GridPosition)>(id).unwrap();
    Match3::try_from(grid.traverse(start, |other| {
        let query = world.query_one_mut::<(&IdleState, &PieceId)>(other);
        let Ok((_, &PieceId(b))) = query else { return false };
        a == b
    }))
}

fn transition_match3_pieces(match3: Match3, cmd: &mut CommandBuffer, grid: &Grid<Entity>) {
    match match3.shape() {
        _ => match3.for_each(|g_pos| cmd.check_to_grow(grid.get(g_pos).unwrap())),
    }
}