use macroquad::prelude::*;
use crate::{
	utils::*,
	get_virtual_mouse,
};

#[derive(Debug)]
enum ShapeType {
	Circle,
	Ellipse,
	Rectangle,
	Polygon,
	Triangle,
	Line,
	CircleOutline,
	EllipseOutline,
	RectangleOutline,
	PolygonOutline,
	TriangleOutline,
}

struct Shape {
	shape: ShapeType,
	x: f32,		// Offset x
	y: f32,		// Offset y 
	w: f32,		// Width
	h: f32,		// Height
	rad: f32, 	// Radius
	rot: f32,	// Rotation
	th: f32, 	// Line Thickness (line, outlined shapes)		
	s: u8, 		// Sides (polygon)
	
	// Additional points (triangle, line)
	x2: f32,
	y2: f32,
	x3: f32,
	y3: f32,
	
	// Color
	r: f32,
	g: f32,
	b: f32,
	a: f32,
}

impl Shape {
	fn new(shape: ShapeType) -> Self {
		Self {
			shape,
			x: 0.0,
			y: 0.0,
			w: 20.0,
			h: 20.0,
			rad: 10.0,
			rot: 0.0,
			th: 1.0,
			s: 6,
			x2: -20.0,
			y2: 20.0,
			x3: 20.0,
			y3: 20.0,
			r: 1.0,
			g: 1.0,
			b: 1.0,
			a: 1.0,
		}
	}
	
	fn draw(&self, origin: Vec2, alpha_modifier: Option<f32>) {
		let Shape { x, y, w, h, rad, rot, th, s, x2, y2, x3, y3, r, g, b, a, .. } = *self;
		let Vec2 { x, y } = origin + vec2(x, y);
		let (x2, y2) = (x + x2, y + y2);
		let (x3, y3) = (x + x3, y + y3);
		let c = Color::new(r, g, b, a * alpha_modifier.unwrap_or(1.0));
		use ShapeType as S;
		use vec2 as v;
		match self.shape {
			S::Circle => draw_circle(x, y, rad, c),
			S::Ellipse => draw_ellipse(x, y, w, h, rot, c),
			S::Rectangle => draw_rectangle(x, y, w, h, c),
			S::Polygon => draw_poly(x, y, s, rad, rot, c),
			S::Triangle => draw_triangle(v(x, y), v(x2, y2), v(x3, y3), c),
			S::Line => draw_line(x, y, x2, y2, th, c),
			S::CircleOutline => draw_circle_lines(x, y, rad, th, c),
			S::EllipseOutline => draw_ellipse_lines(x, y, w, h, rot, th, c),
			S::RectangleOutline => draw_rectangle_lines(x, y, w, h, th + 0.01, c),
			S::PolygonOutline => draw_poly_lines(x, y, s, rad, rot, th, c),
			S::TriangleOutline => draw_triangle_lines(v(x, y), v(x2, y2), v(x3, y3), th, c),
		}
	}
}

#[derive(Debug, Copy, Clone)]
enum Property {
	X,
	Y,
	W,
	H,
	Rad,
	Rot,
	Th,
	S,
	X2,
	Y2,
	X3,
	Y3,
	R,
	G,
	B,
	A,
}

enum ButtonType {
	Name(String),
	Edit(Property)
}

struct Button {
	bounds: Rect,
	button_type: ButtonType,
}

impl Button {
	const BUTTON_GRAY: Color = Color::new(0.2, 0.2, 0.2, 1.0);
	const WIDTH: f32 = 100.0;
	const HEIGHT: f32 = 13.0;
	const TEXT_SIZE: u16 = 16;
	
	fn new(x: f32, y: f32, button_type: ButtonType) -> Self {
		Self {
			bounds: Rect::new(x, y, Self::WIDTH, Self::HEIGHT),
			button_type,
		}
	}
	
	fn draw(&self, highlight: bool) {
		let (Rect { x, y, w, h }, c) = (self.bounds, Self::BUTTON_GRAY);
		match highlight {
			true => draw_rectangle(x, y, w, h, c),
			false => draw_rectangle_lines(x, y, w, h, 1.01, c),
		}
		
		let (size, align) = (Self::TEXT_SIZE, TextAlign::TopLeft);
		match &self.button_type {
			ButtonType::Name(ref s) => draw_text_aligned(s, x, y, size, align),
			ButtonType::Edit(p) => draw_text_aligned(&format!("{p:?}"), x, y, size, align),
		};
	}
}

enum State {
	Idle,
	SelectShape(usize),
	EditProperty(usize, usize),
}

pub struct SpriteEditor {
	state: State,
	shapes: Vec<Shape>,
	name_buttons: Vec<Button>,
	edit_buttons: Vec<Button>,
}

impl SpriteEditor {
	const CANVAS_ORIGIN: Vec2 = vec2(150.0, 150.0);
	
	pub fn new() -> Self {
		let shapes = vec![
			Shape::new(ShapeType::CircleOutline),
			Shape::new(ShapeType::EllipseOutline),
			Shape::new(ShapeType::RectangleOutline),
			Shape::new(ShapeType::PolygonOutline),
			Shape::new(ShapeType::TriangleOutline),
			Shape::new(ShapeType::Line),
		];
		
		let name_buttons: Vec<Button> = shapes
			.iter()
			.take(10)
			.map(|s| format!("{:?}", s.shape))
			.enumerate()
			.map(|(i, name)| Button::new(300.0, (12 * i) as f32, ButtonType::Name(name)))
			.collect();
		
		Self {
			state: State::Idle,
			shapes,
			name_buttons,
			edit_buttons: Vec::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {		
		clear_background(Color::new(0.15, 0.15, 0.15, 1.0));

		match self.state {
			State::Idle => {
				self.draw_shapes(None);
				self.draw_buttons((None, None));

				if let Some(i) = self.get_clicked_name_button() {
					self.state = State::SelectShape(i);
					self.set_edit_buttons(i);
				}					
			},
			
			State::SelectShape(i) => {
				self.draw_shapes(Some(i));
				self.draw_buttons((Some(i), None));	
				
				// Switch to different selected shape
				if let Some(btn_i) = self.get_clicked_name_button() {
					self.state = State::SelectShape(btn_i);
					self.set_edit_buttons(btn_i);
				}	
				
				// Selected a property to edit
				if let Some(btn_i) = self.get_clicked_edit_button() {
					self.state = State::EditProperty(i, btn_i);
				}
			},
			
			State::EditProperty(name_i, edit_i) => {
				self.draw_shapes(Some(name_i));
				self.draw_buttons((Some(name_i), Some(edit_i)));

				// Switch to different selected shape
				if let Some(btn_i) = self.get_clicked_name_button() {
					self.state = State::SelectShape(btn_i);
					self.set_edit_buttons(btn_i);
				}	

				// Selected a different property to edit
				if let Some(btn_i) = self.get_clicked_edit_button() {
					self.state = State::EditProperty(name_i, btn_i);
				}

				let (_, wheel) = mouse_wheel();
				if wheel == 0.0 { return None }
				
				let wheel = wheel.clamp(-1.0, 1.0);
				if let ButtonType::Edit(prop) = self.edit_buttons[edit_i].button_type {
					let shape = &mut self.shapes[name_i];
					match prop {
						Property::X => shape.x += wheel,
						Property::Y => shape.y += wheel,
						Property::W => shape.w += wheel,
						Property::H => shape.h += wheel,
						Property::Rad => shape.rad += wheel,
						Property::Rot => shape.rot += wheel,
						Property::Th => shape.th += wheel,
						Property::S => shape.s += wheel as u8,
						Property::X2 => shape.x2 += wheel,
						Property::Y2 => shape.y2 += wheel,
						Property::X3 => shape.x3 += wheel,
						Property::Y3 => shape.y3 += wheel,
						Property::R => shape.r += wheel,
						Property::G => shape.g += wheel,
						Property::B => shape.b += wheel,
						Property::A => shape.a += wheel,
					}
				}
			},
		}
		
		None
	}
	
	fn set_edit_buttons(&mut self, shape_i: usize) {
		use ShapeType as S;
		use Property::*;
		let common_labels = vec![X, Y, R, G, B, A];
		let specific_labels = match self.shapes[shape_i].shape {
			S::Circle => vec![Rad],
			S::Ellipse => vec![W, H, Rot],
			S::Rectangle => vec![W, H],
			S::Polygon => vec![S, Rad, Rot],
			S::Triangle => vec![X2, Y2, X3, Y3],
			S::Line => vec![X2, Y2, Th],
			S::CircleOutline => vec![Rad, Th],
			S::EllipseOutline => vec![W, H, Rot, Th],
			S::RectangleOutline => vec![W, H, Th],
			S::PolygonOutline => vec![S, Rad, Rot, Th],
			S::TriangleOutline => vec![X2, Y2, X3, Y3, Th],
		};
		
		self.edit_buttons.clear();
		for (i, prop) in common_labels.into_iter().chain(specific_labels.into_iter()).enumerate() {
			let y = (12 * (i+10)) as f32;
			self.edit_buttons.push(Button::new(300.0, y, ButtonType::Edit(prop)));
		}
	}
	
	// Returns the position of the name button that was clicked, if any.
	fn get_clicked_name_button(&self) -> Option<usize> {
		if is_mouse_button_pressed(MouseButton::Left) == false { return None }
		let (mx, my) = get_virtual_mouse();
		self.name_buttons.iter().position(|b| b.bounds.contains(vec2(mx, my)))
	}
	
	// Returns the position of the edit button that was clicked, if any.
	fn get_clicked_edit_button(&self) -> Option<usize> {
		if is_mouse_button_pressed(MouseButton::Left) == false { return None }
		let (mx, my) = get_virtual_mouse();
		self.edit_buttons.iter().position(|b| b.bounds.contains(vec2(mx, my)))
	}
	
	// Draw all shapes on the canvas. If one is selected, draw all other shapes at reduced alpha.
	fn draw_shapes(&self, selected: Option<usize>) {
		let pos = Self::CANVAS_ORIGIN;
		
		match selected {
			None => self.shapes.iter().for_each(|s| s.draw(pos, None)),
			Some(select_i) => for (i, s) in self.shapes.iter().enumerate() {
				match i == select_i {
					true => s.draw(pos, None),
					false => s.draw(pos, Some(0.8)),
				}
			},
		}
	}
	
	// Draw all buttons. Highlight any selected name and/or property buttons.
	fn draw_buttons(&self, selected: (Option<usize>, Option<usize>)) {
		let (selected_name, selected_edit) = selected;
		
		for (i, b) in self.name_buttons.iter().enumerate() {
			match selected_name {
				None => b.draw(false),
				Some(select_i) => b.draw(select_i == i),
			}
		}
		
		for (i, b) in self.edit_buttons.iter().enumerate() {
			match selected_edit {
				None => b.draw(false),
				Some(select_i) => b.draw(select_i == i),
			}
		}
	}
}