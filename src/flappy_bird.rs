use macroquad::prelude::{
    BLACK, LIME, WHITE,
    Rect, Vec2, rand, KeyCode, Color, Circle,
    vec2, is_key_pressed, get_frame_time,
};
use hecs::{ Entity };
use crate::{
    Context, FRAMERATE, audio::SoundName, common::{ 
        Position, 
        Velocity, 
        apply_velocity, 
        update_sprites,
    }, draw::{
        DrawOrder, 
        FontSize, 
        Sprite, 
        TextBox, 
        draw_buffer::Text,
    }, gui::{
        consts::GuiDrawLayers,
        components::UiSimpleButtonType,
        entities::{
            spawn_default_gameover_screen_entities, 
            spawn_default_title_screen_entities
        }, 
        systems::{
            draw_title_screen_schedule, 
            handle_simple_button_press, 
            press_ui_buttons, 
            update_title_screen_schedule,
        },
    }, utils::{ 
        Timer, 
        TimerBuilder,
        TimerResult,
    },
};

const PLAY_AREA: Rect = crate::SCREEN_RECT;
const BIRD_SPAWN_POS: Vec2 = vec2(PLAY_AREA.x + 50.0, PLAY_AREA.y + 60.0);
const BIRD_SPRITE_ROTATION_LIMIT: (f32, f32) = (f32::to_radians(-11.0), f32::to_radians(60.0));
const SPRITE_ROTATION_ACCELERATION: f32 = 25.0;
const JUMP_SPRITE_ROTATION_RATE: f32 = -10.0;
const PIPE_GAP: f32 = 50.0;
const PIPE_SPAWN_MIN: f32 = PLAY_AREA.y + PIPE_GAP * 1.4;
const PIPE_SPAWN_MAX: f32 = GROUND_RECT.y - PIPE_GAP * 0.5;
const PIPE_VELOCITY: Vec2 = Vec2 { x: -120.0, y: 0.0 };
const SPAWN_PIPE_TIMER: Timer = TimerBuilder::new(1.1).build();
const GROUND_Y: f32 = PLAY_AREA.h - 10.0 + PLAY_AREA.y;
const GROUND_RECT: Rect = {
    let y = PLAY_AREA.y + PLAY_AREA.h - 12.0;
    let h = PLAY_AREA.h - y;
    Rect::new(PLAY_AREA.x, y, PLAY_AREA.w, h)
};
const TEXT_BOX: TextBox = TextBox::new()
    .font_size(FontSize::Small)
    .font_scale(2)
    .background(Some(BLACK))
    .padding(Vec2::splat(2.0))
    .draw_order(DrawLayer::Text.order());
const SCORE_TEXT_BOX: TextBox = TEXT_BOX.border(Some(WHITE));
const GRAVITY: f32 = 9.0 * FRAMERATE;
const TERMINAL_VELOCITY: f32 = 4.0 * FRAMERATE;
const JUMP_BTN: KeyCode = KeyCode::Space;
const JUMP_VEL: f32 = -3.0 * FRAMERATE;
const DEATH_JUMP_VEL: f32 = JUMP_VEL * 1.5;
const PLAY_AGAIN_TIMER: f32 = 0.5;

enum DrawLayer {    
    Pipe,
    GroundBg,
    GroundPiece,
    Bird,
    Text,
}

impl DrawLayer {
    pub const fn order(self) -> Option<DrawOrder> {
        Some(DrawOrder(self as u32, 0))
    }
}


struct Bird;
struct Pipe;
struct Ground;
struct Checkpoint;
struct DamageSource;
struct Title;
struct Score(u32);
struct GravityAffected;
struct PositionReset(Vec2);
struct SpriteRotation {
    rate: f32,
    min: f32,
    max: f32,
}

impl SpriteRotation {
    fn new(min: f32, max: f32) -> Self {
        Self { rate: 0.0, min, max }
    }

    fn apply_to(&self, rot: &mut f32, dt: f32) {
        *rot = f32::clamp(*rot + self.rate * dt, self.min, self.max)
    }
}

#[derive(Copy, Clone)]
enum Hitbox {
    Rect(Rect),
    Circ(Circle),
}

impl Hitbox {
    fn overlaps(self, other: Self) -> bool {
        match (self, other) {
            (Self::Circ(a), Self::Circ(b)) => a.overlaps(&b),
            (Self::Rect(a), Self::Rect(b)) => a.overlaps(&b),
            (Self::Circ(a), Self::Rect(b)) | (Self::Rect(b), Self::Circ(a)) => a.overlaps_rect(&b),
        }
    }

    fn offset(self, pos: Vec2) -> Self {
        match self {
            Self::Circ(circ) => Self::Circ(circ.offset(pos)),
            Self::Rect(rect) => Self::Rect(rect.offset(pos)),
        }
    }
}

fn spawn_bird(ctx: &mut Context) -> Entity {
    let sprite = ctx.assets.get_sprite("flappy_bird");
    let radius = sprite.size().min_element() * 0.5;
    let (rot_min, rot_max) = BIRD_SPRITE_ROTATION_LIMIT;
    
    ctx.world.spawn(
        (
            Bird,
            sprite,
            Position(BIRD_SPAWN_POS),
            Hitbox::Circ(Circle::new(0.0, 0.0, radius)),
            Velocity(Vec2::ZERO),
            DrawLayer::Bird.order(),
            GravityAffected,
            SpriteRotation::new(rot_min, rot_max),
        )        
    )
}

fn spawn_pipes_and_checkpoint(ctx: &mut Context) {
    let bottom_end_sprite = ctx.assets.get_sprite("flappy_pipe_end");
    let mut bottom_base_sprite = ctx.assets.get_sprite("flappy_pipe_base");
    let top_end_sprite = bottom_end_sprite.clone_sprite().with_flip_y(true);
    let mut top_base_sprite = bottom_base_sprite.clone_sprite();
    
    let [end_w, end_h] = top_end_sprite.size().to_array();
	let bottom_y = rand::gen_range(PIPE_SPAWN_MIN, PIPE_SPAWN_MAX);
    let x = PLAY_AREA.right();
    let top_y = bottom_y - PIPE_GAP - end_h;
    
    let bottom_end_bounds = Rect::new(x, bottom_y, end_w, end_h);
    let top_end_bounds = Rect::new(x, top_y, end_w, end_h);
    let bottom_base_bounds = {
        let base_y = bottom_y + end_h;
        let h = PLAY_AREA.bottom() - base_y;
        Rect::new(x, base_y, end_w, h)
    };
    let top_base_bounds = Rect::new(x, PLAY_AREA.top(), end_w, top_y);
    
    // Resize base sprites to fit their hitboxes
    bottom_base_sprite.set_size(bottom_base_bounds.size());
    top_base_sprite.set_size(top_base_bounds.size());
    
    let from_bounds = |b: Rect| (b.center(), b.offset(-b.point() - b.size() * 0.5));    
    let (bottom_end_position, bottom_end_hitbox) = from_bounds(bottom_end_bounds);
    let (bottom_base_position, bottom_base_hitbox) = from_bounds(bottom_base_bounds);   
    let (top_end_position, top_end_hitbox) = from_bounds(top_end_bounds);
    let (top_base_position, top_base_hitbox) = from_bounds(top_base_bounds);
    
    let pipe_data = [
        (bottom_end_sprite, bottom_end_position, bottom_end_hitbox),
        (bottom_base_sprite, bottom_base_position, bottom_base_hitbox),
        (top_end_sprite, top_end_position, top_end_hitbox),
        (top_base_sprite, top_base_position, top_base_hitbox),
    ];
    let pipes = pipe_data.map(|(spr, pos, hitbox)| {
        (
            Pipe,
            spr,
            Position(pos),
            Hitbox::Rect(hitbox),
            Velocity(PIPE_VELOCITY),
            DamageSource,
            DrawLayer::Pipe.order(),
        )
    });
    ctx.world.spawn_batch(pipes);
    
    let checkpoint = (
        Checkpoint,
        Position(vec2(x + end_w, 0.0)),
		Velocity(PIPE_VELOCITY),
	);
	ctx.world.spawn(checkpoint);
}

fn spawn_ground(ctx: &mut Context) {
    let ground = (
        Ground,
        GROUND_RECT,
    );
    ctx.world.spawn(ground);

    let ground_piece_spr = ctx.assets.get_sprite("flappy_ground_piece");
    let [w, h] = ground_piece_spr.size().to_array();
    let piece_count = (PLAY_AREA.w / w) as usize + 2;
    let reset_x_offset = piece_count as f32 * w;
    let ground_pieces = (0..piece_count).map(|i| {
        let pos = GROUND_RECT.point() + vec2(i as f32 * w, 1.0) + h * 0.5;
        (
            Ground,
            Position(pos),
            PositionReset(vec2(reset_x_offset, 0.0)),
            Velocity(PIPE_VELOCITY),
            ground_piece_spr.clone_sprite(),
            DrawLayer::GroundPiece.order(),
        )
    });
    ctx.world.spawn_batch(ground_pieces);
}

fn transition_to_gameover_play_again(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&mut Position, &mut TextBox)>()
        .with::<&Score>()
        .into_iter()
        .for_each(|(Position(pos), text_box)| {
            *pos = PLAY_AREA.center();
            *text_box = text_box.border(None).draw_order(GuiDrawLayers::Text.order());
        });
    spawn_default_gameover_screen_entities(ctx);
}

fn spawn_scoreboard(ctx: &mut Context) {
    let Vec2 { x, y } = PLAY_AREA.center();
    let y = y * 0.25;
    let score = 0;
    
    let scoreboard = (
        Score(score),
        Position(vec2(x, y)),
        Text::string(score.to_string()),
        SCORE_TEXT_BOX,
    );
    ctx.world.spawn(scoreboard);
}

fn spawn_title_text(ctx: &mut Context) {    
    let title_text = (
        Title,
        Position(PLAY_AREA.center()),
        Text::Str("Flappy Bird"),
        TEXT_BOX,
    );
    ctx.world.spawn(title_text);
}

enum State {
    Title,
    Init,
	AwaitInputToPlay,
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
        spawn_default_title_screen_entities(ctx, "Flappy Bird", "instructions_flappy");
        
		Self {
			state: State::Title,
            player_id: Entity::DANGLING,
		}
	}	
	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let player_id = self.player_id;
        
		match &mut self.state {	
            State::Title => match update_title_screen_schedule(ctx) {
                Some(UiSimpleButtonType::No) => return Some("MainMenu"),
                Some(UiSimpleButtonType::Yes) => self.state = State::Init,
                None => (),
            },

            State::Init => {
                ctx.world.clear();
                self.player_id = spawn_bird(ctx);
                spawn_title_text(ctx);
                spawn_ground(ctx);
                self.state = State::AwaitInputToPlay;
            },

            State::AwaitInputToPlay => {
                apply_velocity(ctx);
                reset_ground_piece_position(ctx);

                if is_key_pressed(KeyCode::Space) {
                    apply_jump_input(ctx, player_id);
                    despawn_title_entities(ctx);                 
                    spawn_scoreboard(ctx);                    
                    self.state = State::Play { spawn_pipe_timer: SPAWN_PIPE_TIMER }
                }
            },
            
			State::Play { spawn_pipe_timer } => {
                if let TimerResult::Elapsed = spawn_pipe_timer.update() {
                    spawn_pipes_and_checkpoint(ctx);
                }
                apply_gravity(ctx);
                apply_jump_input(ctx, player_id);
                apply_velocity(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                apply_sprite_rotation(ctx);
                apply_sprite_rotation_acceleration(ctx);
                score_passed_pipes(ctx, player_id);
                despawn_offscreen_pipes(ctx);
                reset_ground_piece_position(ctx);
                let hit_ground = clamp_bird_to_ground(ctx, player_id);
                let hit_pipe = handle_bird_to_pipe_collisions(ctx, player_id);                
                if hit_ground || hit_pipe {
                    ctx.audio.play_sound(SoundName::FlappyHurt);
                    self.state = transition_to_gameover(ctx, player_id);
                }
                // _draw_debug(ctx);
                
                ctx.command_buffer.run_on(&mut ctx.world);
            },
            
            State::GameOver(play_again_timer) => {
                apply_gravity(ctx);
                apply_velocity(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                clamp_bird_to_ground(ctx, player_id);
                if let TimerResult::Elapsed = play_again_timer.update() {
                    transition_to_gameover_play_again(ctx);
                    self.state = State::GameOverPlayAgain;
                }
            },
            
            State::GameOverPlayAgain => {
                apply_gravity(ctx);
                apply_velocity(ctx);
                clamp_bird_to_ceiling(ctx, player_id);
                clamp_bird_to_ground(ctx, player_id);
                press_ui_buttons(&mut ctx.world);
                match handle_simple_button_press(ctx) {
                    Some(UiSimpleButtonType::Yes) => self.state = State::Init,
                    Some(UiSimpleButtonType::No) => return Some("MainMenu"),
                    None => (),
                }
            }
		};

        match self.state {
            State::Title => draw_title_screen_schedule(ctx),
            State::Init => (),
            _ => {
                update_sprites(ctx);
                draw_sprites(ctx);
                draw_ground_bg(ctx);
                draw_text(ctx);
                draw_title_screen_schedule(ctx);
            }
        }        
		
		None
	}
}

fn draw_text(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&Position, &Text, &TextBox)>()
        .into_iter()
        .for_each(|(&Position(pos), text, text_box)| ctx.draw.text(text_box, text, pos));
}

fn draw_sprites(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&Position, &Sprite, &Option<DrawOrder>)>()
        .into_iter()
        .for_each(|(&Position(pos), spr, ord)| ctx.draw.sprite(spr, pos, *ord));
}

fn draw_ground_bg(ctx: &mut Context) {
    ctx.world 
        .query_mut::<&Rect>()
        .with::<&Ground>()
        .into_iter()
        .next()
        .map(|&r| ctx.draw.rect(r, WHITE, DrawLayer::GroundBg.order()))
        .unwrap();
}

fn reset_ground_piece_position(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&mut Position, &Sprite, &PositionReset)>()
        .into_iter()
        .filter_map(|(Position(pos), spr, &PositionReset(offset))| {
            match pos.x + spr.size().x < PLAY_AREA.x {
                true => Some((pos, offset)),
                false => None,
            }
        })
        .for_each(|(pos, offset)| *pos += offset);
}

fn apply_gravity(ctx: &mut Context) {
    ctx.world
        .query_mut::<&mut Velocity>()
        .with::<&GravityAffected>()
        .into_iter()
        .for_each(|Velocity(vel)| {
            vel.y += GRAVITY * get_frame_time();
            vel.y = vel.y.min(TERMINAL_VELOCITY);
        });
}

fn apply_sprite_rotation(ctx: &mut Context) {
    let dt = get_frame_time();

    ctx.world
        .query_mut::<(&mut Sprite, &SpriteRotation)>()
        .into_iter()
        .for_each(|(spr, spr_rot)| spr_rot.apply_to(spr.get_rotation_mut(), dt));
}

fn apply_sprite_rotation_acceleration(ctx: &mut Context) {
    let acceleration = SPRITE_ROTATION_ACCELERATION * get_frame_time();

    ctx.world 
        .query_mut::<&mut SpriteRotation>()
        .into_iter()
        .for_each(|spr_rot| spr_rot.rate += acceleration);
}

fn apply_jump_input(ctx: &mut Context, player_id: Entity) {
    if !is_key_pressed(JUMP_BTN) { return }
    
    let query = ctx.world.query_one_mut::<(&mut Velocity, &mut SpriteRotation)>(player_id);
    let (Velocity(vel), spr_rot) = query.unwrap();
    vel.y = JUMP_VEL;
    spr_rot.rate = JUMP_SPRITE_ROTATION_RATE;
    ctx.audio.play_sound(SoundName::FlappyJump);
}

fn clamp_bird_to_ceiling(ctx: &mut Context, player_id: Entity) {
    let query = ctx.world.query_one_mut::<(&mut Position, &Hitbox, &mut Velocity)>(player_id);
    let (Position(pos), &Hitbox::Circ(circ), Velocity(vel)) = query.unwrap() else { panic!() };
    let bird = circ.offset(*pos);

    if bird.y - circ.r < PLAY_AREA.top() {
        pos.y += PLAY_AREA.top() - bird.y + circ.r;
        vel.y = 0.0;
    }
}

fn clamp_bird_to_ground(ctx: &mut Context, player_id: Entity) -> bool {
    let query = ctx.world.query_one_mut::<(&mut Position, &Hitbox, &mut Velocity)>(player_id);
    let (Position(pos), &Hitbox::Circ(circ), Velocity(vel)) = query.unwrap() else { panic!() };
    let bird = circ.offset(*pos);
    let collided = bird.y + circ.r > GROUND_Y;
    
    if collided {
        pos.y += GROUND_Y - bird.y - circ.r;
        vel.y = 0.0;
    } 

    collided
}

fn despawn_offscreen_pipes(ctx: &mut Context) {
    ctx.world
        .query_mut::<(Entity, &Position, &Sprite)>()
        .with::<&Pipe>()
        .into_iter()
        .filter_map(|(id, &Position(pos), spr)| match pos.x + spr.size().x < PLAY_AREA.left() {
            true => Some(id),
            false => None,
        })
        .for_each(|id| ctx.command_buffer.despawn(id));
}

fn handle_bird_to_pipe_collisions(ctx: &mut Context, player_id: Entity) -> bool {
    let query = ctx.world.query_one_mut::<(&Position, &Hitbox)>(player_id);
    let (&Position(pos), &hitbox) = query.unwrap();
    let bird = hitbox.offset(pos);
    
    ctx.world
        .query_mut::<(&Position, &Hitbox)>()
        .with::<&DamageSource>()
        .into_iter()
        .map(|(&Position(pos), &hitbox)| hitbox.offset(pos))
        .any(|pipe| bird.overlaps(pipe))
}

fn score_passed_pipes(ctx: &mut Context, player_id: Entity) {
    let bird_left = ctx.world
        .query_one_mut::<(&Position, &Hitbox)>(player_id)
        .ok()
        .and_then(|(&Position(pos), &hitbox)| match hitbox {
            Hitbox::Circ(circ) => Some(circ.offset(pos).x),
            Hitbox::Rect(_) => None,
        })
        .unwrap();
    
    let score_increase: u32 = ctx.world
        .query_mut::<(Entity, &Position)>()
        .with::<&Checkpoint>()
        .into_iter()
        .filter_map(|(id, &Position(pos))| match bird_left > pos.x {
            true => {
                ctx.command_buffer.despawn(id);
                ctx.audio.play_sound(SoundName::FlappyGoal);
                Some(1)
            }
            false => None,
        })
        .sum();
    
    if score_increase > 0 {
        ctx.world
            .query_mut::<(&mut Score, &mut Text)>()
            .into_iter()
            .for_each(|(Score(score), text)| {
                *score += score_increase;
                text.set(score.to_string());
            });
    }

}

fn _draw_debug(ctx: &mut Context) {
    let draw_order = Some(DrawOrder(u32::MAX, 0));
    let Color { r, g, b, .. } = LIME;
    let color = Color::new(r, g, b, 0.5);
    
    ctx.world
        .query_mut::<(&Position, &Hitbox)>()
        .into_iter()
        .for_each(|(&Position(pos), &hitbox)| match hitbox.offset(pos) {
            Hitbox::Rect(r) => ctx.draw.rect(r, color, draw_order),
            Hitbox::Circ(c) => ctx.draw.circle(c.point(), c.r, color, draw_order),
        });
    
    ctx.world
        .query_mut::<&Position>()
        .with::<&Checkpoint>()
        .into_iter()
        .for_each(|&Position(pos)| ctx.draw.line(pos, vec2(pos.x, 200.0), 1.0, LIME, draw_order));
}

fn transition_to_gameover(ctx: &mut Context, player_id: Entity) -> State {    
    // Stop all entities' velocities
    let query = ctx.world.query_mut::<&mut Velocity>();
    for Velocity(ref mut vel) in query {
        *vel = Vec2::ZERO;
    }
    
    // Mario like death bounce for bird and stop animation
    let query = ctx.world.query_one_mut::<(&mut Velocity, &mut Sprite)>(player_id);
    let (Velocity(ref mut vel), spr) = query.unwrap();
    vel.y = DEATH_JUMP_VEL;
    spr.set_flip_y(true);
    spr.set_animating(false);
    *spr.get_rotation_mut() = 0.0;
    
    State::GameOver(Timer::new(PLAY_AGAIN_TIMER, true))
}

fn despawn_title_entities(ctx: &mut Context) {
    let title_ids: Vec<_> = ctx.world
        .query_mut::<Entity>()
        .with::<&Title>()
        .into_iter()
        .collect();
        
    for id in title_ids {
        if let Err(err) = ctx.world.despawn(id) { panic!("{err}") }
    }
}