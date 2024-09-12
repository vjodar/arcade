use std::cmp::Ordering;
use macroquad::prelude::*;
use crate::{
    assets::Sprite,
};

/// Component used to sort draw calls in the DrawBuffer.
/// First u32 is what layer entity belongs to, second is the order within it's layer.
#[derive(Copy, Clone)]
pub struct DrawOrder(pub u32, pub u32);

enum DrawType {
    Rectangle(f32, f32, Color),
    RectangleLines(f32, f32, f32, Color),
    Circle(f32, Color),
    CircleLines(f32, f32, Color),
    Texture(Texture2D, Color, DrawTextureParams),
}

struct DrawParams {
    draw_order: DrawOrder,
    x: f32,
    y: f32,
    draw_type: DrawType,
}

impl DrawParams {
    fn new(draw_order: DrawOrder, x: f32, y: f32, draw_type: DrawType) -> Self {
        Self { draw_order, x, y, draw_type }
    }
    
    fn draw(self) {
        let (x, y) = (self.x, self.y);
        match self.draw_type {
            DrawType::Rectangle(w, h, c) => draw_rectangle(x, y, w, h, c),
            DrawType::RectangleLines(w, h, l, c) => draw_rectangle_lines(x, y, w, h, l, c),
            DrawType::Circle(r, c) => draw_circle(x, y, r, c),
            DrawType::CircleLines(r, l, c) => draw_circle_lines(x, y, r, l, c),
            DrawType::Texture(t, c, p) => draw_texture_ex(&t, x, y, c, p),
        };
    }
}

/// Querying ECS worlds yields entities in an artibrary order. DrawBuffer can be used to buffer
/// draw calls until after they're sorted.
pub struct DrawBuffer {
    index_generator: u32,
    draw_calls: Vec<DrawParams>
}

impl DrawBuffer {
    pub fn new() -> Self {
        Self { 
            index_generator: 0,
            draw_calls: Vec::new(),
        }
    }
    
    /// Provides an incrementing index for use as a draw_order. Useful for sorting by spawn order.
    pub fn generate_index(&mut self) -> u32 {
        self.index_generator += 1;
        self.index_generator
    }
    
    /// Filled rectangle centered at given position.
    pub fn rectangle(&mut self, draw_order: DrawOrder, x: f32, y: f32, w: f32, h: f32, c: Color) {
        let (x, y) = (x - w * 0.5, y - h * 0.5);
        self.draw_calls.push(DrawParams::new(draw_order, x, y, DrawType::Rectangle(w, h, c)));
    }
    
    /// Outlined rectangle centered at given position.
    pub fn rectangle_lines(
        &mut self, draw_order: DrawOrder, 
        x: f32, y: f32, w: f32, h: f32, l: f32, c: Color
    ) {
        let (x, y) = (x - w * 0.5, y - h * 0.5);
        self.draw_calls.push(DrawParams::new(draw_order, x, y, DrawType::RectangleLines(w, h, l, c)));
    }
    
    pub fn circle(&mut self, draw_order: DrawOrder, x: f32, y: f32, r: f32, c: Color) {
        self.draw_calls.push(DrawParams::new(draw_order, x, y, DrawType::Circle(r, c)));
    }
    
    pub fn circle_lines(&mut self, draw_order: DrawOrder, x: f32, y: f32, r: f32, l: f32, c: Color) {
        self.draw_calls.push(DrawParams::new(draw_order, x, y, DrawType::CircleLines(r, l, c)));
    }
    
    pub fn sprite(&mut self, draw_order: DrawOrder, sprite: &Sprite, position: Vec2) {
        let (t_ref, x, y, c, p) = sprite.get_draw_params(position);
        let t = t_ref.weak_clone();
        self.draw_calls.push(DrawParams::new(draw_order, x, y, DrawType::Texture(t, c, p)));
    }
    
    pub fn draw(&mut self) {
        self.draw_calls.sort_unstable_by(|e1, e2| {
            let (DrawOrder(l1, o1), DrawOrder(l2, o2)) = (e1.draw_order, e2.draw_order);
            let layer_cmp = l1.cmp(&l2);
            match layer_cmp {
                Ordering::Equal => o1.cmp(&o2),
                _ => layer_cmp,
            }
        });
        self.draw_calls.drain(..).for_each(DrawParams::draw);
    }
}