use std::{collections::HashSet, iter::Iterator};

use macroquad::math::Vec2;

pub const GRID_W: i32 = 13;
pub const GRID_H: i32 = 09;
const GRID_SIZE: usize = (GRID_W * GRID_H) as usize;
const HEXAGON_SIZE: f32 = crate::match3_ecs::BUBBLE_RADIUS + 1.0;
const GRID_OFFSET: Vec2 = Vec2 {
    x: HEXAGON_SIZE * 1.1,
    y: HEXAGON_SIZE * 1.4,
};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct GridPosition(pub i32, pub i32);

impl GridPosition {    
    /// Creates a GridPosition given an index in grid array
    pub fn from_index(index: usize) -> Self {
        let i = index as i32;
        Self(i % GRID_W, i / GRID_W)
    }
    
    /// Returns the center point of the hexagon given a grid position.
    /// Grid orientation is Flat Top, Even columns shifted down
    pub fn to_screen_position(&self) -> Vec2 {
        let Self(x, y) = *self;
        let sx = x as f32 * 15.0 + GRID_OFFSET.x;
        let mut sy = y as f32 * HEXAGON_SIZE * 2.0 + GRID_OFFSET.y;
        if x % 2 != 0 { sy += HEXAGON_SIZE }
        Vec2::new(sx, sy)
    }
    
    /// Converts a GridPosition into an array index 
    pub fn to_index(&self) -> usize {
        let Self(x, y) = *self;
        (x + y * GRID_W) as usize
    }

    /// Return true if given GridPosition is outside of grid bounds
    pub fn out_of_bounds(&self) -> bool {
        let GridPosition(x, y) = *self;
        x < 0 || x >= GRID_W || y < 0 || y >= GRID_H
    }    

    /// Returns the 6 positions surrounding given GridPosition 
    pub fn get_adjacent_positions(&self) -> impl Iterator<Item=GridPosition> + use<> {        
        let GridPosition(gx, gy) = *self;
        let offsets = match gx % 2 == 0 {
            true => [
                (-1, 0), (0, 1), (1, 0),
                (-1, -1), (0, -1), (1, -1),
            ],
            false => [
                (-1, 1), (0, 1), (1, 1),
                (-1, 0), (0, -1), (1, 0),
            ],
        };
        
        offsets.into_iter().map(move |(ox, oy)| GridPosition(gx + ox, gy + oy))
    }
    
    pub fn get_bottom_positions(&self) -> impl Iterator<Item=GridPosition> + use<> {
        self.get_adjacent_positions().take(3)
    }
    
    /// Returns the screen distance between the two GridPositions
    pub fn distance(&self, other: Self) -> f32 {
        let p1 = self.to_screen_position();
        let p2 = other.to_screen_position();
        p1.distance(p2)
    }
}

pub struct HexGrid<T> {
    pub array: [Option<T>; GRID_SIZE],
}

impl<T: Copy> HexGrid<T> {    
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
    
    /// Returns the item at a given grid position, or None
    pub fn get(&self, pos: GridPosition) -> Option<T> {
        self.array[pos.to_index()]
    }
    
    pub fn take(&mut self, pos: GridPosition) -> Option<T> {
        self.array[pos.to_index()].take()
    }
    
    pub fn remove(&mut self, pos: GridPosition) {
        let _ = self.take(pos);
    }
    
    pub fn set(&mut self, pos: GridPosition, item: T) {
        if self.get(pos).is_some() { panic!("an item already exists in {pos:?}") }
        
        self.array[pos.to_index()] = Some(item);
    }
    
    /// Given a GridPosition, returns the neighboring open GridPosition whose screen position 
    /// is nearest to the given screen position. Returns None if no neighbor is open.
    pub fn get_nearest_open_adjacent(
        &self, 
        grid_pos: GridPosition, 
        screen_pos: Vec2
    ) -> Option<GridPosition> {      
        self.nearest_open_grid_position(grid_pos.get_adjacent_positions(), screen_pos)
    }
    
    /// Returns the open GridPosition of the top most row nearest to given screen position.
    pub fn get_nearest_open_top_row(&self, screen_pos: Vec2) -> Option<GridPosition> {
        self.nearest_open_grid_position((0..GRID_W).map(|x| GridPosition(x, 0)), screen_pos)
    }
    
    /// Returns the open GridPosition, yeilded by given grid_positions iterator, 
    /// nearest to given screen position.
    fn nearest_open_grid_position(
        &self, 
        grid_positions: impl Iterator<Item = GridPosition>, 
        screen_pos: Vec2
    ) -> Option<GridPosition> {
        grid_positions
        .filter_map(|g_pos| match !g_pos.out_of_bounds() && self.get(g_pos).is_none() {
            true => Some((g_pos, g_pos.to_screen_position().distance_squared(screen_pos))),
            false => None,
        })
        .reduce(|nearest, next| match next.1 < nearest.1 {
            true => next,
            false => nearest,
        })
        .map(|(g_pos, _)| g_pos)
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
            // If out of bounds or already visited, continue. Insert into visited otherwise.
            if current_pos.out_of_bounds() || !visited.insert(current_pos) { continue }
            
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
    
    /// Clears the Grid of all entities
    pub fn clear(&mut self) {
        self.array.iter_mut().for_each(|e| *e = None);
    }
    
    /// Returns true when no items are present on Grid 
    pub fn is_clear(&self) -> bool {
        0 == self.array 
            .iter()
            .filter_map(|e| *e)
            .count()
    }
    
    /// Returns true if bottom row is occupied by any items.
    pub fn is_bottom_row_occupied(&self) -> bool {
        self.array
            .iter()
            .rev()
            .take(GRID_W as usize)
            .any(|e| e.is_some())
    }
    
    /// Returns a list of all items that don't have an item in either position directly below.
    pub fn get_bottom_visible_items(&self) -> Vec<T> {
        let mut res = Vec::new();
        
        for i in 0..self.array.len() {
            let grid_pos = GridPosition::from_index(i);
            if let Some(item) = self.get(grid_pos) {
                let is_visible = grid_pos
                    .get_bottom_positions()
                    .filter(|g_pos| !g_pos.out_of_bounds())
                    .any(|g_pos| self.get(g_pos).is_none());
                    
                if is_visible {
                    res.push(item);
                }             
            }
        }
        
        res
    }
    
    /// Draws the Hexagon Grid
    pub fn _debug_draw(&self, ctx: &mut crate::context::Context) {
        use macroquad::{ color::{Color, GREEN} };
        use crate::draw::{ TextBox, FontSize, draw_buffer::Text };
    
        let Color { r, g, b, .. } = GREEN;
        let c = Color::new(r, g, b, 0.5);
        let rot = 90.0_f32.to_radians();
        for i in 0..GRID_SIZE {
            let g_pos = GridPosition::from_index(i);
            let pos = g_pos.to_screen_position();
            ctx.draw.poly_lines(pos, 6, HEXAGON_SIZE, rot, 1.0, c, None);
            let GridPosition(gx, gy) = g_pos;
            ctx.draw.text(
                &TextBox::new().font_size(FontSize::Small),
                &Text::string(format!("{gx},{gy}")),
                pos,
            );
        }
    }
}