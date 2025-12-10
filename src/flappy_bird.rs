use std::sync::Arc;
use macroquad::prelude::*;
use hecs::{ Entity };
use crate::{
    FRAMERATE,
    SCREEN_RECT,
    Context,
    draw::{
        Sprite,
        TextBox,
    },
    common::{ 
        Position, 
        Hitbox,
        Velocity, 
        apply_velocity,
    },
    utils::{ 
        Timer, 
        TimerResult,
    },
};

const PIPE_LAYER: i32 = 3;
const BIRD_LAYER: i32 = 4;
const TEXT_LAYER: i32 = 5;
const PIPE_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(PIPE_LAYER, 0));
const BIRD_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(BIRD_LAYER, 0));
const TEXT_DRAW_ORDER: Option<DrawOrder> = Some(DrawOrder(TEXT_LAYER, 0));
const TEXT_BOX: TextBox = TextBox::new().draw_order(TEXT_DRAW_ORDER);

struct Bird;
struct Pipe;
struct Checkpoint;
struct DamageSource;
struct Title;
struct Score(u32);
struct Text(Arc<String>);
struct StaticText(&'static str);

fn spawn_bird(ctx: &mut Context) -> Entity {
    let sprite = ctx.assets.get_sprite("flappy_bird");
    let size = sprite.size();
    let offset = size * 0.5;
    ctx.world.spawn(
        (
            Bird,
            sprite,
            Position(vec2(50.0, 50.0) + offset),
            Hitbox(Rect::new(-offset.x, -offset.y, size.x, size.y)),
            Velocity(Vec2::ZERO),
        )        
    )
}

const PIPE_GAP: f32 = 50.0;
const PIPE_VELOCITY: Vec2 = Vec2 { x: -100.0, y: 0.0 };
fn spawn_pipes_and_checkpoint(ctx: &mut Context) {
    let bottom_end_sprite = ctx.assets.get_sprite("flappy_pipe_end");
    let mut bottom_base_sprite = ctx.assets.get_sprite("flappy_pipe_base");
    let top_end_sprite = bottom_end_sprite.clone_sprite().flip_y(true);
    let mut top_base_sprite = bottom_base_sprite.clone_sprite();
    
    let [end_w, end_h] = top_end_sprite.size().to_array();
	let bottom_y = rand::gen_range(PIPE_GAP * 1.5, SCREEN_RECT.h - PIPE_GAP * 0.5);
    let x = SCREEN_RECT.right();
    let top_y = bottom_y - PIPE_GAP - end_h;
    
    let bottom_end_bounds = Rect::new(x, bottom_y, end_w, end_h);
    let top_end_bounds = Rect::new(x, top_y, end_w, end_h);
    let bottom_base_bounds = {
        let base_y = bottom_y + end_h;
        let h = SCREEN_RECT.bottom() - base_y;
        Rect::new(x, base_y, end_w, h)
    };
    let top_base_bounds = Rect::new(x, SCREEN_RECT.top(), end_w, top_y);
    
    // Resize base sprites to fit their hitboxes
    bottom_base_sprite.set_size(bottom_base_bounds.size());
    top_base_sprite.set_size(top_base_bounds.size());
    
    let from_bounds = |b: Rect| (b.center(), b.offset(-b.point() - b.size() * 0.5));    
    let (bottom_end_position, bottom_end_hitbox) = from_bounds(bottom_end_bounds);
    let (bottom_base_position, bottom_base_hitbox) = from_bounds(bottom_base_bounds);   
    let (top_end_position, top_end_hitbox) = from_bounds(top_end_bounds);
    let (top_base_position, top_base_hitbox) = from_bounds(top_base_bounds);
    
    let pipes = [
        ( // bottom pipe end
            Pipe,
            bottom_end_sprite,
            Position(bottom_end_position),
            Hitbox(bottom_end_hitbox),
            Velocity(PIPE_VELOCITY),
            DamageSource,
        ),
        ( // bottom pipe base
            Pipe,
            bottom_base_sprite,
            Position(bottom_base_position),
            Hitbox(bottom_base_hitbox),
            Velocity(PIPE_VELOCITY),
            DamageSource,
        ),
        ( // top pipe end 
            Pipe,
            top_end_sprite,
            Position(top_end_position),
            Hitbox(top_end_hitbox),
            Velocity(PIPE_VELOCITY),
            DamageSource,
        ),
        ( // top pipe base 
            Pipe,
            top_base_sprite,
            Position(top_base_position),
            Hitbox(top_base_hitbox),
            Velocity(PIPE_VELOCITY),
            DamageSource,
        ),
    ];
    ctx.world.spawn_batch(pipes);
    
    let checkpoint = (
        Checkpoint,
        Position(vec2(x + end_w, 0.0)),
		Velocity(PIPE_VELOCITY),
	);
	ctx.world.spawn(checkpoint);
}

fn spawn_gameover_text(ctx: &mut Context) {
    let t = (
        Position(SCREEN_RECT.center()),        
        // Text {
        //     text: "Game Over".into(),
        //     params: TEXT_PARAMS.font_scale(2),
        // },
        "Game Over",
        TEXT_BOX.font_scale(2),
    );
    ctx.world.spawn(t);
}

fn spawn_play_again_text(ctx: &mut Context) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let y = y + 48.0;
    let text = (
        Position(vec2(x, y)),
        // Text {
        //     text: "Spacebar to play again".into(),
        //     params: TEXT_PARAMS,
        // },
        StaticStr("Spacebar to play again"),
        TEXT_BOX,
    );
    ctx.world.spawn(text);
}

fn spawn_scoreboard(ctx: &mut Context) {
    let Vec2 { x, y } = SCREEN_RECT.center();
    let y = y * 0.25;
    
    let scoreboard = (
        Score(0),
        Position(vec2(x, y)),
        // Text {
        //     text: "Score: 0".into(),
        //     params: TEXT_PARAMS,
        // },
        Text(Arc::new("Score: 0".into())),
        TEXT_BOX,
    );
    ctx.world.spawn(scoreboard);
}

fn spawn_title_text(ctx: &mut Context) {    
    let title_text = (
        Title,
        Position(SCREEN_RECT.center()),
        // Text {
        //     text: "Flappy Bird".into(),
        //     params: TEXT_PARAMS.font_scale(2),
        // },
        "Flappy Bird",
        TEXT_BOX.font_scale(2),
    );
    ctx.world.spawn(title_text);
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
        spawn_title_text(ctx);
        
		Self {
			state: State::Title,
            player_id,
		}
	}	
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let player_id = self.player_id;
        
		match self.state {	
            State::Title => {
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
                apply_velocity(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                score_passed_pipes(ctx, player_id);
                despawn_offscreen_pipes(ctx);
                let bird_has_died = handle_bird_collisions(ctx, player_id);                
                if bird_has_died {
                    self.state = transition_to_gameover(ctx, player_id);
                }
                // _draw_debug(ctx);
                
                ctx.command_buffer.run_on(&mut ctx.world);
            },
            
            State::GameOver(ref mut play_again_timer) => {
                apply_gravity(ctx, player_id);
                apply_velocity(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                if let TimerResult::Elapsed = play_again_timer.update() {
                    spawn_play_again_text(ctx);
                    self.state = State::GameOverPlayAgain;
                }
            },
            
            State::GameOverPlayAgain => {
                apply_gravity(ctx, player_id);
                apply_velocity(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                if is_key_pressed(KeyCode::Space) {
                    return Some("FlappyBird")
                }
            }
		};
        
        draw_pipes(ctx);
        draw_bird(ctx, player_id);
        draw_text(ctx);
		
		match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
	}
}

fn draw_text(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Position, &Text, &TextBox)>();
    for (_, (&Position(pos), Text(txt), &text_box)) in query {
        ctx.draw.text_box(text_box, Arc::clone(txt), pos);
    }

    let query = ctx.world.query_mut::<(&Position, &StaticStr, &TextBox)>();
    for (_, (&Position(pos), &StaticStr(txt), &text_box)) in query {
        ctx.draw.text_box_static(text_box, txt, pos);
    }
}

fn draw_bird(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<(&Position, &Sprite)>(player_id);
    let (Position(ref pos), spr) = query.unwrap();
    spr.draw(*pos, BIRD_DRAW_ORDER);
}

fn draw_pipes(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Position, &Sprite)>();
    for (_, (Position(ref pos), spr)) in query {
        spr.draw(*pos, PIPE_DRAW_ORDER)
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
    let query = ctx.world.query_one_mut::<(&mut Position, &Hitbox, &mut Velocity)>(player_id);
    let (Position(ref mut pos), Hitbox(ref rect), Velocity(ref mut vel)) = query.unwrap();
    let bird = rect.offset(*pos);
    if bird.y < SCREEN_RECT.top() {
        pos.y += SCREEN_RECT.top() - bird.y;
        vel.y = 0.0;
    }
}

fn despawn_offscreen_pipes(ctx: &mut Context) {
    let query = ctx.world.query_mut::<(&Position, &Sprite)>().with::<&Pipe>();
    for (id, (Position(ref pos), spr)) in query {
        if pos.x + spr.size().x < SCREEN_RECT.left() {
            ctx.command_buffer.despawn(id);
        }
    }
}

fn handle_bird_collisions(ctx: &mut Context, player_id: Entity) -> bool {
    let query = ctx.world.query_one_mut::<(&Position, &Hitbox)>(player_id);
    let (Position(ref pos), Hitbox(ref rect)) = query.unwrap();
    let bird = rect.offset(*pos);
    let hit_ground = bird.bottom() > SCREEN_RECT.bottom();
    hit_ground || ctx.world
        .query_mut::<(&Position, &Hitbox)>()
        .with::<&DamageSource>()
        .into_iter()
        .any(|(_, (Position(ref pos), Hitbox(ref rect)))| bird.overlaps(&rect.offset(*pos)))
}

fn score_passed_pipes(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<(&Position, &Hitbox)>(player_id);
    let (Position(ref pos), Hitbox(ref rect)) = query.unwrap();
    let bird_pos = rect.offset(*pos).left();
    
    let score_increase: u32 = ctx.world
        .query_mut::<&Position>()
        .with::<&Checkpoint>()
        .into_iter()
        .filter_map(|(id, Position(ref pos))| match bird_pos > pos.x {
            false => None,
            true => {
                ctx.command_buffer.despawn(id);
                Some(1)
            }
        })
        .sum();
    
    let query = ctx.world.query_mut::<(&mut Score, &mut Text)>();
    for (_, (Score(ref mut score), Text(txt))) in query {
        *score += score_increase;
        if let Some(text) = Arc::get_mut(txt) {
            *text = format!("Score: {}", *score);
        }
    }
}

fn _draw_debug(ctx: &mut Context) {
    let draw_order = Some(DrawOrder(i32::MAX, 0));
    
    let query = ctx.world.query_mut::<(&Position, &Hitbox)>();
    for (_, (Position(ref pos), Hitbox(ref rect))) in query {
        let Rect { x, y, w, h } = rect.offset(*pos);
        let Color { r, g, b, .. } = LIME;
        let c = Color::new(r, g, b, 0.5);
        draw_rectangle(x, y, w, h, c, draw_order);
    }
    
    for (_, Position(ref pos)) in ctx.world.query_mut::<&Position>().with::<&Checkpoint>() {
        draw_line(pos.x, pos.y, pos.x, 200.0, 1.0, LIME, draw_order);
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
    let (Velocity(ref mut vel), spr) = query.unwrap();
    vel.y = DEATH_JUMP_VEL;
    spr.set_flip_y(true);
    
    // Spawn Game over text, move scoreboard text below it
    spawn_gameover_text(ctx);
    for (_, Position(ref mut pos)) in ctx.world.query_mut::<&mut Position>().with::<&Score>() {
        pos.y = SCREEN_RECT.center().y + 24.0;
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