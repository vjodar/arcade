mod grid;
mod components;
mod systems;
mod match_3;

mod consts {
    use macroquad::prelude::{ Vec2, Rect };
    use crate::SCREEN_RECT;
    
    pub const GRID_W: i32 = 8;
    pub const GRID_H: i32 = 8;
    pub const GRID_SIZE: usize = (GRID_W * GRID_H) as usize;
    pub const ADJACENT_GRID_POSITIONS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    
    pub const CELL_SIZE: Vec2 = Vec2::splat(22.0);
    pub const CELL_OFFSET: Vec2 = {
        let bounds_w = GRID_W as f32 * CELL_SIZE.x;
        let bounds_h = GRID_H as f32 * CELL_SIZE.y;
        let Rect { w, h, .. } = SCREEN_RECT;
        let (diff_w, diff_h) = (w - bounds_w, h - bounds_h);
        Vec2::new((diff_w + CELL_SIZE.x) * 0.5, (diff_h + CELL_SIZE.y) * 0.5)
    };
    
    pub const PIECE_RECT: Rect = Rect {
        x: CELL_SIZE.x * -0.5,
        y: CELL_SIZE.y * -0.5,
        w: CELL_SIZE.x,
        h: CELL_SIZE.y,
    };
    pub const PIECE_SWAP_SPEED: f32 = 2.0 * 60.0;
    pub const PIECE_RESIZE_RATE: f32 = 0.12 * 60.0;
    pub const PIECE_MAX_SCALE: Vec2 = Vec2::splat(1.4);
    pub const PIECE_FALL_SPEED: f32 = 2.0 * 60.0;
    pub const PIECE_COMBINE_TIME: f32 = 0.25;
    
    pub const RAY_SIGNUMS: [[f32; 2]; 4] = [[-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0]];  
    pub const RAY_MOVESPEED: f32 = 8.0 * 60.0;
    pub const RAY_THIN_RATE: f32 = RAY_MOVESPEED * 0.15;
    pub const RAY_THICKNESS: Vec2 = {
        let size_fraction = 0.5;
        Vec2::new(CELL_SIZE.x * size_fraction, CELL_SIZE.y * size_fraction)
    };
    pub const RAY_SHOOT_DURATION: Vec2 = {
        let dist_fraction = 1.2;
        let dist_x = CELL_SIZE.x * GRID_W as f32 * dist_fraction;
        let dist_y = CELL_SIZE.y * GRID_H as f32 * dist_fraction;
        Vec2::new(dist_x / RAY_MOVESPEED, dist_y / RAY_MOVESPEED)
    };
    pub const ACTIVATOR_DELAY: f32 = 0.08;
    
    // Offsets used to determine if a given GridPosition is part of a Match3
    pub const MATCH3_CONFIGURATIONS: [[(i32, i32); 2]; 6] = [
        [(-1, 0), (-2, 0)], // two pieces to the left
        [(1, 0), (2, 0)], 	// two pieces to the right
        [(0, -1), (0, -2)], // two pieces above 
        [(0, 1), (0, 2)], 	// two pieces below
        [(-1, 0), (1, 0)], 	// middle of two pieces horizontally
        [(0, -1), (0, 1)], 	// middle of two pieces vertically
    ];

    // These offsets are used to determine if a piece can be swapped into a match3
    // . . . o . . .
    // . . o o o . .
    // . o o 3 o o .
    // o o 1 p 2 o o
    // . o o 4 o o .
    // . . o o o . .
    // . . . o . . .
    pub const VALID_SWAP_CONFIGURATIONS: [[(i32, i32); 2]; 16] = [
        [(-3, 0), (-2, 0)], [(-1, -1), (-1, 1)], [(-1, -1), (-1, -2)], [(-1, 1), (-1, 2)],
        [(3, 0), (2, 0)], [(1, -1), (1, 1)], [(1, -1), (1, -2)], [(1, 1), (1, 2)],
        [(0, -3), (0, -2)], [(-1, -1), (1, -1)], [(-1, -1), (-2, -1)], [(1, -1), (2, -1)],
        [(0, 3), (0, 2)], [(-1, 1), (1, 1)], [(-1, 1), (-2, 1)], [(1, 1), (2, 1)],
    ];
    
    pub const MAX_SCORE: f32 = 100.0;
    pub const PROGRESS_BAR_H: f32 = 10.0;
    pub const PROGRESS_BAR: Rect = Rect { 
        x: 1.0,
        y: SCREEN_RECT.h - PROGRESS_BAR_H - 1.0,
        w: SCREEN_RECT.w - 2.0,
        h: PROGRESS_BAR_H,
    };
}

use macroquad::prelude::{
    is_key_pressed,
    KeyCode,
    rand::gen_range,
};
use hecs::Entity;
use crate::{
    Context,
    SCREEN_RECT,
    draw::{ Sprite, TextParams },
};
use consts::*;
use grid::{ Grid, GridPosition };
use components::SpecialPiece;

enum State {
    Play {
        current_piece: Option<(Entity, GridPosition)>,
        valid_move: Option<GridPosition>,
    },
    SpecialPieceActivation(GridPosition),
    GameOver,
}

pub struct Bejeweled {
    grid: Grid<Entity>,
    select_icon: Sprite,
    state: State,
    current_score: f32,
}

impl Bejeweled {
    pub fn new(ctx: &mut Context) -> Self {
        
        let debug = true;
        let debug_grid = [
            0, 1, 0, 1, 0, 1, 0, 1,
            1, 0, 2, 0, 1, 0, 1, 0,
            0, 1, 0, 1, 0, 1, 0, 1,
            1, 0, 1, 0, 1, 0, 1, 0,
            2, 2, 3, 2, 2, 1, 0, 1,
            1, 0, 2, 0, 1, 0, 1, 0,
            0, 1, 3, 1, 0, 1, 0, 1,
            1, 0, 3, 0, 1, 0, 1, 0,
        ];
        
        let grid = match debug {
            true => Grid::from(
                debug_grid
                    .iter()
                    .enumerate()
                    .map(|(i, &id)| entities::spawn_piece(ctx, i.into(), Some(id)))
            ),
            false => starting_grid(ctx),
        };
        
        // Find an initial valid move. On rare occasion when none exist, turn a random piece 
        // into an Adapt piece to create a valid move
        let valid_move = match systems::get_valid_move_skip_checks(ctx, &grid) {
            None => {
                let rnd_pos = GridPosition::from(gen_range(0, GRID_SIZE));
                let selected_id = grid.get(rnd_pos).unwrap();
                ctx.world.insert_one(selected_id, SpecialPiece::Adapt(None)).unwrap();
                Some(rnd_pos)
            },
            valid => valid,
        };
        
        Self {
            grid,
            select_icon: ctx.assets.get_sprite("bejeweled_select"),
            state: State::Play { current_piece: None, valid_move },
            current_score: 0.0,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let grid = &mut self.grid;
        
        match &mut self.state {
            State::Play { current_piece, valid_move } => {
                systems::update_current_piece_ref(ctx, current_piece);
                let new_piece = systems::get_clicked_idle_piece(ctx);
                systems::select_new_piece(ctx, current_piece, new_piece);
                systems::switch_to_new_selected_piece(ctx, current_piece, new_piece);
                if systems::swap_selected_pieces(ctx, current_piece, new_piece) {
                    *valid_move = None;
                }
                systems::move_pieces(ctx);
                systems::transition_swap_pieces_to_check(ctx, grid);
                let swapped_pairs = systems::get_swapped_pairs(ctx);
                systems::check_swapped_pieces(&swapped_pairs, ctx, grid);
                systems::transition_swapback_pieces_to_idle(ctx, grid);
                systems::resize_pieces(ctx);
                systems::update_despawn_pieces(ctx, grid);
                systems::transition_pieces_to_fall(ctx, grid);
                systems::transition_fallen_pieces(ctx, grid);
                systems::check_fallen_pieces(ctx, grid);
                systems::remove_combined_pieces(ctx, grid);
                systems::spawn_new_top_row_pieces(ctx, grid);
                systems::run_convert_timers(ctx);
                systems::convert_pieces(ctx);
                systems::_debug_piece(ctx);
                systems::activate_regular_pieces(ctx);
                let active_special_piece = systems::get_activate_special_piece(ctx);
                
                if valid_move.is_none() { 
                    match systems::get_valid_move(ctx, grid) {
                        Err(_) => (),
                        Ok(None) => self.state = State::GameOver,
                        Ok(valid) => *valid_move = valid,
                    }
                }
                
                if let Some(g_pos) = active_special_piece {
                    systems::spawn_special_piece_entities(ctx, grid, g_pos);
                    self.state = State::SpecialPieceActivation(g_pos);
                }
            },
            
            State::SpecialPieceActivation(special_piece_pos) => {
                systems::resize_pieces(ctx);
                systems::update_despawn_pieces(ctx, grid);
                systems::shoot_rays(ctx);
                systems::run_ray_shoot_timers(ctx);
                systems::thin_rays(ctx);
                systems::remove_rays_spawn_activators(ctx);
                systems::run_activators(ctx, grid);
                systems::activate_regular_pieces(ctx);
                
                if systems::no_more_special_effect_entities(ctx) { 
                    systems::transition_special_piece(ctx, grid, *special_piece_pos);
                    self.state = State::Play { current_piece: None, valid_move: None };
                }
            },
            
            State::GameOver => if is_key_pressed(KeyCode::Space) {
                return Some("Bejeweled");
            },
        }
        
        match self.state {
            State::Play { .. } => {
                systems::draw_sprites(ctx);
                systems::draw_special_piece_effect(ctx);
                systems::draw_select_icon(ctx, &self.select_icon);
                systems::draw_progress_bar(self.current_score);
                // grid._debug_draw();                
            },
            
            State::SpecialPieceActivation(_) => {
                systems::draw_sprites(ctx);
                systems::draw_rays(ctx);
            },
            
            State::GameOver => {
                systems::draw_sprites(ctx);
                TextParams::new().draw("Game Over!", SCREEN_RECT.center(), None);
            },
        }
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

// Create an initial grid layout with no immediate Match3's.
// Start with a fully random board, then iterate through each piece on the grid.
// For any two matching pieces in a row to the left or above, set the current piece 
// to be any other piece_id so that a Match3 won't be formed
fn starting_grid(ctx: &mut Context) -> Grid<Entity> {
    let max_id = ctx.assets.get_sprite_names("bejeweled_pieces").len();
    let rnd_id = || gen_range(0, max_id);
    let rnd_except = |except: &[usize]| {
        let valid = (0..max_id).filter(|i| !except.contains(i)).collect::<Vec<_>>();
        valid[gen_range(0, valid.len())]
    };    
    let mut id_grid = Grid::from((0..GRID_SIZE).map(|_| rnd_id()));
    
    (0..GRID_SIZE)
        .map(|i| GridPosition::from(i))
        .map(|p| (p, p.left(), p.left().left(), p.above(), p.above().above()))
        .for_each(|(p, l_pos, ll_pos, u_pos, uu_pos)| {
            let (l_res, ll_res) = (id_grid.try_get(l_pos), id_grid.try_get(ll_pos));
            let (u_res, uu_res) = (id_grid.try_get(u_pos), id_grid.try_get(uu_pos));
            
            match (l_res, ll_res, u_res, uu_res) {
                (Ok(Some(l)), Ok(Some(ll)), Ok(Some(u)), Ok(Some(uu))) => {
                    match (l == ll, u == uu, l == u) {
                        (true, true, true) => id_grid.set(p, rnd_except(&[l])),
                        (true, true, false) => id_grid.set(p, rnd_except(&[l, u])),
                        (true, false, _) => id_grid.set(p, rnd_except(&[l])),
                        (false, true, _) => id_grid.set(p, rnd_except(&[u])),
                        _ => (),
                    }
                }
                (Ok(Some(l)), Ok(Some(ll)), ..) if l == ll => id_grid.set(p, rnd_except(&[l])),
                (.., Ok(Some(u)), Ok(Some(uu))) if u == uu => id_grid.set(p, rnd_except(&[u])),
                _ => (),
            }
        });
    
    let spawn_iter = (0..GRID_SIZE).map(|i| {
       let pos = GridPosition::from(i);
       let piece_id = id_grid.get(pos).unwrap();
       entities::spawn_piece(ctx, pos, Some(piece_id))
    });
    
    Grid::from(spawn_iter)
}

mod entities {
    use macroquad::prelude::{ Vec2, rand::gen_range };
    use hecs::{ Entity, CommandBuffer };
    use crate::Context;
    use super::{
        components::*,
        grid::GridPosition,
    };
    
    pub fn spawn_piece(ctx: &mut Context, g_pos: GridPosition, piece_id: Option<usize>) -> Entity {
        let sprite_names = ctx.assets.get_sprite_names("bejeweled_pieces");        
        let id = piece_id.unwrap_or_else(|| gen_range(0, sprite_names.len()));
        let sprite = ctx.assets.get_sprite(sprite_names[id]);
        
        let piece = (
            PieceId(id),
            PieceState::Idle,
            Position(g_pos.into()),
            g_pos,
            sprite,
        );
        
        ctx.world.spawn(piece)
    }
    
    pub fn spawn_falling_piece(ctx: &mut Context, g_pos: GridPosition, piece_id: Option<usize>) -> Entity {
        let sprite_names = ctx.assets.get_sprite_names("bejeweled_pieces");        
        let id = piece_id.unwrap_or_else(|| gen_range(0, sprite_names.len()));
        let sprite = ctx.assets.get_sprite(sprite_names[id]);
        
        let piece = (
            PieceId(id),
            PieceState::Fall,
            Position(g_pos.above().into()),
            g_pos,
            Move { target: g_pos.into(), speed: PIECE_FALL_SPEED },
            sprite,
        );
        
        ctx.world.spawn(piece)
    }
    
    pub fn spawn_bomb_explosion(ctx: &mut Context, g_pos: GridPosition) {
        todo!();
    }
    
    pub fn spawn_star_rays(ctx: &mut Context, g_pos: GridPosition) {
        let rays_spawn_iter = RAY_SIGNUMS
            .iter()
            .map(|&signum| match signum {
                [0.0, _] => (signum, RAY_THICKNESS.y, RAY_SHOOT_DURATION.y),
                [_, 0.0] => (signum, RAY_THICKNESS.x, RAY_SHOOT_DURATION.x),
                _ => unreachable!(),
            })
            .map(|(signum, ray_thickness, shoot_duration)| (
                Ray(g_pos.into(), ray_thickness),
                RayState::Shoot(Timer::new(shoot_duration, true)),
                Velocity(Vec2::from_array(signum) * RAY_MOVESPEED),
                g_pos,
            ));
        
        ctx.world.spawn_batch(rays_spawn_iter);
    }
    
    pub fn spawn_activator(cmd: &mut CommandBuffer, g_pos: GridPosition, delay: f32) {
        let activator = (
            Activator(Timer::new(delay, true)),
            g_pos,
        );
        
        cmd.spawn(activator);
    }
}