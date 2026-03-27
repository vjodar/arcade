//! Mininal, stateless, text-only Immediate Mode UI module because macroquad::ui is buggy

use macroquad::{
    color::{Color, ORANGE, SKYBLUE, WHITE}, 
    input::{KeyCode, is_key_down, is_key_pressed}, 
    math::Vec2,
    text::{Font, TextDimensions, measure_text},
};
use crate::{
    context::Context, 
    draw::{ DrawOrder, FontSize, TextBox, draw_buffer::{DrawBuffer, Text} },
};

const TEXT_BOX: TextBox = TextBox::new()
    .font_size(FontSize::Small)
    .align(Vec2::ZERO)
    .draw_order(Some(DrawOrder(u32::MAX, 0)));

enum ButtonAction {
    Down,
    Press,
}

pub struct Ui {
    cursor: Vec2,
    font: Option<Font>,
    font_size: u16,
    height_increment: f32,
    tab_width: f32,
    draw_calls: Vec<(TextBox, Text, Vec2)>,
}

impl Ui {    
    pub fn new(ctx: &Context) -> Self {
        let (font, font_size) = ctx.assets.get_font(TEXT_BOX.font_size);
        let TextDimensions { height, .. } = measure_text("H", font, font_size, TEXT_BOX.font_scale.into());
        let height_increment = height + 1.0;
        let tab_width = height_increment;
        
        Self {
            cursor: Vec2::ZERO,
            font: font.cloned(),
            font_size,
            height_increment,
            tab_width,
            draw_calls: Vec::with_capacity(56),
        }
    }
    
    pub fn label(&mut self, text: &str) {
        self.colored_label(text, WHITE);
    }
    
    /// Does the actual draw call, Macroquad will internally sort these at the end of frame.
    pub fn colored_label(&mut self, text: &str, color: Color) {
        let t_box = TEXT_BOX.text_color(color);
        let t = Text::string(text);
        self.draw_calls.push((t_box, t, self.cursor));
        self.cursor.y += self.height_increment;
    }
    
    pub fn btn_press(&mut self, key: KeyCode, text: &str) -> bool {
        self.button(key, text, ButtonAction::Press)
    }
    
    pub fn btn_down(&mut self, key: KeyCode, text: &str) -> bool {
        self.button(key, text, ButtonAction::Down)
    }
    
    pub fn tree<F: FnOnce(&mut Self)>(&mut self, title: &str, f: F) {
        self.colored_label(title, SKYBLUE);
        self.indent(self.tab_width, f);
    }

    // Call Once per frame to flush all draw calls into DrawBuffer
    pub fn flush(&mut self, draw: &mut DrawBuffer) {
        self.cursor = Vec2::ZERO;
        self.draw_calls.drain(..).for_each(|(t_box, text, pos)| draw.text(&t_box, &text, pos));
    }

    pub fn clear(&mut self) {
        self.cursor = Vec2::ZERO;
        self.draw_calls.clear();
    }
    
    fn button(&mut self, key: KeyCode, text: &str, action: ButtonAction) -> bool {
        let key_str = &format!("[{key:?}]");
        let measure = measure_text(key_str, self.font.as_ref(), self.font_size, TEXT_BOX.font_scale.into());
        self.colored_label(key_str, ORANGE);
        self.cursor.y -= self.height_increment;
        self.indent(measure.width, |ui| { ui.label(text) });
        match action {
            ButtonAction::Down => is_key_down(key),
            ButtonAction::Press => is_key_pressed(key),
        }
    }
    
    fn indent<F: FnOnce(&mut Self)>(&mut self, tab_width: f32, f: F) {
        self.cursor.x += tab_width;
        f(self);
        self.cursor.x -= tab_width;
    }
}