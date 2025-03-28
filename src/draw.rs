//! Custom drawing. Includes Types and Components related to automatic Entity rendering.

use macroquad::prelude::*;
use macroquad::experimental::animation::AnimatedSprite;
use crate::{
    context::Context,
    common::Position,
};

// ECS Components
pub struct Text {
    pub text: String,
    pub params: TextParams,
}

pub struct Shape {
    pub shape: ShapeType,
    pub draw_order: Option<DrawOrder>,
}

pub enum ShapeType {
    Rectangle(Rect),
    RectangleBordered(Rect),
    Circle(Circle),
    CircleBordered(Circle),
}

// Ecs Systems
pub fn draw_text(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Position, &Text)>();
    for (_, (Position(ref pos), Text { ref text, ref params })) in query {
        params.draw(text, *pos, None);
    }
}

pub fn draw_shapes(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Position, &Shape)>();
    for (_, (Position(ref pos), Shape { ref shape, ref draw_order })) in query {
        match shape {
            ShapeType::Rectangle(ref rect) => {
                let Rect { x, y, w, h } = rect.offset(*pos);
                draw_rectangle(x, y, w, h, WHITE, *draw_order);
            },
            ShapeType::RectangleBordered(ref rect) => {
                let Rect { x, y, w, h } = rect.offset(*pos);
                draw_rectangle(x, y, w, h, WHITE, *draw_order);
                draw_rectangle_lines(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 1.0, BLACK, *draw_order);
            },
            ShapeType::Circle(ref circ) => {
                let Circle { x, y, r } = circ.offset(*pos);
                draw_circle(x, y, r, WHITE, *draw_order);
            },
            ShapeType::CircleBordered(ref circ) => {
                let Circle { x, y, r } = circ.offset(*pos);
                draw_circle(x, y, r, WHITE, *draw_order);
                draw_circle_lines(x, y, r - 0.5, 1.0, BLACK, *draw_order);
            },
        }
    }
}

pub struct Sprite {
	texture: Texture2D,
	animation: Option<AnimatedSprite>,
	scale: Vec2,
	color: Color,
	flip_y: bool,
}

impl Sprite {
	pub fn new(texture: Texture2D, animation: Option<AnimatedSprite>) -> Self {
        Self {
            texture,
            animation,
            scale: vec2(1.0, 1.0),
            color: WHITE,
            flip_y: false,
        }
    }
    
	pub fn update(&mut self) {
		if let Some(ref mut a) = self.animation {
			a.update();
		}
	}
	
	pub fn draw(&self, position: Vec2, draw_order: Option<DrawOrder>) {
		let texture = &self.texture;
		let (source, size) = match self.animation {
			Some(ref a) => (Some(a.frame().source_rect), a.frame().dest_size),
			None => (None, texture.size()),
		};
        let size = size * self.scale;
        let dest_size = Some(size);
        let Vec2 { x, y } = position - size * 0.5;
		let flip_y = self.flip_y;
        let params = DrawTextureParams { source, dest_size, flip_y, ..Default::default() };
        draw_texture_ex(texture, x, y, self.color, params, draw_order);
	}
	
	pub fn size(&self) -> Vec2 {
		let size = match self.animation {
			Some(ref a) => a.frame().dest_size,
			None => self.texture.size(),
		};
		
		size * self.scale 
	}
	
	pub fn clone_sprite(&self) -> Self {
		Self {
			texture: self.texture.weak_clone(),
			animation: self.animation.clone(),
			..*self
		}
	}
	
	pub fn flip_y(mut self, b: bool) -> Self {
		self.set_flip_y(b);
		self
	}
	
	pub fn set_flip_y(&mut self, b: bool) {
		self.flip_y = b;
	}
    
    pub fn set_size(&mut self, size: Vec2) {
        self.scale = size / self.size();
    }
    
    pub fn get_scale(&self) -> Vec2 {
        self.scale
    }
    
    pub fn set_scale(&mut self, scale: Vec2) {
        self.scale = scale;
    }
}

/// Custom TextParams with Alignment and Background
#[derive(Copy, Clone)]
pub struct TextParams {
	pub font_size: u16,
	pub align: TextAlign,
	pub color: Color,
    pub bg_color: Option<Color>,
    pub draw_order: Option<DrawOrder>,
}

#[derive(Copy, Clone)]
pub enum TextAlign {
	Center,
	TopLeft,
	_TopRight,
	_BottomLeft,
	_BottomRight,
}

impl TextParams {
    pub fn new() -> Self {
        Self { 
            font_size: 16, 
            align: TextAlign::Center, 
            color: WHITE, 
            bg_color: BLACK, 
            draw_order: None, 
        }
    }
    
    pub fn font_size(self, font_size: u16) -> Self {
        Self { font_size, ..self }
    }
    
    pub fn align(self, align: TextAlign) -> Self {
        Self { align, ..self }
    }
    
    pub fn color(self, color: Color) -> Self {
        Self { color, ..self }
    }
    
    pub fn bg_color(self, bg_color: Option<Color>) -> Self {
        Self { bg_color, ..self }
    }
    
    pub fn draw_order(self, draw_order: Option<DrawOrder>) -> Self {
        Self { draw_order, ..self }
    }
    
    pub fn draw(&self, text: &str, position: Vec2, font: Option<&Font>) {
        let Vec2 { x, y } = position;
        let TextParams { font_size, ref align, color, draw_order } = *self;
        let TextDimensions { width, height, offset_y } = measure_text(text, font, font_size, 1.0);
        let (x, y) = match align {
            TextAlign::Center => (x - width * 0.5, y + offset_y - height * 0.5),
            TextAlign::TopLeft => (x, y + offset_y),
            TextAlign::_TopRight => (x - width, y + offset_y),
            TextAlign::_BottomLeft => (x, y + offset_y - height),
            TextAlign::_BottomRight => (x - width, y + offset_y - height),
        };
        let params = macroquad::text::TextParams { font, font_size, color, ..Default::default() };
        if let &Some(color) = self.bg_color {
            
        }
        draw_text_ex(text, x, y.floor(), params, draw_order);
    }
}