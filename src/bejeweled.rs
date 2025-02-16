use macroquad::prelude::{
    is_key_pressed,
    KeyCode,
};
use hecs::Entity;
use crate::{
    Context,
};
use grid::Grid;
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
    pub const RAISED_PIECE_SCALE: Vec2 = Vec2::splat(1.2);
}

enum State {
    SelectFirstPiece,
    SelectSecondPiece,
    Swap,
}

pub struct Bejeweled {
    grid: Grid<Entity>,
    state: State,
}

impl Bejeweled {
    pub fn new(ctx: &mut Context) -> Self {
        let spawn_piece_iter = (0..GRID_SIZE).map(|i| entities::spawn_piece(ctx, i.into()));
        
        Self {
            grid: Grid::from(spawn_piece_iter),
            state: State::SelectFirstPiece,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let grid = &mut self.grid;
        
        match self.state {
            State::SelectFirstPiece => {
                systems::raise_mouse_over_pieces(ctx);
                systems::idle_mouse_off_pieces(ctx);
            },            
            State::SelectSecondPiece => {},            
            State::Swap => {},
        }
        
        systems::draw_idle_pieces(ctx);
        systems::draw_raised_pieces(ctx);
        
        // grid._debug_draw();
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod components {
    use hecs::{ CommandBuffer, Entity };
    pub use crate::{
        draw::Sprite,
        common::Position,
    };
    
    pub struct PieceId(pub usize);
    
    pub struct IdleState;
    pub struct RaisedState;
    
    impl IdleState {
        pub fn to_raised(&self, cmd: &mut CommandBuffer, id: Entity) {
            cmd.remove_one::<IdleState>(id);
            cmd.insert_one(id, RaisedState);
        }
    }
    
    impl RaisedState {
        pub fn to_idle(&self, cmd: &mut CommandBuffer, id: Entity) {
            cmd.remove_one::<RaisedState>(id);
            cmd.insert_one(id, IdleState);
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
        let sprite_names = ctx.assets.get_sprite_names("match3");        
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

mod systems {
    use crate::{
        Context,
        get_virtual_mouse,
    };
    use macroquad::prelude::Vec2;
    use super::{
        consts::*,
        components::*,
    };
    
    pub fn draw_idle_pieces(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Position, &Sprite)>()
            .with::<&IdleState>()
            .into_iter()
            .map(|(_, (&Position(pos), spr))| (pos, spr))
            .for_each(|(pos, spr)| spr.draw(pos, None))
    }
    
    pub fn draw_raised_pieces(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Position, &mut Sprite)>()
            .with::<&RaisedState>()
            .into_iter()
            .map(|(_, (&Position(pos), spr))| (pos, spr))
            .for_each(|(pos, spr)| {
                spr.set_scale(RAISED_PIECE_SCALE);
                spr.draw(pos, None);
                spr.set_scale(Vec2::ONE);
            });
    }
    
    pub fn raise_mouse_over_pieces(ctx: &mut Context) {
        let (mx, my) = get_virtual_mouse();
        let mouse = Vec2::new(mx, my);
        
        ctx.world
            .query_mut::<(&Position, &IdleState)>()
            .into_iter()
            .map(|(id, (&Position(pos), idle))| (id, PIECE_RECT.offset(pos), idle))
            .filter_map(|(id, piece_rect, idle)| match piece_rect.contains(mouse) {
                true => Some((id, idle)),
                false => None,
            })
            .for_each(|(id, idle)| idle.to_raised(&mut ctx.command_buffer, id));
        
        ctx.command_buffer.run_on(&mut ctx.world);
    }
    
    pub fn idle_mouse_off_pieces(ctx: &mut Context) {
        let (mx, my) = get_virtual_mouse();
        let mouse = Vec2::new(mx, my);
        
        ctx.world
            .query_mut::<(&Position, &RaisedState)>()
            .into_iter()
            .map(|(id, (&Position(pos), raised))| (id, PIECE_RECT.offset(pos), raised))
            .filter_map(|(id, piece_rect, raised)| match piece_rect.contains(mouse) {
                true => None,
                false => Some((id, raised)),
            })
            .for_each(|(id, raised)| raised.to_idle(&mut ctx.command_buffer, id));
        
        ctx.command_buffer.run_on(&mut ctx.world);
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
    }
}