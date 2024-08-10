//! Mininal, stateless, text-only Immediate Mode UI module because macroquad::ui is buggy

use macroquad::prelude::*;
use crate::utils::{ TextParams, TextAlign, text_ex };

pub struct Ui {
    cursor: Vec2,
    labels: Vec<(Vec2, String)>,    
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
        self.labels.push((self.cursor, text.to_owned()));
        self.cursor.y += self.height_increment;
    }
    
    pub fn btn_press(&mut self, key: KeyCode, text: &str) -> bool {
        self.label(&format!("[{key:?}]{text}"));
        is_key_pressed(key)
    }
    
    pub fn btn_down(&mut self, key: KeyCode, text: &str) -> bool {
        self.label(&format!("[{key:?}]{text}"));
        is_key_down(key)
    }
    
    pub fn tree<F: FnOnce(&mut Self)>(&mut self, title: &str, f: F) {
        self.label(title);
        let tab_width = self.tab_width;
        self.cursor.x += tab_width;
        f(self);
        self.cursor.x -= tab_width;
    }
    
    /// Draws all elements then clears the labels vec and reset's cursor for next render pass.
    pub fn draw(&mut self) {
        for (position, text) in self.labels.iter() {
            let Vec2 { x, y } = *position;
            text_ex(text, TextParams { x, y, ..self.text_params });
        }
        
        self.labels.clear();
        self.cursor = Vec2::ZERO;
    }
}