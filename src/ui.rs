//! Mininal, stateless, text-only Immediate Mode UI module because macroquad::ui is buggy

use macroquad::prelude::*;
use crate::text::{ TextParams, TextAlign::TopLeft };

enum ButtonAction {
    Down,
    Press,
}

struct Label {
    position: Vec2, 
    text: String,
    color: Color,
}

pub struct Ui {
    cursor: Vec2,
    labels: Vec<Label>,
    font: Option<Font>,
    text_params: TextParams,
    height_increment: f32,
    tab_width: f32,
}

impl Ui {    
    pub fn new(custom_font: Option<(Font, u16)>) -> Self {
        let (font, size) = match custom_font {
            Some((f, s)) => (Some(f), s),
            None => (None, 16),
        };
        let Color { r, g, b, .. } = BLACK;
        let bgc = Some(Color::new(r, g, b, 0.7));
        let text_params = TextParams::new(0.0, 0.0).font_size(size).align(TopLeft).bg_color(bgc);
        let TextDimensions { height, .. } = measure_text("H", font.as_ref(), size, 1.0);
        let height_increment = height + 1.0;
        let tab_width = height_increment;
        
        Self {
            cursor: Vec2::ZERO,
            labels: Vec::new(),
            font,
            text_params,
            height_increment,
            tab_width,
        }
    }
    
    pub fn label(&mut self, text: &str) {
        self.colored_label(text, WHITE);
    }
    
    pub fn colored_label(&mut self, text: &str, color: Color) {
        self.labels.push(Label { 
            position: self.cursor, 
            text: text.to_owned(),
            color,
        });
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
    
    /// Draws all elements then clears the labels vec and reset's cursor for next render pass.
    pub fn draw(&mut self) {
        for Label { position, text, color } in self.labels.drain(..) {
            let Vec2 { x, y } = position;
            self.text_params.pos(x, y).color(color).draw(&text, self.font.as_ref());
        }
        self.cursor = Vec2::ZERO;
        self.text_params.x = 0.0;
        self.text_params.y = 0.0;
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