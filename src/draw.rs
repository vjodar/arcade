//! Custom drawing. Includes Types and Components related to automatic Entity rendering.

use macroquad::prelude::*;
use macroquad::experimental::animation::AnimatedSprite;

/// Used to create Drawables with a unique draw order based on spawn order.
pub struct DrawableGenerator(u32);
impl DrawableGenerator {
    pub fn new() -> Self {
        Self(u32::MIN)
    }
    
    pub fn generate(&mut self, draw_type: DrawType, layer: u32) -> Drawable {
        Drawable {
            draw_type,
            draw_order: DrawOrder(layer, self.new_generation()),
            position_offset: Vec2::ZERO,
        }
    }
    
    pub fn new_generation(&mut self) -> u32 {
        let Self(ref mut generation) = self;
        *generation += 1;
        *generation
    }
}

pub enum DrawType {
    /// Solid White Rectangle of given dimensions centered at Position 
    Rectangle(f32, f32),
    /// Solid White Rectangle of given dimensions with 1px Black border centered at Position.
    RectangleBordered(f32, f32),
    /// Solid White Circle
    Circle(f32),
    /// Sprite 
    Sprite(Sprite),
    /// Text 
    Text(String, Option<FontName>, TextParams),
}

/// Entities with a Drawable and Position component will be automatically drawn at the end of frame
pub struct Drawable {
    pub draw_type: DrawType,
    pub draw_order: DrawOrder,
    pub position_offset: Vec2,
}

impl Drawable {
    pub fn new(draw_type: DrawType, draw_order: DrawOrder) -> Self {
        Self { 
            draw_type,
            draw_order,
            position_offset: Vec2::ZERO,
        }
    }
}

/// Used in Drawable component to sort a vec of draw calls.
/// First u32 is what layer entity belongs to, second is the order within it's layer.
#[derive(Copy, Clone, PartialEq, PartialOrd, Eq, Ord)]
pub struct DrawOrder(pub u32, pub u32);

/// Used in DrawType::Text to draw text with a corresponding Font stored in Context
#[derive(Debug, Copy, Clone)]
pub enum FontName {
    Small,
}

pub struct DrawCall<'a> {
    pub position: Vec2,
    pub draw_type: &'a DrawType,
    pub font: Option<&'a Font>,
    pub draw_order: DrawOrder,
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
            DrawType::Text(text, _, params) => params.draw(text, self.position, self.font),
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
	
	pub fn draw(&self, position: Vec2) {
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
        draw_texture_ex(texture, x, y, self.color, params);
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
}

/// Custom TextParams with Alignment and Background
#[derive(Copy, Clone)]
pub struct TextParams {
	pub font_size: u16,
	pub align: TextAlign,
	pub color: Color,
	pub bg_color: Option<Color>,
}

#[derive(Copy, Clone)]
pub enum TextAlign {
	Center,
	TopLeft,
	TopRight,
	// BottomLeft,
	// BottomRight,
}

impl TextParams {
    pub fn new() -> Self {
        Self { font_size: 16, align: TextAlign::Center, color: WHITE, bg_color: None }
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
    
    pub fn draw(&self, text: &str, position: Vec2, font: Option<&Font>) {
        let Vec2 { x, y } = position;
        let TextParams { font_size, ref align, color, bg_color } = *self;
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