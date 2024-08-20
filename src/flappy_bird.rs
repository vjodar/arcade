use macroquad::prelude::*;
use hecs::{ World, Entity };
use crate::{
    FRAMERATE,
    SCREEN_RECT,
    Context,
    assets::*,
    utils::{ 
        Timer, 
        TimerResult,
        text_ex,
        TextParams,
    },
};

struct Bird;
struct Pipe;
struct Collider(Rect);
struct Velocity(Vec2);
struct ScoreCounted(bool);
struct DamageSource;
struct Text {
    string: String,
    params: TextParams,
}
struct Score(u32);
struct Title;

fn spawn_bird(world: &mut World, ctx: &Context) -> Entity {
    let sprite = ctx.assets.get_sprite("flappy_bird");
    let [w, h] = sprite.size().to_array();
    world.spawn(
        (
            Bird,
            sprite,
            Collider(Rect::new(50.0, 50.0, w, h)),
            Velocity(Vec2::ZERO),            
        )        
    )
}

const PIPE_GAP: f32 = 95.0;
fn spawn_pipes_and_checkpoint(world: &mut World, ctx: &Context) {
    let bottom_sprite = ctx.assets.get_sprite("flappy_pipe");
	let top_sprite = bottom_sprite.clone_sprite().flip_y(true);
    let [w, h] = top_sprite.size().to_array();
    let x = SCREEN_RECT.right();
    let vel = vec2(-180.0, 0.0);
	let bottom_y = rand::gen_range(PIPE_GAP * 1.5, SCREEN_RECT.h - PIPE_GAP * 0.5);
	let top_y = bottom_y - PIPE_GAP - h;
    let bottom_pipe = (
        Pipe,
        bottom_sprite,
        Collider(Rect::new(x, bottom_y, w, h)),
        Velocity(vel),
        DamageSource,
    );
    let top_pipe = (
        Pipe,
        top_sprite,
        Collider(Rect::new(x, top_y, w, h)),
        Velocity(vel),
        DamageSource,
    );
    world.spawn_batch([top_pipe, bottom_pipe]);
    
    let checkpoint = (
		Collider(Rect::new(x + w, 0.0, 1.0, SCREEN_RECT.h)),
		Velocity(vel),
		ScoreCounted(false),
	);
	world.spawn(checkpoint);
}

fn spawn_ground(world: &mut World, _ctx: &Context) {
    let collider = Rect::new(0.0, SCREEN_RECT.h, SCREEN_RECT.w, 1.0);
    let ground = (
        Collider(collider),
        DamageSource,
    );
    world.spawn(ground);
}

fn spawn_gameover_text(world: &mut World) {
    let Vec2 { x, y } = SCREEN_RECT.center();    
    let text = (
        Text {
            string: String::from("Game Over"),
            params: TextParams { x, y, size: 48, bg_color: Some(BLACK), ..Default::default() },
        },
    );
    world.spawn(text);
}

fn spawn_scoreboard(world: &mut World) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let y = y * 0.25;
    let score = 0;
    let scoreboard = (
        Score(score),
        Text {
            string: format!("Score: {score}"),
            params: TextParams { x, y, size: 32, bg_color: Some(BLACK), ..Default::default() },
        },
    );
    world.spawn(scoreboard);
}

fn spawn_title_text(world: &mut World) {    
    let Vec2 { x, y } = SCREEN_RECT.center();
    let title_text = (
        Title,
        Text {
            string: format!("Flappy Bird"),
            params: TextParams { x, y, size: 48, bg_color: Some(BLACK), ..Default::default() },
        }
    );
    world.spawn(title_text);
    
    let y = y + 34.0;
    let start_text = (
        Title,
        Text {
            string: format!("Spacebar to Start"),
            params: TextParams { x, y, size: 32, bg_color: Some(BLACK), ..Default::default() },
        },
    );
    world.spawn(start_text);
}

enum State {
	Title,
	Play {
        spawn_pipe_timer: Timer,
    },
	GameOver,
}

pub struct FlappyBird {
	state: State,
    world: World,
    player_id: Entity,
}

impl FlappyBird {
	pub fn new(ctx: &Context) -> Self {
        let mut world = World::new();
        let player_id = spawn_bird(&mut world, ctx);
        spawn_ground(&mut world, ctx);
        spawn_title_text(&mut world);
        
		Self {
			state: State::Title,
            world,
            player_id,
		}
	}	
	
	pub fn update(&mut self, ctx: &Context) -> Option<&str> {		
		match self.state {	
            State::Title => {
                self.update_positions();
                self.update_sprites();
                self.draw_sprites();
                self.draw_text();
                if is_key_pressed(KeyCode::Space) {
                    // Despawn title texts
                    let title_ids: Vec<_> = self.world
                        .query_mut::<&Title>()
                        .into_iter()
                        .map(|(id, _)| id)
                        .collect();
                        
                    for id in title_ids {
                        if let Err(err) = self.world.despawn(id) { panic!("{err}") }
                    }
                
                    let mut spawn_pipe_timer = Timer::new(1.3, true);
                    spawn_pipe_timer.elapse();                    
                    spawn_scoreboard(&mut self.world);                    
                    self.state = State::Play { spawn_pipe_timer }
                }
            },
            
			State::Play { ref mut spawn_pipe_timer } => {
                if let TimerResult::Elapsed = spawn_pipe_timer.update() {
                    spawn_pipes_and_checkpoint(&mut self.world, ctx);
                }                
                self.apply_gravity();
                self.apply_jump_input();
                self.update_positions();
                self.score_passed_pipes();
                self.clamp_bird_to_ceiling();
                self.despawn_offscreen_entities();
                self.update_sprites();
                let bird_has_died = self.handle_bird_collisions();                
                if bird_has_died {
                    self.transition_to_gameover();
                }
                self.draw_sprites();
                self.draw_text();
            },
            
            State::GameOver => {
                self.apply_gravity();
                self.update_positions();
                self.clamp_bird_to_ceiling();
                self.draw_pipes();
                self.draw_bird();
                self.draw_text();
                if is_key_pressed(KeyCode::Space) {
                    *self = Self::new(ctx);
                }
            },
		};
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
    
    fn draw_text(&mut self) {
        let query = self.world.query_mut::<&Text>();
        for (_, Text { ref string, ref params }) in query {
            text_ex(string, *params);
        }
    }
    
    const GRAVITY: f32 = 18.0 * FRAMERATE;
    const TERMINAL_VELOCITY: f32 = 8.0 * FRAMERATE;
    fn apply_gravity(&mut self) {
        let query = self.world.query_one_mut::<&mut Velocity>(self.player_id);
        let Velocity(ref mut vel) = query.unwrap();
        vel.y += Self::GRAVITY * get_frame_time();
        vel.y = vel.y.min(Self::TERMINAL_VELOCITY);
    }
    
    const JUMP_BTN: KeyCode = KeyCode::Space;
    const JUMP_VEL: f32 = -6.0 * FRAMERATE;
    fn apply_jump_input(&mut self) {
        if !is_key_pressed(Self::JUMP_BTN) { return }
        
        let query = self.world.query_one_mut::<&mut Velocity>(self.player_id);
        let Velocity(ref mut vel) = query.unwrap();
        vel.y = Self::JUMP_VEL;
    }
    
    fn clamp_bird_to_ceiling(&mut self) {
        let query = self.world.query_one_mut::<(&mut Collider, &mut Velocity)>(self.player_id);
        let (Collider(ref mut rect), Velocity(ref mut vel)) = query.unwrap();
        if rect.y < SCREEN_RECT.top() {
            rect.y = SCREEN_RECT.top();
            vel.y = 0.0;
        }
    }
    
    fn update_positions(&mut self) {
        let query = self.world.query_mut::<(&mut Collider, &Velocity)>();
        for (_, (Collider(ref mut rect), Velocity(vel))) in query {
            let pos = rect.point() + *vel * get_frame_time();
            rect.move_to(pos);
        }
    }
    
    fn update_sprites(&mut self) {
        for (_, sprite) in self.world.query_mut::<&mut Sprite>() {
            sprite.update();
        }
    }
    
    fn despawn_offscreen_entities(&mut self) {
        let ids_to_despawn: Vec<_> = self.world
            .query_mut::<&Collider>()
            .into_iter()
            .filter_map(|(id, Collider(ref rect))| match rect.right() < SCREEN_RECT.left() {
                true => Some(id),
                false => None,
            })
            .collect();
            
        for id in ids_to_despawn { 
            if let Err(err) = self.world.despawn(id) { panic!("{err}") }
        }
    }
    
    fn handle_bird_collisions(&mut self) -> bool {
        let query = self.world.query_one_mut::<&Collider>(self.player_id);
        let Collider(ref rect) = query.unwrap();
        let bird = *rect;
        self.world
            .query_mut::<&Collider>()
            .with::<&DamageSource>()
            .into_iter()
            .any(|(_, Collider(ref hazard))| bird.overlaps(hazard))
    }
    
    fn score_passed_pipes(&mut self) {
        let query = self.world.query_one_mut::<&Collider>(self.player_id);
        let Collider(ref rect) = query.unwrap();
        let bird_pos = rect.left();
        
        let query = self.world.query_mut::<(&Collider, &mut ScoreCounted)>();
        let score_increase: u32 = query
            .into_iter()
            .filter_map(|(_, (Collider(ref checkpoint), ScoreCounted(ref mut is_counted)))| {
                match (*is_counted, bird_pos > checkpoint.right()) {
                    (false, true) => {
                        *is_counted = true;
                        Some(1)
                    },
                    _ => None,
                }
            })
            .sum();
        
        let query = self.world.query_mut::<(&mut Score, &mut Text)>();
        for (_, (Score(ref mut score), Text { ref mut string, .. })) in query {
            *score += score_increase;
            *string = format!("Score: {}", *score);
        }
    }
    
    fn draw_pipes(&mut self) {
        let query = self.world.query_mut::<(&Sprite, &Collider)>().with::<&Pipe>();
        for (_, (sprite, Collider(rect))) in query {
            sprite.draw(rect.center());
        }        
    }
    
    fn draw_bird(&mut self) {
        let query = self.world.query_one_mut::<(&Sprite, &Collider)>(self.player_id);
        let (sprite, Collider(rect)) = query.unwrap();
        sprite.draw(rect.center());
    }
    
    fn draw_sprites(&mut self) {
        // TODO: draw paralax background
        // TODO: draw clouds
        self.draw_pipes();
        // TODO: draw ground
        self.draw_bird();
    }
    
    fn _draw_debug(&mut self) {
        let query = self.world.query_mut::<&Collider>();
        for (_, Collider(ref rect)) in query {
            let Rect { x, y, w, h } = *rect;
            let Color { r, g, b, .. } = LIME;
            let c = Color::new(r, g, b, 0.5);
            draw_rectangle(x, y, w, h, c);
        }
    }
    
    const DEATH_JUMP_VEL: f32 = Self::JUMP_VEL * 1.5;
    fn transition_to_gameover(&mut self) {
        let world = &mut self.world;
        
        // Stop all entities' velocities
        let query = world.query_mut::<&mut Velocity>();
        for (_, Velocity(ref mut vel)) in query {
            *vel = Vec2::ZERO;
        }
        
        // Mario like death bounce for bird
        let query = world.query_one_mut::<(&mut Velocity, &mut Sprite)>(self.player_id);
        let (Velocity(ref mut vel), sprite) = query.unwrap();
        vel.y = Self::DEATH_JUMP_VEL;
		sprite.set_flip_y(true);
        
        // Spawn Game over text, move scoreboard text below it
        spawn_gameover_text(world);
        for (_, Text { ref mut params, .. }) in world.query_mut::<&mut Text>().with::<&Score>() {
            params.y = SCREEN_RECT.center().y + 24.0;
        }
        
        self.state = State::GameOver;
    }
}