mod grid;
mod systems;
mod match_3;

use macroquad::prelude::{
    is_key_pressed,
    KeyCode,
};
use hecs::Entity;
use crate::{
    Context,
    draw::Sprite,
};
use grid::{ Grid, GridPosition };
use consts::*;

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
    
    // Offsets used to determine if a given GridPosition is part of a Match3
    pub const MATCH3_CONFIGURATIONS: [[(i32, i32); 2]; 6] = [
        [(-1, 0), (-2, 0)], // two pieces to the left
        [(1, 0), (2, 0)], 	// two pieces to the right
        [(0, -1), (0, -2)], // two pieces above 
        [(0, 1), (0, 2)], 	// two pieces below
        [(-1, 0), (1, 0)], 	// middle of two pieces horizontally
        [(0, -1), (0, 1)], 	// middle of two pieces vertically
    ];
}

enum State {
    Play {
        current_piece: Option<(Entity, GridPosition)>,
    }
}

pub struct Bejeweled {
    grid: Grid<Entity>,
    select_icon: Sprite,
    state: State,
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
            false => Grid::from((0..GRID_SIZE).map(|i| entities::spawn_piece(ctx, i.into(), None))),
        };
        
        Self {
            grid,
            select_icon: ctx.assets.get_sprite("bejeweled_select"),
            state: State::Play { current_piece: None },
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let grid = &mut self.grid;
        
        match self.state {
            State::Play { ref mut current_piece } => {
                let new_piece = systems::get_clicked_idle_piece(ctx);
                systems::select_new_piece(ctx, current_piece, new_piece);
                systems::switch_to_new_selected_piece(ctx, current_piece, new_piece);
                systems::swap_selected_pieces(ctx, current_piece, new_piece);
                systems::move_pieces(ctx);
                systems::transition_swap_pieces_to_check(ctx, grid);
                let swapped_pairs = systems::get_swapped_pairs(ctx);
                systems::check_swapped_pieces(&swapped_pairs, ctx, grid);
                systems::transition_swapback_pieces_to_idle(ctx, grid);
                systems::resize_pieces(ctx);
                systems::update_despawn_pieces(ctx, grid);
                systems::transition_idle_pieces_to_fall(ctx, grid);
                systems::transition_fallen_pieces(ctx, grid);
                // systems::check_fallen_pieces(ctx, grid);
                // systems::remove_combined_pieces(ctx, grid);
                // systems::spawn_new_top_row_pieces(ctx, grid);
            }
        }
        
        systems::draw_sprites(ctx);
        systems::draw_special_piece_effect(ctx);
        systems::draw_select_icon(ctx, &self.select_icon);
        
        // grid._debug_draw();
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod components {
    use macroquad::prelude::Vec2;
    use hecs::{ CommandBuffer, Entity };
    pub use crate::{
        draw::Sprite,
        common::Position,
    };
    pub use super::{
        consts::*,
        grid::GridPosition,
    };
    
    pub struct PieceId(pub usize);
    
    pub enum PieceState {
        Idle,
        Selected,
        Combine,
        DespawnGrow,
        DespawnShrink,
        CheckSwap {
            prev_position: GridPosition,
            swap_partner: Entity,
        },
        CheckFall,
        Swap(GridPosition, Entity),
        SwapBack(GridPosition),
        Fall(GridPosition),
    }
    
    pub enum SpecialPiece {
        Bomb,
        Star,
        Adapt,
    }
    
    pub struct Move {
        pub target: Vec2,
        pub speed: f32,
    }
    pub struct Resize {
        pub target: Vec2,
        pub speed: f32,
    }
    
    impl PieceState {
        pub fn to_selected(&mut self) {
            *self = match self {
                Self::Idle => Self::Selected,
                _ => panic!(),
            };
        }
        
        pub fn to_idle(&mut self) {
            *self = match self {
                Self::Selected => Self::Idle,
                Self::CheckSwap { .. } => Self::Idle,
                Self::CheckFall => Self::Idle,
                Self::SwapBack(_) => Self::Idle,
                _ => panic!(),
            };
        }
        
        pub fn to_swap(&mut self, target: GridPosition, partner: Entity) {
            *self = match self {
                Self::Selected | Self::Idle => Self::Swap(target, partner),
                _ => panic!(),
            }
        }
        
        pub fn to_swap_back(&mut self) {
            *self = match self {
                &mut Self::CheckSwap { prev_position, .. } => Self::SwapBack(prev_position),
                _ => panic!(),
            };
        }
        
        pub fn to_check_swap(&mut self, prev_position: GridPosition) {
            *self = match self {
                &mut Self::Swap(_, swap_partner) => Self::CheckSwap { prev_position, swap_partner },
                _ => panic!(),
            };
        }
        
        pub fn to_check_fall(&mut self) {
            *self = match self {
                Self::Fall(_) => Self::CheckFall,
                _ => panic!(),
            };
        }
        
        pub fn to_despawn_grow(&mut self) {
            *self = match self {
                Self::Idle => Self::DespawnGrow,
                Self::CheckSwap { .. } => Self::DespawnGrow,
                _ => panic!(),
            };
        }
        
        pub fn to_despawn_shrink(&mut self) {
            *self = match self {
                Self::DespawnGrow => Self::DespawnShrink,
                _ => panic!(),
            };
        }
        
        pub fn to_combine(&mut self) {
            *self = match self {
                Self::Idle => Self::Combine,
                _ => panic!(),
            };
        }
        
        pub fn to_fall(&mut self, target: GridPosition) {
            *self = match self {
                Self::Idle => Self::Fall(target),
                _ => panic!(),
            };
        }
    }
    
    // pub struct IdleState;
    // pub struct SelectedState;
    // pub struct CombineState;
    // pub enum DespawnState {
        // Grow,
        // Shrink,
    // }
    // pub enum CheckState {
        // Swap {
            // prev_position: GridPosition,
            // swap_partner: Entity,
        // },
        // Fall,
    // }
    // pub struct SwapState {
        // pub target: GridPosition,
        // pub swap_partner: Entity,
    // }
    // pub struct SwapBackState {
        // pub target: GridPosition,
    // }    
    // pub struct FallState {
        // pub target: GridPosition,
    // }
    
    // pub trait PieceStateMachine {
        // fn idle_to_selected(&mut self, id: Entity);
        // fn idle_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity);
        // fn idle_to_fall(&mut self, id: Entity, target: GridPosition);
        // fn idle_to_despawn(&mut self, id: Entity);
        // fn idle_to_combine(&mut self, id: Entity, g_pos: GridPosition, target: GridPosition);
        // fn selected_to_idle(&mut self, id: Entity);
        // fn selected_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity);
        // fn swap_to_check(&mut self, id: Entity, prev_position: GridPosition, swap_partner: Entity);
        // fn swapback_to_idle(&mut self, id: Entity);
        // fn check_to_swapback(&mut self, id: Entity, target: GridPosition);
        // fn check_to_idle(&mut self, id: Entity);
        // fn check_to_despawn(&mut self, id: Entity);
        // fn check_to_idle_special(&mut self, id: Entity, special_piece: SpecialPiece);
        // fn fall_to_check(&mut self, id: Entity, grid_pos: GridPosition);
        // fn stop_movement(&mut self, id: Entity);
        // fn start_movement(&mut self, id: Entity, target: Vec2, speed: f32);
        // fn stop_resize(&mut self, id: Entity);
        // fn start_resize(&mut self, id: Entity, target: Vec2, speed: f32);
    // }
    
    // impl PieceStateMachine for CommandBuffer {
        // fn idle_to_selected(&mut self, id: Entity) {
            // self.remove_one::<IdleState>(id);
            // self.insert_one(id, SelectedState);
        // }
        
        // fn idle_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity) {
            // self.remove_one::<IdleState>(id);
            // let swap = SwapState { target, swap_partner };
            // let movement = Move { target: target.into(), speed: PIECE_SWAP_SPEED };
            // self.insert(id, (swap, movement));
        // }
        
        // fn idle_to_fall(&mut self, id: Entity, target: GridPosition) {
            // self.remove::<(IdleState, GridPosition)>(id);
            // let fall = FallState { target };
            // let movement = Move { target: target.into(), speed: PIECE_FALL_SPEED };
            // self.insert(id, (fall, movement));
        // }
        
        // fn idle_to_despawn(&mut self, id: Entity) {
            // self.remove_one::<IdleState>(id);
            // let resize = Resize { target: PIECE_MAX_SCALE, speed: PIECE_RESIZE_RATE };
            // self.insert(id, (DespawnState::Grow, resize));
        // }
        
        // fn idle_to_combine(&mut self, id: Entity, g_pos: GridPosition, target: GridPosition) {
            // self.remove_one::<IdleState>(id);
            // let speed = Vec2::distance(target.into(), g_pos.into()) / PIECE_COMBINE_TIME;
            // self.insert(id, (CombineState, Move { target: target.into(), speed }));
        // }
        
        // fn selected_to_idle(&mut self, id: Entity) {
            // self.remove_one::<SelectedState>(id);
            // self.insert_one(id, IdleState);
        // }
        
        // fn selected_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity) {
            // self.remove_one::<SelectedState>(id);
            // let swap = SwapState { target, swap_partner };
            // let movement = Move { target: target.into(), speed: PIECE_SWAP_SPEED };
            // self.insert(id, (swap, movement));
        // }
        
        // fn swap_to_check(&mut self, id: Entity, prev_position: GridPosition, swap_partner: Entity) {
            // self.remove_one::<SwapState>(id);
            // self.insert_one(id, CheckState::Swap { prev_position, swap_partner });
        // }
        
        // fn swapback_to_idle(&mut self, id: Entity) {
            // self.remove_one::<SwapBackState>(id);
            // self.insert_one(id, IdleState);
        // }
        
        // fn check_to_despawn(&mut self, id: Entity) {
            // self.remove_one::<CheckState>(id);
            // let resize = Resize { target: PIECE_MAX_SCALE, speed: PIECE_RESIZE_RATE };
            // self.insert(id, (DespawnState::Grow, resize));
        // }
        
        // fn check_to_swapback(&mut self, id: Entity, target: GridPosition) {
            // self.remove_one::<CheckState>(id);
            // let swapback = SwapBackState { target };
            // let movement = Move { target: target.into(), speed: PIECE_SWAP_SPEED };
            // self.insert(id, (swapback, movement));
        // }
        
        // fn check_to_idle(&mut self, id: Entity) {
            // self.remove_one::<CheckState>(id);
            // self.insert_one(id, IdleState);
        // }
        
        // fn check_to_idle_special(&mut self, id: Entity, special_piece: SpecialPiece) {
            // self.remove_one::<CheckState>(id);
            // self.insert(id, (IdleState, special_piece));
        // }
        
        // fn fall_to_check(&mut self, id: Entity, grid_pos: GridPosition) {
            // self.remove_one::<FallState>(id);
            // self.insert(id, (CheckState::Fall, grid_pos));
        // }
        
        // fn stop_movement(&mut self, id: Entity) {
            // self.remove_one::<Move>(id);
        // }
        
        // fn start_movement(&mut self, id: Entity, target: Vec2, speed: f32) {
            // self.insert_one(id, Move { target, speed });
        // }
        
        // fn stop_resize(&mut self, id: Entity) {
            // self.remove_one::<Resize>(id);
        // }
        
        // fn start_resize(&mut self, id: Entity, target: Vec2, speed: f32) {
            // self.insert_one(id, Resize { target, speed });
        // }
    // }
}

mod entities {
    use macroquad::prelude::rand::gen_range;
    use hecs::Entity;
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
            PieceState::Fall(g_pos),
            Position(g_pos.offset((0, -1)).into()),
            Move { target: g_pos.into(), speed: PIECE_FALL_SPEED },
            sprite,
        );
        
        ctx.world.spawn(piece)
    }
}