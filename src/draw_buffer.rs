use macroquad::prelude::*;

enum DrawType {
    Rectangle(f32, f32, Color),
    RectangleLines(f32, f32, f32, Color),
    Circle(f32, Color),
    CircleLines(f32, f32, Color),
}

struct DrawParams {
    sort_index: u32,
    x: f32,
    y: f32,
    draw_type: DrawType,
}

impl DrawParams {
    fn new(sort_index: u32, x: f32, y: f32, draw_type: DrawType) -> Self {
        Self { sort_index, x, y, draw_type }
    }
    
    fn draw(self) {
        let (x, y) = (self.x, self.y);
        match self.draw_type {
            DrawType::Rectangle(w, h, c) => draw_rectangle(x, y, w, h, c),
            DrawType::RectangleLines(w, h, l, c) => draw_rectangle_lines(x, y, w, h, l, c),
            DrawType::Circle(r, c) => draw_circle(x, y, r, c),
            DrawType::CircleLines(r, l, c) => draw_circle_lines(x, y, r, l, c),
        };
    }
}

/// Querying ECS worlds yields entities in an artibrary order. DrawBuffer can be used to buffer
/// draw calls until after sorting the draw calls by some index.
pub struct DrawBuffer {
    index_gen: u32,
    draw_calls: Vec<DrawParams>
}

impl DrawBuffer {
    pub fn new() -> Self {
        Self { 
            index_gen: 0,
            draw_calls: Vec::new(),
        }
    }
    
    /// Provides an incrementing index for use as a sort_index. Useful for sorting by spawn order.
    pub fn generate_index(&mut self) -> u32 {
        self.index_gen += 1;
        self.index_gen
    }
    
    /// Filled rectangle centered at given position.
    pub fn rectangle(&mut self, sort_index: u32, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let (x, y) = (x - w * 0.5, y - h * 0.5);
        self.draw_calls.push(DrawParams::new(sort_index, x, y, DrawType::Rectangle(w, h, c)));
    }
    
    /// Outlined rectangle centered at given position.
    pub fn rectangle_lines(&mut self, sort_index: u32, x: f32, y: f32, w: f32, h: f32, l: f32, c: Color) {
        let (x, y) = (x - w * 0.5, y - h * 0.5);
        self.draw_calls.push(DrawParams::new(sort_index, x, y, DrawType::RectangleLines(w, h, l, c)));
    }
    
    pub fn circle(&mut self, sort_index: u32, x: f32, y: f32, r: f32, c: Color) {
        self.draw_calls.push(DrawParams::new(sort_index, x, y, DrawType::Circle(r, c)));
    }
    
    pub fn circle_lines(&mut self, sort_index: u32, x: f32, y: f32, r: f32, l: f32, c: Color) {
        self.draw_calls.push(DrawParams::new(sort_index, x, y, DrawType::CircleLines(r, l, c)));
    }
    
    pub fn draw(&mut self) {
        self.draw_calls.sort_by_key(|e| e.sort_index);
        self.draw_calls.drain(..).for_each(DrawParams::draw);
    }
}