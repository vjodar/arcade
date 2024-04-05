use macroquad::prelude::*;
use crate::{
	utils::*,
	get_virtual_mouse,
};

#[derive(Copy, Clone)]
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

// Default params values 
impl Params {
	const THICKNESS: f32 = 1.0;
	const WIDTH: f32 = 20.0;
	const HEIGHT: f32 = 15.0;
	const RADIUS: f32 = 20.0;
	const ROTATION: f32 = 0.0;
	const SIDES: u8 = 6;
	const V2: Vec2 = vec2(-20.0, 20.0);
	const V3: Vec2 = vec2(20.0, 20.0);
	const X2: f32 = 30.0;
	const Y2: f32 = 30.0;
}

struct Shape {		
	offset: Vec2,
	color: Color,
	params: Params,
}

impl Shape {
	// Default values for shapes
	const OFFSET: Vec2 = Vec2::ZERO;
	const COLOR: Color = WHITE;
	
	fn new(name: &str) -> Self {
		use Params as P;
		let (offset, color) = (Self::OFFSET, Self::COLOR);
		let params = match name {
			"Circle" => P::Circle(P::RADIUS),
			"CircleOutline" => P::CircleOutline(P::RADIUS, P::THICKNESS),
			"Ellipse" => P::Ellipse(P::WIDTH, P::HEIGHT, P::ROTATION),
			"EllipseOutline" => P::EllipseOutline(P::WIDTH, P::HEIGHT, P::ROTATION, P::THICKNESS),
			"Rectangle" => P::Rectangle(P::WIDTH, P::HEIGHT),
			"RectangleOutline" => P::RectangleOutline(P::WIDTH, P::HEIGHT, P::THICKNESS),
			"Polygon" => P::Polygon(P::SIDES, P::RADIUS, P::ROTATION),
			"PolygonOutline" => P::PolygonOutline(P::SIDES, P::RADIUS, P::ROTATION, P::THICKNESS),
			"Triangle" => P::Triangle(P::V2, P::V3),
			"TriangleOutline" => P::TriangleOutline(P::V2, P::V3, P::THICKNESS),
			"Line" => P::Line(P::X2, P::Y2, P::THICKNESS),
			_ => panic!(),
		};
		return Self { offset, color, params }
	}
	
	pub fn draw(&self, position: Vec2) {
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
	
	fn to_string(&self) -> String {
		let s = match self.params {
			Params::Circle(..) => "Circle",
			Params::CircleOutline(..) => "Circle(L)",
			Params::Ellipse(..) => "Ellipse",
			Params::EllipseOutline(..) => "Ellipse(L)",
			Params::Rectangle(..) => "Rectangle",
			Params::RectangleOutline(..) => "Rectangle(L)",
			Params::Polygon(..) => "Polygon",
			Params::PolygonOutline(..) => "Polygon(L)",
			Params::Triangle(..) => "Triangle",
			Params::TriangleOutline(..) => "Triangle(L)",
			Params::Line(..) => "Line",
		};
		
		return String::from(s);
	}
}

#[derive(Copy, Clone)]
enum ButtonProperty {
	X, 
	Y,
	Color,
	W,
	H,
	Radius,
	Rotation,
	Sides,
	X2,
	Y2,
	X3,
	Y3,
	Thickness,
}

struct Button {
	bounds: Rect,
	label: Option<String>,
	property: Option<ButtonProperty>,
}

impl Button {
	const BUTTON_GRAY: Color = Color::new(0.2, 0.2, 0.2, 1.0);
	
	fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
		return Self {
			bounds: Rect::new(x, y, w, h),
			label: None,
			property: None,
		}
	}
	
	fn draw(&self, highlight: bool) {
		let (Rect { x, y, w, h }, c) = (self.bounds, Self::BUTTON_GRAY);
		match highlight {
			true => draw_rectangle(x, y, w, h, c),
			false => draw_rectangle_lines(x, y, w, h, 1.01, c),
		}
		
		if let Some(ref l) = self.label {
			draw_text_aligned(l, x, y, 16, TextAlign::TopLeft);
		}
	}
}

pub struct SpriteTool {
	sprite: Vec<Shape>,
	buttons: Vec<Button>,
	selected_shape: Option<usize>,
	selected_property: Option<usize>,
}

impl SpriteTool {
	const CANVAS_ORIGIN: Vec2 = vec2(150.0, 150.0);
	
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
			Shape {
				offset: vec2(0.0, -50.0),
				color: BLUE,
				params: Params::TriangleOutline(vec2(-50.0, 50.0), vec2(50.0, 50.0), 3.0),
			},
			Shape::new("Line"),
		];
		
		let mut buttons: Vec<Button> = (0..25)
			.map(|i| Button::new(300.0, (12 * i) as f32, 400.0, 13.0))
			.collect();
		
		// Set the first 10 buttons' label to be the name of the shapes in sprite
		buttons.iter_mut()
			.zip(sprite.iter())
			.take(10)
			.for_each(|(b, s)| b.label = Some(s.to_string()));
		
		return Self {
			sprite,
			buttons,
			selected_shape: None,
			selected_property: None,
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		clear_background(Color::new(0.15, 0.15, 0.15, 1.0));
		self.draw_buttons();
		self.draw_shapes();
		
		if is_mouse_button_pressed(MouseButton::Left) {
			let (mx, my) = get_virtual_mouse();
			let selected_button = self.buttons
				.iter()
				.position(|b| b.label.is_some() && b.bounds.contains(vec2(mx, my)));
				
			if let Some(button_index) = selected_button { 
				if button_index < 10 {
					self.selected_shape = Some(button_index);
					self.selected_property = None;
					self.update_properties_buttons(button_index);
					
				} else {
					self.selected_property = Some(button_index);
				}
			}
		}
		
		return None;
	}
	
	fn update_properties_buttons(&mut self, shape_index: usize) {
		let shape = &self.sprite[shape_index];
		let [x, y] = shape.offset.to_array();
		
		use ButtonProperty as BP;		
		let mut button_data = vec![
			(BP::X, format!("x: {x}")),
			(BP::Y, format!("y: {y}")),
			(BP::Color, format!("color")),
		];
		
		match shape.params {
			Params::Circle(r) => {
				button_data.push((BP::Radius, format!("rad: {r}")));
			},
			Params::CircleOutline(r, th) => {	
				button_data.push((BP::Radius, format!("r: {r}")));
				button_data.push((BP::Thickness, format!("th: {th}")));
			},
			Params::Ellipse(w, h, rot) => {
				button_data.push((BP::W, format!("w: {w}")));
				button_data.push((BP::H, format!("h: {h}")));
				button_data.push((BP::Rotation, format!("rot: {rot}")));
			},
			Params::EllipseOutline(w, h, rot, th) => {	
				button_data.push((BP::W, format!("w: {w}")));
				button_data.push((BP::H, format!("h: {h}")));
				button_data.push((BP::Rotation, format!("rot: {rot}")));
				button_data.push((BP::Thickness, format!("th: {th}")));
			},
			Params::Rectangle(w, h) => {
				button_data.push((BP::W, format!("w: {w}")));
				button_data.push((BP::H, format!("h: {h}")));
			},
			Params::RectangleOutline(w, h, th) => {
				button_data.push((BP::W, format!("w: {w}")));
				button_data.push((BP::H, format!("h: {h}")));
				button_data.push((BP::Thickness, format!("th: {th}")));
			},
			Params::Polygon(s, rad, rot) => {
				button_data.push((BP::Sides, format!("s: {s}")));
				button_data.push((BP::Radius, format!("rad: {rad}")));
				button_data.push((BP::Rotation, format!("rot: {rot}")));
			},
			Params::PolygonOutline(s, rad, rot, th) => {
				button_data.push((BP::Sides, format!("s: {s}")));
				button_data.push((BP::Radius, format!("rad: {rad}")));
				button_data.push((BP::Rotation, format!("rot: {rot}")));
				button_data.push((BP::Thickness, format!("th: {th}")));
			},
			Params::Triangle(v2, v3) => {
				let [x2, y2] = v2.to_array();
				let [x3, y3] = v3.to_array();
				button_data.push((BP::X2, format!("x2: {x2}")));
				button_data.push((BP::Y2, format!("y2: {y2}")));
				button_data.push((BP::X3, format!("x3: {x3}")));
				button_data.push((BP::Y3, format!("y3: {y3}")));
			},
			Params::TriangleOutline(v2, v3, th) => {
				let [x2, y2] = v2.to_array();
				let [x3, y3] = v3.to_array();
				button_data.push((BP::X2, format!("x2: {x2}")));
				button_data.push((BP::Y2, format!("y2: {y2}")));
				button_data.push((BP::X3, format!("x3: {x3}")));
				button_data.push((BP::Y3, format!("y3: {y3}")));
				button_data.push((BP::Thickness, format!("th: {th}")));
			},
			Params::Line(x2, y2, th) => {
				button_data.push((BP::X2, format!("x2: {x2}")));
				button_data.push((BP::Y2, format!("y2: {y2}")));
				button_data.push((BP::Thickness, format!("th: {th}")));
			},
		}
	
		// Set the label and property of each button, reset all other buttons
		for i in (9..self.buttons.len()).rev() { 			
			let b = &mut self.buttons[i];
			(b.label, b.property) = match button_data.pop() {
				Some((p, l)) => (Some(l), Some(p)),
				None => (None, None),
			};
		}
	}
	
	fn draw_shapes(&self) {
		self.sprite.iter().for_each(|shape| shape.draw(Self::CANVAS_ORIGIN));	
	}
	
	fn draw_buttons(&self) {
		for (i, b) in self.buttons.iter().enumerate() {
			let selected = [self.selected_shape, self.selected_property]
				.into_iter()
				.filter_map(|s| s)
				.any(|s| s == i);
				
			b.draw(selected);
		}
	}
}

fn prototype() {
	let topleft = TextAlign::TopLeft;
	let text_size: u16 = 16;
	let y_pos = |y: u16| (12 * y) as f32;
	
	clear_background(Color::new(0.15, 0.15, 0.15, 1.0));
	let line_color = Color::new(0.2, 0.2, 0.2, 1.0);
	draw_line(300.0, 0.0, 300.0, 300.0, 1.0, line_color);
	draw_line(300.0, y_pos(10) - 1.0, 400.0, y_pos(10) - 1.0, 1.0, line_color);
	draw_line(300.0, y_pos(16) - 1.0, 400.0, y_pos(16) - 1.0, 1.0, line_color);
	// for i in 0..20 {
		// draw_rectangle_lines(300.0, y_pos(i as u16), 100.0, 11.0, 1.01, WHITE);
	// }
	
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
	// draw_colors(300.0, y_pos(13), None);
	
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