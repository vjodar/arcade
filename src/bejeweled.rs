mod grid;
mod systems;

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
    pub const PIECE_SHRINK_FACTOR: f32 = 0.1 * 60.0;
    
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
        let grid = Grid::from((0..GRID_SIZE).map(|i| entities::spawn_piece(ctx, i.into())));
        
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
                systems::update_swap_piece_positions(ctx);
                systems::transition_swap_pieces_to_check(ctx, grid);
                let swapped_pairs = systems::get_swapped_pairs(ctx);
                systems::check_swapped_pieces(&swapped_pairs, ctx, grid);
                systems::update_swapback_piece_positions(ctx);
                systems::transition_swapback_pieces_to_idle(ctx, grid);
                systems::shrink_pieces(ctx);
                systems::remove_shrunk_pieces(ctx);
            }
        }
        
        systems::draw_sprites(ctx);
        systems::draw_select_icon(ctx, &self.select_icon);
        
        // grid._debug_draw();
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod match_3 {
    use super::{
        consts::MATCH3_CONFIGURATIONS,
        grid::GridPosition,
    };
    
    #[derive(Debug)]
    pub enum MatchShape {
        ThreeLine,
        FourLine,
        FiveLine,
        FiveL,
        SixL,
        SevenL,
    }
    
    pub struct Match3 {
        positions: Vec<GridPosition>,
        shape: MatchShape,
    }
    
    impl Match3 {        
        pub fn new(positions: Vec<GridPosition>) -> Self {
            let shape = match positions.len() {
                0..3 => unreachable!(),
                3 => MatchShape::ThreeLine,
                4 => MatchShape::FourLine,
                5 => match get_max_bounds_dimension(&positions) {
                    1 => MatchShape::FiveLine,
                    _ => MatchShape::FiveL,
                },
                6 => MatchShape::SixL,
                7 => MatchShape::SevenL,
                8.. => unreachable!(),
            };
            
            Self { positions, shape }
        }
        
        pub fn iter(&self) -> impl Iterator<Item = GridPosition> + '_ {
            self.positions.iter().map(|&g_pos| g_pos)
        }
    }
    
    impl TryFrom<Vec<GridPosition>> for Match3 {
        type Error = ();
        
        fn try_from(subgraph: Vec<GridPosition>) -> Result<Self, Self::Error> {
            if subgraph.len() < 3 { return Err(()) }
            
            let valid: Vec<_> = subgraph
                .iter()
                .filter_map(|&g_pos| match MATCH3_CONFIGURATIONS
                        .iter()
                        .any(|offsets| offsets
                            .iter()
                            .map(|&off| g_pos.offset(off))
                            .all(|pos| subgraph.contains(&pos)))
                    {
                        true => Some(g_pos),
                        false => None,
                    })
                .collect();

            Ok(Self::new(valid))
        }
    }
    
    // Returns the larger dimension of the bounds of given subgraph
    fn get_max_bounds_dimension(subgraph: &[GridPosition]) -> i32 {
        let x_min = subgraph.iter().map(|pos| pos.0).min().unwrap();
        let x_max = subgraph.iter().map(|pos| pos.0).max().unwrap();
        let y_min = subgraph.iter().map(|pos| pos.1).min().unwrap();
        let y_max = subgraph.iter().map(|pos| pos.1).max().unwrap();
        i32::max(x_max - x_min, y_max - y_min)
    }
}

mod components {
    use hecs::{ CommandBuffer, Entity };
    pub use crate::{
        draw::Sprite,
        common::Position,
    };
    pub use super::grid::GridPosition;
    
    pub struct PieceId(pub usize);
    
    pub struct IdleState;
    pub struct SelectedState;
    pub enum CheckState {
        Swap {
            prev_position: GridPosition,
            swap_partner: Entity,
        },
        Fall,
    }
    pub struct SwapState {
        pub target: GridPosition,
        pub swap_partner: Entity,
    }
    pub struct SwapBackState {
        pub target: GridPosition,
    }    
    pub struct ShrinkState;
    
    pub trait PieceStateMachine {
        fn idle_to_selected(&mut self, id: Entity);
        fn selected_to_idle(&mut self, id: Entity);
        fn idle_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity);
        fn selected_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity);
        fn swap_to_check(&mut self, id: Entity, prev_position: GridPosition, swap_partner: Entity);
        fn check_to_swapback(&mut self, id: Entity, target: GridPosition);
        fn check_to_idle(&mut self, id: Entity);
        fn swapback_to_idle(&mut self, id: Entity);
        fn check_to_shrink(&mut self, id: Entity);
    }
    
    impl PieceStateMachine for CommandBuffer {
        fn idle_to_selected(&mut self, id: Entity) {
            self.remove_one::<IdleState>(id);
            self.insert_one(id, SelectedState);
        }
        
        fn selected_to_idle(&mut self, id: Entity) {
            self.remove_one::<SelectedState>(id);
            self.insert_one(id, IdleState);
        }
        
        fn idle_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity) {
            self.remove_one::<IdleState>(id);
            self.insert_one(id, SwapState { target, swap_partner });
        }
        
        fn selected_to_swap(&mut self, id: Entity, target: GridPosition, swap_partner: Entity) {
            self.remove_one::<SelectedState>(id);
            self.insert_one(id, SwapState { target, swap_partner });
        }
        
        fn swap_to_check(&mut self, id: Entity, prev_position: GridPosition, swap_partner: Entity) {
            self.remove_one::<SwapState>(id);
            self.insert_one(id, CheckState::Swap { prev_position, swap_partner });
        }
        
        fn check_to_shrink(&mut self, id: Entity) {
            self.remove_one::<CheckState>(id);
            self.insert_one(id, ShrinkState);
        }
        
        fn check_to_swapback(&mut self, id: Entity, target: GridPosition) {
            self.remove_one::<CheckState>(id);
            self.insert_one(id, SwapBackState { target });
        }
        
        fn check_to_idle(&mut self, id: Entity) {
            self.remove_one::<CheckState>(id);
            self.insert_one(id, IdleState);
        }
        
        fn swapback_to_idle(&mut self, id: Entity) {
            self.remove_one::<SwapBackState>(id);
            self.insert_one(id, IdleState);
        }
    }
}

mod entities {
    use macroquad::prelude::rand::gen_range;
    use hecs::Entity;
    use crate::Context;
    use super::{
        components::*,
        grid::GridPosition,
    };
    
    pub fn spawn_piece(ctx: &mut Context, g_pos: GridPosition) -> Entity {
        let sprite_names = ctx.assets.get_sprite_names("bejeweled_pieces");        
        let id = gen_range(0, sprite_names.len());
        let sprite = ctx.assets.get_sprite(sprite_names[id]);
        
        let piece = (
            PieceId(id),
            sprite,
            Position(g_pos.into()),
            g_pos,
            IdleState,
        );
        
        ctx.world.spawn(piece)
    }
}