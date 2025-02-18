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
use components::*;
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
        selected_piece: Option<(Entity, GridPosition)>,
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
            state: State::Play { selected_piece: None },
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        
        match self.state {
            State::Play { ref mut selected_piece } => {                
                match (*selected_piece, systems::get_clicked_idle_piece(ctx)) {
                    (Some((id_a, pos_a)), Some((id_b, pos_b))) => match pos_a.is_adjacent(pos_b) {
                        true => {
                            // both selected are adjacent, transition both to SwapState
                            // prev piece is in SelectedState, new piece is in IdleState 
                            ctx.world.selected_to_swap(id_a, pos_b);
                            ctx.world.idle_to_swap(id_b, pos_a);
                            *selected_piece = None;
                        },
                        false => {
                            // newly selected piece is not adjacent to prev selected piece, 
                            // transition prev piece to IdleState, new piece to SelectedState 
                            ctx.world.selected_to_idle(id_a);
                            ctx.world.idle_to_selected(id_b);
                            *selected_piece = Some((id_b, pos_b));
                        }
                    },
                    // No previously selected piece, transition new piece to SelectedState 
                    (None, Some((id, pos))) => {
                        ctx.world.idle_to_selected(id);
                        *selected_piece = Some((id, pos));
                    },
                    _ => {},
                }
                
                systems::update_swap_piece_positions(ctx);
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
    
    pub fn update_swap_piece_positions(ctx: &mut Context) {
        let vel = PIECE_SWAP_SPEED * get_frame_time();
        
        ctx.world 
            .query_mut::<(&SwapState, &mut Position)>()
            .into_iter()
            .map(|(_, (&SwapState { target }, Position(ref mut pos)))| (target, pos))
            .for_each(|(target, pos)| *pos = pos.move_towards(target.into(), vel));
    }
}

mod components {
    use hecs::{ World, CommandBuffer, Entity };
    pub use crate::{
        draw::Sprite,
        common::Position,
    };
    pub use super::grid::GridPosition;
    
    pub struct PieceId(pub usize);
    
    pub struct IdleState;
    pub struct SelectedState;
    pub struct SwapState {
        pub target: GridPosition,
    }
    
    pub trait PieceStateMachine {
        fn idle_to_selected(&mut self, id: Entity);
        fn selected_to_idle(&mut self, id: Entity);
        fn idle_to_swap(&mut self, id: Entity, target: GridPosition);
        fn selected_to_swap(&mut self, id: Entity, target: GridPosition);
    }
    
    impl PieceStateMachine for World {
        fn idle_to_selected(&mut self, id: Entity) {
            if let Err(e) = self.exchange_one::<IdleState, SelectedState>(id, SelectedState) {
                panic!("{e}");
            }
        }
        
        fn selected_to_idle(&mut self, id: Entity) {
            if let Err(e) = self.exchange_one::<SelectedState, IdleState>(id, IdleState) {
                panic!("{e}");
            }
        }
        
        fn idle_to_swap(&mut self, id: Entity, target: GridPosition) {
            let new_state = SwapState { target };
            if let Err(e) = self.exchange_one::<IdleState, SwapState>(id, new_state) {
                panic!("{e}");
            }
        }
        
        fn selected_to_swap(&mut self, id: Entity, target: GridPosition) {
            let new_state = SwapState { target };
            if let Err(e) = self.exchange_one::<SelectedState, SwapState>(id, new_state) {
                panic!("{e}");
            }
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
    use macroquad::prelude::{ 
        Vec2,        
        Rect,
        Color,
        draw_rectangle_lines,
    };
    use super::consts::*;
    
    #[derive(Debug, Copy, Clone)]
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
        
        // pub fn take(&mut self, pos: GridPosition) -> Option<T> {
            // self.array[usize::from(pos)].take()
        // }
        
        // pub fn remove(&mut self, pos: GridPosition) {
            // let _ = self.take(pos);
        // }
        
        pub fn set(&mut self, pos: GridPosition, item: T) {
            if self.get(pos).is_some() { panic!("an item already exists in {pos:?}") }
            
            self.array[usize::from(pos)] = Some(item);
        }
        
        const _DEBUG_COLOR: Color = {
            let Color { r, b, g, .. } = macroquad::prelude::GREEN;
            Color::new(r, g, b, 0.5)
        };
        pub fn _debug_draw(&self) {
            (0..GRID_SIZE)
                .map(|i| {
                    let Vec2 { x, y } = Vec2::from(GridPosition::from(i));
                    let s = CELL_SIZE;
                    let hs = s * 0.5;
                    Rect::new(x - hs.x, y - hs.y, s.x, s.y)
                })
                .for_each(|Rect { x, y, w, h }| {
                    draw_rectangle_lines(x, y, w, h, 1.0, Self::_DEBUG_COLOR, None);
                });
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
            x < 0 || x >= GRID_W || y < 0 || y >= GRID_H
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
        
        /// Returns true if other is immediately left, right, above, or below self.
        pub fn is_adjacent(&self, other: Self) -> bool {
            let Self(x0, y0) = *self;
            let Self(x1, y1) = other;
            let dx = (x1 - x0).abs();
            let dy = (y1 - y0).abs();
            dx + dy == 1
        }
    }
}