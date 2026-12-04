use hecs::Entity;
use macroquad::{
    rand,
    color::{WHITE, BLACK}, 
    input::{KeyCode, is_key_down}, 
    math::{Rect, UVec2, Vec2, vec2}, 
    time::get_frame_time,
};
use crate::{
    FRAMERATE, 
    SCREEN_RECT, 
    audio::SoundName, 
    common::Position, 
    context::Context, 
    draw::{ FontSize, DrawOrder, TextBox, draw_buffer::Text}, 
    gui::{ 
        consts::{GuiDrawLayers, GAMEOVER_UI_POSITION, GAMEOVER_UI_TEXTBOX}, 
        components::*, 
        entities::*, 
        systems::*,
    }, 
    physics::{ self, CollisionFilter, CollisionResponse }, 
    utils::{ Timer, TimerResult, rnd_sign, vec2_add, rect },
};

enum DrawLayers {    
    Scoreboard,
    Game,
}

impl DrawLayers {
    fn order(self) -> Option<DrawOrder> {
        Some(DrawOrder(self as u32, 0))
    }
}

const DEFAULT_PLAYERS: (PlayerType, PlayerType) = (PlayerType::Player, PlayerType::Computer);
const PADDLE_SIZE: Vec2 = Vec2 { x: 4.0, y: 14.0 };
const PADDLE_COLLIDER: Rect = Rect { 
    x: -PADDLE_SIZE.x * 0.5, 
    y: -PADDLE_SIZE.y * 0.5,
    w: PADDLE_SIZE.x,
    h: PADDLE_SIZE.y,
};
const PADDLE_WALL_GAP: f32 = 16.0;
const PADDLE_MOVESPEED: Vec2 = Vec2 { x: 0.0, y: 4.0 * FRAMERATE };
const PADDLE_AI_MOVE_TIMER: f32 = 0.3;
const BALL_SIZE: Vec2 = Vec2 { x: 4.0, y: 4.0 };
const BALL_COLLIDER: Rect = Rect {
    x: -BALL_SIZE.x * 0.5, 
    y: -BALL_SIZE.y * 0.5,
    w: BALL_SIZE.x,
    h: BALL_SIZE.y,
};
const BALL_SERVE_SPEED: f32 = 1.5 * FRAMERATE;
const BALL_SERVE_TIMER: f32 = 1.0;
const BALL_SPEED_UP_TIMER: f32 = 0.5;
const BALL_SPEED_UP_MULTIPLIER: f32 = 1.025;
const ANGLE_INFLUENCE: Vec2 = Vec2 { x: 1.0, y : 0.5 };
const GAMEPOINT: u32 = 3;
const NET_PIECE_COUNT: usize = 14;
const NET_PIECE: Rect = {
    let [w, h] = vec2(2.0, 6.0).to_array();
    Rect::new(w * -0.5, h * -0.5, w, h)
};
const VS_TEXT_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .padding(Vec2::splat(2.0))
    .draw_order(GuiDrawLayers::Text.order())
    .background(Some(BLACK));
const RADIO_BUTTON_LEFT_POS: Vec2 = vec2_add(SCREEN_RECT.center(), vec2(-50.0, 0.0));
const RADIO_BUTTON_RIGHT_POS: Vec2 = vec2_add(SCREEN_RECT.center(), vec2(50.0, 0.0));
const PLAYER_SELECT_CONNECT_LINE_LEFT_X: f32 = SCREEN_RECT.center().x - 11.0;
const PLAYER_SELECT_CONNECT_LINE_RIGHT_X: f32 = SCREEN_RECT.center().x + 11.0;
pub const GAMEOVER_UI_SCORE_TEXT_POS: Vec2 = GAMEOVER_UI_POSITION;
pub const GAMEOVER_UI_WINNER_TEXT_POS: Vec2 = Vec2 {
    x: GAMEOVER_UI_SCORE_TEXT_POS.x, 
    y: GAMEOVER_UI_SCORE_TEXT_POS.y - 12.0,
};

struct Paddle;
struct Wall;
struct Net;
struct VsText;
struct Scoreboard(u32);
struct PaddleAi {
	move_timer: Timer,
	move_target: f32,
}
enum BallState {
    Serve(Timer, Side),
    Move(Vec2, Timer),
    Scored(Side),
}

#[derive(Copy, Clone, PartialEq)]
enum Side {
    Left, 
    Right,
}
impl Side {
	fn to_controls(&self) -> (KeyCode, KeyCode) {
		match self {
			Self::Left => (KeyCode::W, KeyCode::S),
			Self::Right => (KeyCode::Up, KeyCode::Down),
		}
	}
	
	fn to_x_dir(&self) -> f32 {
		match self {
			Self::Left => -1.0,
			Self::Right => 1.0,
		}
	}
	
	fn to_paddle_position(&self) -> Vec2 {
		match self {
			Self::Left => vec2(PADDLE_WALL_GAP, SCREEN_RECT.center().y),
			Self::Right => vec2(SCREEN_RECT.right() - PADDLE_WALL_GAP, SCREEN_RECT.center().y),
		}
	}
}

enum CollisionType {
    Ball,
    Paddle,
    Wall,
}

impl CollisionFilter for CollisionType {
    fn respond(&self, other: &Self) -> CollisionResponse {
        match (self, other) {
            (Self::Ball, Self::Paddle | Self::Wall) => CollisionResponse::Bounce,
            (Self::Paddle, Self::Wall | Self::Ball) => CollisionResponse::Touch,
            _ => CollisionResponse::Ignore
        }
    }
}

type PhysicsWorld = physics::PhysicsWorld<hecs::Entity, CollisionType>;

#[derive(Copy, Clone)]
pub enum PlayerType {
    Player,
    Computer,
}

enum State {
    Title,
    PlayerSelect,
    Init,
    Play,
    GameOver,
}

pub struct Pong {
    state: State,
    physics_world: PhysicsWorld,
    players: (PlayerType, PlayerType),
}

impl Pong {
    pub fn new(ctx: &mut Context) -> Self {        
        spawn_default_title_screen_entities(ctx, "Pong", "instructions_pong");

        Self {
            state: State::Title,
            physics_world: PhysicsWorld::new(),
            players: DEFAULT_PLAYERS,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {         
		match self.state {
            State::Title => match update_title_screen_schedule(ctx) {
                Some(UiSimpleButtonType::No) => return Some("MainMenu"),
                Some(UiSimpleButtonType::Yes) => {
                    ctx.world.clear();
                    spawn_player_select_entities(ctx);
                    self.state = State::PlayerSelect;
                },
                None => (),
            },

            State::PlayerSelect => {    
                handle_radio_button_press(ctx);
                match press_and_handle_simple_ui_buttons(ctx) {
                    Some(UiSimpleButtonType::No) => return Some("Pong"),
                    Some(UiSimpleButtonType::Yes) => {
                        self.players = get_selected_players(ctx);
                        self.state = State::Init;
                    },
                    None => (),
                }
            },

            State::Init => {
                self.physics_world = PhysicsWorld::new();
                let phys = &mut self.physics_world;

                ctx.world.clear();
                spawn_floor_and_ceiling(ctx, phys);
                spawn_ball(ctx, phys);
                spawn_scoreboards(ctx);
                spawn_net(ctx);
                match self.players {
                    (PlayerType::Computer, PlayerType::Computer) => {
                        spawn_ai_paddle(ctx, phys, Side::Left);
                        spawn_ai_paddle(ctx, phys, Side::Right);
                    },
                    (PlayerType::Player, PlayerType::Computer) => {
                        spawn_player_paddle(ctx, phys, Side::Left);
                        spawn_ai_paddle(ctx, phys, Side::Right);
                    },
                    (PlayerType::Computer, PlayerType::Player) => {
                        spawn_ai_paddle(ctx, phys, Side::Left);
                        spawn_player_paddle(ctx, phys, Side::Right);
                    },
                    (PlayerType::Player, PlayerType::Player) => {
                        spawn_player_paddle(ctx, phys, Side::Left);
                        spawn_player_paddle(ctx, phys, Side::Right);
                    },
                }

                self.state = State::Play;
            },
            
			State::Play => {
                let phys = &mut self.physics_world;
                run_ball_serve_timers(ctx);
                control_player_paddles(ctx, phys);
				run_paddle_ai_move_timers(ctx);
				move_ai_paddles(ctx, phys);
                speed_up_balls(ctx);
                move_and_resolve_balls(ctx, phys);
                score_offscreen_balls(ctx);
                update_scoreboards(ctx);
                reset_scored_balls(ctx, phys);
                if let Some(winner) = check_for_winner(ctx, &self.players) {
                    let (winner_str, left_score, right_score) = winner;
                    self.transition_to_gameover(ctx, winner_str, left_score, right_score);
                }
            },
            
            State::GameOver => {
                match press_and_handle_simple_ui_buttons(ctx) {
                    Some(UiSimpleButtonType::Yes) => self.state = State::Init,
                    Some(UiSimpleButtonType::No) => return Some("MainMenu"),
                    None => (),
                } 
            }
		};
        
        match self.state {
            State::Title => draw_default_ui_screen_schedule(ctx),
            State::Init => (),
            State::PlayerSelect => {
                draw_player_select_connect_lines(ctx);
                draw_default_ui_screen_schedule(ctx);
            }
            State::Play => {
                draw_rects(ctx);
                draw_text(ctx);
            }
            State::GameOver => {
                draw_rects(ctx);
                draw_text(ctx);
                draw_default_ui_screen_schedule(ctx);
            }
        }
		
		None
	}
    
    fn transition_to_gameover(
        &mut self, 
        ctx: &mut Context, 
        winner_string: &'static str, 
        left_score: u32,
        right_score: u32,
    ) {
        let winner_text = (
            Ui,
            Position(GAMEOVER_UI_WINNER_TEXT_POS),
            UiText {
                pos: Vec2::ZERO,
                text: Text::Str(winner_string),
                text_box: GAMEOVER_UI_TEXTBOX,
            }
        );

        let score_text = (
            Ui,
            Position(GAMEOVER_UI_SCORE_TEXT_POS),
            UiText {
                pos: Vec2::ZERO,
                text: Text::string(format!("{left_score} - {right_score}")),
                text_box: GAMEOVER_UI_TEXTBOX,
            }
        );
        
        ctx.world.spawn_batch([winner_text, score_text]);
        spawn_default_gameover_screen_entities(ctx);
        
        self.state = State::GameOver;
    }
}

// Systems
fn draw_text(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&TextBox, &Text, &Position)>()
        .into_iter()
        .for_each(|(t_box, text, &Position(pos))| ctx.draw.text(t_box, text, pos));
}

fn draw_rects(ctx: &mut Context) {
    ctx.world 
        .query_mut::<(&Rect, &Position, &Option<DrawOrder>)>()
        .into_iter()
        .map(|(rect, &Position(pos), &ord)| (rect.offset(pos), ord))
        .for_each(|(rect, ord)| {
            let Rect { x, y, w, h } = rect;
            let outline = Rect::new(x - 1.0, y - 1.0, w + 2.0, h + 2.0);
            ctx.draw.rect(outline, BLACK, ord);
            ctx.draw.rect(rect, WHITE, ord);
        });
}

fn draw_player_select_connect_lines(ctx: &mut Context) {
    let [mut left_pos, mut right_pos] = [None; 2];

    ctx.world 
        .query_mut::<(&UiRadioButton, &Position, &Side, &UiRect)>()
        .into_iter()
        .filter_map(|(radio_btn, &Position(pos), &side, &UiRect(r, _))| match radio_btn.selected {
            true => Some((pos, side, r.w * 0.5)),
            false => None,
        })
        .for_each(|(pos, side, w)| match side {
            Side::Left => left_pos = Some(pos + vec2(w, 0.0)), 
            Side::Right => right_pos = Some(pos - vec2(w, 0.0)),
        });

    let center = SCREEN_RECT.center();
    let (l, r) = (left_pos.unwrap(), right_pos.unwrap());
    let p0 = l;
    let p1 = vec2(PLAYER_SELECT_CONNECT_LINE_LEFT_X, p0.y);
    let p2 = vec2(p1.x, center.y);
    let p3 = vec2(PLAYER_SELECT_CONNECT_LINE_RIGHT_X, p2.y);
    let p4 = vec2(p3.x, r.y);
    let p5 = r;
    let points = [p0, p1, p2, p3, p4, p5];
    points.windows(2)
        .map(|w| (w[0], w[1]))
        .for_each(|(p0, p1)| ctx.draw.line(p0, p1, 1.0, WHITE, GuiDrawLayers::Button.order()));
}

fn check_for_winner(ctx: &mut Context, players: &(PlayerType, PlayerType)) -> Option<(&'static str, u32, u32)> {
    let UVec2 { x: left_score, y: right_score } = ctx.world 
        .query_mut::<(&Scoreboard, &Side)>()
        .into_iter()
        .map(|(&Scoreboard(score), side)| match side {
            Side::Left => UVec2::new(score, 0),
            Side::Right => UVec2::new(0, score),
        })
        .sum();
    
    let winner_str = match (left_score >= GAMEPOINT, right_score >= GAMEPOINT, players) {
        (true, true, _) => Some("Draw!"),
        (true, false, (PlayerType::Player, PlayerType::Player)) => Some("Left Player Wins!"),
        (true, false, (PlayerType::Computer, PlayerType::Computer)) => Some("Left Computer Wins!"),
        (true, false, (PlayerType::Player, PlayerType::Computer)) => Some("Player Wins!"),
        (true, false, (PlayerType::Computer, PlayerType::Player)) => Some("Computer Wins!"),
        (false, true, (PlayerType::Player, PlayerType::Player)) => Some("Right Player Wins!"),
        (false, true, (PlayerType::Computer, PlayerType::Computer)) => Some("Right Computer Wins!"),
        (false, true, (PlayerType::Player, PlayerType::Computer)) => Some("Computer Wins!"),
        (false, true, (PlayerType::Computer, PlayerType::Player)) => Some("Player Wins!"),
        (false, false, _) => None,
    };
    
    winner_str.map(|s| (s, left_score, right_score))
}

fn run_paddle_ai_move_timers(ctx: &mut Context) {
    let balls = ctx.world
        .query_mut::<(&BallState, &Position)>()
        .into_iter()
        .filter_map(|(s, Position(ref pos))| match s {
            BallState::Move(ref vel, ..) => Some((*pos, *vel)),
            _ => None,
        })
        .collect::<Vec<_>>();
    
    ctx.world
        .query_mut::<(&mut PaddleAi, &Side, &Position)>()
        .into_iter()
        .filter_map(|(PaddleAi { move_timer, move_target }, side, &Position(pos))| {
            match move_timer.update() {
                TimerResult::Elapsed => Some((move_target, side, pos)),
                _ => None,
            }
        })
        .map(|(move_target, side, pos)| {
            let closest: Option<(Vec2, Vec2)> = balls.iter()
                .filter_map(|(p, v)| match (*side, v.x > 0.0, v.x < 0.0) {
                    (Side::Left, _, true) => Some((*p, *v)),
                    (Side::Right, true, _) => Some((*p, *v)),
                    _ => None,
                })
                .reduce(|(cp, cv), (bp, bv)| match side {
                    Side::Left => if bp.x < cp.x { (bp, bv) } else { (cp, cv) },
                    Side::Right => if bp.x > cp.x { (bp, bv) } else { (cp, cv) },
                });
                
            (move_target, closest, pos)
        })
        .for_each(|(move_target, closest, pos)| *move_target = match closest {
            Some((ball_pos, ball_vel)) => {
                let tx = (pos.x - ball_pos.x) / ball_vel.x;
                let dy = ball_vel.y * tx;
                let y_target = ball_pos.y + dy;
                let variance = ball_vel.length() * 0.09;						
                y_target + rand::gen_range(-variance, variance)
            },
            None => SCREEN_RECT.center().y,
        });
}

fn move_ai_paddles(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let vel = PADDLE_MOVESPEED * get_frame_time();
    
    ctx.world
        .query_mut::<(Entity, &PaddleAi, &mut Position)>()
        .into_iter()
        .for_each(|(id, &PaddleAi { move_target, .. }, Position(pos))| {
            let dy = move_target - pos.y;
            let vel = Vec2::new(0.0, dy.clamp(-vel.y, vel.y));
            *pos += phys.move_item(id, vel).pos_delta();
        });
}

fn score_offscreen_balls(ctx: &mut Context) {
    ctx.world
        .query_mut::<(&mut BallState, &Position)>()
        .into_iter()
        .filter_map(|(state, &Position(Vec2 { x, .. }))| match state {
            BallState::Move(..) => Some((state, x)),
            _ => None,
        })
        .for_each(|(state, x)| match (x > SCREEN_RECT.right(), x < SCREEN_RECT.left()) {
            (true, false) => *state = BallState::Scored(Side::Left),
            (false, true) => *state = BallState::Scored(Side::Right),
            _ => (),
        });
}

fn update_scoreboards(ctx: &mut Context) {
    let scored_sides = ctx.world
        .query_mut::<&BallState>()
        .into_iter()
        .filter_map(|ball_state| match ball_state {
            BallState::Scored(ref side) => Some(*side),
            _ => None,
        })
        .collect::<Vec<_>>();
    
    ctx.world
        .query_mut::<(&mut Scoreboard, &Side, &mut Text)>()
        .into_iter()
        .filter_map(|(Scoreboard(score), board_side, text)| {
            match scored_sides.contains(board_side) {
                true => Some((score, text)),
                false => None,
            }
        })
        .for_each(|(score, text)| {
            *score += 1;
            text.set(format!("{score}"));
            ctx.audio.play_sound(SoundName::PongGoal);
        });
}

fn reset_scored_balls(ctx: &mut Context, phys: &mut PhysicsWorld) {
    ctx.world
        .query_mut::<(Entity, &mut BallState, &mut Position)>()
        .into_iter()
        .for_each(|(id, state, Position(pos))| if let BallState::Scored(side) = state {
            *pos = SCREEN_RECT.center();
            phys.relocate_item(id, *pos, Vec2::new(0.5, 0.5));
            *state = BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), *side);
        });
}

fn control_player_paddles(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let vel = PADDLE_MOVESPEED * get_frame_time();
    
    ctx.world
        .query_mut::<(Entity, &Side, &mut Position)>()
        .with::<&Paddle>()
        .without::<&PaddleAi>()
        .into_iter()
        .for_each(|(id, side, Position(pos))| {
            let (up_btn, down_btn) = side.to_controls();
            let signum = match (is_key_down(up_btn), is_key_down(down_btn)) {
                (false, false) | (true, true) => Vec2::ZERO,
                (true, false) => Vec2::NEG_Y,
                (false, true) => Vec2::Y,
            };
            if signum != Vec2::ZERO {
                *pos += phys.move_item(id, vel * signum).pos_delta();
            }
        });
}

fn move_and_resolve_balls(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let dt = get_frame_time();
    
    let paddles = ctx.world 
        .query_mut::<(Entity, &Position)>()
        .with::<&Paddle>()
        .into_iter()
        .map(|(id, &Position(pos))| (id, pos))
        .collect::<std::collections::HashMap<_, _>>();
    
    ctx.world
        .query_mut::<(Entity, &mut BallState, &mut Position)>()
        .into_iter()
        .filter_map(|(id, state, Position(pos))| match state {
            BallState::Move(vel, ..) => Some((id, pos, vel)),
            _=> None,
        })
        .for_each(|(id, pos, vel)| {
            let res = phys.move_item(id, *vel * dt);
            *pos += res.pos_delta();

            let Some(col) = res.collisions().last() else { return };
            let (new_vel, sfx_name) = match paddles.get(&col.id) {
                Some(&paddle_pos) => (
                    vel.length() * ((*pos - paddle_pos) * ANGLE_INFLUENCE).normalize(),
                    SoundName::PongBouncePaddle,
                ),
                None => (
                    *vel * res.vel_signum(),
                    SoundName::PongBounceWall,
                ),
            };

            *vel = new_vel;
            ctx.audio.play_sound(sfx_name);
        });
}

fn speed_up_balls(ctx: &mut Context) {    
    ctx.world 
        .query_mut::<&mut BallState>()
        .into_iter()
        .filter_map(|state| match state {
            BallState::Move(vel, speed_up_timer) => match speed_up_timer.update() {
                TimerResult::Elapsed => Some(vel),
                _ => None,
            },
            _ => None,
        })
        .for_each(|vel| *vel *= BALL_SPEED_UP_MULTIPLIER);
}

fn run_ball_serve_timers(ctx: &mut Context) {    
    ctx.world   
        .query_mut::<&mut BallState>()
        .into_iter()
        .filter_map(|state| match state {
            BallState::Serve(serve_timer, side) => match serve_timer.update() {
                TimerResult::Elapsed => Some((side.to_x_dir(), state)),
                _ => None,
            },
            _ => None,
        })
        .for_each(|(x_dir, state)| {
            let rnd_vec2 = vec2(x_dir, rand::gen_range(-1.5, 1.5));
            *state = BallState::Move(
                rnd_vec2.normalize() * BALL_SERVE_SPEED,
                Timer::new(BALL_SPEED_UP_TIMER, true),
            );
        })
}

fn get_selected_players(ctx: &mut Context) -> (PlayerType, PlayerType) {
    let (mut left, mut right) = (None, None);

    ctx.world 
        .query_mut::<(&UiRadioButton, &Side, &PlayerType)>()
        .into_iter()
        .filter_map(|(radio_btn, side, player_type)| match radio_btn.selected {
            true => Some((side, player_type)),
            false => None,
        })
        .for_each(|(side, &player_type)| match side {
            Side::Left => left = Some(player_type),
            Side::Right => right = Some(player_type),
        });

    (left.unwrap(), right.unwrap())
}

// Spawners
fn spawn_player_paddle(ctx: &mut Context, phys: &mut PhysicsWorld, side: Side) {
    let pos = side.to_paddle_position();
    let player_paddle = (
        PADDLE_COLLIDER,
        DrawLayers::Game.order(),
        Paddle,
        Position(pos),
        side,
    );
	let id = ctx.world.spawn(player_paddle);
    phys.spawn_item(id, PADDLE_COLLIDER.offset(pos), CollisionType::Paddle);
}

fn spawn_ai_paddle(ctx: &mut Context, phys: &mut PhysicsWorld, side: Side) {
    let pos = side.to_paddle_position();
    let ai_paddle = (
        PADDLE_COLLIDER,
        DrawLayers::Game.order(),
        Paddle,
		PaddleAi {
			move_timer: Timer::new(PADDLE_AI_MOVE_TIMER, true),
			move_target: SCREEN_RECT.center().y,
		},
        Position(pos),
        side,
    );
	let id = ctx.world.spawn(ai_paddle);
    phys.spawn_item(id, PADDLE_COLLIDER.offset(pos), CollisionType::Paddle);
}

fn spawn_scoreboards(ctx: &mut Context) {
    let start_score = 0;
    let y = SCREEN_RECT.h * 0.25;
    let params = TextBox::new().font_scale(2).draw_order(DrawLayers::Scoreboard.order());
    let side_pos = [
        (Side::Left, vec2(SCREEN_RECT.w * 0.25, y)),
        (Side::Right, vec2(SCREEN_RECT.w * 0.75, y)),
    ];
    let batch = side_pos.into_iter().map(|(side, pos)| (
        side,
        Scoreboard(start_score),
        Position(pos),
        Text::string(start_score.to_string()),
        params,
    ));
    
    ctx.world.spawn_batch(batch);
}

fn spawn_ball(ctx: &mut Context, phys: &mut PhysicsWorld) {
    let serve_direction = match rnd_sign() == 1.0 {
        true => Side::Right,
        false => Side::Left,
    };
    let pos = SCREEN_RECT.center();
    let ball = (
        BALL_COLLIDER,
        DrawLayers::Game.order(),
        Position(pos),
        BallState::Serve(Timer::new(BALL_SERVE_TIMER, true), serve_direction),
    );
    let id = ctx.world.spawn(ball);
    phys.spawn_item(id, BALL_COLLIDER.offset(pos), CollisionType::Ball);
}

fn spawn_floor_and_ceiling(ctx: &mut Context, phys: &mut PhysicsWorld) {
	let ceiling = (Wall,);
	let floor = (Wall,);
    let ceiling_id = ctx.world.spawn(ceiling);
    let floor_id = ctx.world.spawn(floor);
	let Rect { x, y, w, h } = SCREEN_RECT;
    phys.spawn_item(ceiling_id, Rect::new(x, y - 1.0, w, 1.0), CollisionType::Wall);
    phys.spawn_item(floor_id, Rect::new(x, y + h, w, 1.0), CollisionType::Wall);
}

fn spawn_net(ctx: &mut Context) {
    let y_inc = SCREEN_RECT.h / (NET_PIECE_COUNT - 1) as f32;
    let net_pieces = (0..NET_PIECE_COUNT + 1).map(|i| {
        let pos = vec2(SCREEN_RECT.center().x, i as f32 * y_inc);
        (
            Net,
            Position(pos),
            NET_PIECE,
            DrawLayers::Scoreboard.order(),
        )
    });
    ctx.world.spawn_batch(net_pieces);
}

fn spawn_player_select_entities(ctx: &mut Context) {    
    spawn_default_instructions_menu_buttons(ctx);

    let [l_top, l_bot] = spawn_radio_buttons(ctx, "Player", "Computer", RADIO_BUTTON_LEFT_POS, true);
    let [r_top, r_bot] = spawn_radio_buttons(ctx, "Player", "Computer", RADIO_BUTTON_RIGHT_POS, false);
    let components = [
        (l_top, (Side::Left, PlayerType::Player)),
        (l_bot, (Side::Left, PlayerType::Computer)),
        (r_top, (Side::Right, PlayerType::Player)),
        (r_bot, (Side::Right, PlayerType::Computer)),
    ];
    
    for (id, comp) in components {
        ctx.world.insert(id, comp).unwrap();
    }

    let vs_text = (
        Ui,
        VsText,
        Position(SCREEN_RECT.center()),
        UiText {
            pos: Vec2::ZERO,
            text_box: VS_TEXT_TEXTBOX,
            text: Text::Str("vs"),
        },
    );
    
    ctx.world.spawn(vs_text);
    
    let player_select_text = (
        Ui,
        VsText,
        Position(SCREEN_RECT.center() + vec2(0.0, -50.0)),
        UiText {
            pos: Vec2::ZERO,
            text_box: VS_TEXT_TEXTBOX,
            text: Text::Str(" Player Select"),
        },
    );
    
    ctx.world.spawn(player_select_text);

    let surrounding_rect = (
        Ui,
        UiRect(rect(vec2(170.0, 102.0)), GuiDrawLayers::Background.order()),
        Position(SCREEN_RECT.center()),
    );

    ctx.world.spawn(surrounding_rect);
}