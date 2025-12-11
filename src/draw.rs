//! Custom drawing. Includes Types and Components related to automatic Entity rendering.

use macroquad::prelude::*;
use macroquad::experimental::animation::AnimatedSprite;
use crate::assets::Assets;

#[derive(Clone)]
pub struct Sprite {
	texture: Texture2D,
	animation: Option<AnimatedSprite>,
	scale: Vec2,
	flip_y: bool,
}

impl Sprite {
	pub fn new(texture: Texture2D, animation: Option<AnimatedSprite>) -> Self {
        Self {
            texture,
            animation,
            scale: vec2(1.0, 1.0),
            flip_y: false,
        }
    }
    
	pub fn update(&mut self) {
		if let Some(a) = &mut self.animation {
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
        draw_texture_ex(texture, x, y, WHITE, params, draw_order);
	}
	
	pub fn draw2(&self, position: Vec2) {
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
        draw_texture_ex(texture, x, y, WHITE, params, None);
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

#[derive(Copy, Clone)]
pub enum FontSize {
    Default,
    Small,
    Big,
}

impl FontSize {
    pub fn get(&self) -> (Option<&Font>, u16) {
        let f = match self {
            Self::Default => None,
            Self::Small => crate::assets::FONT_SMALL.get(),
            Self::Big => crate::assets::FONT_BIG.get(),
        };
        
        f.map(|(f, s)| (Some(f), *s)).unwrap_or((None, 16))
    }
}

#[derive(Copy, Clone)]
pub struct TextBox {
    pub font_size: FontSize,
    pub font_scale: u16,
	pub align: Vec2,
	pub text_color: Color,
    pub padding: Vec2,
    pub background: Option<Color>,
    pub border: Option<Color>,
    pub draw_order: Option<DrawOrder>,
}

impl TextBox {
    pub const fn new() -> Self {
        Self {
            font_size: FontSize::Default,
            font_scale: 1,
            align: Vec2::new(0.5, 0.5),
            text_color: WHITE,
            padding: Vec2::ZERO,
            background: None,
            border: None,
            draw_order: None,
        }
    }
    
    pub const fn font_size(self, font_size: FontSize) -> Self {
        Self { font_size, ..self }
    }
    
    pub const fn font_scale(self, font_scale: u16) -> Self {
        Self { font_scale, ..self }
    }
    
    pub const fn align(self, align: Vec2) -> Self {
        Self { align, ..self }
    }
    
    pub const fn text_color(self, text_color: Color) -> Self {
        Self { text_color, ..self }
    }
    
    pub const fn padding(self, padding: Vec2) -> Self {
        Self { padding, ..self }
    }
    
    pub const fn background(self, background: Option<Color>) -> Self {
        Self { background, ..self }
    }
    
    pub const fn border(self, border: Option<Color>) -> Self {
        Self { border, ..self }
    }
    
    pub const fn draw_order(self, draw_order: Option<DrawOrder>) -> Self {
        Self { draw_order, ..self }
    }
    
    pub fn draw(&self, text: &str, pos: Vec2) {
        let &Self { align, text_color, draw_order, padding, background, border, font_size, font_scale } = self;
        let (font, font_size) = font_size.get();
        let font_scale = font_scale as f32;
        let TextDimensions { width, height, offset_y } = measure_text(text, font, font_size, font_scale);
        let text_rect = Rect::new(0.0, -offset_y, width, height);
        let text_size = vec2(width, height);
        let box_size = text_size + padding * 2.0;
        let text_box = Rect::new(0.0, 0.0, box_size.x, box_size.y).offset(box_size * -align);
        let text_pos = pos + (text_box.center() - text_rect.center());
        let bg = text_box.offset(pos);        
        let params = TextParams { font, font_size, color: text_color, font_scale, ..Default::default() };
        background.map(|c| draw_rectangle(bg.x, bg.y, bg.w, bg.h, c, draw_order));
        border.map(|c| draw_rectangle_lines(bg.x, bg.y, bg.w, bg.h, 1.0, c, draw_order));
        draw_text_ex(text, text_pos.x, text_pos.y.ceil(), params, draw_order);
    }
    
    pub fn draw2(&self, text: &str, pos: Vec2, assets: &Assets) {
        let &Self { align, text_color, padding, background, border, font_size, font_scale, .. } = self;
        let (font, font_size) = assets.get_font(font_size);
        let font_scale = font_scale as f32;
        let TextDimensions { width, height, offset_y } = measure_text(text, font, font_size, font_scale);
        let text_rect = Rect::new(0.0, -offset_y, width, height);
        let text_size = vec2(width, height);
        let box_size = text_size + padding * 2.0;
        let text_box = Rect::new(0.0, 0.0, box_size.x, box_size.y).offset(box_size * -align);
        let text_pos = pos + (text_box.center() - text_rect.center());
        let bg = text_box.offset(pos);        
        let params = TextParams { font, font_size, color: text_color, font_scale, ..Default::default() };
        background.map(|c| draw_rectangle(bg.x, bg.y, bg.w, bg.h, c, None));
        border.map(|c| draw_rectangle_lines(bg.x, bg.y, bg.w, bg.h, 1.0, c, None));
        draw_text_ex(text, text_pos.x, text_pos.y.ceil(), params, None);
    }
}

pub mod draw_buffer {
    use std::sync::Arc;
    use macroquad::{
        color::Color, 
        math::{Rect, Vec2}, 
        prelude::DrawOrder, 
        shapes::{draw_line, draw_poly, draw_poly_lines, draw_rectangle, draw_rectangle_lines},
    };
    use crate::{assets::Assets, draw::{Sprite, TextBox}};

    enum DrawCall {
        Text(TextBox, Text, Vec2),
        Sprite(Sprite, Vec2),
        Rect(Rect, Color, Option<f32>),
        Line(Vec2, Vec2, f32, Color),
        Poly(Vec2, u8, f32, f32, Color, Option<f32>),
    }

    pub enum Text {
        String(Arc<String>),
        Str(&'static str),
    }

    impl<'a> Text {
        fn as_str(&'a self) -> &'a str {
            match self {
                Self::String(s) => s.as_str(),
                Self::Str(s) => s,
            }
        }

        fn clone(&self) -> Self {
            match self {
                Self::String(s) => Self::String(Arc::clone(s)),
                Self::Str(s) => Self::Str(*s),
            }
        }

        pub fn set(&mut self, text: String) {
            let t = match self {
                Self::String(t) => Arc::get_mut(t).unwrap(),
                Self::Str(_) => panic!("Attempt to mutate &'static str"),
            };
            *t = text;
        }
    }

    pub struct DrawBuffer {
        unsorted: Vec<DrawCall>,
        sorted: Vec<(DrawCall, DrawOrder)>,
    }

    impl DrawBuffer {
        pub fn new() -> Self {
            Self {
                unsorted: Vec::with_capacity(128),
                sorted: Vec::with_capacity(128),
            }
        }

        pub fn flush(&mut self, assets: &Assets) {
            self.sorted.sort_by_key(|&(_, ord)| ord);
            let sorted_iter = self.sorted.drain(..).map(|(call, _)| call);
            self.unsorted.drain(..).chain(sorted_iter).for_each(|draw_call| match draw_call {
                DrawCall::Text(t_box, text, pos) => t_box.draw2(text.as_str(), pos, assets),
                DrawCall::Sprite(spr, pos) => spr.draw2(pos),
                DrawCall::Rect(Rect { x, y, w, h }, c, line_thickness) => match line_thickness {
                    Some(th) => draw_rectangle_lines(x, y, w, h, th, c, None),
                    None => draw_rectangle(x, y, w, h, c, None),
                },
                DrawCall::Line(p0, p1, th, c) => draw_line(p0.x, p0.y, p1.x, p1.y, th, c, None),
                DrawCall::Poly(pos, sides, rad, rot, c, line_thickness) => match line_thickness {
                    Some(th) => draw_poly_lines(pos.x, pos.y, sides, rad, rot, th, c, None),
                    None => draw_poly(pos.x, pos.y, sides, rad, rot, c, None),
                }
            });
        }

        pub fn text(&mut self, text_box: &TextBox, text: &Text, pos: Vec2) {
            let draw_order = text_box.draw_order;
            let call = DrawCall::Text(*text_box, text.clone(), pos);
            self.buffer(call, draw_order);
        }

        pub fn text_extend(&mut self, draw_calls: impl Iterator<Item=(TextBox, Text, Vec2)>) {
            draw_calls.into_iter().for_each(|(t_box, t, pos)| {
                let ord = t_box.draw_order;
                let call = DrawCall::Text(t_box, t, pos);
                self.buffer(call, ord);
            });
        }

        pub fn sprite(&mut self, sprite: &Sprite, pos: Vec2, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Sprite(sprite.clone(), pos);
            self.buffer(call, draw_order);
        }

        pub fn rect(&mut self, rect: Rect, color: Color, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Rect(rect, color, None);
            self.buffer(call, draw_order);
        }

        pub fn rect_lines(
            &mut self, 
            rect: Rect, 
            thickness: f32, 
            color: Color, 
            draw_order: Option<DrawOrder>,
        ) {
            let call = DrawCall::Rect(rect, color, Some(thickness));
            self.buffer(call, draw_order);
        }

        pub fn line(&mut self, p0: Vec2, p1: Vec2, th: f32, color: Color, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Line(p0, p1, th, color);            
            self.buffer(call, draw_order);
        }

        pub fn poly(
            &mut self, 
            pos: Vec2, 
            sides: u8, 
            radius: f32, 
            rotation: f32, 
            color: Color,
            draw_order: Option<DrawOrder>,
        ) {
            let call = DrawCall::Poly(pos, sides, radius, rotation, color, None);
            self.buffer(call, draw_order);
        }

        pub fn poly_lines(
            &mut self, 
            pos: Vec2, 
            sides: u8, 
            radius: f32, 
            rotation: f32, 
            thickness: f32, 
            color: Color,
            draw_order: Option<DrawOrder>,
        ) {
            let call = DrawCall::Poly(pos, sides, radius, rotation, color, Some(thickness));
            self.buffer(call, draw_order);
        }

        pub fn circle(&mut self, pos: Vec2, radius: f32, color: Color, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Poly(pos, 20, radius, 0.0, color, None);
            self.buffer(call, draw_order);
        }

        pub fn circle_lines(
            &mut self, 
            pos: Vec2, 
            radius: f32, 
            thickness: f32, 
            color: Color, 
            draw_order: Option<DrawOrder>,
        ) {
            let call = DrawCall::Poly(pos, 20, radius, 0.0, color, Some(thickness));
            self.buffer(call, draw_order);
        }

        fn buffer(&mut self, draw_call: DrawCall, draw_order: Option<DrawOrder>) {
            match draw_order {
                Some(ord) => self.sorted.push((draw_call, ord)),
                None => self.unsorted.push(draw_call),
            }
        }
    }
}