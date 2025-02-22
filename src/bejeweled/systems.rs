use std::collections::HashSet;
use macroquad::prelude::{
    is_mouse_button_pressed,
    MouseButton,
    get_frame_time,
    Vec2,
};
use hecs::Entity;
use crate::{
    Context,
    get_virtual_mouse,
};
use super::{
    consts::*,
    components::*,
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

pub fn update_swap_piece_positions(ctx: &mut Context) {
    let vel = PIECE_SWAP_SPEED * get_frame_time();
    
    ctx.world 
        .query_mut::<(&SwapState, &mut Position)>()
        .into_iter()
        .map(|(_, (state, Position(ref mut pos)))| (state.target, pos))
        .for_each(|(target, pos)| *pos = pos.move_towards(target.into(), vel));
}

pub fn transition_swap_pieces_to_check(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(&SwapState, &Position, &mut GridPosition)>()
        .into_iter()
        .filter_map(|(id, (state, &Position(pos), g_pos))| match pos == state.target.into() {
            true => Some((id, g_pos, state)),
            false => None,
        })
        .for_each(|(id, g_pos, state)| {
            ctx.command_buffer.swap_to_check(id, *g_pos, state.swap_partner);
            *g_pos = state.target;
            grid.set(*g_pos, id);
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
        
        pair.iter().for_each(|id_a| {                
            let query = world.query_one_mut::<(&PieceId, &GridPosition)>(*id_a);
            let (&PieceId(piece_a), &grid_pos_a) = query.unwrap();
            let subgraph = grid.traverse(grid_pos_a, |id_b| {
                let query = world.query_one_mut::<(&IdleState, &PieceId)>(id_b);
                let Ok((_, &PieceId(piece_b))) = query else { return false };
                piece_a == piece_b
            });
            
            if let Ok(match_3) = Match3::try_from(subgraph) {
                found_match_3 = true;
                match_3.iter().for_each(|g_pos| cmd.check_to_shrink(grid.get(g_pos).unwrap()));
                cmd.run_on(world);
            }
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

pub fn update_swapback_piece_positions(ctx: &mut Context) {
    let vel = PIECE_SWAP_SPEED * get_frame_time();
    
    ctx.world 
        .query_mut::<(&SwapBackState, &mut Position)>()
        .into_iter()
        .map(|(_, (&SwapBackState { target }, Position(ref mut pos)))| (target, pos))
        .for_each(|(target, pos)| *pos = pos.move_towards(target.into(), vel));
}

pub fn transition_swapback_pieces_to_idle(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(&SwapBackState, &Position, &mut GridPosition)>()
        .into_iter()
        .filter_map(|(id, (state, &Position(pos), g_pos))| match pos == state.target.into() {
            true => Some((id, g_pos, state.target)),
            false => None,
        })
        .for_each(|(id, g_pos, target)| {
            ctx.command_buffer.swapback_to_idle(id);
            *g_pos = target;
            grid.set(target, id);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn shrink_pieces(ctx: &mut Context) {
    let shink_factor = PIECE_SHRINK_FACTOR * get_frame_time();
    
    ctx.world 
        .query_mut::<&mut Sprite>()
        .with::<&ShrinkState>()
        .into_iter()
        .for_each(|(_, spr)| spr.set_scale(spr.get_scale() - shink_factor));
}

pub fn despawn_shrunk_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(&Sprite, &GridPosition)>()
        .with::<&ShrinkState>()
        .into_iter()
        .map(|(_, (spr, &g_pos))| (spr.get_scale(), g_pos))
        .filter_map(|(Vec2 { x: w, y: h }, g_pos)| match w < 0.0 || h < 0.0  {
            true => Some(g_pos),
            false => None,
        })
        .for_each(|g_pos| ctx.command_buffer.despawn(grid.remove(g_pos)));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn transition_idle_pieces_to_fall(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world
        .query_mut::<&GridPosition>()
        .with::<&IdleState>()
        .into_iter()
        .map(|(id, &g_pos)| (id, g_pos, g_pos.below()))
        .for_each(|(id, pos, below)| if below.in_bounds() && grid.get(below).is_none() {
            ctx.command_buffer.idle_to_fall(id, below);
            grid.swap(pos, below); // swap to 'reserve' position while falling
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn update_fall_piece_positions(ctx: &mut Context) {
    let vel = PIECE_FALL_SPEED * get_frame_time();
    
    ctx.world 
        .query_mut::<(&mut Position, &FallState)>()
        .into_iter()
        .map(|(_, (Position(ref mut pos), state))| (pos, state.target.into()))
        .for_each(|(pos, target_pos)| *pos = pos.move_towards(target_pos, vel));
}

// Once a piece reaches it's fall target, check the position below;
// if no position below, transition to CheckState.
// if position below is open, continue falling down.
// if position below is occupied, transition to CheckState only if piece below is in IdleState.
// This system might leave a fallen piece completely ignored, but this is necessary to work 
// around the arbitrary iteration order of ECS.
pub fn transition_fallen_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    world 
        .query_mut::<(&Position, &mut FallState)>()
        .into_iter()
        .filter_map(|(id, (&Position(pos), state))| match pos == state.target.into() {
            true => Some((id, state.target.below(), state)),
            false => None,
        })
        .filter_map(|(id, below, state)| match grid.get_check_bounds(below) {
            Err(_) => {
                cmd.fall_to_check(id, state.target);
                None
            },
            Ok(None) => {
                grid.swap(state.target, below);
                state.target = below;
                None
            },
            Ok(Some(_)) => Some((id, state.target)),
        })
        .collect::<Vec<_>>()
        .into_iter()
        .filter_map(|(id_a, g_pos)| grid.get(g_pos.below()).map(|id_b| (id_a, id_b, g_pos)))
        .filter(|(_, id_b, _)| world.query_one_mut::<&IdleState>(*id_b).is_ok())
        .for_each(|(id, _, g_pos)| cmd.fall_to_check(id, g_pos));
        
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
            let query = world.query_one_mut::<(&PieceId, &GridPosition)>(id_a);
            let (&PieceId(piece_a), &grid_pos_a) = query.unwrap();
            let subgraph = grid.traverse(grid_pos_a, |id_b| {
                let query = world.query_one_mut::<(&IdleState, &PieceId)>(id_b);
                let Ok((_, &PieceId(piece_b))) = query else { return false };
                piece_a == piece_b
            });
            
            match Match3::try_from(subgraph) {
                Ok(m) => m.iter().for_each(|p| cmd.check_to_shrink(grid.get(p).unwrap())),
                Err(_) => cmd.check_to_idle(id_a),
            }
            
            cmd.run_on(world);
        });   
}