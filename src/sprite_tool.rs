use macroquad::prelude::*;
use crate::utils::*;

pub struct SpriteTool {
	
}

impl SpriteTool {
	pub fn new() -> Self {
		return Self {
			
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		prototype();
		
		return None;
	}
}

fn prototype() {
	let topleft = TextAlign::TopLeft;
	let text_size: u16 = 16;
	
	clear_background(Color::new(0.15, 0.15, 0.15, 1.0));
	draw_line(300.0, 0.0, 300.0, 300.0, 1.0, Color::new(0.2, 0.2, 0.2, 1.0));
	draw_line(300.0, 130.0, 400.0, 130.0, 1.0, Color::new(0.2, 0.2, 0.2, 1.0));
	
	// Canvas / Shapes 
	draw_ellipse(150.0, 150.0, 20.0, 10.0, 0.0, WHITE);
	
	// Upper Panel - List of all shapes in group
	let y_pos = |y: u16| (text_size * y) as f32;
	draw_text_aligned("Tri", 300.0, y_pos(0), text_size, topleft);
	draw_text_aligned("Poly", 300.0, y_pos(1), text_size, topleft);
	draw_text_aligned("Circ", 300.0, y_pos(2), text_size, topleft);
	draw_text_aligned("Rect", 300.0, y_pos(3), text_size, topleft);
	draw_text_aligned("Tri", 300.0, y_pos(4), text_size, topleft);
	draw_text_aligned("Poly", 300.0, y_pos(5), text_size, topleft);
	draw_text_aligned("Oval", 300.0, y_pos(6), text_size, topleft);
	draw_text_aligned("Line", 300.0, y_pos(7), text_size, topleft);
	
	// Lower Panel - Currently selected shape controls and parameters
	let y_pos = |y: u16| 140.0 + (text_size * y) as f32;	
	draw_text_aligned("x: 100.5", 300.0, y_pos(0), text_size, topleft);
	draw_text_aligned("y: 100.5", 300.0, y_pos(1), text_size, topleft);
	draw_text_aligned("sides: 8", 300.0, y_pos(2), text_size, topleft);
	draw_text_aligned("rad: 20.0", 300.0, y_pos(3), text_size, topleft);
	draw_text_aligned("rot: 0.0", 300.0, y_pos(4), text_size, topleft);
	draw_text_aligned("color:", 300.0, y_pos(5), text_size, topleft);
	draw_rectangle(345.0, 220.0, 10.0, 10.0, WHITE);
	colors(None);
}

fn colors(palette: Option<Vec<Color>>) {
	let colors = palette.unwrap_or(vec![
		BLANK, 
		LIGHTGRAY,
		GRAY,
		DARKGRAY,
		YELLOW,
		GOLD,
		ORANGE,
		PINK,
		RED,
		MAROON,
		GREEN,
		LIME,
		DARKGREEN,
		SKYBLUE,
		BLUE,
		DARKBLUE,
		PURPLE,
		VIOLET,
		DARKPURPLE,
		BEIGE,
		BROWN,
		DARKBROWN,
		WHITE,
		BLACK,
		MAGENTA,
	]);
	
	let w = 10;
	let color_size = 10.0;
	for (i, c) in colors.into_iter().enumerate() {
		let x = 300.0 + color_size * (i % w) as f32;
		let y = 240.0 + color_size * (i / w) as f32;
		draw_rectangle(x, y, 10.0, 10.0, c);
	}
}