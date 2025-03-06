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
    
    pub fn try_get(&self, pos: GridPosition) -> Result<Option<T>, ()> {
        match pos.in_bounds() {
            true => Ok(self.get(pos)),
            false => Err(()),
        }
    }
    
    pub fn take(&mut self, pos: GridPosition) -> Option<T> {
        self.array[usize::from(pos)].take()        
    }
    
    pub fn remove(&mut self, pos: GridPosition) -> T {
        self.take(pos).unwrap()
    }
    
    pub fn set(&mut self, pos: GridPosition, item: T) {            
        self.array[usize::from(pos)] = Some(item);
    }
    
    pub fn swap(&mut self, pos_a: GridPosition, pos_b: GridPosition) {
        let (a, b) = (self.take(pos_a), self.take(pos_b));
        b.map(|item| self.set(pos_a, item));
        a.map(|item| self.set(pos_b, item));
    }
    
    /// Traverse Grid starting at start_pos, returns an Vec of all GridPositions whose item
    /// passes given 'accept' function.
    pub fn traverse(
        &self, 
        start_pos: GridPosition, 
        mut accept: impl FnMut(T) -> bool
    ) -> Vec<GridPosition> {
        let mut subgraph = Vec::from([start_pos]);
        let mut visited = HashSet::from([start_pos]);
        let mut next: Vec<_> = start_pos.get_adjacent_positions().collect();
        
        while let Some(current_pos) = next.pop() {
            if !visited.insert(current_pos) { continue }
            
            if let Some(item) = self.get(current_pos) {
                if accept(item) {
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

    pub fn get_adjacent_positions(self) -> impl Iterator<Item=Self> {
        ADJACENT_GRID_POSITIONS.iter().filter_map(move |&offset| {
            let new_pos = self.offset(offset);
            match new_pos.in_bounds() {
                true => Some(new_pos),
                false => None,
            }
        })
    }
    
    pub fn around(self) -> impl Iterator<Item=Self> {
        let diagonals = [(-1, -1), (1, -1), (-1, 1), (1, 1)].iter();
        ADJACENT_GRID_POSITIONS.iter().chain(diagonals).filter_map(move |&offset| {
            let new_pos = self.offset(offset);
            match new_pos.in_bounds() {
                true => Some(new_pos),
                false => None,
            }
        })
    }
    
    pub fn column(self) -> impl Iterator<Item=Self> {
        let Self(x, _) = self;
        (0..GRID_H)
            .map(move |y| Self(x, y))
            .filter_map(move |g_pos| match (g_pos == self, g_pos.in_bounds()) {
                (false, true) => Some(g_pos),
                _ => None,
            })
    }
    
    pub fn row(self) -> impl Iterator<Item=Self> {
        let Self(_, y) = self;
        (0..GRID_W)
            .map(move |x| Self(x, y))
            .filter_map(move |g_pos| match (g_pos == self, g_pos.in_bounds()) {
                (false, true) => Some(g_pos),
                _ => None,
            })
    }
    
    pub fn distance(self, other: Self) -> i32 {
        let Self(x0, y0) = self;
        let Self(x1, y1) = other;
        let dx = (x1 - x0).abs();
        let dy = (y1 - y0).abs();
        dx + dy
    }
    
    pub fn is_adjacent(self, other: Self) -> bool {
        other.in_bounds() && self.distance(other) == 1
    }
    
    pub fn offset(&self, offset: (i32, i32)) -> Self {
        let (off_x, off_y) = offset;
        let Self(x, y) = *self;
        Self(x + off_x, y + off_y)
    }
    
    pub fn below(&self) -> Self {
        self.offset((0, 1))
    }
    
    pub fn left(&self) -> Self {
        self.offset((-1, 0))
    }
    
    pub fn above(&self) -> Self {
        self.offset((0, -1))
    }
}