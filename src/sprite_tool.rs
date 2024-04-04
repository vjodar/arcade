use macroquad::prelude::*;
use crate::utils::*;

enum Params {
	// radius
	Circle(f32), 
	// radius, thickness
	CircleOutline(f32, f32), 
	// width, height, rotation 
	Ellipse(f32, f32, f32),
	// width, height, rotation, thickness 
	EllipseOutline(f32, f32, f32, f32),
	// width, height 
	Rectangle(f32, f32), 
	// width, height, thickness 
	RectangleOutline(f32, f32, f32), 
	// sides, radius, rotation
	Polygon(u8, f32, f32), 
	// sides, radius, rotation, thickness
	PolygonOutline(u8, f32, f32, f32), 
	// Vertex2, Vertex3
	Triangle(Vec2, Vec2), 
	// Vertex2, Vertex3, thickness 
	TriangleOutline(Vec2, Vec2, f32), 
	// x2, y2, thickness
	Line(f32, f32, f32), 
}

struct Shape {		
	offset: Vec2,
	color: Color,
	params: Params,
}

impl Shape {
	pub fn draw(&self, position: Vec2) {
		let pos = position + self.offset;
		let ([x, y], c) = (pos.to_array(), self.color);
		match self.params {
			Params::Circle(r) => draw_circle(x, y, r, c),
			Params::CircleOutline(r, th) => draw_circle_lines(x, y, r, th, c),
			Params::Ellipse(w, h, rot) => draw_ellipse(x, y, w, h, rot, c),
			Params::EllipseOutline(w, h, rot, th) => draw_ellipse_lines(x, y, w, h, rot, th, c),
			Params::Rectangle(w, h) => draw_rectangle(x, y, w, h, c),
			Params::RectangleOutline(w, h, th) => draw_rectangle_lines(x, y, w, h, th, c),
			Params::Polygon(s, rad, rot) => draw_poly(x, y, s, rad, rot, c),
			Params::PolygonOutline(s, r, rot, th) => draw_poly_lines(x, y, s, r, rot, th, c),
			Params::Triangle(v2, v3) => draw_triangle(pos, v2, v3, c),
			Params::TriangleOutline(v2, v3, th) => draw_triangle_lines(pos, v2, v3, th, c),
			Params::Line(x2, y2, th) => draw_line(x, y, x2, y2, th, c),
		}
	}
}

pub struct SpriteTool {
	sprite: Vec<Shape>,
}

impl SpriteTool {
	pub fn new() -> Self {
		let sprite = vec![
			Shape {
				offset: vec2(10.0, 10.0),
				color: RED,
				params: Params::RectangleOutline(30.0, 20.0, 4.0),
			},
			Shape {
				offset: vec2(0.0, 0.0),
				color: WHITE,
				params: Params::Ellipse(10.0, 30.0, 45.0),
			},
			Shape {
				offset: vec2(-40.0, -40.0),
				color: GREEN,
				params: Params::Polygon(5, 20.0, 60.0),
			},
		];
		
		return Self {
			sprite,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		// prototype();
		
		self.draw();
		
		return None;
	}
	
	fn draw(&self) {
		clear_background(Color::new(0.15, 0.15, 0.15, 1.0));
		
		self.sprite.iter().for_each(|shape| shape.draw(vec2(150.0, 150.0)));
	}
}

fn prototype() {
	let topleft = TextAlign::TopLeft;
	let text_size: u16 = 16;
	let y_pos = |y: u16| (text_size * y) as f32 * 0.7;
	
	clear_background(Color::new(0.15, 0.15, 0.15, 1.0));
	let line_color = Color::new(0.2, 0.2, 0.2, 1.0);
	draw_line(300.0, 0.0, 300.0, 300.0, 1.0, line_color);
	draw_line(300.0, y_pos(10) - 1.0, 400.0, y_pos(10) - 1.0, 1.0, line_color);
	draw_line(300.0, y_pos(16) - 1.0, 400.0, y_pos(16) - 1.0, 1.0, line_color);
	
	// Canvas / Shapes 
	let origin = vec2(150.0, 150.0);
	let [x, y] = origin.to_array();
	draw_ellipse(x + 0.0, y + 0.0, 40.0, 20.0, 0.0, WHITE);
	let (v1, v2, v3) = (vec2(-50.0, -50.0), vec2(-50.0, 50.0), vec2(-100.0, -100.0));
	draw_triangle(origin + v1, origin + v2, origin + v3, BLUE);
	draw_poly(x + 75.0, y + -50.0, 4, 40.0, 0.0, BLACK);
	
	// Upper Panel - List of shapes
	draw_text_aligned("Tri", 300.0, y_pos(0), text_size, topleft);
	draw_text_aligned("Poly", 300.0, y_pos(1), text_size, topleft);
	draw_text_aligned("Circ", 300.0, y_pos(2), text_size, topleft);
	draw_text_aligned("Rect", 300.0, y_pos(3), text_size, topleft);
	draw_text_aligned("Tri", 300.0, y_pos(4), text_size, topleft);
	draw_text_aligned("Poly", 300.0, y_pos(5), text_size, topleft);
	draw_text_aligned("Oval", 300.0, y_pos(6), text_size, topleft);
	draw_text_aligned("Line", 300.0, y_pos(7), text_size, topleft);
	draw_text_aligned("Oval", 300.0, y_pos(8), text_size, topleft);
	draw_text_aligned("Line", 300.0, y_pos(9), text_size, topleft);
	
	// Middle Panel - Position and Colors (standard to all shapes)
	draw_text_aligned("x: 100.5", 300.0, y_pos(10), text_size, topleft);
	draw_text_aligned("y: 100.5", 300.0, y_pos(11), text_size, topleft);	
	draw_text_aligned("color:", 300.0, y_pos(12), text_size, topleft);
	draw_rectangle(345.0, y_pos(12), 10.0, 10.0, WHITE);
	draw_colors(300.0, y_pos(13), None);
	
	// Lower Panel - Currently selected shape's specific controls and parameters
	draw_text_aligned("sides: 8", 300.0, y_pos(16), text_size, topleft);
	draw_text_aligned("size: 20.0", 300.0, y_pos(17), text_size, topleft);
	draw_text_aligned("rotate: 360.0", 300.0, y_pos(18), text_size, topleft);
}

fn draw_colors(x: f32, y: f32, palette: Option<Vec<Color>>) {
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
		let x = x + color_size * (i % w) as f32;
		let y = y + color_size * (i / w) as f32;
		draw_rectangle(x, y, color_size, color_size, c);
	}
}