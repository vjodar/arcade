//! Types and Components related to automatic Entity Drawing

use macroquad::prelude::*;
use crate::{
    assets::Sprite,
};

pub enum DrawType {
    /// Solid White Rectangle of given dimensions centered at Position 
    Rectangle(f32, f32),
    /// Solid White Rectangle of given dimensions with 1px Black border centered at Position.
    RectangleBordered(f32, f32),
    /// Solid White Circle
    Circle(f32),
    /// Sprite 
    Sprite(Sprite),
}

/// Entities with a Drawable and Position component will be automatically drawn at the end of frame
pub struct Drawable {
    pub draw_type: DrawType,
    pub draw_order: DrawOrder,
    pub position_offset: Vec2,
}

impl Drawable {
    pub fn new(draw_type: DrawType, draw_order: DrawOrder, position_offset: Vec2) -> Self {
        Self { 
            draw_type,
            draw_order,
            position_offset, 
        }
    }
}

/// Sub-component of Drawable used to sort a vec of draw calls.
/// First u32 is what layer entity belongs to, second is the order within it's layer.
pub struct DrawOrder(pub u32, pub u32);

pub struct DrawCall<'a> {
    pub position: Vec2,
    pub draw_type: &'a DrawType,
    pub draw_order: &'a DrawOrder,
}

impl<'a> DrawCall<'_> {
    pub fn draw(self) {
        match self.draw_type {
            DrawType::Rectangle(w, h) => {
                let Vec2 { x, y } = self.position - vec2(*w, *h) * 0.5;
                draw_rectangle(x, y, *w, *h, WHITE);
            }
            DrawType::RectangleBordered(w, h) => {
                let size = vec2(*w, *h) + 2.0;
                let Vec2 { x, y } = self.position - size * 0.5;
                draw_rectangle(x, y, size.x, size.y, WHITE);
                draw_rectangle_lines(x, y, size.x, size.y, 2.0, BLACK);
            }
            DrawType::Circle(r) => {
                let Vec2 { x, y } = self.position;
                draw_circle(x, y, *r, WHITE);
            },
            DrawType::Sprite(spr) => spr.draw(self.position),
        }
    }
    
    pub fn sort(&self, other: &Self) -> std::cmp::Ordering {
        let (DrawOrder(l1, o1), DrawOrder(l2, o2)) = (self.draw_order, other.draw_order);
        let layer_cmp = l1.cmp(&l2);
        match layer_cmp {
            std::cmp::Ordering::Equal => o1.cmp(&o2),
            _ => layer_cmp,
        }
    }
}