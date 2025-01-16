use macroquad::prelude::*;
use hecs::Entity;

const GRID_W: i32 = 10;
const GRID_H: i32 = 10;
const GRID_SIZE: usize = (GRID_W * GRID_H) as usize;
const HEXAGON_SIZE: f32 = 9.0;
const GRID_OFFSET: Vec2 = Vec2 {
    x: HEXAGON_SIZE * 1.5,
    y: HEXAGON_SIZE,
};

// Position offsets resulting in positions adjacent to center hexagon
const ADJACENT_OFFSETS: [(i32, i32); 6] = [
    (0, -1), (1, -1),
    (-1, 0), (1, 0),
    (0, 1), (1, 1),
];

#[derive(Debug, Copy, Clone)]
pub struct GridPosition(pub i32, pub i32);

impl GridPosition {    
    /// Creates a GridPosition given an index in grid array
    pub fn from_index(index: usize) -> Self {
        let i = index as i32;
        Self(i % GRID_W, i / GRID_W)
    }
    
    /// Returns the center point of the hexagon given a grid position.
    /// Grid orientation is Pointy Top, Odd rows shifted right
    pub fn to_screen_position(&self) -> Vec2 {
        let Self(x, y) = *self;
        let mut sx = x as f32 * HEXAGON_SIZE * 2.0 + GRID_OFFSET.x;
        let sy = y as f32 * HEXAGON_SIZE * 1.5 + GRID_OFFSET.y;
        if y % 2 != 0 { sx += HEXAGON_SIZE }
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
}

pub struct HexGrid {
    array: [Option<Entity>; GRID_SIZE],
}

impl HexGrid {
    pub fn new() -> Self {
        Self {
            array: [None; GRID_SIZE],
        }
    }
    
    /// Returns the ID of the entity at a given grid position, or None
    pub fn get(&self, pos: GridPosition) -> Option<Entity> {
        self.array[pos.to_index()]
    }
    
    pub fn set(&mut self, pos: GridPosition, entity: Entity) {
        if self.get(pos).is_some() { panic!("bubble already exists in {pos:?}") }
        
        self.array[pos.to_index()] = Some(entity);
    }
    
    /// Given a GridPosition, returns the neighboring open GridPosition whose screen position 
    /// is nearest to the given screen position. Returns None if no neighbor is open.
    pub fn get_nearest_open_adjacent(
        &mut self, 
        grid_pos: GridPosition, 
        screen_pos: Vec2
    ) -> Option<GridPosition> {
        let GridPosition(gx, gy) = grid_pos;
        ADJACENT_OFFSETS
            .into_iter()
            .filter_map(|(off_x, off_y)| {
                let g_pos = GridPosition(gx + off_x, gy + off_y);
                match !g_pos.out_of_bounds() && self.get(g_pos).is_none() {
                    true => Some((g_pos, g_pos.to_screen_position().distance_squared(screen_pos))),
                    false => None,
                }
            })
            .reduce(|nearest, next|  match next.1 < nearest.1 {
                true => next,
                false => nearest,
            })
            .map(|(g_pos, _)| g_pos)
    }
    
    /// Draws the Hexagon Grid
    pub fn _debug_draw(&self) {
        let Color { r, g, b, .. } = GREEN;
        let c = Color::new(r, g, b, 0.5);
        for i in 0..GRID_SIZE {
            let pos = GridPosition::from_index(i).to_screen_position();
            draw_poly_lines(pos.x, pos.y, 6, HEXAGON_SIZE, 90.0_f32.to_radians(), 1.0, c, None);
        }
    }
}