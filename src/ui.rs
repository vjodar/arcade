//! Mininal, stateless, text-only Immediate Mode UI module because macroquad::ui is buggy

use macroquad::prelude::*;
use crate::draw::{ TextParams, TextAlign::TopLeft };

enum ButtonAction {
    Down,
    Press,
}

pub struct Ui {
    cursor: Vec2,
    counter: i32,
    font: Option<Font>,
    text_params: TextParams,
    height_increment: f32,
    tab_width: f32,
}

impl Ui {    
    pub fn new(custom_font: Option<(&Font, u16)>) -> Self {
        let (font, size) = match custom_font {
            Some((f, s)) => (Some(f.clone()), s),
            None => (None, 16),
        };
        let text_params = TextParams::new().font_size(size).align(TopLeft);
        let TextDimensions { height, .. } = measure_text("H", font.as_ref(), size, 1.0);
        let height_increment = height + 1.0;
        let tab_width = height_increment;
        
        Self {
            cursor: Vec2::ZERO,
            counter: 0,
            font,
            text_params,
            height_increment,
            tab_width,
        }
    }
    
    pub fn label(&mut self, text: &str) {
        self.colored_label(text, WHITE);
    }
    
    /// Does the actual draw call, Macroquad will internally sort these at the end of frame.
    pub fn colored_label(&mut self, text: &str, color: Color) {
        self.text_params
            .color(color)
            .draw_order(Some(DrawOrder(i32::MAX, self.counter)))
            .draw(&text, self.cursor, self.font.as_ref());
        self.counter += 1;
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
    
    /// Doesn't actually draw anything since implementing sorted draw calls, 
    /// so just reset and counter for next frame.
    pub fn draw(&mut self) {
        self.counter = 0;
        self.cursor = Vec2::ZERO;        
    }
    
    fn button(&mut self, key: KeyCode, text: &str, action: ButtonAction) -> bool {
        let key_str = &format!("[{key:?}]");
        let measure = measure_text(key_str, self.font.as_ref(), self.text_params.font_size, 1.0);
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