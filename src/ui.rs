//! Mininal, stateless, text-only Immediate Mode UI module because macroquad::ui is buggy

use macroquad::prelude::*;
use crate::utils::{ TextParams, TextAlign, text_ex };

enum ButtonAction {
    Down,
    Pressed,
}

struct Label {
    position: Vec2, 
    text: String,
    color: Color,
}

pub struct Ui {
    cursor: Vec2,
    labels: Vec<Label>,    
    text_params: TextParams,
    height_increment: f32,
    tab_width: f32,
}

impl Ui {    
    pub fn new() -> Self {
        let Color { r, g, b, .. } = BLACK;
        let text_params = TextParams { 
			align: TextAlign::TopLeft, 
			bg_color: Some(Color::new(r, g, b, 0.7)),
			..Default::default() 
		};
        let TextDimensions { height, .. } = measure_text("|", None, text_params.size, 1.0);
        let height_increment = height + 1.0;
        let tab_width = height_increment;
        
        Self {
            cursor: Vec2::ZERO,
            labels: Vec::new(),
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
        self.button(key, text, ButtonAction::Pressed)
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
        for Label { position, text, color } in self.labels.iter() {
            let Vec2 { x, y } = *position;
            text_ex(text, TextParams { x, y, text_color: *color, ..self.text_params });
        }
        
        self.labels.clear();
        self.cursor = Vec2::ZERO;
    }
    
    fn button(&mut self, key: KeyCode, text: &str, action: ButtonAction) -> bool {
        let key_str = &format!("[{key:?}]");
        let TextDimensions { width, .. } = measure_text(key_str, None, self.text_params.size, 1.0);
        self.colored_label(key_str, ORANGE);
        self.cursor.y -= self.height_increment;
        self.indent(width, |ui| { ui.label(text) });
        match action {
            ButtonAction::Down => is_key_down(key),
            ButtonAction::Pressed => is_key_pressed(key),
        }
    }
    
    fn indent<F: FnOnce(&mut Self)>(&mut self, tab_width: f32, f: F) {
        self.cursor.x += tab_width;
        f(self);
        self.cursor.x -= tab_width;
    }
}