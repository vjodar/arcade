use macroquad::prelude::*;
use std::collections::HashMap;

#[derive(Debug)]
pub enum Params {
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

#[derive(Debug)]
pub struct Shape {
	pub offset: Vec2,
	pub color: Color,
	pub params: Params,
}

impl Shape {	
	fn draw(&self, position: Vec2) {
		use Params as P;
		let pos = position + self.offset;
		let ([x, y], c) = (pos.to_array(), self.color);
		match self.params {
			P::Circle(r) => draw_circle(x, y, r, c),
			P::CircleOutline(r, th) => draw_circle_lines(x, y, r, th, c),
			P::Ellipse(w, h, rot) => draw_ellipse(x, y, w, h, rot, c),
			P::EllipseOutline(w, h, rot, th) => draw_ellipse_lines(x, y, w, h, rot, th, c),
			P::Rectangle(w, h) => draw_rectangle(x, y, w, h, c),
			P::RectangleOutline(w, h, th) => draw_rectangle_lines(x, y, w, h, th + 0.01, c),
			P::Polygon(s, rad, rot) => draw_poly(x, y, s, rad, rot, c),
			P::PolygonOutline(s, r, rot, th) => draw_poly_lines(x, y, s, r, rot, th, c),
			P::Triangle(v2, v3) => draw_triangle(pos, pos + v2, pos + v3, c),
			P::TriangleOutline(v2, v3, th) => draw_triangle_lines(pos, pos + v2, pos + v3, th, c),
			P::Line(x2, y2, th) => draw_line(x, y, x + x2, y + y2, th, c),
		}
	}
}

#[derive(Debug)]
pub struct Sprite {
	pub shapes: Vec<Shape>,
}

impl Sprite {	
	pub fn draw(&self, position: Vec2) {
		self.shapes.iter().for_each(|s| s.draw(position));
	}
	
	pub fn definitions() -> HashMap<String, Self> {
		use Params::*;
		
		HashMap::from([
			(String::from("shmup_player"), Sprite { shapes: vec![Shape { offset: vec2(0.0, -11.0), color: Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, params: Triangle(vec2(-18.0, 18.0), vec2(18.0, 18.0)) }, Shape { offset: vec2(0.0, -10.0), color: Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, params: Triangle(vec2(-16.0, 16.0), vec2(16.0, 16.0)) }, Shape { offset: vec2(0.0, 0.0), color: Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, params: Circle(5.0) }, Shape { offset: vec2(0.0, 0.0), color: Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, params: Circle(4.0) }] }),
			(String::from("shmup_enemy1"), Sprite { shapes: vec![Shape { offset: vec2(0.0, 0.0), color: Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, params: Polygon(4, 11.0, 0.0) }, Shape { offset: vec2(0.0, 0.0), color: Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, params: Polygon(4, 10.0, 0.0) }] }),
			(String::from("shmup_projectile1"), Sprite { shapes: vec![Shape { offset: vec2(0.0, 0.0), color: Color { r: 0.0, g: 0.0, b: 0.0, a: 1.0 }, params: Circle(5.0) }, Shape { offset: vec2(0.0, 0.0), color: Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, params: Circle(4.0) }] }),
			(String::from("shmup_star"), Sprite { shapes: vec![Shape { offset: vec2(0.0, 0.0), color: Color { r: 1.0, g: 1.0, b: 1.0, a: 1.0 }, params: Polygon(4, 4.0, -25.13274) }] }),
		])
	}
}