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
        let spawn_piece_iter = (0..GRID_SIZE).map(|i| entities::spawn_piece(ctx, i.into()));
        
        Self {
            grid: Grid::from(spawn_piece_iter),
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
                let match_3s = systems::find_match_3s(ctx, grid);
                systems::remove_match3_pieces(ctx, grid, &match_3s);
                systems::transition_swap_partners(ctx, grid, &match_3s);
                systems::update_swapback_piece_positions(ctx);
                systems::transition_swapback_pieces_to_idle(ctx, grid);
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

mod systems {
    use std::collections::HashSet;
    use macroquad::prelude::{
        is_mouse_button_pressed,
        MouseButton,
        get_frame_time,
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
        ctx.command_buffer.selected_to_swap(id_a, pos_b);
        ctx.command_buffer.idle_to_swap(id_b, pos_a);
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
                true => Some((id, g_pos, state.target)),
                false => None,
            })
            .for_each(|(id, g_pos, target)| {
                ctx.command_buffer.swap_to_check(id, *g_pos);
                *g_pos = target;
                grid.set(target, id);
            });
            
        ctx.command_buffer.run_on(&mut ctx.world);
    }
    
    pub fn find_match_3s(ctx: &mut Context, grid: &mut Grid<Entity>) -> HashSet<GridPosition> {
        let check_pieces: Vec<_> = ctx.world 
            .query_mut::<(&PieceId, &GridPosition)>()
            .with::<&CheckState>()
            .into_iter()
            .map(|(_, (&PieceId(piece), g_pos))| (piece, *g_pos))
            .collect();
        
        check_pieces
            .into_iter()
            .filter_map(|(piece_a, g_pos)| {
                let subgraph = grid.traverse(g_pos, |id| {
                    let query = ctx.world.query_one_mut::<(&IdleState, &PieceId)>(id);
                    let Result::Ok((_, &PieceId(piece_b))) = query else { return false };
                    piece_a == piece_b
                });
                
                match subgraph.len() > 2 {
                    true => Some(subgraph),
                    false => None,
                }                
            })
            .flatten()
            .collect()
    }
    
    pub fn remove_match3_pieces(
        ctx: &mut Context, 
        grid: &mut Grid<Entity>, 
        match_3s: &HashSet<GridPosition>,
    ) {
        match_3s.iter().for_each(|g_pos| ctx.command_buffer.despawn(grid.remove(*g_pos)));
        ctx.command_buffer.run_on(&mut ctx.world);
    }
    
    // Any CheckState pieces remaining due to not being in match_3s will either remain in 
    // new GridPosition in IdleState or return to previous position in SwapBackState.
    pub fn transition_swap_partners(
        ctx: &mut Context, 
        grid: &mut Grid<Entity>, 
        match_3s: &HashSet<GridPosition>,
    ) {
        ctx.world
            .query_mut::<(&CheckState, &GridPosition)>()
            .into_iter()
            .for_each(|(id, (state, g_pos))| match match_3s.contains(&state.prev_position) {
                true => {
                    ctx.command_buffer.check_to_idle(id);
                    grid.set(*g_pos, id);
                },
                false => ctx.command_buffer.check_to_swapback(id, state.prev_position),
            });
            
        ctx.command_buffer.run_on(&mut ctx.world);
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
    pub struct CheckState {
        pub prev_position: GridPosition,
    }
    pub struct SwapState {
        pub target: GridPosition,
    }
    pub struct SwapBackState {
        pub target: GridPosition,
    }
    
    pub trait PieceStateMachine {
        fn idle_to_selected(&mut self, id: Entity);
        fn selected_to_idle(&mut self, id: Entity);
        fn idle_to_swap(&mut self, id: Entity, target: GridPosition);
        fn selected_to_swap(&mut self, id: Entity, target: GridPosition);
        fn swap_to_check(&mut self, id: Entity, prev_position: GridPosition);
        fn check_to_swapback(&mut self, id: Entity, target: GridPosition);
        fn check_to_idle(&mut self, id: Entity);
        fn swapback_to_idle(&mut self, id: Entity);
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
        
        fn idle_to_swap(&mut self, id: Entity, target: GridPosition) {
            self.remove_one::<IdleState>(id);
            self.insert_one(id, SwapState { target });
        }
        
        fn selected_to_swap(&mut self, id: Entity, target: GridPosition) {
            self.remove_one::<SelectedState>(id);
            self.insert_one(id, SwapState { target });
        }
        
        fn swap_to_check(&mut self, id: Entity, prev_position: GridPosition) {
            self.remove_one::<SwapState>(id);
            self.insert_one(id, CheckState { prev_position });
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

mod grid {
    use std::collections::HashSet;
    use macroquad::prelude::{ 
        Vec2,        
        Rect,
        Color,
        draw_rectangle_lines,
    };
    use super::consts::*;
    
    #[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
    pub struct GridPosition(pub i32, pub i32);
    
    pub struct Grid<T> {
        array: [Option<T>; GRID_SIZE],
    }
    
    impl<T: Copy> Grid<T> {        
        pub fn new() -> Self {
            Self {
                array: [None; GRID_SIZE],
            }
        }
        
        pub fn from(iter: impl Iterator<Item=T>) -> Self {
            let mut grid = Self::new();
            grid.array.iter_mut().zip(iter).for_each(|(slot, item)| *slot = Some(item));
            grid
        }
        
        pub fn get(&self, pos: GridPosition) -> Option<T> {
            self.array[usize::from(pos)]
        }
        
        pub fn remove(&mut self, pos: GridPosition) -> T {
            self.array[usize::from(pos)].take().unwrap()
        }
        
        pub fn set(&mut self, pos: GridPosition, item: T) {            
            self.array[usize::from(pos)] = Some(item);
        }
        
        /// Traverse Grid starting at start_pos, returns an Vec of all GridPositions whose item
        /// passes given 'accept' function.
        pub fn traverse(
            &mut self, 
            start_pos: GridPosition, 
            mut accept: impl FnMut(T) -> bool
        ) -> Vec<GridPosition> {
            let mut subgraph = Vec::from([start_pos]);
            let mut visited = HashSet::from([start_pos]);
            let mut next: Vec<_> = start_pos.get_adjacent_positions().collect();
            
            while let Some(current_pos) = next.pop() {
                if !visited.insert(current_pos) { continue }
                
                // If there is an item in the current position and passing it to 'accept'
                // returns true, add current grid position to subgraph.
                if let Some(entity_id) = self.get(current_pos) {
                    if accept(entity_id) {
                        subgraph.push(current_pos);
                        next.extend(current_pos.get_adjacent_positions());
                    }
                }
            }
            
            subgraph
        }
        
        pub fn _debug_draw(&self) {
            let Color { r, b, g, .. } = macroquad::prelude::GREEN;
            let c = Color::new(r, g, b, 0.5);
            
            (0..GRID_SIZE)
                .map(|i| {
                    let Vec2 { x, y } = Vec2::from(GridPosition::from(i));
                    let s = CELL_SIZE;
                    let hs = s * 0.5;
                    Rect::new(x - hs.x, y - hs.y, s.x, s.y)
                })
                .for_each(|Rect { x, y, w, h }| draw_rectangle_lines(x, y, w, h, 1.0, c, None));
        }
    }
    
    impl From<GridPosition> for usize {
        fn from(g_pos: GridPosition) -> usize {
            let GridPosition(x, y) = g_pos;
            (x + y * GRID_W) as usize
        }
    }
    
    impl From<GridPosition> for Vec2 {
        fn from(g_pos: GridPosition) -> Vec2 {
            let GridPosition(gx, gy) = g_pos;
            Vec2::new(gx as f32, gy as f32) * CELL_SIZE + CELL_OFFSET
        }
    }
    
    impl From<usize> for GridPosition {
        fn from(index: usize) -> GridPosition {
            let i = index as i32;
            GridPosition(i % GRID_W, i / GRID_W)
        }
    }

    impl GridPosition {
        pub fn in_bounds(&self) -> bool {
            let GridPosition(x, y) = *self;
            x >= 0 && x < GRID_W && y >= 0 && y < GRID_H
        }    

        pub fn get_adjacent_positions(&self) -> impl Iterator<Item=GridPosition> {        
            let GridPosition(gx, gy) = *self;            
            ADJACENT_GRID_POSITIONS.iter().filter_map(move |(ox, oy)| {
                let new_pos = GridPosition(gx + ox, gy + oy);
                match new_pos.in_bounds() {
                    true => Some(new_pos),
                    false => None,
                }
            })
        }
        
        pub fn is_adjacent(&self, other: Self) -> bool {
            other.in_bounds() && {
                let Self(x0, y0) = *self;
                let Self(x1, y1) = other;
                let dx = (x1 - x0).abs();
                let dy = (y1 - y0).abs();
                dx + dy == 1                
            }
        }
    }
}