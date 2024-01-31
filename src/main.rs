use macroquad::prelude::*;
use macroquad::rand;

const FRAMERATE: f32 = 60.0;
const PIPE_VX: f32 = -4.0 * FRAMERATE;

fn window_conf() -> Conf {
    Conf {
        window_width: 400,
		window_height: 300,
        ..Default::default()
    }
}

struct Bird {
	collider: Rect,
	color: Color,
	is_dead: bool,
	vy: f32,
	gravity: f32,
	terminal_veloctiy: f32,
	jump_velocity: f32,
}

impl Bird {
	fn new() -> Self {
		Self {
			collider: Rect::new(20.0, 20.0, 30.0, 30.0),
			color: LIGHTGRAY,
			is_dead: false,
			vy: 0.0,
			gravity: 18.0 * FRAMERATE,
			terminal_veloctiy: 8.0 * FRAMERATE,
			jump_velocity: -6.0 * FRAMERATE,
		}
	}
	
	fn update(&mut self, dt: f32, pipe_pairs: &Vec<PipePair>) {
		self.apply_gravity(dt);
		
		// Hit bottom of screen, die
		if self.collider.bottom() > screen_height() {
			self.is_dead = true;
			return;
		}
		
		// Hit top of screen
		if self.collider.top() < 0.0 {
			self.collider.y = 0.0;
			self.vy = 0.0;
		}
		
		// Check collisions with all pipe pairs
		for pipes in pipe_pairs {
			if pipes.overlaps(&self) {
				self.is_dead = true;
				return;
			}
		}
		
		self.draw();
	}
	
	fn draw(&self) {
		draw_rectangle(
			self.collider.x, self.collider.y,
			self.collider.w, self.collider.h,
			self.color
		)
	}
	
	fn apply_gravity(&mut self, dt: f32) {
		self.vy = {
			let vy = self.vy + self.gravity * dt;
			let max = self.terminal_veloctiy;
			if vy > max { max } else { vy }
		};
		self.collider.y += self.vy * dt;
	}
	
	fn jump(&mut self) {
		self.vy = self.jump_velocity;
	}
}

struct Pipe {
	collider: Rect,
	color: Color,
}

impl Pipe {
	fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
		Self {
			collider: Rect::new(x, y, w, h),
			color: GRAY,
		}
	}
	
	fn draw(&self) {
		draw_rectangle(
			self.collider.x, self.collider.y,
			self.collider.w, self.collider.h,
			self.color
		)
	}
}

struct PipePair {
	top_pipe: Pipe,
	bot_pipe: Pipe,
	top_pipe_y_offset: f32,
	respawn_x: f32,
	respawn_y_range: (f32, f32),
	is_passed_bird: bool,
}

impl PipePair {
	fn new(
		x: f32, y_bot: f32, pipe_width: f32, pipe_height: f32, 
		vertial_gap: f32, respawn_x: f32, respawn_y_range: (f32, f32)
	) -> Self {
		let top_pipe_y_offset = -(pipe_height + vertial_gap);
		let y_top = y_bot + top_pipe_y_offset;
		
		Self {
			top_pipe: Pipe::new(x, y_top, pipe_width, pipe_height),
			bot_pipe: Pipe::new(x, y_bot, pipe_width, pipe_height),
			top_pipe_y_offset, respawn_x, respawn_y_range, is_passed_bird: false
		}
	}
	
	fn move_left(&mut self, dt: f32) {
		let dx = PIPE_VX * dt;
		self.top_pipe.collider.x += dx;
		self.bot_pipe.collider.x += dx;
		
		if self.bot_pipe.collider.right() < 0.0 { 
			let (y_min, y_max) = self.respawn_y_range;
			let y_bot = rand::gen_range(y_min, y_max);
			let y_top = y_bot + self.top_pipe_y_offset;
			
			self.bot_pipe.collider.x = self.respawn_x;
			self.bot_pipe.collider.y = y_bot;
			
			self.top_pipe.collider.x = self.respawn_x;
			self.top_pipe.collider.y = y_top;
			
			self.is_passed_bird = false;
		}
	}
	
	fn draw(&self) {
		self.top_pipe.draw();
		self.bot_pipe.draw();
	}
	
	fn overlaps(&self, bird: &Bird) -> bool {
		return self.top_pipe.collider.overlaps(&bird.collider)
			|| self.bot_pipe.collider.overlaps(&bird.collider);
	}
}

struct PipeManager {
	pipe_pairs: Vec<PipePair>
}

impl PipeManager {	
	fn new() -> Self {		
		let pipe_width = 50.0;
		let pipe_height = screen_height();
		let pipe_gap_vertical = 100.0;
		let pipe_gap_horizontal = 200.0;
		let pipe_y_min = 125.0;
		let pipe_y_max = screen_height() - 25.0;
		
		let pipes_per_screen = f32::ceil(screen_width() / (pipe_width + pipe_gap_horizontal));
		let mut pipe_pairs: Vec<PipePair> = Vec::with_capacity(pipes_per_screen as usize);
		
		let pipe_respawn_y_range = (pipe_y_min, pipe_y_max);
		let pipe_respawn_x = (pipe_width + pipe_gap_horizontal) * pipes_per_screen - pipe_width;
		
		for i in 0 .. pipes_per_screen as i32 {
			let x = screen_width() + (pipe_width + pipe_gap_horizontal) * i as f32;
			let y_bot = rand::gen_range(pipe_y_min, pipe_y_max);
			
			pipe_pairs.push(
				PipePair::new(
					x, y_bot, pipe_width, pipe_height, pipe_gap_vertical,
					pipe_respawn_x, pipe_respawn_y_range
				)
			);
		}
		
		Self {
			pipe_pairs
		}
	}
	
	fn update(&mut self, dt: f32) {
		for pairs in &mut self.pipe_pairs {
			pairs.move_left(dt);
			pairs.draw();
		}
	}
}

struct Scoreboard {
	score: u32,
	text: String,
	position: Vec2,
	font_size: u16,
	font_scale: f32,
	text_dimensions: TextDimensions,
}

impl Scoreboard {
	fn new() -> Self {
		let score: u32 = 0;
		let text = String::from("Score: 0");
		let position = Vec2::new(50.0, 30.0);
		let font_size: u16 = 30;
		let font_scale = 1.0;
		let text_dimensions = measure_text(&text, None, font_size, font_scale);
		
		Self { score, text, position, font_size, font_scale, text_dimensions }
	}
	
	fn increase(&mut self) {
		self.score += 1;
		self.text = String::from("Score: ");
		self.text.push_str(&self.score.to_string());
		self.text_dimensions = measure_text(&self.text, None, self.font_size, self.font_scale);
	}
	
	fn draw(&self) {
		let Vec2 { x, y } = self.position;
		let TextDimensions { width, height, offset_y } = self.text_dimensions;
		draw_rectangle(x, y, width, height, BLACK);
		draw_text(&self.text, x, y + offset_y, self.font_size.into(), WHITE);
	}
}

fn init() -> (Bird, PipeManager, Scoreboard) {
	(Bird::new(), PipeManager::new(), Scoreboard::new())
}

enum GameState {
	Title,
	Play,
	GameOver,
}

#[macroquad::main(window_conf)]
async fn main() {
	let mut gamestate = GameState::Title;

	let mut bird: Bird;
	let mut pipe_manager: PipeManager;
	let mut scoreboard: Scoreboard;
	(bird, pipe_manager, scoreboard) = init();
	
	loop {
		if is_key_pressed(KeyCode::Escape) { break }
		
		let dt = get_frame_time();
		
		match gamestate {			
			GameState::Title => {
				if is_mouse_button_pressed(MouseButton::Left) {
					gamestate = GameState::Play;
				}
				
				draw_text("Start!", 50.0, 50.0, 50.0, WHITE);
			},
			
			GameState::Play => {
				if is_mouse_button_pressed(MouseButton::Left) {
					bird.jump();
				}
				
				pipe_manager.update(dt);				
				bird.update(dt, &pipe_manager.pipe_pairs);
				
				if bird.is_dead {
					gamestate = GameState::GameOver;
				}

				scoreboard.draw();
			},
			
			GameState::GameOver => {
				if is_mouse_button_pressed(MouseButton::Left) {
					(bird, pipe_manager, scoreboard) = init();
					gamestate = GameState::Play;
				}
				
				draw_text("Game Over!", 50.0, 50.0, 50.0, WHITE);
			},
		};
		
		next_frame().await
	}
}