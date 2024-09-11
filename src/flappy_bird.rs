use macroquad::prelude::*;
use hecs::{ World, Entity };
use crate::{
    FRAMERATE,
    SCREEN_RECT,
    Context,
    assets::*,
    text::TextParams,
    utils::{ 
        Timer, 
        TimerResult,
    },
    physics::Velocity,
};

struct Bird;
struct Pipe;
struct Collider(Rect);
struct ScoreCounted(bool);
struct DamageSource;
struct Text {
    string: String,
    params: TextParams,
}
struct Score(u32);
struct Title;

fn spawn_bird(ctx: &mut Context) -> Entity {
    let sprite = ctx.assets.get_sprite("flappy_bird");
    let [w, h] = sprite.size().to_array();
    ctx.world.spawn(
        (
            Bird,
            sprite,
            Collider(Rect::new(50.0, 50.0, w, h)),
            Velocity(Vec2::ZERO),
        )        
    )
}

const PIPE_GAP: f32 = 50.0;
const PIPE_MOVESPEED: f32 = -100.0;
fn spawn_pipes_and_checkpoint(ctx: &mut Context) {
    let bottom_end_sprite = ctx.assets.get_sprite("flappy_pipe_end");
    let mut bottom_base_sprite = ctx.assets.get_sprite("flappy_pipe_base");
    let top_end_sprite = bottom_end_sprite.clone_sprite().flip_y(true);
    let mut top_base_sprite = bottom_base_sprite.clone_sprite();
    let [end_w, end_h] = top_end_sprite.size().to_array();
    let base_w = top_end_sprite.size().x;
	let bottom_y = rand::gen_range(PIPE_GAP * 1.5, SCREEN_RECT.h - PIPE_GAP * 0.5);
    let x = SCREEN_RECT.right();
    let top_y = bottom_y - PIPE_GAP - end_h;
    let vel = vec2(PIPE_MOVESPEED, 0.0);
    let bottom_base_collider = {
        let base_y = bottom_y + end_h;
        let h = SCREEN_RECT.bottom() - base_y;
        Rect::new(x, base_y, base_w, h)
    };
    let top_base_collider = Rect::new(x, SCREEN_RECT.top(), base_w, top_y);
    
    // Resize base sprites to fit their colliders
    bottom_base_sprite.set_size(bottom_base_collider.size());
    top_base_sprite.set_size(top_base_collider.size());
    
    let pipes = [
        ( // bottom pipe end
            Pipe,
            bottom_end_sprite,
            Collider(Rect::new(x, bottom_y, end_w, end_h)),
            Velocity(vel),
            DamageSource,
        ),
        ( // bottom pipe base
            Pipe,
            bottom_base_sprite,
            Collider(bottom_base_collider),
            Velocity(vel),
            DamageSource,
        ),
        ( // top pipe end 
            Pipe, 
            top_end_sprite,
            Collider(Rect::new(x, top_y, end_w, end_h)),
            Velocity(vel),
            DamageSource,
        ),
        ( // top pipe base 
            Pipe,
            top_base_sprite,
            Collider(top_base_collider),
            Velocity(vel),
            DamageSource,
        ),
    ];
    ctx.world.spawn_batch(pipes);
    
    let checkpoint = (
		Collider(Rect::new(x + end_w, 0.0, 1.0, SCREEN_RECT.h)),
		Velocity(vel),
		ScoreCounted(false),
	);
	ctx.world.spawn(checkpoint);
}

fn spawn_ground(ctx: &mut Context) {
    let collider = Rect::new(0.0, SCREEN_RECT.h, SCREEN_RECT.w, 1.0);
    let ground = (
        Collider(collider),
        DamageSource,
    );
    ctx.world.spawn(ground);
}

fn spawn_gameover_text(ctx: &mut Context) {
    let Vec2 { x, y } = SCREEN_RECT.center();    
    let text = (
        Text {
            string: String::from("Game Over"),
            params: TextParams::new(x, y).font_size(32).bg_color(Some(BLACK)),
        },
    );
    ctx.world.spawn(text);
}

fn spawn_play_again_text(ctx: &mut Context) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let y = y + 48.0;
    let text = (
        Text {
            string: String::from("Spacebar to play again"),
            params: TextParams::new(x, y).bg_color(Some(BLACK)),
        },
    );
    ctx.world.spawn(text);
}

fn spawn_scoreboard(ctx: &mut Context) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let y = y * 0.25;
    let score = 0;
    let scoreboard = (
        Score(score),
        Text {
            string: format!("Score: {score}"),
            params: TextParams::new(x, y).bg_color(Some(BLACK)),
        },
    );
    ctx.world.spawn(scoreboard);
}

fn spawn_title_text(ctx: &mut Context) {    
    let Vec2 { x, y } = SCREEN_RECT.center();
    let title_text = (
        Title,
        Text {
            string: format!("Flappy Bird"),
            params: TextParams::new(x, y).bg_color(Some(BLACK)),
        }
    );
    ctx.world.spawn(title_text);
    
    let y = y + 24.0;
    let start_text = (
        Title,
        Text {
            string: format!("Spacebar to Start"),
            params: TextParams::new(x, y).bg_color(Some(BLACK)),
        },
    );
    ctx.world.spawn(start_text);
}

enum State {
	Title,
	Play {
        spawn_pipe_timer: Timer,
    },
	GameOver(Timer),
	GameOverPlayAgain,
}

pub struct FlappyBird {
	state: State,
    player_id: Entity,
}

impl FlappyBird {
	pub fn new(ctx: &mut Context) -> Self {
        let player_id = spawn_bird(ctx);
        spawn_ground(ctx);
        spawn_title_text(ctx);
        
		Self {
			state: State::Title,
            player_id,
		}
	}	
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        let player_id = self.player_id;
        
		match self.state {	
            State::Title => {
                update_positions(ctx);
                update_sprites(ctx);
                draw_sprites(ctx, player_id);
                draw_text(ctx);
                if is_key_pressed(KeyCode::Space) {
                    despawn_title_entities(ctx);
                    let mut spawn_pipe_timer = Timer::new(1.3, true);
                    spawn_pipe_timer.elapse();                    
                    spawn_scoreboard(ctx);                    
                    self.state = State::Play { spawn_pipe_timer }
                }
            },
            
			State::Play { ref mut spawn_pipe_timer } => {
                if let TimerResult::Elapsed = spawn_pipe_timer.update() {
                    spawn_pipes_and_checkpoint(ctx);
                }
                apply_gravity(ctx, player_id);
                apply_jump_input(ctx, player_id);
                update_positions(ctx);
                score_passed_pipes(ctx, player_id);
                clamp_bird_to_ceiling(ctx, player_id);
                despawn_offscreen_entities(ctx);
                update_sprites(ctx);
                let bird_has_died = handle_bird_collisions(ctx, player_id);                
                if bird_has_died {
                    self.state = transition_to_gameover(ctx, player_id);
                }
                draw_sprites(ctx, player_id);
                draw_text(ctx);
            },
            
            State::GameOver(ref mut play_again_timer) => {
                apply_gravity(ctx, player_id);
                update_positions(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                draw_pipes(ctx);
                draw_bird(ctx, player_id);
                draw_text(ctx);
                if let TimerResult::Elapsed = play_again_timer.update() {
                    spawn_play_again_text(ctx);
                    self.state = State::GameOverPlayAgain;
                }
            },
            
            State::GameOverPlayAgain => {
                apply_gravity(ctx, player_id);
                update_positions(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                draw_pipes(ctx);
                draw_bird(ctx, player_id);
                draw_text(ctx);
                if is_key_pressed(KeyCode::Space) {
                    return Some("FlappyBird")
                }
            }
		};
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
}

fn draw_text(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&Text>();
    for (_, Text { ref string, ref params }) in query {
        params.draw(string, None);
    }
}

const GRAVITY: f32 = 9.0 * FRAMERATE;
const TERMINAL_VELOCITY: f32 = 4.0 * FRAMERATE;
fn apply_gravity(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<&mut Velocity>(player_id);
    let Velocity(ref mut vel) = query.unwrap();
    vel.y += GRAVITY * get_frame_time();
    vel.y = vel.y.min(TERMINAL_VELOCITY);
}

const JUMP_BTN: KeyCode = KeyCode::Space;
const JUMP_VEL: f32 = -3.0 * FRAMERATE;
fn apply_jump_input(ctx: &mut Context, player_id: Entity) {
    if !is_key_pressed(JUMP_BTN) { return }
    
    let query = ctx.world.query_one_mut::<&mut Velocity>(player_id);
    let Velocity(ref mut vel) = query.unwrap();
    vel.y = JUMP_VEL;
}

fn clamp_bird_to_ceiling(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<(&mut Collider, &mut Velocity)>(player_id);
    let (Collider(ref mut rect), Velocity(ref mut vel)) = query.unwrap();
    if rect.y < SCREEN_RECT.top() {
        rect.y = SCREEN_RECT.top();
        vel.y = 0.0;
    }
}

fn update_positions(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&mut Collider, &Velocity)>();
    for (_, (Collider(ref mut rect), Velocity(vel))) in query {
        let pos = rect.point() + *vel * get_frame_time();
        rect.move_to(pos);
    }
}

fn update_sprites(ctx: &mut Context) {
    for (_, sprite) in ctx.world.query_mut::<&mut Sprite>() {
        sprite.update();
    }
}

fn despawn_offscreen_entities(ctx: &mut Context) {
    let ids_to_despawn: Vec<_> = ctx.world
        .query_mut::<&Collider>()
        .into_iter()
        .filter_map(|(id, Collider(ref rect))| match rect.right() < SCREEN_RECT.left() {
            true => Some(id),
            false => None,
        })
        .collect();
        
    for id in ids_to_despawn { 
        if let Err(err) = ctx.world.despawn(id) { panic!("{err}") }
    }
}

fn handle_bird_collisions(ctx: &mut Context, player_id: Entity) -> bool {
    let query = ctx.world.query_one_mut::<&Collider>(player_id);
    let Collider(ref rect) = query.unwrap();
    let bird = *rect;
    ctx.world
        .query_mut::<&Collider>()
        .with::<&DamageSource>()
        .into_iter()
        .any(|(_, Collider(ref hazard))| bird.overlaps(hazard))
}

fn score_passed_pipes(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<&Collider>(player_id);
    let Collider(ref rect) = query.unwrap();
    let bird_pos = rect.left();
    
    let query = ctx.world.query_mut::<(&Collider, &mut ScoreCounted)>();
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
    
    let query = ctx.world.query_mut::<(&mut Score, &mut Text)>();
    for (_, (Score(ref mut score), Text { ref mut string, .. })) in query {
        *score += score_increase;
        *string = format!("Score: {}", *score);
    }
}

fn draw_pipes(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Sprite, &Collider)>().with::<&Pipe>();
    for (_, (sprite, Collider(rect))) in query {
        sprite.draw(rect.center());
    }        
}

fn draw_bird(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<(&Sprite, &Collider)>(player_id);
    let (sprite, Collider(rect)) = query.unwrap();
    sprite.draw(rect.center());
}

fn draw_sprites(ctx: &mut Context, player_id: Entity) {
    // TODO: draw paralax background
    // TODO: draw clouds
    draw_pipes(ctx);
    // TODO: draw ground
    draw_bird(ctx, player_id);
}

fn _draw_debug(ctx: &mut Context) {
    let query = ctx.world.query_mut::<&Collider>();
    for (_, Collider(ref rect)) in query {
        let Rect { x, y, w, h } = *rect;
        let Color { r, g, b, .. } = LIME;
        let c = Color::new(r, g, b, 0.5);
        draw_rectangle(x, y, w, h, c);
    }
}

const DEATH_JUMP_VEL: f32 = JUMP_VEL * 1.5;
const PLAY_AGAIN_TIMER: f32 = 0.5;
fn transition_to_gameover(ctx: &mut Context, player_id: Entity) -> State {    
    // Stop all entities' velocities
    let query = ctx.world.query_mut::<&mut Velocity>();
    for (_, Velocity(ref mut vel)) in query {
        *vel = Vec2::ZERO;
    }
    
    // Mario like death bounce for bird
    let query = ctx.world.query_one_mut::<(&mut Velocity, &mut Sprite)>(player_id);
    let (Velocity(ref mut vel), sprite) = query.unwrap();
    vel.y = DEATH_JUMP_VEL;
    sprite.set_flip_y(true);
    
    // Spawn Game over text, move scoreboard text below it
    spawn_gameover_text(ctx);
    for (_, Text { ref mut params, .. }) in ctx.world.query_mut::<&mut Text>().with::<&Score>() {
        params.y = SCREEN_RECT.center().y + 24.0;
    }
    
    State::GameOver(Timer::new(PLAY_AGAIN_TIMER, true))
}

fn despawn_title_entities(ctx: &mut Context) {
    let title_ids: Vec<_> = ctx.world
        .query_mut::<&Title>()
        .into_iter()
        .map(|(id, _)| id)
        .collect();
        
    for id in title_ids {
        if let Err(err) = ctx.world.despawn(id) { panic!("{err}") }
    }
}