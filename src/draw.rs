//! Custom drawing. Includes Types and Components related to automatic Entity rendering.

use macroquad::prelude::*;
use macroquad::experimental::animation::AnimatedSprite;
use crate::{
    assets::Assets, common::Position, context::Context
};

// ECS Components
pub struct Text {
    pub text: String,
    pub params: TextBox,
}

pub struct Shape {
    pub shape: ShapeType,
    pub draw_order: Option<DrawOrder>,
}

pub enum ShapeType {
    Rectangle(Rect),
    // RectangleBordered(Rect),
    // Circle(Circle),
    // CircleBordered(Circle),
}

// Ecs Systems
pub fn draw_text(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Position, &Text)>();
    for (_, (Position(ref pos), Text { ref text, ref params })) in query {
        params.draw(text, *pos);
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
            // ShapeType::RectangleBordered(ref rect) => {
                // let Rect { x, y, w, h } = rect.offset(*pos);
                // draw_rectangle(x, y, w, h, WHITE, *draw_order);
                // draw_rectangle_lines(x - 1.0, y - 1.0, w + 2.0, h + 2.0, 1.0, BLACK, *draw_order);
            // },
            // ShapeType::Circle(ref circ) => {
                // let Circle { x, y, r } = circ.offset(*pos);
                // draw_circle(x, y, r, WHITE, *draw_order);
            // },
            // ShapeType::CircleBordered(ref circ) => {
                // let Circle { x, y, r } = circ.offset(*pos);
                // draw_circle(x, y, r, WHITE, *draw_order);
                // draw_circle_lines(x, y, r - 0.5, 1.0, BLACK, *draw_order);
            // },
        }
    }
}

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
    use macroquad::{math::Vec2, prelude::DrawOrder};
    use crate::{assets::Assets, draw::{Sprite, TextBox}};

    enum DrawCall {
        // TextBox(TextBox, Arc<String>, Vec2),
        // TextBoxStatic(TextBox, &'static str, Vec2),
        Text(TextBox, Text, Vec2),
        Sprite(Sprite, Vec2),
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
                // DrawCall::TextBox(t_box, text, pos) => t_box.draw2(text.as_str(), pos, assets),
                // DrawCall::TextBoxStatic(t_box, text, pos) => t_box.draw2(text, pos, assets),
                DrawCall::Text(t_box, text, pos) => t_box.draw2(text.as_str(), pos, assets),
                DrawCall::Sprite(spr, pos) => spr.draw2(pos),
            });
        }

        // pub fn text_box(&mut self, text_box: TextBox, text: Arc<String>, pos: Vec2) {
        //     let draw_order = text_box.draw_order;
        //     let call = DrawCall::TextBox(text_box, text, pos);
        //     self.buffer(call, draw_order);
        // }

        // pub fn text_box_static(&mut self, text_box: TextBox, text: &'static str, pos: Vec2) {
        //     let draw_order = text_box.draw_order;
        //     let call = DrawCall::TextBoxStatic(text_box, text, pos);
        //     self.buffer(call, draw_order); 
        // }

        pub fn text(&mut self, text_box: &TextBox, text: &Text, pos: Vec2) {
            let draw_order = text_box.draw_order;
            let call = DrawCall::Text(*text_box, text.clone(), pos);
            self.buffer(call, draw_order);
        }

        pub fn sprite(&mut self, sprite: &Sprite, pos: Vec2, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Sprite(sprite.clone(), pos);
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