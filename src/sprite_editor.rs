use macroquad::prelude::*;
use std::{
	collections::HashMap,
	io,
	fs,
};
use crate::{
	utils::*,
	get_virtual_mouse,
	sprite::{self, *},
};

#[derive(Debug, Copy, Clone)]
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

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Property {	
	X,	// Offset X 
	Y,	// Offset Y 
	W,	// Width 
	H,	// Height 
	Rad,// Radius 
	Rot,// Rotation 
	Th,	// Line Thickness (line, outlined shapes)
	S,	// Sides (polygon )
	
	// Additional points (triangle, line)
	X2,	
	Y2,		
	X3,		
	Y3,	
	
	// Color properties
	R,
	G,
	B,
	A,
}

struct Shape {
	shape_type: ShapeType,
	properties: HashMap<Property, f32>,
}

impl Shape {
	fn new(shape_type: ShapeType) -> Self {
		let default_properties = HashMap::from([
			(Property::X, 0.0),	
			(Property::Y, 0.0),	
			(Property::W, 20.0),	
			(Property::H, 20.0),	
			(Property::Rad, 10.0),
			(Property::Rot, 0.0),
			(Property::Th, 1.0),
			(Property::S, 6.0),	
			(Property::X2, -20.0),	
			(Property::Y2, 20.0),		
			(Property::X3, 20.0),		
			(Property::Y3, 20.0),
			(Property::R, 1.0),
			(Property::G, 1.0),
			(Property::B, 1.0),
			(Property::A, 1.0),
		]);
		
		Self {
			shape_type,
			properties: default_properties,
		}
	}
	
	fn get_properties(&self) -> [f32; 16] {
		[
			*self.properties.get(&Property::X).unwrap(),	
			*self.properties.get(&Property::Y).unwrap(),	
			*self.properties.get(&Property::W).unwrap(),	
			*self.properties.get(&Property::H).unwrap(),	
			*self.properties.get(&Property::Rad).unwrap(),
			*self.properties.get(&Property::Rot).unwrap(),
			*self.properties.get(&Property::Th).unwrap(),
			*self.properties.get(&Property::S).unwrap(),	
			*self.properties.get(&Property::X2).unwrap(),	
			*self.properties.get(&Property::Y2).unwrap(),		
			*self.properties.get(&Property::X3).unwrap(),		
			*self.properties.get(&Property::Y3).unwrap(),
			*self.properties.get(&Property::R).unwrap(),
			*self.properties.get(&Property::G).unwrap(),
			*self.properties.get(&Property::B).unwrap(),
			*self.properties.get(&Property::A).unwrap(),
		]
	}
	
	fn draw(&self, origin: Vec2, alpha_modifier: Option<f32>) {
		let [x, y, w, h, rad, rot, th, s, x2, y2, x3, y3, r, g, b, a] = self.get_properties();
		let Vec2 { x, y } = origin + vec2(x, y);
		let (x2, y2) = (x + x2, y + y2);
		let (x3, y3) = (x + x3, y + y3);
		let s = s as u8;
		let c = Color::new(r, g, b, a * alpha_modifier.unwrap_or(1.0));
		use ShapeType as S;
		use vec2 as v;
		match self.shape_type {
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

	fn from(shape: &sprite::Shape) -> Self {
		use Property::*;
		use Params as P;
		use ShapeType as ST;
		
		let Color { r, g, b, a } = shape.color;
		let Vec2 { x, y } = shape.offset;
		let common_properties = vec![(X, x), (Y, y), (R, r), (G, g), (B, b), (A, a)];
		
		let (shape_type, properties) = match shape.params {
			P::Circle(rad) => (ST::Circle, vec![(Rad, rad)]),
			P::Ellipse(w, h, rot) => (ST::Ellipse, vec![(W, w), (H, h), (Rot, rot)]),
			P::Rectangle(w, h) => (ST::Rectangle, vec![(W, w), (H, h)]),
			P::Polygon(s, rad, rot) => (ST::Polygon, vec![(S, s as f32), (Rad, rad), (Rot, rot)]),
			P::Triangle(v2, v3) => (ST::Triangle, vec![(X2, v2.x), (Y2, v2.y), (X3, v3.x), (Y3, v3.y)]),
			P::Line(x2, y2, th) => (ST::Line, vec![(X2, x2), (Y2, y2), (Th, th)]),
			P::CircleOutline(rad, th) => (ST::CircleOutline, vec![(Rad, rad), (Th, th)]),
			P::EllipseOutline(w, h, rot, th) => (ST::EllipseOutline, vec![(W, w), (H, h), (Rot, rot), (Th, th)]),
			P::RectangleOutline(w, h, th) => (ST::RectangleOutline, vec![(W, w), (H, h), (Th, th)]),
			P::PolygonOutline(s, rad, rot, th) => (ST::PolygonOutline, vec![(S, s as f32), (Rad, rad), (Rot, rot), (Th, th)]),
			P::TriangleOutline(v2, v3, th) => (ST::TriangleOutline, vec![(X2, v2.x), (Y2, v2.y), (X3, v3.x), (Y3, v3.y), (Th, th)]),
		};
		
		let mut converted = Self::new(shape_type);
		for (prop, val) in common_properties.into_iter().chain(properties.into_iter()) {
			converted.properties.insert(prop, val);
		}
		
		converted 
	}
	
	fn into(&self) -> sprite::Shape {
		let [x, y, w, h, rad, rot, th, s, x2, y2, x3, y3, r, g, b, a] = self.get_properties();
		
		let params = match self.shape_type {
			ShapeType::Circle => Params::Circle(rad),
			ShapeType::Ellipse => Params::Ellipse(w, h, rot),
			ShapeType::Rectangle => Params::Rectangle(w, h),
			ShapeType::Polygon => Params::Polygon(s as u8, rad, rot),
			ShapeType::Triangle => Params::Triangle(vec2(x2, y2), vec2(x3, y3)),
			ShapeType::Line => Params::Line(x2, y2, th),
			ShapeType::CircleOutline => Params::CircleOutline(rad, th),
			ShapeType::EllipseOutline => Params::EllipseOutline(w, h, rot, th),
			ShapeType::RectangleOutline => Params::RectangleOutline(w, h, th),
			ShapeType::PolygonOutline => Params::PolygonOutline(s as u8, rad, rot, th),
			ShapeType::TriangleOutline => Params::TriangleOutline(vec2(x2, y2), vec2(x3, y3), th),
		};
		
		sprite::Shape {
			offset: vec2(x, y),
			color: Color::new(r, g, b, a),
			params,
		}
	}
}

enum ButtonType {
	Name(String),
	Edit(Property, f32),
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
			ButtonType::Edit(p, val) => {
				let txt = &format!("{p:?}: {val}");
				draw_text_aligned(txt, x, y, size, align);
			},
		};
	}
}

enum State {
	Idle,
	SelectShape(usize),
	EditProperty(usize, usize),
	DragToMove(usize),
	Color(usize),
}

pub struct SpriteEditor {
	sprite_to_edit: String,
	state: State,
	shapes: Vec<Shape>,
	name_buttons: Vec<Button>,
	edit_buttons: Vec<Button>,
	colors: [Color; 24],
}

impl SpriteEditor {
	const CANVAS_ORIGIN: Vec2 = vec2(150.0, 150.0);
	const SHAPE_LIMIT: usize = 14;
	
	pub fn new() -> Self {		
		let sprite_to_edit = String::from("shmup_player");
		let sprites = Sprite::definitions();
		let sprite = &sprites[&sprite_to_edit];
		let shapes: Vec<Shape> = sprite.shapes.iter().map(|s| Shape::from(s)).collect();
		
		let name_buttons: Vec<Button> = shapes
			.iter()
			.take(Self::SHAPE_LIMIT)
			.map(|s| format!("{:?}", s.shape_type))
			.enumerate()
			.map(|(i, name)| Button::new(300.0, (12 * i) as f32, ButtonType::Name(name)))
			.collect();
		
		Self {
			sprite_to_edit,
			state: State::Idle,
			shapes,
			name_buttons,
			edit_buttons: Vec::new(),
			colors: [
				LIGHTGRAY, GRAY, DARKGRAY,
				YELLOW,	GOLD, ORANGE,
				PINK, RED, MAROON,
				GREEN, LIME, DARKGREEN,
				SKYBLUE, BLUE, DARKBLUE,
				PURPLE, VIOLET, DARKPURPLE,
				BEIGE, BROWN, DARKBROWN,
				WHITE, BLACK, MAGENTA,
			],
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {		
		let [cx, cy] = Self::CANVAS_ORIGIN.to_array();
		clear_background(Color::new(0.15, 0.15, 0.15, 1.0));
		draw_line(cx, 0.0, cx, 300.0, 1.0, Color::new(0.2, 0.2, 0.2, 0.5));
		draw_line(0.0, cy, 400.0, cy, 1.0, Color::new(0.2, 0.2, 0.2, 0.5));
		
		// Print sprite to console
		if is_key_pressed(KeyCode::P) {
			if let Err(e) = export(&self.sprite_to_edit, &self.shapes) {
				panic!("{e}");
			}
		}

		match self.state {			
			State::Idle => {
				self.draw_shapes(None);
				self.draw_buttons((None, None));

				if let Some(i) = self.get_clicked_name_button() {
					self.state = State::SelectShape(i);
					self.set_edit_buttons(i);
				}

				// Add a new shape
				if let Some(new_i) = self.add_shape() {
					self.state = State::SelectShape(new_i);
					self.set_edit_buttons(new_i);
					return None;
				}				
			},
			
			State::SelectShape(i) => {
				self.draw_shapes(Some(i));
				self.draw_buttons((Some(i), None));	
				
				// Choose a preset color 
				if is_key_pressed(KeyCode::C) {
					self.state = State::Color(i);
					return None;
				}
				
				// Switch to different selected shape
				if let Some(btn_i) = self.get_clicked_name_button() {
					self.state = State::SelectShape(btn_i);
					self.set_edit_buttons(btn_i);
					return None;
				}	
				
				// Selected a property to edit
				if let Some(btn_i) = self.get_clicked_edit_button() {
					self.state = State::EditProperty(i, btn_i);
					return None;
				}
				
				// Drag to move shape 
				if is_mouse_button_pressed(MouseButton::Left) {
					self.state = State::DragToMove(i);
					return None;
				}
				
				// Move shape to foreground/background with arrow keys
				// Swap name buttons accordingly
				let swap_up = is_key_pressed(KeyCode::Up) && i > 0;
				let swap_down = is_key_pressed(KeyCode::Down) && i + 1 < self.name_buttons.len();
				let swap_data = match (swap_up, swap_down) {
					(true, false) => Some((i-1, -12.0, 12.0)),
					(false, true) => Some((i+1, 12.0, -12.0)),
					(..) => None,
				};
				if let Some((i2, b1_inc, b2_inc)) = swap_data {
					self.shapes.swap(i, i2);
					self.name_buttons[i].bounds.y += b1_inc;
					self.name_buttons[i2].bounds.y += b2_inc;
					self.name_buttons.swap(i, i2);					
					self.state = State::SelectShape(i2);
					return None;
				}
				
				// Add a new shape
				if let Some(new_i) = self.add_shape() {
					self.state = State::SelectShape(new_i);
					self.set_edit_buttons(new_i);
					return None;
				}
				
				// Delete current shape
				if is_key_pressed(KeyCode::Delete) {
					self.shapes.remove(i);
					self.name_buttons.remove(i);
					for btn in self.name_buttons.iter_mut().skip(i) {
						btn.bounds.y -= 12.0;
					}
					self.edit_buttons.clear();
					self.state = State::Idle;					
					return None;
				}
				
				let (_, wheel_y) = mouse_wheel();
				let wheel = wheel_y.clamp(-1.0, 1.0);
				if wheel == 0.0 { return None }
				
				// Resize shape using wheel 
				let properties = &mut self.shapes[i].properties;
				for btn in self.edit_buttons.iter_mut() {
					let prop_val = match btn.button_type {
						ButtonType::Edit(Property::W, ref mut val) => Some((Property::W, val)),
						ButtonType::Edit(Property::H, ref mut val) => Some((Property::H, val)),
						ButtonType::Edit(Property::Rad, ref mut val) => Some((Property::Rad, val)),
						_ => None,
					};
					
					if let Some((prop_type, btn_val)) = prop_val {
						let prop = properties.get_mut(&prop_type).unwrap();
						*prop += wheel;
						*btn_val = *prop;
					}
				}
			},
			
			State::EditProperty(name_i, edit_i) => {
				self.draw_shapes(Some(name_i));
				self.draw_buttons((Some(name_i), Some(edit_i)));
				
				// Choose a preset color 
				if is_key_pressed(KeyCode::C) {
					self.state = State::Color(name_i);
					return None;
				}

				// Switch to different selected shape
				if let Some(btn_i) = self.get_clicked_name_button() {
					self.state = State::SelectShape(btn_i);
					self.set_edit_buttons(btn_i);
					return None;
				}	

				// Selected a different property to edit
				if let Some(btn_i) = self.get_clicked_edit_button() {
					self.state = State::EditProperty(name_i, btn_i);
					return None;
				}
				
				// Drag to move shape 
				if is_mouse_button_pressed(MouseButton::Left) {
					self.state = State::DragToMove(name_i);
					return None;
				}

				let (_, wheel_y) = mouse_wheel();
				if wheel_y == 0.0 { return None }
				let sign = wheel_y.signum();
				
				// Modify the appropriate property value of the shape with mouse wheel.
				// Multiply by 10 if Shift is held down.
				let button = &mut self.edit_buttons[edit_i];
				let shape = &mut self.shapes[name_i];
				if let ButtonType::Edit(ref btn_prop, ref mut val) = button.button_type {
					let mut inc = match btn_prop {
						Property::R | Property::G | Property::B | Property::A => sign / 255.0,
						Property::Rot => std::f32::consts::PI * 0.1 * sign,
						_ => 1.0 * sign,
					};
					let prop = shape.properties.get_mut(btn_prop).unwrap();
					if is_key_down(KeyCode::LeftShift) { inc *= 10.0; }
					*prop += inc;
					*val = *prop;
				}
			},
			
			State::DragToMove(i) => {
				self.draw_shapes(Some(i));
				self.draw_buttons((Some(i), None));	
				
				if !is_mouse_button_down(MouseButton::Left) {
					self.state = State::SelectShape(i);
					return None;
				}
				
				let (mx, my) = get_virtual_mouse();
				let [origin_x, origin_y] = Self::CANVAS_ORIGIN.to_array();
				let (mx, my) = (mx - origin_x, my - origin_y);
				let properties = &mut self.shapes[i].properties;				
				for btn in self.edit_buttons.iter_mut() {
					let prop_val_mouse = match btn.button_type {
						ButtonType::Edit(Property::X, ref mut x) => Some((Property::X, x, mx)),
						ButtonType::Edit(Property::Y, ref mut y) => Some((Property::Y, y, my)),
						_ => None,
					};
					
					if let Some((prop_type, btn_val, mouse)) = prop_val_mouse {
						let prop = properties.get_mut(&prop_type).unwrap();
						*prop = mouse;
						*btn_val = *prop;
					}
				}
			},
			
			State::Color(i) => {
				let size = 50.0;
				let w = 400 / size as usize;
				let to_pos = |i: usize| ((i % w) as f32 * size, (i / w) as f32 * size);
				let pos: Vec<(f32, f32)> = (0..self.colors.len()).map(to_pos).collect();
				
				for (c, (x, y)) in self.colors.iter().zip(pos.iter()) {
					draw_rectangle(*x, *y, size, size, *c);
				}
				
				if is_mouse_button_pressed(MouseButton::Left) {
					let (mx, my) = get_virtual_mouse();
					let selected_color = pos
						.into_iter()
						.map(|(x, y)| Rect::new(x, y, size, size))
						.position(|r| r.contains(vec2(mx, my)));
						
					// A color was selected, update shape and edit buttons 
					if let Some(color_i) = selected_color {
						let Color { r, g, b, a } = self.colors[color_i];
						use Property as P;
						for btn in self.edit_buttons.iter_mut() {
							let type_val_color = match btn.button_type {
								ButtonType::Edit(P::R, ref mut val) => Some((P::R, val, r)),
								ButtonType::Edit(P::G, ref mut val) => Some((P::G, val, g)),
								ButtonType::Edit(P::B, ref mut val) => Some((P::B, val, b)),
								ButtonType::Edit(P::A, ref mut val) => Some((P::A, val, a)),
								_ => None,
							};
							
							if let Some((prop_type, btn_val, color)) = type_val_color {
								let prop = self.shapes[i].properties.get_mut(&prop_type).unwrap();
								*prop = color;
								*btn_val = color;
							}
						}
						self.state = State::SelectShape(i);
						return None;
					}
				}
				
				if is_key_pressed(KeyCode::C) {
					self.state = State::SelectShape(i);
					return None;
				}
			},
		}
		
		None
	}
	
	fn add_shape(&mut self) -> Option<usize> {
		if self.shapes.len() < Self::SHAPE_LIMIT {
			let new_shape = if is_key_pressed(KeyCode::Key1) { 
				Some(ShapeType::Circle)
			} else if is_key_pressed(KeyCode::Key2) { 
				Some(ShapeType::Ellipse)
			} else if is_key_pressed(KeyCode::Key3) { 
				Some(ShapeType::Rectangle)
			} else if is_key_pressed(KeyCode::Key4) { 
				Some(ShapeType::Polygon)
			} else if is_key_pressed(KeyCode::Key5) { 
				Some(ShapeType::Triangle)
			} else if is_key_pressed(KeyCode::Key6) { 
				Some(ShapeType::Line)
			} else if is_key_pressed(KeyCode::Key7) { 
				Some(ShapeType::CircleOutline )
			} else if is_key_pressed(KeyCode::Key8) { 
				Some(ShapeType::EllipseOutline)
			} else if is_key_pressed(KeyCode::Key9) { 
				Some(ShapeType::RectangleOutline)
			} else if is_key_pressed(KeyCode::Key0) { 
				Some(ShapeType::PolygonOutline)
			} else if is_key_pressed(KeyCode::Minus) { 
				Some(ShapeType::TriangleOutline)
			} else { 
				None 
			};
			
			if let Some(shape_type) = new_shape {
				let button_type = ButtonType::Name(format!("{:?}", shape_type));
				let new_i = self.shapes.len();
				self.name_buttons.push(Button::new(300.0, (12 * new_i) as f32, button_type));
				self.shapes.push(Shape::new(shape_type));
				return Some(new_i);
			}
		}
		
		None
	}
	
	fn set_edit_buttons(&mut self, shape_i: usize) {
		use ShapeType as S;
		use Property::*;
		let common_labels = vec![X, Y, R, G, B, A];
		let specific_labels = match self.shapes[shape_i].shape_type {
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
			let y = (12 * (i + Self::SHAPE_LIMIT)) as f32;
			let val = self.shapes[shape_i].properties.get(&prop).unwrap();
			self.edit_buttons.push(Button::new(300.0, y, ButtonType::Edit(prop, *val)));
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

// Re-writes the code in sprite.rs with the updated definition of given sprite
fn export(name: &str, shapes: &Vec<Shape>) -> io::Result<()> {
	let sprite = Sprite { shapes: shapes.iter().map(|s| s.into()).collect() };
	let mut s = format!("{:?}", sprite);
	
	let replacements = [
		// Vec debug prints as arrays, convert back to Vec 
		("shapes: [", "shapes: vec!["), 
		
		// Vec2 debug prints as Vec2(x, y) instead of Vec2 { x, y }, convert to vec2(x, y)
		("Vec2", "vec2"),
	];	
	replacements.iter().for_each(|(before, after)| s = s.replace(before, after));
	
	let to_replace = format!("(String::from(\"{name}\")");
	let sprite_str = format!("			(String::from(\"{name}\"), {s}),");
	
	let path = "src/sprite.rs";
	let contents = fs::read_to_string(path)?;
	
	match contents.lines().find(|l| l.contains(&to_replace)) {
		None => println!("can't find \"{name}\" key in Sprite::Definitions"),
		Some(s) => {
			let new_contents = contents.replace(s, &sprite_str);
			fs::write(path, new_contents)?;
			println!("Successfully updated Sprite::Definitions");
		},
	}
	
	Ok(())
}