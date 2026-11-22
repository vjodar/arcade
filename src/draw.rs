//! Custom drawing. Includes Types and Components related to automatic Entity rendering.

use macroquad::{
    color::{Color, WHITE}, 
    experimental::animation::AnimatedSprite, 
    math::{Rect, Vec2, vec2}, 
    text::{TextDimensions, TextParams, measure_text}, 
    texture::{DrawTextureParams, Texture2D},
};
use crate::{
    assets::Fonts, 
    draw::{
        draw_buffer::DrawCall, 
        pixel_perfect_drawing::{draw_rectangle, draw_rectangle_lines, draw_text_ex}
    },    
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DrawOrder(pub u32, pub u32);

#[derive(Clone)]
pub struct Sprite {
	texture: Texture2D,
	animation: Option<Animation>,
	scale: Vec2,
	flip_y: bool,
    rotation: f32,
    offset: Vec2,
    is_visible: bool,
    source_rect: Option<Rect>,
}

impl Sprite {
	pub fn new(texture: Texture2D, animation: Option<AnimatedSprite>) -> Self {
        Self {
            texture,
            animation: animation.map(Animation::from),
            scale: vec2(1.0, 1.0),
            flip_y: false,
            rotation: 0.0,
            offset: Vec2::ZERO,
            is_visible: true,
            source_rect: None,
        }
    }
    
	pub fn update(&mut self) {
        self.animation
            .as_mut()
            .filter(|a| a.is_animating)
            .map(|a| a.animated_sprite.update());
	}

    pub fn set_visible(&mut self, is_visible: bool) {
        self.is_visible = is_visible;
    }

    pub fn set_source_rect(&mut self, source_rect: Option<Rect>) {
        self.source_rect = source_rect;
    }

    pub fn get_source_rect_mut(&mut self) -> Option<&mut Rect> {
        self.source_rect.as_mut()
    }

    pub fn get_source_rect(&self) -> Option<Rect> {
        self.source_rect
    }
	
	pub fn draw_call(&self, position: Vec2) -> Option<DrawCall> {
        if self.is_visible == false { return None }

		let (source, size) = match self.animation.as_ref().map(|a| &a.animated_sprite) {
			Some(a) => (Some(a.frame().source_rect), a.frame().dest_size),
            None => match self.source_rect {
                Some(r) => (Some(r), r.size()),
                None => (None, self.texture.size())
            }
		};
        let size = size * self.scale;
        let params = DrawTextureParams { 
            source, 
            dest_size: Some(size), 
            flip_x: false,
            flip_y: self.flip_y,
            rotation: self.rotation,
            pivot: None,
        };
        Some(DrawCall::Sprite(self.texture.clone(), (position + self.offset) - size * 0.5, params))
	}
	
	pub fn size(&self) -> Vec2 {
		let size = match &self.animation {
			Some(a) => a.animated_sprite.frame().dest_size,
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
	
	pub fn with_flip_y(self, flip_y: bool) -> Self {
        Self { flip_y, ..self }
	}

    pub fn with_offset(self, offset: Vec2) -> Self {
        Self { offset, ..self }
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

    pub fn set_animating(&mut self, is_animating: bool) {
        if let Some(a) = &mut self.animation {
            a.is_animating = is_animating;
        }
    }

    pub fn get_rotation_mut(&mut self) -> &mut f32 {
        &mut self.rotation
    }

    pub fn get_offset_mut(&mut self) -> &mut Vec2 {
        &mut self.offset
    }
}

#[derive(Clone)]
struct Animation {
    animated_sprite: AnimatedSprite,
    is_animating: bool,
}

impl From<AnimatedSprite> for Animation {
    fn from(animated_sprite: AnimatedSprite) -> Self {
        Self { animated_sprite, is_animating: true }
    }
}

#[derive(Copy, Clone)]
pub enum FontSize {
    Default,
    Small,
    Big,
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
    
    pub fn draw(&self, text: &str, pos: Vec2, fonts: &Fonts) {
        let &Self { align, text_color, padding, background, border, font_size, font_scale, .. } = self;
        let (font, font_size) = fonts.get_font(font_size);
        let font_scale = font_scale as f32;
        let TextDimensions { width, height, offset_y } = measure_text(text, font, font_size, font_scale);
        let width = width - font_scale; // removing the last char's trailing whitespace.
        let text_rect = Rect::new(0.0, -offset_y, width, height);
        let text_size = vec2(width, height);
        let box_size = text_size + padding * 2.0;
        let text_box = Rect::new(0.0, 0.0, box_size.x, box_size.y).offset(box_size * -align);
        let text_pos = pos + (text_box.center() - text_rect.center());
        let bg = text_box.offset(pos);      
        let params = TextParams { font, font_size, color: text_color, font_scale, ..Default::default() };
        background.map(|c| draw_rectangle(bg, c));
        border.map(|c| draw_rectangle_lines(bg, 1.0, c));
        draw_text_ex(text, text_pos, params);
    }
}

pub mod pixel_perfect_drawing {
    // Wrappers for Macroquad draw functions 
    // to prevent any pixel stretch/squeeze due to sub pixel positions

    use macroquad::{
        color::Color, 
        math::{Rect, Vec2}, 
        text::TextParams, 
        texture::{DrawTextureParams, Texture2D},
    };

    trait SnapToGrid {
        fn snap(self) -> [f32; 2];
    }

    impl SnapToGrid for Vec2 {
        fn snap(self) -> [f32; 2] {
            self.round().to_array()
        }
    }

    pub fn draw_line(p0: Vec2, p1: Vec2, thickness: f32, color: Color) {
        let ([x1, y1], [x2, y2]) = (p0.snap(), p1.snap());
        macroquad::shapes::draw_line(x1, y1, x2, y2, thickness, color);
    }
    
    pub fn draw_rectangle(rect: Rect, color: Color) {
        draw_rect(rect, None, color);
    }
    
    pub fn draw_rectangle_lines(rect: Rect, thickness: f32, color: Color) {
        draw_rect(rect, Some(thickness), color);
    }

    fn draw_rect(r: Rect, th: Option<f32>, c: Color) {
        let [w, h] = r.size().to_array();
        let [x, y] = r.point().snap();
        match th {
            Some(n) => macroquad::shapes::draw_rectangle_lines(x, y, w, h, n * 2.0, c), // Issue #704 workaround
            None => macroquad::shapes::draw_rectangle(x, y, w, h, c),
        }
    }

    pub fn draw_poly(pos: Vec2, sides: u8, radius: f32, rotation: f32, color: Color) {
        draw_polygon(pos, sides, radius, rotation, None, color);
    }

    pub fn draw_poly_lines(pos: Vec2, sides: u8, radius: f32, rotation: f32, thickness: f32, color: Color) {
        draw_polygon(pos, sides, radius, rotation, Some(thickness), color);
    }

    fn draw_polygon(p: Vec2, s: u8, rad: f32, rot: f32, th: Option<f32>, c: Color) {
        let [x, y] = p.snap();
        let rot = rot.to_degrees(); // draw_poly now uses draw_arc internally, which uses degrees.
        match th {
            Some(th) => macroquad::shapes::draw_poly_lines(x, y, s, rad, rot, th, c),
            None => macroquad::shapes::draw_poly(x, y, s, rad, rot, c),
        }
    }

    pub fn draw_texture_ex(texture: &Texture2D, pos: Vec2, color: Color, params: DrawTextureParams) {
        let [x, y] = pos.snap();
        macroquad::texture::draw_texture_ex(texture, x, y, color, params);
    }

    pub fn draw_text_ex(text: &str, pos: Vec2, params: TextParams) {
        let [x, y] = pos.snap();
        macroquad::text::draw_text_ex(text, x, y, params);
    }
}

pub mod draw_buffer {
    use std::sync::Arc;
    use macroquad::{
        color::{Color, WHITE}, 
        math::{Rect, Vec2},
        texture::{DrawTextureParams, Texture2D},
    };
    use crate::{
        assets::{Assets, Fonts}, 
        draw::{
            DrawOrder, Sprite, TextBox, 
            pixel_perfect_drawing::{
                draw_line, draw_poly, draw_poly_lines, 
                draw_rectangle, draw_rectangle_lines, draw_texture_ex
            }
        }
    };

    pub enum DrawCall {
        Text(TextBox, Text, Vec2),
        Sprite(Texture2D, Vec2, DrawTextureParams),
        Rect(Rect, Color, Option<f32>),
        Line(Vec2, Vec2, f32, Color),
        Poly(Vec2, u8, f32, f32, Color, Option<f32>),
    }

    pub enum Text {
        String(Arc<String>),
        Str(&'static str),
    }

    impl Default for Text {
        fn default() -> Self {
            Self::Str("")
        }
    }

    impl<'a> Text {
        pub fn as_str(&'a self) -> &'a str {
            match self {
                Self::String(s) => s.as_str(),
                Self::Str(s) => s,
            }
        }

        pub fn set(&mut self, text: String) {
            match self {
                Self::String(t) => *Arc::get_mut(t).unwrap() = text,
                Self::Str(_) => panic!("Attempt to mutate &'static str"),
            };
        }

        pub fn string(text: impl Into<String>) -> Self {
            Self::String(Arc::new(text.into()))
        }
    }

    impl Clone for Text {
        fn clone(&self) -> Self {
            match self {
                Self::String(s) => Self::String(Arc::clone(s)),
                Self::Str(s) => Self::Str(*s),
            }
        }
    }

    pub struct DrawBuffer {
        buffer: Vec<(DrawCall, DrawOrder)>,
        fonts: Fonts,
    }

    impl DrawBuffer {
        const CIRCLE_POLY_SIDES: u8 = 10;
        const CIRCLE_POLY_ROTATION: f32 = 0.0;

        pub fn new(assets: &Assets) -> Self {
            Self {
                buffer: Vec::with_capacity(128),
                fonts: assets.get_font_storage(),
            }
        }

        pub fn flush(&mut self) {
            self.buffer.sort_by_key(|&(_, ord)| ord);
            self.buffer.drain(..).for_each(|(call, _)| perform_draw_call(call, &self.fonts));
        }

        pub fn text(&mut self, text_box: &TextBox, text: &Text, pos: Vec2) {
            let draw_order = text_box.draw_order;
            let call = DrawCall::Text(*text_box, text.clone(), pos);
            self.draw_or_buffer(call, draw_order);
        }

        pub fn sprite(&mut self, sprite: &Sprite, pos: Vec2, draw_order: Option<DrawOrder>) {
            if let Some(call) = sprite.draw_call(pos) {
                self.draw_or_buffer(call, draw_order);
            }
        }

        pub fn rect(&mut self, rect: Rect, color: Color, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Rect(rect, color, None);
            self.draw_or_buffer(call, draw_order);
        }

        pub fn point(&mut self, pos: Vec2, color: Color, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Rect(Rect::new(pos.x, pos.y, 1.0, 1.0), color, None);
            self.draw_or_buffer(call, draw_order);
        }

        pub fn rect_lines(
            &mut self, 
            rect: Rect, 
            thickness: f32, 
            color: Color, 
            draw_order: Option<DrawOrder>,
        ) {
            let call = DrawCall::Rect(rect, color, Some(thickness));
            self.draw_or_buffer(call, draw_order);
        }

        pub fn line(&mut self, p0: Vec2, p1: Vec2, th: f32, color: Color, draw_order: Option<DrawOrder>) {
            let call = DrawCall::Line(p0, p1, th, color);            
            self.draw_or_buffer(call, draw_order);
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
            self.draw_or_buffer(call, draw_order);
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
            self.draw_or_buffer(call, draw_order);
        }

        pub fn circle(&mut self, pos: Vec2, radius: f32, color: Color, draw_order: Option<DrawOrder>) {
            let (sides, rotation) = (Self::CIRCLE_POLY_SIDES, Self::CIRCLE_POLY_ROTATION);
            self.poly(pos, sides, radius, rotation, color, draw_order);
        }

        pub fn circle_lines(
            &mut self, 
            pos: Vec2, 
            radius: f32, 
            thickness: f32, 
            color: Color, 
            draw_order: Option<DrawOrder>,
        ) {
            let (sides, rotation) = (Self::CIRCLE_POLY_SIDES, Self::CIRCLE_POLY_ROTATION);
            self.poly_lines(pos, sides, radius, rotation, thickness, color, draw_order);
        }

        fn draw_or_buffer(&mut self, draw_call: DrawCall, draw_order: Option<DrawOrder>) {
            match draw_order {
                Some(ord) => self.buffer.push((draw_call, ord)),
                None => perform_draw_call(draw_call, &self.fonts),
            }
        }
    }

    fn perform_draw_call(draw_call: DrawCall, fonts: &Fonts) {
        match draw_call {
            DrawCall::Text(t_box, text, pos) => t_box.draw(text.as_str(), pos, fonts),
            DrawCall::Sprite(texture, pos, params) => draw_texture_ex(&texture, pos, WHITE, params),
            DrawCall::Rect(rect, c, line_thickness) => match line_thickness {
                Some(th) => draw_rectangle_lines(rect, th, c),
                None => draw_rectangle(rect, c),
            },
            DrawCall::Line(p0, p1, th, c) => draw_line(p0, p1, th, c),
            DrawCall::Poly(pos, sides, rad, rot, c, line_thickness) => match line_thickness {
                Some(th) => draw_poly_lines(pos, sides, rad, rot, th, c),
                None => draw_poly(pos, sides, rad, rot, c),
            }
        }
    }
}