use std::collections::HashSet;
use std::f32::consts::TAU;
use macroquad::prelude::{
    BLACK, 
    WHITE, 
    MouseButton, 
    Vec2, 
    get_frame_time, 
    is_mouse_button_down,
    is_mouse_button_pressed, 
    rand::gen_range,
};
use hecs::{
    CommandBuffer, 
    Entity, 
    QueryOneError, 
    World,
};
use crate::{
    draw::TextBox, 
    utils::TimerResult,
    get_virtual_mouse, 
    particles::EmitParams,
    audio::SoundName,
};
use crate::Context;
use super::{
    components::*,
    entities,
    grid::Grid,
    match_3::{ Match3, Match3Error, MatchShape },
    scoreboard::ScoreBoard,
};
pub use crate::{
    gui::systems::*,
    common::update_sprites,
};

pub fn draw_sprites(ctx: &mut Context) {
    let ord = DrawOrders::Sprite.order();

    ctx.world
        .query_mut::<(&Position, &Sprite)>()
        .into_iter()
        .for_each(|(&Position(pos), spr)| ctx.draw.sprite(spr, pos, ord));
}

pub fn draw_score_text(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Score, &TextBox, &Position)>()
        .into_iter()
        .for_each(|(score, t_box, &Position(pos))| ctx.draw.text(t_box, &score.text, pos));
} 

pub fn draw_select_icon(ctx: &mut Context, select_icon: &Sprite) {
    ctx.world 
        .query_mut::<(&Position, &PieceState)>()
        .into_iter()
        .filter_map(|(&Position(pos), state)| match state {
            &PieceState::Selected => Some(pos),
            _ => None,
        })
        .for_each(|pos| ctx.draw.sprite(select_icon, pos, DrawOrders::Text.order()));
}

/// Handles player input, both mouse press and mouse hold.
/// Returns true when player makes a move (swaps pieces or activates Adapt piece).
pub fn handle_player_input(
    ctx: &mut Context, 
    grid: &Grid<Entity>, 
    cur_piece: &mut Option<(Entity, GridPosition)>,
    score_board: &mut ScoreBoard,
) -> bool {
    let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
    let mouse_down = is_mouse_button_down(MouseButton::Left);
    let pieces_to_swap = match (mouse_pressed, mouse_down) {
        (true, _) => handle_mouse_pressed(ctx, cur_piece),
        (false, true) => handle_mouse_down(ctx, grid, cur_piece),
        _ => None,
    };    
    let Some(((id_a, pos_a), (id_b, pos_b))) = pieces_to_swap else { return false };
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    match (world.is_adapt_piece(id_a), world.is_adapt_piece(id_b)) {
        // Make all pieces activated bombs
        (true, true) => {
            world
                .query_mut::<(Entity, &Position)>()
                .with::<&PieceState>()
                .into_iter()
                .map(|(id, &Position(pos))| (id, pos))
                .collect::<Vec<_>>()
                .into_iter()
                .for_each(|(id, pos)| {
                    world.insert(id, (SpecialPiece::bomb(), PieceState::Activated(None))).unwrap();
                    let score = score_board.increase_score();
                    entities::spawn_score_text(cmd, score, pos);
                });
        },
        // Set Adapt piece's target to new piece
        (true, false) => {
            activate(world.get_state_mut(id_a), None, cmd, pos_a.into(), score_board);
            world.insert_one(id_a, SpecialPiece::adapt(Some(id_b))).unwrap();
        },
        // Swap adjacent pieces
        (false, _) => {
            let mov = world.get_state_mut(id_a).to_swap(pos_b, id_b);
            world.insert_one(id_a, mov).unwrap();
            let mov = world.get_state_mut(id_b).to_swap(pos_a, id_a);
            world.insert_one(id_b, mov).unwrap();
            ctx.audio.play_sound(SoundName::BejeweledSwap);
        },
    } 
    
    *cur_piece = None;    
    cmd.run_on(world);

    true
}

fn handle_mouse_down(
    ctx: &mut Context,
    grid: &Grid<Entity>, 
    cur_piece: &mut Option<(Entity, GridPosition)>,
) -> Option<((Entity, GridPosition), (Entity, GridPosition))> {
    let &mut Some((id_a, pos_a)) = cur_piece else { return None };
    pos_a
        .get_adjacent_positions()
        .find_map(|pos_b| match PIECE_RECT.offset(pos_b.into()).contains(get_virtual_mouse()) {
            true => grid.get(pos_b).map(|id_b| (id_b, pos_b)),
            false => None,
        })
        .and_then(|(id_b, pos_b)| match ctx.world.get_state(id_b) {
            &PieceState::Idle => Some(((id_a, pos_a), (id_b, pos_b))),
            _ => None,
        })
}

fn handle_mouse_pressed(
    ctx: &mut Context, 
    cur_piece: &mut Option<(Entity, GridPosition)>,
) -> Option<((Entity, GridPosition), (Entity, GridPosition))> {    
    let mouse = get_virtual_mouse();
    let mouse_over_piece = |g_pos: GridPosition| PIECE_RECT.offset(g_pos.into()).contains(mouse);
    let new_piece = ctx.world 
        .query_mut::<(Entity, &GridPosition, &PieceState)>()
        .into_iter()
        .find_map(|(id, &g_pos, state)| match (state, mouse_over_piece(g_pos)) {
            (&PieceState::Idle | &PieceState::Selected, true) => Some((id, g_pos)),
            _ => None,
        });
        
    match (*cur_piece, new_piece) {
        // Select new piece
        (None, Some((id, _))) => {
            ctx.world.get_state_mut(id).to_selected();
            *cur_piece = new_piece;
            ctx.audio.play_sound(SoundName::BejeweledSelectPiece);
            None
        },
        // Deselect current piece
        (Some((id_a, _)), Some((id_b, _))) if id_a == id_b => {
            ctx.world.get_state_mut(id_a).to_idle();
            *cur_piece = None;
            None
        },
        (Some((id_a, pos_a)), Some((id_b, pos_b))) => match pos_a.is_adjacent(pos_b) {
            // Swap adjacent pieces
            true => Some(((id_a, pos_a), (id_b, pos_b))),
            // Deselect current piece, select new piece
            false => {
                ctx.world.get_state_mut(id_a).to_idle();
                ctx.world.get_state_mut(id_b).to_selected();
                *cur_piece = new_piece;
                ctx.audio.play_sound(SoundName::BejeweledSelectPiece);
                None
            }
        },
        _ => None,
    }
}

// Updates Position based on Move component, removes Move once movement is complete.
pub fn move_entities(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world
        .query_mut::<(Entity, &mut Position, &Move)>()
        .into_iter()
        .filter_map(|(id, Position(ref mut pos), &Move { target, speed })| {
            *pos = pos.move_towards(target, speed * dt);
            match *pos == target {
                true => Some(id),
                false => None,
            }
        })
        .for_each(|id| ctx.command_buffer.remove_one::<Move>(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn transition_swap_pieces_to_check(ctx: &mut Context, grid: &mut Grid<Entity>) {        
    ctx.world 
        .query_mut::<(Entity, &mut PieceState, &mut GridPosition)>()
        .without::<&Move>()
        .into_iter()
        .for_each(|(id, state, g_pos)| {
            let &mut PieceState::Swap(target, _) = state else { return };
            state.to_check_swap(*g_pos);
            *g_pos = target;
            grid.set(target, id);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

// Find all pairs of CheckSwap pieces, 
// using a HashSet to ensure swap_partners are also in CheckState::Swap.
pub fn get_swapped_pairs(ctx: &mut Context) -> Option<Vec<[Entity; 2]>> {
    let mut ready = HashSet::new();
    
    let swapped_pairs = ctx.world 
        .query_mut::<(Entity, &PieceState)>()
        .into_iter()
        .filter_map(|(id, state)| match state {
            &PieceState::CheckSwap { swap_partner, .. } => Some((id, swap_partner)),
            _ => None,
        })
        .filter_map(|(id_a, id_b)| match (ready.insert(id_a), ready.insert(id_b)) {
            (_, true) => None,
            (_, false) => Some([id_a, id_b]),
        })
        .collect::<Vec<_>>();
        
    match swapped_pairs.is_empty() {
        true => None,
        false => Some(swapped_pairs),
    }
}

// Check both pieces in each pair for match_3s, transitioning piece states as needed.
// Any piece that doesn't result in a match_3 will either swap back if their parter also didn't
// result in a match_3, otherwise it will remain in place.
pub fn check_swapped_pieces(
    swapped_pairs: &[[Entity; 2]],
    ctx: &mut Context, 
    grid: &mut Grid<Entity>,
    score_board: &mut ScoreBoard,
) {    
    swapped_pairs.into_iter().for_each(|pair| {
        let mut found_match_3 = false;
        
        pair.iter().for_each(|&id| if let Ok(match3) = get_match_3(id, &mut ctx.world, grid) {
            found_match_3 = true;
            transition_match3_pieces(match3, ctx, grid, score_board);
        });
        
        pair.iter().for_each(|&id| {
            let query = ctx.world.query_one_mut::<(&mut PieceState, &GridPosition)>(id);
            let Ok((state, &g_pos)) = query else { return };
            let &mut PieceState::CheckSwap { .. } = state else { return };
            
            match found_match_3 {
                true => {
                    state.to_idle();
                    grid.set(g_pos, id);
                },
                false => {
                    let mov = state.to_swap_back();
                    ctx.world.insert_one(id, mov).unwrap();
                    ctx.audio.play_sound(SoundName::BejeweledSwapBack);
                },
            }
        });
    })
}

pub fn transition_swapback_pieces_to_idle(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(Entity, &mut PieceState, &mut GridPosition)>()
        .without::<&Move>()
        .into_iter()
        .for_each(|(id, state, g_pos)| if let &mut PieceState::SwapBack(target) = state {
            state.to_idle();
            *g_pos = target;
            grid.set(target, id);
        });
}

pub fn resize_pieces(ctx: &mut Context) {
    let dt = get_frame_time();
    
    ctx.world 
        .query_mut::<(Entity, &mut Sprite, &Resize)>()
        .into_iter()
        .filter_map(|(id, spr, &Resize { target, speed })| {
            spr.set_scale(spr.get_scale().move_towards(target, speed * dt));
            match spr.get_scale() == target {
                true => Some(id),
                false => None,
            }
        })
        .for_each(|id| ctx.command_buffer.remove_one::<Resize>(id));
    
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn update_despawn_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(Entity, &mut PieceState, &GridPosition)>()
        .without::<&Resize>()
        .into_iter()
        .for_each(|(id, state, &g_pos)| match state {
            &mut PieceState::DespawnGrow => {
                let resize = state.to_despawn_shrink();
                ctx.command_buffer.insert_one(id, resize);
            },
            &mut PieceState::DespawnShrink => ctx.command_buffer.despawn(grid.remove(g_pos)),
            _ => (),
        });

    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn transition_pieces_to_fall(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world
        .query_mut::<(Entity, &mut PieceState, &mut GridPosition)>()
        .into_iter()
        .filter_map(|(id, state, g_pos)| match state {
            PieceState::Idle | PieceState::Selected => Some((id, state, g_pos.below(), g_pos)),
            _ => None,
        })
        .for_each(|(id, state, below, g_pos)| if let Ok(None) = grid.try_get(below) {
            state.to_fall();
            ctx.command_buffer.insert_one(id, Move::piece_fall(below.into()));
            grid.swap(*g_pos, below);
            *g_pos = below;
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn update_falling_piece_move_targets(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(&PieceState, &mut Move, &mut GridPosition)>()
        .into_iter()
        .filter_map(|(state, mov, g_pos)| match state {
            &PieceState::Fall => Some((mov, g_pos.below(), g_pos)),
            _ => None,
        })
        .for_each(|(mov, below, g_pos)| if let Ok(None) = grid.try_get(below) {
            grid.swap(below, *g_pos);
            *g_pos = below;
            mov.target = below.into();
        });
}

pub fn accelerate_falling_pieces(ctx: &mut Context) {
    let da = PIECE_FALL_ACCELERATION * get_frame_time();
    
    ctx.world   
        .query_mut::<(&PieceState, &mut Move)>()
        .into_iter()
        .filter_map(|(state, mov)| match state {
            &PieceState::Fall => Some(mov),
            _ => None,
        })
        .for_each(|mov| mov.speed += da);
}

// This system might leave a fallen piece completely ignored, but this is necessary to work 
// around the arbitrary iteration order of ECS.
pub fn transition_fallen_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    let mut piece_landed = false;
    
    world 
        .query_mut::<(Entity, &mut PieceState, &mut GridPosition)>()
        .without::<&Move>()
        .into_iter()
        .filter_map(|(id, state, g_pos)| match state {
            &mut PieceState::Fall => Some((id, state, g_pos.below(), g_pos)),
            _ => None,
        })
        .filter_map(|(id, state, below, g_pos)| match grid.try_get(below) {
            Err(_) => {
                state.to_check_fall();
                piece_landed = true;
                None 
            },
            Ok(None) => {
                grid.swap(*g_pos, below);
                *g_pos = below;
                cmd.insert_one(id, Move::piece_fall(below.into()));
                None
            },
            Ok(Some(other)) => Some((id, other)),
        })
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|(id, below_id)| match world.get_state(below_id) {
            &PieceState::Idle 
            | &PieceState::CheckFall 
            | &PieceState::Selected => {
                world.get_state_mut(id).to_check_fall();
                piece_landed = true;
            },
            _ => (),
        });
        
    cmd.run_on(world);

    if piece_landed {
        ctx.audio.play_sound(SoundName::BejeweledPieceLanding);
    }
}

pub fn check_fallen_pieces(ctx: &mut Context, grid: &Grid<Entity>, score_board: &mut ScoreBoard) {
    ctx.world
        .query_mut::<(Entity, &PieceState)>()
        .into_iter()
        .filter_map(|(id, state)| match state {
            &PieceState::CheckFall => Some(id),
            _ => None,
        })
        .collect::<Vec<_>>()
        .iter()
        .for_each(|&id_a| {
            match get_match_3(id_a, &mut ctx.world, grid) {
                Ok(match3) => transition_match3_pieces(match3, ctx, grid, score_board),
                Err(
                    Match3Error::InvalidLength 
                    | Match3Error::AdaptStartPiece
                ) => ctx.world.get_state_mut(id_a).to_idle(),
                Err(
                    Match3Error::ContainsFallingPiece 
                    | Match3Error::InvalidStartState 
                    | Match3Error::NoSuchStartPiece
                ) => (),
            }
        });
}

pub fn remove_combined_pieces(ctx: &mut Context, grid: &mut Grid<Entity>) {
    ctx.world 
        .query_mut::<(&PieceState, &GridPosition)>()
        .without::<&Move>()
        .into_iter()
        .filter_map(|(state, &g_pos)| match state {
            &PieceState::Combine => Some(g_pos),
            _ => None,
        })
        .for_each(|g_pos| ctx.command_buffer.despawn(grid.remove(g_pos)));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

// Spawn a new piece if any top-most grid position is open.
// Use spawn delay timers to prevent spawning multiple overlapping pieces at once.
pub fn spawn_new_top_row_pieces(
    ctx: &mut Context, 
    grid: &mut Grid<Entity>,
    spawn_delay: &mut [Timer; GRID_W as usize],
) {    
    spawn_delay
        .iter_mut()
        .enumerate()
        .map(|(i, timer)| (GridPosition::from(i), timer))
        .for_each(|(g_pos, timer)| match (timer.update(), grid.get(g_pos).is_none()) {
            (TimerResult::Running, _) => (),
            (TimerResult::Elapsed | TimerResult::Stopped, true) => {
                let piece = entities::spawn_falling_piece(ctx, g_pos, None);
                grid.set(g_pos, piece);
                timer.restart();
            },
            (TimerResult::Elapsed, false) => timer.stop(),
            (TimerResult::Stopped, false) => (),
        });
}

pub fn activate_regular_pieces(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut PieceState>()
        .without::<&SpecialPiece>()
        .into_iter()
        .filter_map(|state| match &state {
            &&mut PieceState::Activated(_) => Some(state),
            _ => None,
        })
        .for_each(|state| {
            state.to_transition(0.0);
            ctx.audio.play_sound(SoundName::BejeweledPieceActivate);
        });
}

pub fn activate_bomb_pieces(ctx: &mut Context, score_board: &mut ScoreBoard) {
    let Context { world, command_buffer: cmd, particle_emitter: emitter, .. } = ctx;

    let bombs = world
        .query_mut::<(&mut PieceState, &SpecialPiece, &GridPosition)>()
        .into_iter()
        .filter_map(|(state, special, &g_pos)| match (&state, special) {
            (PieceState::Activated(_), SpecialPiece::Bomb {..}) => {
                state.to_transition(0.0);
                Some(BOMB_EXPLOSION_RECT.offset(g_pos.into()))
            },
            _ => None,
        })
        .collect::<Vec<_>>();

    if bombs.is_empty() { return }

    let emit_iter = {
        let name = BOMB_EXPLOSION_EMITTER_NAME;
        let ord = DrawOrders::ParticleForeground.order();
        bombs.iter().map(move |r| (name, r.center(), ord, EmitParams::default()))
    };
    emitter.emit_batch_ex(emit_iter);

    world
        .query_mut::<(&Position, &mut PieceState)>()
        .into_iter()
        .map(|(&Position(pos), state)| (PIECE_RECT.offset(pos), state))
        .for_each(|(piece, state)| if bombs.iter().any(|b| piece.overlaps(b)) {
            activate(state, None, cmd, piece.center(), score_board);
        });

    ctx.audio.play_sound(SoundName::BejeweledBombExplosion);
    ctx.audio.play_sound(SoundName::BejeweledBombShatter);

    cmd.run_on(world);
}

pub fn activate_star_pieces(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&mut PieceState, &SpecialPiece, &GridPosition)>()
        .into_iter()
        .filter_map(|(state, special, g_pos)| match (&state, special) {
            (&&mut PieceState::Activated(_), &SpecialPiece::Star {..}) => Some((state, *g_pos)),
            _ => None,
        })
        .for_each(|(state, g_pos)| {
            entities::spawn_star_rays(&mut ctx.command_buffer, g_pos);
            state.to_transition(RAY_SHOOT_DURATION.max_element());
            ctx.audio.play_sound(SoundName::BejeweledStarRay);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world)
}

pub fn activate_adapt_piece(ctx: &mut Context, grid: &Grid<Entity>) {    
    let world = &mut ctx.world;
    
    world 
        .query_mut::<(&mut PieceState, &SpecialPiece, &GridPosition)>()
        .into_iter()
        .filter_map(|(state, special, g_pos)| match (&state, special) {
            (PieceState::Activated(_), &SpecialPiece::Adapt { target: t, .. }) => Some((*g_pos, t)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|(g_pos, t_id)| {
            t_id.or_else(|| random_adjacent_piece(g_pos, world, grid))
                .or_else(|| world.get_rnd_piece())
                .map(|id| {
                    entities::spawn_adapt_missile(world, g_pos, id);
                    ctx.audio.play_sound(SoundName::BejeweledAdaptActivate);
                });
            world.get_state_mut(grid.get(g_pos).unwrap()).to_transition(0.0);
        });
}

pub fn update_missile_current_targets(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(Entity, &mut MissileTargets)>()
        .into_iter()
        .filter_map(|(id, m_targets)| match m_targets.current.is_none() {
            true => {
                m_targets.current = m_targets.rest.pop();
                m_targets.current.map(|t_id| (id, t_id))
            },
            false => None,
        })
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|(id, t_id)| if let Ok(&Position(target)) = ctx.world.query_one_mut::<&Position>(t_id) {
            ctx.world.insert_one(id, Move { target, speed: ADAPT_MISSILE_SPEED }).unwrap();
        });
}

pub fn despawn_adapt_missiles(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(Entity, &MissileTargets)>()
        .without::<&Move>()
        .into_iter()
        .filter_map(|(id, m)| match m.current.is_none() && m.rest.is_empty() {
            true => Some(id),
            false => None,
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn update_missile_move_targets(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(Entity, &MissileTargets)>()
        .with::<&Move>()
        .into_iter()
        .filter_map(|(id, m_targets)| m_targets.current.map(|t_id| (id, t_id)))
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|(id, t)| if let Ok(&Position(pos)) = ctx.world.query_one_mut::<&Position>(t) {
            let mov = ctx.world.query_one_mut::<&mut Move>(id).unwrap();
            mov.target = pos;
        });
}

pub fn activate_missile_impacted_pieces(ctx: &mut Context, score_board: &mut ScoreBoard) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    world
        .query_mut::<(&AdaptMissile, &mut MissileTargets)>()
        .without::<&Move>()
        .into_iter()
        .filter_map(|(m, m_targets)| m_targets.current.take().map(|t| (*m, t)))
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|(m, t_id)| {
            let is_target_special_piece = world.query_one_mut::<&SpecialPiece>(t_id).is_ok();
            match world.query_one_mut::<(&mut PieceState, &GridPosition)>(t_id) {
                Ok((state, &g_pos)) => {
                    let behavior = match m {
                        AdaptMissile::Default => None,
                        AdaptMissile::Bomb => Some(ActivationBehavior::Convert(SpecialPiece::bomb())),
                        AdaptMissile::Star => Some(ActivationBehavior::Convert(SpecialPiece::star())),
                    };                    
                    match (behavior.is_some(), is_target_special_piece) {
                        (true, true) => (), // Don't activate/convert already SpecialPieces
                        _ => activate(state, behavior, cmd, g_pos.into(), score_board),
                    }
                },
                _ => (),
            }
        });
        
    cmd.run_on(world);
}

pub fn transition_pieces(ctx: &mut Context) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    world
        .query_mut::<(Entity, &mut PieceState)>()
        .into_iter()
        .filter_map(|(id, state)| match state {
            PieceState::Transition(timer, _) => match timer.update() {
                TimerResult::Elapsed => Some((id, state)),
                _ => None,
            },
            _ => None,
        })
        .for_each(|(id, state)| match state {
            &mut PieceState::Transition(_, None) => {
                let resize = state.to_despawn_grow();
                cmd.insert_one(id, resize);
            },
            &mut PieceState::Transition(_, Some(ActivationBehavior::Convert(_))) => {
                let convert_timer = state.to_convert();
                cmd.insert_one(id, convert_timer);
            },
            &mut PieceState::Transition(_, Some(ActivationBehavior::Combine(_))) => { 
                let movement = state.to_combine();
                cmd.insert_one(id, movement);
            }
            _ => unreachable!(),
        });
        
    cmd.run_on(world);
}

pub fn run_convert_timers(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(Entity, &mut ConvertTimer)>()
        .into_iter()
        .filter_map(|(id, ConvertTimer(timer))| match timer.update() {
            TimerResult::Elapsed => Some(id),
            _ => None,
        })
        .for_each(|id| ctx.command_buffer.remove_one::<ConvertTimer>(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn convert_pieces(ctx: &mut Context) {
    ctx.world
        .query_mut::<(Entity, &mut PieceState)>()
        .without::<&ConvertTimer>()
        .into_iter()
        .for_each(|(id, state)| if let &mut PieceState::Convert(special_piece) = state {
            state.to_idle();
            if let SpecialPiece::Adapt {..} = special_piece {
                ctx.command_buffer.insert_one(id, ctx.assets.get_sprite("bejeweled_adapt"));
                ctx.command_buffer.remove_one::<PieceId>(id);
            }
            ctx.command_buffer.insert_one(id, special_piece);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

fn random_adjacent_piece(
    g_pos: GridPosition, 
    world: &mut World, 
    grid: &Grid<Entity>,
) -> Option<Entity> {
    let ents = g_pos
        .get_adjacent_positions()
        .filter_map(|g_pos| grid.get(g_pos))
        .collect::<Vec<_>>();
    
    ents.get(gen_range(0, ents.len()))
        .filter(|&&id| world.query_one_mut::<&PieceId>(id).is_ok())
        .copied()
}

fn get_match_3(id: Entity, world: &mut hecs::World, grid: &Grid<Entity>) -> Result<Match3, Match3Error> {
    match world.query_one_mut::<(&PieceState, &PieceId, &GridPosition)>(id) {
        Ok((&PieceState::CheckFall | &PieceState::CheckSwap { .. }, &PieceId(a), &start)) => {
            let subgraph = grid.traverse(start, |other|
                match world.query_one_mut::<(&PieceState, &PieceId)>(other) {
                    Ok((state, &PieceId(b))) => match state {
                        &PieceState::Idle 
                        | &PieceState::Selected
                        | &PieceState::CheckFall 
                        | &PieceState::CheckSwap { .. } => Some(a == b),
                        &PieceState::Fall if a == b => None,
                        _ => Some(false),
                    },
                    _ => Some(false),
                }
            );
            
            match subgraph {
                Some(s) => Match3::try_from(s),
                None => Err(Match3Error::ContainsFallingPiece),
            }
        },
        Ok(..) => Err(Match3Error::InvalidStartState),
        Err(QueryOneError::Unsatisfied) => Err(Match3Error::AdaptStartPiece),
        Err(QueryOneError::NoSuchEntity) => Err(Match3Error::NoSuchStartPiece),
    }
}

// The stored Selected piece may have been transitioned to another state such as by falling
// or by being in a Match3. Update the reference if the piece is no longer in the Selected state 
pub fn update_current_piece_ref(
    ctx: &mut Context, 
    current_piece: &mut Option<(Entity, GridPosition)>,
) {
    let &mut Some((id, _)) = current_piece else { return };
    match ctx.world.get_state(id) {
        PieceState::Selected => (),
        _ => *current_piece = None,
    }
}

pub fn get_valid_move(ctx: &mut Context, grid: &Grid<Entity>) -> Result<Option<GridPosition>, ()> {
    let all_pieces_idle_or_selected = ctx.world 
        .query_mut::<&PieceState>()
        .into_iter()
        .all(|state| match state {
            &PieceState::Idle | &PieceState::Selected => true,
            _ => false,
        });
        
    if all_pieces_idle_or_selected == false {
        return Err(());
    }
    
    let adapt_piece_pos = ctx.world
        .query_mut::<(&SpecialPiece, &GridPosition)>()
        .into_iter()
        .find_map(|(special, &g_pos)| match special {
            &SpecialPiece::Adapt {..} => Some(g_pos),
            _ => None,
        });
        
    Ok(
        match adapt_piece_pos.is_some() {
            true => adapt_piece_pos,
            false => get_valid_move_skip_checks(ctx, grid),
        }
    )
}

pub fn get_valid_move_skip_checks(ctx: &mut Context, grid: &Grid<Entity>) -> Option<GridPosition> {
    (0..GRID_SIZE)
        .map(|i| GridPosition::from(i))
        .flat_map(|g_pos| VALID_SWAP_CONFIGURATIONS
            .into_iter()
            .map(move |[off_b, off_c]| (g_pos, g_pos.offset(off_b), g_pos.offset(off_c)))
        )
        .filter_map(|(a, b, c)| match (grid.get(a), grid.try_get(b), grid.try_get(c)) {
            (Some(id_a), Ok(Some(id_b)), Ok(Some(id_c))) => Some((a, id_a, id_b, id_c)),
            _ => None,
        })
        .find_map(|(pos_a, id_a, id_b, id_c)| {
            let Ok(&PieceId(a)) = ctx.world.query_one_mut::<&PieceId>(id_a) else { return None };
            let Ok(&PieceId(b)) = ctx.world.query_one_mut::<&PieceId>(id_b) else { return None };
            let Ok(&PieceId(c)) = ctx.world.query_one_mut::<&PieceId>(id_c) else { return None };
            match a == b && b == c {
                true => Some(pos_a),
                false => None,
            }
        })
}

pub fn special_pieces_present(ctx: &mut Context) -> bool {
    ctx.world.query_mut::<&SpecialPiece>().into_iter().next().is_some()
}

pub fn force_activate_special_pieces(ctx: &mut Context, score_board: &mut ScoreBoard) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    
    world
        .query_mut::<(&mut PieceState, &Position)>()
        .with::<&SpecialPiece>()
        .into_iter()
        .for_each(|(state, &Position(pos))| activate(state, None, cmd, pos, score_board));
        
    cmd.run_on(world);
}

pub fn draw_star_rays(ctx: &mut Context) {
    let ord = DrawOrders::ParticleForeground.order();

    ctx.world 
        .query_mut::<&Ray>()
        .into_iter()
        .for_each(|&Ray(p1, p2, th)| {
            ctx.draw.line(p1, p2, th + 2.0, BLACK, ord);
            ctx.draw.line(p1, p2, th, WHITE, ord);
        })
}

pub fn update_shoot_ray_positions(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&RayState, &mut Ray, &Velocity)>()
        .into_iter()
        .filter_map(|(state, Ray(_, pos, _), &Velocity(vel))| match state {
            &RayState::Shoot(_) => Some((pos, vel)),
            _ => None,
        })
        .for_each(|(pos, vel)| *pos += vel * get_frame_time());
}

pub fn run_shoot_ray_timers(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut RayState>()
        .into_iter()
        .for_each(|state| if let RayState::Shoot(timer) = state {
            if let TimerResult::Elapsed = timer.update() {
                *state = RayState::Thin;
            }
        });
}

pub fn thin_rays(ctx: &mut Context) {
    let dth = RAY_THIN_RATE * get_frame_time();
    
    ctx.world
        .query_mut::<(&RayState, &mut Ray)>()
        .into_iter()
        .filter_map(|(state, Ray(.., th))| match state {
            &RayState::Thin => Some(th),
            _ => None,
        })
        .for_each(|th| *th = (*th - dth).max(0.0));
}

pub fn remove_rays_spawn_activators(ctx: &mut Context) { 
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);

    world 
        .query_mut::<(Entity, &RayState, &Ray, &Velocity)>()
        .into_iter()
        .filter_map(|(id, state, &Ray(p1, _, th), &Velocity(vel))| match (state, th == 0.0) {
            (&RayState::Thin, true) => Some((id, p1, vel)),
            _ => None,
        })
        .for_each(|(id, p1, vel)| {
            cmd.despawn(id);
            entities::spawn_activator(cmd, p1, vel);
        });
        
    cmd.run_on(world);
}

pub fn run_activators(ctx: &mut Context, score_board: &mut ScoreBoard) {
    let activators = ctx.world 
        .query_mut::<&Position>()
        .with::<&Activator>()
        .into_iter()
        .map(|&Position(pos)| pos)
        .collect::<Vec<_>>();
        
    if activators.is_empty() { return }
        
    ctx.world
        .query_mut::<(&Position, &mut PieceState)>()
        .into_iter()
        .map(|(&Position(pos), state)| (PIECE_RECT.offset(pos), state))
        .for_each(|(piece, state)| if activators.iter().any(|&a| piece.contains(a)) {
            activate(state, None, &mut ctx.command_buffer, piece.center(), score_board);
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn despawn_activators(ctx: &mut Context) {
    ctx.world
        .query_mut::<Entity>()
        .with::<&Activator>()
        .without::<&Move>()
        .into_iter()
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn despawn_score_text(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(Entity, &mut Score)>()
        .without::<&Move>()
        .into_iter()
        .filter_map(|(id, Score { hang_timer, .. })| match hang_timer.update() {
            TimerResult::Elapsed => Some(id),
            _ => None,
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn all_pieces_settled(ctx: &mut Context, grid: &Grid<Entity>) -> bool {    
    grid.all_filled() && ctx.world
        .query_mut::<&PieceState>()
        .into_iter()
        .all(|state| matches!(state, &PieceState::Idle))
}

pub fn deselect_current_piece(
    ctx: &mut Context, 
    current_piece: &mut Option<(Entity, GridPosition)>,
) {
    if let &mut Some((id, _)) = current_piece {
        ctx.world.get_state_mut(id).to_idle();
        *current_piece = None;
    }
}

pub fn draw_text_bar(ctx: &mut Context) {
    let ord = DrawOrders::Text.order();

    ctx.world 
        .query_mut::<&TextBar>()
        .into_iter()
        .for_each(|TextBar { rect, text, pos, .. }| {
            ctx.draw.rect(*rect, BLACK, ord);
            ctx.draw.rect_lines(*rect, 1.0, WHITE, ord);
            ctx.draw.text(&TEXT_BAR_TEXT, text, *pos);
        });
}

pub fn grow_text_bar(ctx: &mut Context) {
    let dh = TEXT_BAR_GROW_RATE_SPAWN * get_frame_time();
    
    ctx.world 
        .query_mut::<(&mut TextBarState, &mut TextBar)>()
        .into_iter()
        .for_each(|(state, TextBar { rect, .. })| if let &mut TextBarState::Spawn = state {
            let dh_clamped = dh.min(TEXT_BAR_MAX_HEIGHT - rect.h);
            rect.h += dh_clamped;
            rect.y -= dh_clamped * 0.5;
            if rect.h == TEXT_BAR_MAX_HEIGHT {
                *state = TextBarState::MoveTextToCenter;
            }
        });
}

pub fn move_text_bar_text_to_center(ctx: &mut Context) {
    let vel = TEXT_BAR_TEXT_MOVESPEED * get_frame_time();
    
    ctx.world 
        .query_mut::<(&mut TextBarState, &mut TextBar)>()
        .into_iter()
        .for_each(|(state, TextBar { pos, .. })| {
            if let &mut TextBarState::MoveTextToCenter = state {
                *pos = pos.move_towards(PLAY_AREA.center(), vel);
                if *pos == PLAY_AREA.center() {
                    *state = TextBarState::HoldText(
                        Timer::new(TEXT_BAR_TEXT_PAUSE_DURATION, true)
                    );
                }
            }
        });
}

pub fn hold_text_bar_text(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&mut TextBarState>()
        .into_iter()
        .for_each(|state| if let TextBarState::HoldText(timer) = state {
            if let TimerResult::Elapsed = timer.update() {
                *state = TextBarState::MoveTextOffscreen;
            }
        });
}

pub fn move_text_bar_text_offscreen(ctx: &mut Context) {
    let vel = TEXT_BAR_TEXT_MOVESPEED * get_frame_time();
    
    ctx.world 
        .query_mut::<(&mut TextBarState, &mut TextBar)>()
        .into_iter()
        .for_each(|(state, TextBar { pos, width, .. })| {
            if let &mut TextBarState::MoveTextOffscreen = state {
                let target = Vec2::new(*width * -0.5, PLAY_AREA.center().y);
                *pos = pos.move_towards(target, vel);
                if *pos == target {
                    *state = TextBarState::CoverScreen;
                }
            }
        });
}

pub fn cover_screen_with_text_bar(ctx: &mut Context) {
    let dh = TEXT_BAR_GROW_RATE_COVER * get_frame_time();
    
    ctx.world 
        .query_mut::<(Entity, &mut TextBarState, &mut TextBar)>()
        .into_iter()
        .filter_map(|(id, state, TextBar { rect, .. })| match state {
            TextBarState::CoverScreen => Some((id, rect)),
            _ => None,
        })
        .for_each(|(id, rect)| {
            rect.h += dh;
            rect.y -= dh * 0.5;
            if rect.h >= PLAY_AREA.h + 10.0 {
                ctx.command_buffer.despawn(id);
            }
        });
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn text_bar_cleared(ctx: &mut Context) -> bool {
    ctx.world.query_mut::<&TextBar>().into_iter().next().is_none()
}

pub fn get_special_pieces(ctx: &mut Context) -> Vec<SpecialPiece> {
    ctx.world
        .query_mut::<&SpecialPiece>()
        .into_iter()
        .map(|&special| special)
        .collect()
}

// Used to transfer remaining special pieces from one level to the next, randomly across the grid.
pub fn convert_random_pieces_to_specials(ctx: &mut Context, mut specials: Vec<SpecialPiece>) {
    let s_len = match specials.len() {
        0 => return,
        l => l,
    };
    
    let mut normal_pieces = ctx.world 
        .query_mut::<Entity>()
        .with::<&PieceId>()
        .without::<&SpecialPiece>()
        .into_iter()
        .collect::<Vec<_>>();
    
    let n_len = normal_pieces.len();
    // Shuffle normal_pieces to distribute specials randomly across grid
    (0..s_len.min(n_len)).for_each(|i| normal_pieces.swap(i, gen_range(0, n_len)));
    
    specials
        .drain(..)
        .zip(normal_pieces.into_iter())
        .for_each(|(special_piece, id)| {
            if let SpecialPiece::Adapt {..} = special_piece {
                ctx.world.insert_one(id, ctx.assets.get_sprite("bejeweled_adapt")).unwrap();
                ctx.world.remove_one::<PieceId>(id).unwrap();
            }
            ctx.world.insert_one(id, special_piece).unwrap();
        });
}

pub fn despawn_all_pieces(ctx: &mut Context) {
    ctx.world
        .query_mut::<Entity>()
        .with::<&PieceState>()
        .into_iter()
        .for_each(|id| ctx.command_buffer.despawn(id));
        
    ctx.command_buffer.run_on(&mut ctx.world);
}

pub fn update_bomb_particle_emitters(ctx: &mut Context) {
    let ord = DrawOrders::ParticleBackground.order();

    ctx.world 
        .query_mut::<(&Position, &mut SpecialPiece)>()
        .into_iter()
        .for_each(|(&Position(pos), special_piece)| match special_piece {
            SpecialPiece::Bomb { emission_timer } => if emission_timer.elapsed() {
                ctx.particle_emitter.emit(PARTICLE_EMITTER_NAME_BOMB, pos, ord);
            },
            SpecialPiece::Star { emission_timer } => if emission_timer.elapsed() {
                let name = PARTICLE_EMITTER_NAME_STAR;
                let count = 4;
                let emit_iter = (0..count)
                    .map(|n| n as f32 / count as f32 * TAU)
                    .map(|dir| (name, pos, ord, EmitParams { direction_offset: dir }));
                ctx.particle_emitter.emit_batch_ex(emit_iter);
            },
            SpecialPiece::Adapt { emission_timer, .. } => if emission_timer.elapsed() {
                let name = PARTICLE_EMITTER_NAME_ADAPT;
                let count = 14;
                let emit_iter = (0..count)
                    .map(|n| n as f32 / count as f32 * TAU)
                    .map(|dir| (name, pos, ord, EmitParams { direction_offset: dir }));
                ctx.particle_emitter.emit_batch_ex(emit_iter);
            },
        });
}

pub fn update_adapt_missile_emitter_timers(ctx: &mut Context) {
    let name = ADAPT_MISSILE_EMITTER_NAME;
    let ord = DrawOrders::ParticleForeground.order();

    let emit_iter = ctx.world
        .query_mut::<(&mut EmitterTimer, &Position)>()
        .with::<&MissileTargets>()
        .into_iter()
        .filter_map(|(EmitterTimer(timer), &Position(pos))| match timer.update() {
            TimerResult::Elapsed => Some((name, pos, ord, EmitParams::default())),
            _ => None,
        });

    ctx.particle_emitter.emit_batch_ex(emit_iter);
}

pub fn raise_pieces_for_drop_state(ctx: &mut Context) {
    let piece_h = PIECE_RECT.h;
    let screen_h = PLAY_AREA.h;

    ctx.world 
        .query_mut::<(&mut Position, &GridPosition, &mut PieceState)>()
        .into_iter()
        .for_each(|(Position(pos), &GridPosition(gx, gy), state)| {
            let flipped = GRID_H - 1 - gy;
            let row_order = match flipped % 2 == 0 {
                true => gx,
                false => GRID_W - 1 - gx,
            };
            let global_order = flipped * GRID_W + row_order;
            pos.y -= screen_h + global_order as f32 * piece_h;
            *state = PieceState::DropIn { speed: DROP_PIECE_BASE_SPEED };
        });
}

// Drop pieces into place (for State::DropPieces)
pub fn drop_pieces(ctx: &mut Context) {
    let mut piece_landed = false;

    ctx.world 
        .query_mut::<(&mut Position, &GridPosition, &mut PieceState)>()
        .into_iter()
        .for_each(|(pos, &g_pos, state)| if let PieceState::DropIn { speed } = state {
            let Position(pos) = pos;
            let target = Vec2::from(g_pos);
            *pos = pos.move_towards(target, *speed * get_frame_time());
            *speed += DROP_PIECE_ACCELERATION * get_frame_time();            
            if *pos == target {
                state.to_idle();
                piece_landed = true;
            }
        });

    if piece_landed {
        ctx.audio.play_sound(SoundName::BejeweledPieceLanding);
    }
}

pub fn has_dropping_pieces(ctx: &mut Context) -> bool {
    ctx.world 
        .query_mut::<&PieceState>()
        .into_iter()
        .any(|state| match state {
            PieceState::DropIn {..} => true,
            _ => false,
        })
}

pub fn no_more_score_text(ctx: &mut Context) -> bool {
    ctx.world 
        .query_mut::<&Score>()
        .into_iter()
        .next()
        .is_none()
}

fn transition_match3_pieces(
    match3: Match3, 
    ctx: &mut Context, 
    grid: &Grid<Entity>,
    score_board: &mut ScoreBoard,
) {
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);

    let special_piece = match match3.shape() {
        MatchShape::ThreeLine => {
            match3.iter()
                .filter_map(|&g_pos| grid.get(g_pos).map(|id| (id, g_pos)))
                .for_each(|(id, p)| {
                    activate(world.get_state_mut(id), None, cmd, p.into(), score_board);
                });
            ctx.audio.play_sound(SoundName::BejeweledMatch3);
            return;
        },
        MatchShape::FourLine => SpecialPiece::bomb(),
        MatchShape::FiveLine => SpecialPiece::adapt(None),
        MatchShape::FiveCross => SpecialPiece::star(),
        MatchShape::FiveL => SpecialPiece::adapt(None),
        MatchShape::SixCross => SpecialPiece::star(),
        MatchShape::SevenCross => SpecialPiece::adapt(None),
    };
    
    let (&origin, rest) = match3.split_at_origin();
    let id = grid.get(origin).unwrap();
    let activation_behavior = Some(ActivationBehavior::Convert(special_piece));
    activate(world.get_state_mut(id), activation_behavior, cmd, origin.into(), score_board);
    
    rest.iter().filter_map(|&p| grid.get(p).map(|id| (id, p))).for_each(|(id, g_pos)| {
        let activation_behavior = match world.query_one_mut::<&SpecialPiece>(id).is_ok() {
            true => None,
            false => {
                let target = Vec2::from(origin);
                let speed = target.distance(g_pos.into()) / PIECE_COMBINE_TIME;
                let movement = Move { target, speed };
                Some(ActivationBehavior::Combine(movement))
            },
        };
        activate(world.get_state_mut(id), activation_behavior, cmd, g_pos.into(), score_board);
    });

    let sound = match special_piece {
        SpecialPiece::Bomb { .. } => SoundName::BejeweledMatchBomb,
        SpecialPiece::Star { .. } => SoundName::BejeweledMatchStar,
        SpecialPiece::Adapt { .. } => SoundName::BejeweledMatchAdapt,
    };
    ctx.audio.play_sound(sound);
    
    cmd.run_on(world);
}

// Transition piece to Activated with given ActivationBehavior, spawn score text
fn activate(
    state: &mut PieceState, 
    behavior: Option<ActivationBehavior>, 
    cmd: &mut CommandBuffer,
    pos: Vec2,
    score_board: &mut ScoreBoard,
) {
    if state.to_activated(behavior) {
        let score = score_board.increase_score();
        entities::spawn_score_text(cmd, score, pos);
    }
}

trait PieceContainer {
    fn get_state(&mut self, id: Entity) -> &PieceState;
    fn get_state_mut(&mut self, id: Entity) -> &mut PieceState;
    fn is_adapt_piece(&mut self, id: Entity) -> bool;
    fn get_rnd_piece(&mut self) -> Option<Entity>;
}

impl PieceContainer for World {
    fn get_state(&mut self, id: Entity) -> &PieceState {
        self.query_one_mut::<&PieceState>(id).unwrap()
    }
    
    fn get_state_mut(&mut self, id: Entity) -> &mut PieceState {
        self.query_one_mut::<&mut PieceState>(id).unwrap()
    }
    
    fn is_adapt_piece(&mut self, id: Entity) -> bool {
        match self.query_one_mut::<&SpecialPiece>(id) {
            Ok(&SpecialPiece::Adapt {..}) => true, 
            _ => false,
        }
    }
    
    fn get_rnd_piece(&mut self) -> Option<Entity> {
        let ids = self.query_mut::<Entity>().with::<&PieceId>().into_iter().collect::<Vec<_>>();
        ids.get(gen_range(0, ids.len())).copied()
    }
}

pub fn _debug_piece(ctx: &mut Context, score_board: &mut ScoreBoard) {
    use macroquad::prelude::{KeyCode, is_key_pressed};
    let (world, cmd) = (&mut ctx.world, &mut ctx.command_buffer);
    let mouse = get_virtual_mouse();
    
    world 
        .query_mut::<(&Position, &mut PieceState)>()
        .into_iter()
        .find_map(|(&Position(pos), state)| match PIECE_RECT.offset(pos).contains(mouse) {
            true => Some((state, pos)),
            false => None,
        })
        .map(|(state, pos)| if is_key_pressed(KeyCode::Key1) {
            activate(state, None, cmd, pos, score_board);
        } else if is_key_pressed(KeyCode::Key2) {
            let movement = Move { target: Vec2::ZERO, speed: PIECE_SWAP_SPEED * 2.0 };
            activate(state, Some(ActivationBehavior::Combine(movement)), cmd, pos, score_board);
        } else if is_key_pressed(KeyCode::Key3) {
            activate(state, Some(ActivationBehavior::Convert(SpecialPiece::bomb())), cmd, pos, score_board);
        } else if is_key_pressed(KeyCode::Key4) {
            activate(state, Some(ActivationBehavior::Convert(SpecialPiece::star())), cmd, pos, score_board);
        } else if is_key_pressed(KeyCode::Key5) {
            activate(state, Some(ActivationBehavior::Convert(SpecialPiece::adapt(None))), cmd, pos, score_board);
        } else if is_mouse_button_pressed(MouseButton::Right) {
            dbg!(state);
        });
        
    cmd.run_on(world);
}