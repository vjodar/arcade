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
    pub const GRID_W: i32 = 8;
    pub const GRID_H: i32 = 8;
    pub const GRID_SIZE: usize = (GRID_W * GRID_H) as usize;
    pub const ADJACENT_GRID_POSITIONS: [(i32, i32); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    pub const CELL_SIZE: f32 = 24.0;
    pub const CELL_OFFSET: f32 = 16.0;
}

pub struct Bejeweled {
    grid: Grid<Entity>,
}

impl Bejeweled {
    pub fn new(ctx: &mut Context) -> Self {
        let spawn_piece_iter = (0..GRID_SIZE).map(|i| entities::spawn_piece(ctx, i.into()));
        
        Self {
            grid: Grid::from(spawn_piece_iter),
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        systems::draw_sprites(ctx);
        
        match is_key_pressed(KeyCode::Backspace) {
            true => Some("MainMenu"),
            false => None,
        }
    }
}

mod components {
    pub use crate::{
        draw::Sprite,
        common::Position,
    };
    
    pub struct PieceId(pub usize);
    
    pub struct PieceState<S>(S);
    pub struct Idle;
    pub struct Swap;
    
    impl PieceState<Idle> {
        pub fn new() -> PieceState<Idle> {
            PieceState(Idle)
        }
        
        pub fn to_swap(&self) -> PieceState<Swap> {
            PieceState(Swap)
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
            sprite,
            Position(g_pos.into()),
            g_pos,
            PieceId(id),
        );
        
        ctx.world.spawn(piece)
    }
}

mod systems {
    use crate::Context;
    use super::{
        components::*,
    };
    
    pub fn draw_sprites(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Position, &Sprite)>();
        for (_, (Position(ref pos), spr)) in query {
            spr.draw(*pos, None);
        }
    }
}

mod grid {
    use macroquad::prelude::{ vec2, Vec2 };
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
            vec2(gx as f32, gy as f32) * CELL_SIZE + CELL_OFFSET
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