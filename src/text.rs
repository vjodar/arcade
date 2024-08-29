/// Helper/Wrapper for drawing aligned text 

use macroquad::prelude::*;

#[derive(Copy, Clone)]
pub enum TextAlign {
	Center,
	TopLeft,
	// TopRight,
	// BottomLeft,
	// BottomRight,
}

#[derive(Copy, Clone)]
pub struct Text {
	pub x: f32, 
	pub y: f32, 
	pub font_size: u16,
	pub align: TextAlign,
	pub color: Color,
	pub bg_color: Option<Color>,
}

impl Default for Text {
	fn default() -> Self {
		Self {
			x: 0.0, 
			y: 0.0, 
			font_size: 16,
			align: TextAlign::Center,
			color: WHITE,
			bg_color: None,
		}
	}
}

impl Text {
    pub fn draw(&self, text: &str, font: Option<&Font>) {
        let Text { x, y, font_size, ref align, color, bg_color } = *self;
        let TextDimensions { width, height, offset_y } = measure_text(text, font, font_size, 1.0);
        let (x, y) = match align {
            TextAlign::Center => (x - width * 0.5, y + offset_y - height * 0.5),
            TextAlign::TopLeft => (x, y + offset_y),
            // TextAlign::TopRight => (x - width, y + offset_y),
            // TextAlign::BottomLeft => (x, y + offset_y - height),
            // TextAlign::BottomRight => (x - width, y + offset_y - height),
        };	
        if let Some(c) = bg_color {
            draw_rectangle(x, y - offset_y, width, height, c);
        }
        let params = TextParams { font, font_size, color, ..Default::default() };
        draw_text_ex(text, x, y.floor(), params);
    }
}