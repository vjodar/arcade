/// Helper/Wrapper for drawing aligned text 

use macroquad::prelude::*;

#[derive(Copy, Clone)]
pub enum TextAlign {
	Center,
	TopLeft,
	TopRight,
	// BottomLeft,
	// BottomRight,
}

#[derive(Copy, Clone)]
pub struct TextParams {
	pub x: f32, 
	pub y: f32, 
	pub font_size: u16,
	pub align: TextAlign,
	pub color: Color,
	pub bg_color: Option<Color>,
}

impl TextParams {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y, font_size: 16, align: TextAlign::Center, color: WHITE, bg_color: None }
    }
    
    // pub fn pos(self, x: f32, y: f32) -> Self {
        // Self { x, y, ..self }
    // }
    
    pub fn font_size(self, font_size: u16) -> Self {
        Self { font_size, ..self }
    }
    
    pub fn align(self, align: TextAlign) -> Self {
        Self { align, ..self }
    }
    
    // pub fn color(self, color: Color) -> Self {
        // Self { color, ..self }
    // }
    
    pub fn bg_color(self, bg_color: Option<Color>) -> Self {
        Self { bg_color, ..self }
    }
    
    pub fn draw(&self, text: &str, font: Option<&Font>) {
        let TextParams { x, y, font_size, ref align, color, bg_color } = *self;
        let TextDimensions { width, height, offset_y } = measure_text(text, font, font_size, 1.0);
        let (x, y) = match align {
            TextAlign::Center => (x - width * 0.5, y + offset_y - height * 0.5),
            TextAlign::TopLeft => (x, y + offset_y),
            TextAlign::TopRight => (x - width, y + offset_y),
            // TextAlign::BottomLeft => (x, y + offset_y - height),
            // TextAlign::BottomRight => (x - width, y + offset_y - height),
        };	
        if let Some(c) = bg_color {
            draw_rectangle(x, y - offset_y, width, height, c);
        }
        let params = macroquad::text::TextParams { font, font_size, color, ..Default::default() };
        draw_text_ex(text, x, y.floor(), params);
    }
}