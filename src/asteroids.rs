use std::collections::HashSet;
use hecs::Entity;
use macroquad::input::{KeyCode, is_key_pressed};
use crate::{
    Context, asteroids::components::UiButtonType, draw::draw_buffer::Text, utils::{Timer, TimerResult},
};
use consts::*;

mod consts {
    use std::f32::consts::PI;
    use macroquad::math::{Circle, Rect, Vec2, vec2};
    use crate::{draw::{FontSize, TextBox}, utils::{Timer, TimerBuilder}};

    pub const PLAY_AREA: Rect = crate::SCREEN_RECT;
    pub const MIN_ASTEROID_COUNT: usize = 2;
    pub const MAX_EFFECTIVE_WAVE_COUNT: usize = 12;
    pub const SETUP_LEVEL_DELAY_NEW_GAME: Timer = TimerBuilder::new(0.5).build();
    pub const SETUP_LEVEL_DELAY: Timer = TimerBuilder::new(2.0).build();
    pub const AIM_TARGET_BASE_DEVIATION: f32 = PI * 0.25;

    pub const SCORE_ASTEROID_LARGE: u32 = 20;
    pub const SCORE_ASTEROID_MEDIUM: u32 = 50;
    pub const SCORE_ASTEROID_SMALL: u32 = 100;
    pub const SCORE_SAUCER_LARGE: u32 = 200;
    pub const SCORE_SAUCER_SMALL: u32 = 1000;
    pub const SCORE_EXTRA_LIFE_THRESHOLD: u32 = 10_000;

    pub const UI_TEXT_BOX: TextBox = TextBox::new()
        .font_size(FontSize::Small)
        .padding(Vec2::ONE);
    pub const UI_SCORE_TEXT_BOX: TextBox = UI_TEXT_BOX.align(Vec2::ZERO);
    pub const UI_SCORE_TEXT_POS: Vec2 = PLAY_AREA.point();
    pub const UI_LIVES_TEXT_BOX: TextBox = UI_TEXT_BOX.align(Vec2::X);
    pub const UI_LIVES_TEXT_POS: Vec2 = vec2(PLAY_AREA.x + PLAY_AREA.w, PLAY_AREA.y);
    pub const UI_HYPERSPACE_COOLDOWN_RECT: Rect = {
        let w = SHIP_RADIUS * 2.0;
        let h = 3.0;
        let y = -SHIP_RADIUS - h - 1.0;
        let x = -w * 0.5;
        Rect::new(x, y, w, h)
    };
    pub const UI_GAMEOVER_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
    pub const UI_GAMEOVER_TEXT: &'static str = "Game Over!";
    pub const UI_GAMEOVER_TOP_TEXT_POS: Vec2 = Vec2 {
        x: PLAY_AREA.x + PLAY_AREA.w * 0.5,
        y: PLAY_AREA.y + PLAY_AREA.h * 0.5,
    };
    pub const UI_GAMEOVER_BOTTOM_TEXT_POS: Vec2 = Vec2 {
        x: UI_GAMEOVER_TOP_TEXT_POS.x,
        y: UI_GAMEOVER_TOP_TEXT_POS.y + 10.0,
    };

    pub const GAMEOVER_ACCEPT_INPUT_DELAY: Timer = TimerBuilder::new(1.5).build();

    pub const SHIP_POLY_INDICIES: &[[usize; 2]] = &[
        [0, 1], [1, 2], [2, 3], [3, 0]
    ];
    pub const SHIP_START_LIVES: u8 = 5;
    pub const SHIP_START_ROTATION: f32 = f32::to_radians(-90.0);
    pub const SHIP_START_POSITION: Vec2 = Vec2 {
        x: PLAY_AREA.x + PLAY_AREA.w * 0.5,
        y: PLAY_AREA.y + PLAY_AREA.h * 0.5,
    };
    pub const SHIP_DEAD_TIMER: Timer = TimerBuilder::new(1.0).build();
    pub const SHIP_RESPAWN_BLINK_TIMER: Timer = TimerBuilder::new(0.2).build();
    pub const SHIP_RESPAWN_BLINK_COUNT: u8 = 4;
    pub const SHIP_STEER_SPEED: f32 = 6.0;
    pub const SHIP_THRUST_FORCE: f32 = 120.0;
    pub const SHIP_MAX_VEL: Vec2 = Vec2::splat(100.0);
    pub const SHIP_LINEAR_DAMPING: f32 = 0.2;
    
    pub const MISSILE_SPEED: f32 = 250.0;
    pub const MISSILE_LIFESPAN: f32 = PLAY_AREA.w.min(PLAY_AREA.h) / MISSILE_SPEED * 0.6;
    pub const MISSILE_TRAIL_LENGTH: f32 = 12.0;
    pub const SHIP_BLASTER_COOLDOWN: Timer = TimerBuilder::new(0.2).build();
    pub const SHIP_POLY_POINTS: &[Vec2] = &[
        vec2(6.0, 0.0),
        vec2(-6.0, -3.0),
        vec2(-3.0, 0.0),
        vec2(-6.0, 3.0),
    ];
    const SHIP_RADIUS: f32 = const_max(SHIP_POLY_POINTS);

    pub const SAUCER_POLY_INDICIES: &[[usize; 2]] = &[
        [0, 1],
        [1, 2],
        [2, 3],
        [3, 4],
        [4, 5],
        [5, 6],
        [6, 7],
        [7, 8],
        [8, 9],
        [9, 5],
        [9, 0],
        [0, 10],
        [10, 3],
    ];
    pub const SAUCER_POLY_POINTS: &[Vec2] = &[
        vec2(8.0, 0.0),
        vec2(4.0, 3.0),
        vec2(-4.0, 3.0),
        vec2(-8.0, 0.0),
        vec2(-4.0, -3.0),
        vec2(-3.0, -3.0),
        vec2(-1.0, -5.0),
        vec2(1.0, -5.0),
        vec2(3.0, -3.0),
        vec2(4.0, -3.0),
        vec2(0.0, 0.0),
    ];
    const SAUCER_RADIUS: f32 = const_max(SAUCER_POLY_POINTS);
    pub const SAUCER_SHOT_START_DELAY: Timer = TimerBuilder::new(1.5).build();
    pub const SAUCER_SHOT_TIMER_LARGE: Timer = TimerBuilder::new(2.0).elapse().build();
    pub const SAUCER_SHOT_TIMER_SMALL: Timer = TimerBuilder::new(1.0).elapse().build();
    pub const SAUCER_MOVESPEED_LARGE: f32 = 25.0;
    pub const SAUCER_MOVESPEED_SMALL: f32 = SAUCER_MOVESPEED_LARGE * 1.5;
    pub const SAUCER_SPAWN_TIMER: Timer = TimerBuilder::new(15.0).build();
    pub const SAUCER_SPAWN_RETRY_TIMER: Timer = TimerBuilder::new(1.0).build();
    pub const SAUCER_SPAWN_POSITION_COUNT: usize = 20;
    pub const SAUCER_SPAWN_BUFFER_RADIUS: f32 = SAUCER_RADIUS * 2.5;
    pub const SAUCER_SPAWN_Y_MIN: f32 = PLAY_AREA.y + SAUCER_SPAWN_BUFFER_RADIUS;
    pub const SAUCER_SPAWN_Y_MAX: f32 = PLAY_AREA.y + PLAY_AREA.h - SAUCER_SPAWN_BUFFER_RADIUS;
    pub const SAUCER_SPAWN_POSITIONS: [Circle; SAUCER_SPAWN_POSITION_COUNT] = {
        let radius = SAUCER_SPAWN_BUFFER_RADIUS;
        let mut positions = [Circle::new(0.0, 0.0, radius); SAUCER_SPAWN_POSITION_COUNT];
        let mut pos_i = 0;

        let spawn_range = SAUCER_SPAWN_Y_MAX - SAUCER_SPAWN_Y_MIN;
        let check_count = SAUCER_SPAWN_POSITION_COUNT / 2;
        let spawn_check_interval = spawn_range / (check_count - 1) as f32;
        
        let mut i = 0;
        while i < check_count {
            let y = SAUCER_SPAWN_Y_MIN + i as f32 * spawn_check_interval;
            let l = &mut positions[pos_i];
            l.x = PLAY_AREA.x + radius;
            l.y = y;
            let r = &mut positions[pos_i + 1];
            r.x = PLAY_AREA.x + PLAY_AREA.w - radius;
            r.y = y;
            pos_i += 2;
            i += 1;
        }
            
        positions
    };
    pub const SAUCER_SFX_TIMER: Timer = TimerBuilder::new(0.36).elapse().build();

    pub const LINE_SPEED_RANGE: (f32, f32) = (50.0, 80.0);
    pub const LINE_LINEAR_DAMPING_RANGE: (f32, f32) = (0.7, 1.0);
    
    pub const MOVEMENT_AI_DIRECTION_CHANGE_TIMER: Timer = TimerBuilder::new(1.5).build();

    pub const HYPERSPACE_COOLDOWN_TIMER: Timer = TimerBuilder::new(5.0).elapse().stopped().build();
    pub const HYPERSPACE_POINT_BUFFER: f32 = SHIP_RADIUS * 3.0;
    pub const HYPERSPACE_AREA: Rect = Rect {
        x: PLAY_AREA.x + HYPERSPACE_POINT_BUFFER,
        y: PLAY_AREA.y + HYPERSPACE_POINT_BUFFER,
        w: PLAY_AREA.w - HYPERSPACE_POINT_BUFFER * 2.0,
        h: PLAY_AREA.h - HYPERSPACE_POINT_BUFFER * 2.0,
    };
    pub const HYPERSPACE_LINE_SHRINK_RATE: f32 = 9.0 * 60.0;    
    pub const HYPERSPACE_POINT_COUNT_X: usize = 7;
    pub const HYPERSPACE_POINT_COUNT_Y: usize = 7;
    pub const HYPERSPACE_POINT_COUNT: usize = HYPERSPACE_POINT_COUNT_X * HYPERSPACE_POINT_COUNT_Y;
    pub const HYPERSPACE_POSITIONS: [Circle; HYPERSPACE_POINT_COUNT] = {
        let mut circles = [Circle::new(0.0, 0.0, HYPERSPACE_POINT_BUFFER); HYPERSPACE_POINT_COUNT];
        let mut circles_i = 0;

        let w = HYPERSPACE_POINT_COUNT_X as f32;
        let h = HYPERSPACE_POINT_COUNT_Y as f32;
        let dx = HYPERSPACE_AREA.w / (w - 1.0);
        let dy = HYPERSPACE_AREA.h / (h - 1.0);

        let mut j = 0;
        while j < h as i32 {
            let mut i = 0;
            while i < w as i32 {
                let circ = &mut circles[circles_i];
                circ.x = HYPERSPACE_AREA.x + i as f32 * dx;
                circ.y = HYPERSPACE_AREA.y + j as f32 * dy;
                i += 1;
                circles_i += 1;
            }
            j += 1;
        }

        circles
    };

    const fn const_max(arr: &[Vec2]) -> f32 {
        let mut max = arr[0].x;
        let mut i = 0;
        while i < arr.len() {
            let Vec2 { x, y } = arr[i];
            max = max.max(x).max(y);
            i += 1;
        }
        max
    }
}

pub struct SaucerSpawnTimer {
    timer: Timer,
    retry_timer: Timer,
}

impl SaucerSpawnTimer {
    pub fn new() -> Self {
        Self {
            timer: SAUCER_SPAWN_TIMER,
            retry_timer: SAUCER_SPAWN_RETRY_TIMER,
        }
    }

    pub fn update(&mut self) -> TimerResult {
        // Will update timer and return result as normal. Once primary timer elapses, it will stop.
        // After which point, the retry_timer will take over until everything is restarted.
        // This is so that if the Saucer has nowhere to spawn, it will try again at shorter 
        // intervals until it can spawn successfully
        match self.timer.update() {            
            TimerResult::Running => TimerResult::Running,
            TimerResult::Elapsed => {
                self.timer.stop();
                TimerResult::Elapsed
            },
            TimerResult::Stopped => self.retry_timer.update(),
        }
    }

    pub fn restart(&mut self) {
        self.timer.restart();
        self.retry_timer.restart();
    }
}

enum State {
    Title,
    SetupLevel(Timer),
    Play(SaucerSpawnTimer),
    Gameover(Timer),
}

#[derive(Default)]
struct Events {
    damage: Vec<Entity>,
    despawn: HashSet<Entity>,
}

fn format_score_string(score: u32) -> String {
    format!("Score: {score}")
}

fn format_lives_string(lives: u8) -> String {
    let lives_str = match lives > 99 {
        true => "99+",
        false => &lives.to_string(),
    };
    format!("Lives: {lives_str}")
}

pub struct Asteroids {
    state: State,
    events: Events,
    waves_cleared_count: usize,
    player_score: (Text, u32),
    player_lives: (Text, u8),
}

impl Asteroids {
    pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_ui_play_button(ctx);
        entities::spawn_ui_back_button(ctx);
        entities::spawn_ui_title_text(ctx);        
        entities::spawn_ui_instructions_sprite(ctx);        
        
        Self {
            state: State::Title,
            events: Events::default(),
            waves_cleared_count: 0,
            player_score: (Text::string(format_score_string(0)), 0),
            player_lives: (Text::string(format_lives_string(SHIP_START_LIVES)), SHIP_START_LIVES),
        }
    }

    fn get_asteroid_count(&self) -> usize {
        let count = MIN_ASTEROID_COUNT + self.waves_cleared_count;
        count.min(MAX_EFFECTIVE_WAVE_COUNT)
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let Self { events, player_score, player_lives, .. } = self;

        match &mut self.state {
            State::Title => {
                systems::press_ui_buttons(&mut ctx.world);
                systems::scroll_instruction_source_rects(&mut ctx.world);

                match systems::handle_title_button_press(ctx) {
                    Some(UiButtonType::Play) => {
                        ctx.world.clear();
                        ctx.world.spawn(entities::spawn_ship());
                        self.state = State::SetupLevel(SETUP_LEVEL_DELAY_NEW_GAME);
                    }
                    Some(UiButtonType::Back) => return Some("MainMenu"),
                    None => (),
                }
            }
            
            State::SetupLevel(timer) => {
                systems::apply_velocity(ctx);
                systems::apply_radial_velocity(ctx);
                systems::apply_linear_damping(ctx);
                systems::wrap_position(ctx);
                let ship_obstacles = systems::get_ship_obstacles(ctx);
                systems::steer_ship(ctx);
                systems::thrust_ship(ctx);
                systems::update_ship_blasters(ctx);
                systems::run_hyperspace_timers(ctx);
                systems::enter_hyperspace(ctx, &ship_obstacles);
                systems::run_lifespans(ctx, events);
                systems::run_dead_ship_timer(ctx, &ship_obstacles);
                systems::run_respawning_timer(ctx);
                systems::shrink_lines(ctx);
                systems::despawn_shrunken_lines(ctx, events);
                systems::flush_events(ctx, events, player_score, player_lives);

                if let TimerResult::Elapsed = timer.update() {
                    let asteroid_count = self.get_asteroid_count();
                    ctx.world.spawn_batch(entities::spawn_asteroid_wave(asteroid_count));
                    self.state = State::Play(SaucerSpawnTimer::new());
                }
            }
            
            State::Play(saucer_spawn_timer) => {
                systems::apply_velocity(ctx);
                systems::apply_radial_velocity(ctx);
                systems::apply_linear_damping(ctx);
                systems::wrap_position(ctx);
                let ship_obstacles = systems::get_ship_obstacles(ctx);
                systems::steer_ship(ctx);
                systems::thrust_ship(ctx);
                systems::update_ship_blasters(ctx);
                systems::run_hyperspace_timers(ctx);
                systems::enter_hyperspace(ctx, &ship_obstacles);
                systems::run_lifespans(ctx, events);
                systems::handle_missile_collisions(ctx, events);
                systems::handle_hitbox_collisions(ctx, events);
                systems::shoot_auto_blasters(ctx, self.waves_cleared_count);
                systems::run_dead_ship_timer(ctx, &ship_obstacles);
                systems::run_respawning_timer(ctx);
                systems::run_saucer_spawn_timer(ctx, saucer_spawn_timer, self.waves_cleared_count);
                systems::shrink_lines(ctx);
                systems::despawn_shrunken_lines(ctx, events);
                systems::change_movement_ai_direction(ctx);
                systems::play_saucer_sfx(ctx);
                systems::despawn_offscreen_saucers(ctx, events);
                systems::flush_events(ctx, events, player_score, player_lives);

                systems::_debug(ctx);
                
                if systems::no_more_enemies(ctx) {
                    self.waves_cleared_count += 1;
                    self.state = State::SetupLevel(SETUP_LEVEL_DELAY);
                } else if player_lives.1 == 0 {
                    self.state = State::Gameover(GAMEOVER_ACCEPT_INPUT_DELAY);
                }
                
                ctx.command_buffer.run_on(&mut ctx.world); 
            },
            
            State::Gameover(timer) => {
                systems::apply_velocity(ctx);
                systems::apply_radial_velocity(ctx);
                systems::apply_linear_damping(ctx);
                systems::wrap_position(ctx);
                systems::run_lifespans(ctx, events);
                systems::handle_missile_collisions(ctx, events);
                systems::handle_hitbox_collisions(ctx, events);
                systems::shoot_auto_blasters(ctx, self.waves_cleared_count);
                systems::shrink_lines(ctx);
                systems::despawn_shrunken_lines(ctx, events);
                systems::change_movement_ai_direction(ctx);
                systems::play_saucer_sfx(ctx);
                systems::despawn_offscreen_saucers(ctx, events);
                systems::flush_events(ctx, events, player_score, player_lives);

                match timer.update() {
                    TimerResult::Elapsed => timer.stop(),
                    _ => (),
                }
                
                if timer.is_running() == false && is_key_pressed(KeyCode::Space) {
                    return Some("Asteroids");
                }
            }
        }

        match &self.state {
            State::Title => {
                let Context { world, draw, .. } = ctx;
                systems::draw_sprites(world, draw);
                systems::draw_ui_rects(world, draw);
                systems::draw_ui_text(world, draw);
                systems::highlight_mouseover_ui_rect(world, draw);
                // systems::_draw_saucer_spawn_positions(ctx);
                // systems::_draw_hyperspace_positions(ctx);
            },
            State::SetupLevel(..) | State::Play(..) => {
                systems::draw_wrapping_polygons(ctx);
                systems::draw_missiles(ctx);
                systems::draw_lines(ctx);
                systems::draw_ui(ctx, &self.player_score.0, &self.player_lives.0);
                // systems::_draw_hitboxes(ctx);
                // systems::_draw_poly_bounds(ctx);
                // systems::_draw_wrapped_positions(ctx);
            },
            State::Gameover(timer) => {
                systems::draw_wrapping_polygons(ctx);
                systems::draw_missiles(ctx);
                systems::draw_lines(ctx);

                if timer.is_running() == false {
                    ctx.draw.text(
                        &UI_GAMEOVER_TEXT_BOX, 
                        &Text::Str(UI_GAMEOVER_TEXT), 
                        UI_GAMEOVER_TOP_TEXT_POS
                    );

                    let (score_text, _) = &self.player_score;
                    ctx.draw.text(&UI_GAMEOVER_TEXT_BOX, score_text, UI_GAMEOVER_BOTTOM_TEXT_POS);
                }                
            },
        }
        
        match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
    }
}

mod components {
    use macroquad::math::{Circle, Vec2};
    use crate::audio::SoundName;
    pub use crate::{
        gui::components::*,
        utils::{TimerResult, Timer, BlinkTimer},
        common::{
            Position,
            Velocity,
        },
    };
    use super::consts::*;
    
    pub struct Missile;
    pub struct Rotation(pub f32);
    pub struct RadialVelocity(pub f32);
    pub struct BlasterCooldown(pub Timer);
    pub struct Hitbox(pub bool, pub HitboxType, pub Circle);
    pub struct Lifespan(pub Timer);
    pub struct Line(pub Vec2, pub Vec2);
    pub struct LinearDamping(pub f32);
    pub struct MovementAI(pub Timer);
    pub struct Hyperspace(pub Timer);
    pub struct LineShrinkRate(pub f32);
    pub struct SaucerSfxTimer(pub Timer);

    #[derive(Copy, Clone)]
    pub enum UiButtonType {
        Play,
        Back,
    }
    
    #[derive(Copy, Clone)]
    pub enum Aim {
        Target,
        Random,
    }
    
    pub struct AutoBlaster {
        pub aim: Aim,
        pub start_delay: Timer,
        pub shot_timer: Timer,
    }

    impl AutoBlaster {
        pub fn update(&mut self) -> TimerResult {
            match self.start_delay.update() {
                TimerResult::Running => (),
                TimerResult::Elapsed => self.start_delay.stop(),
                TimerResult::Stopped => return self.shot_timer.update(),
            };

            TimerResult::Running
        }
    }

    pub enum ShipState {
        Active,
        Dead(Timer),
        Respawning(BlinkTimer),
    }

    impl ShipState {
        pub fn to_dead(&mut self) {
            *self = Self::Dead(SHIP_DEAD_TIMER);
        }

        pub fn to_respawning(&mut self) {
            let toggle_timer = SHIP_RESPAWN_BLINK_TIMER;
            let blink_count = SHIP_RESPAWN_BLINK_COUNT;
            *self = Self::Respawning(BlinkTimer::new(toggle_timer, blink_count))
        }
    }

    #[derive(Copy, Clone)]
    pub enum HitboxType {
        Ship,
        Asteroid,
        Saucer,
    }

    impl HitboxType {
        // Checks if self will collide with another HitboxType.
        pub fn collides_with(self, other: Self) -> bool {
            match self {
                Self::Ship => match other {
                    Self::Ship => false,
                    Self::Asteroid | Self::Saucer => true,
                },
                Self::Asteroid => match other {
                    Self::Asteroid => false,
                    Self::Ship | Self::Saucer => true,                    
                },
                Self::Saucer => match other {
                    Self::Ship | Self::Asteroid => true,
                    Self::Saucer => false,
                }
            }
        }
    }

    pub enum Saucer {
        Large,
        Small,
    }

    impl Saucer {
        pub fn to_sound_name(&self) -> SoundName {
            match self {
                Self::Large => SoundName::AsteroidsSaucerLarge,
                Self::Small => SoundName::AsteroidsSaucerSmall,
            }
        }
    }
    
    #[derive(Copy, Clone)]
    pub enum Asteroid {
        Large,
        Medium,
        Small,
    }

    impl Asteroid {
        pub fn radius(self) -> f32 {
            let r = 16.0;

            match self {
                Self::Large => r,
                Self::Medium => r * 0.6,
                Self::Small => r * 0.36,
            }
        }

        pub fn point_count(self) -> usize {
            match self {
                Self::Large => 10,
                Self::Medium => 8,
                Self::Small => 6,
            }
        }
    }

    #[derive(Default)]
    pub struct Poly {
        pub is_visible: bool,
        lines: Vec<(Vec2, Vec2)>,
        points: Vec<Vec2>,
        radius: f32,
    }

    impl Poly {
        pub fn new(points: &[Vec2], indicies: impl IntoIterator<Item=[usize; 2]>) -> Self {            
            // radius of bounding circle
            let radius = points.iter().fold(0.0, |r, e| e.abs().max_element().max(r));
            let lines = indicies.into_iter().map(|[i0, i1]| (points[i0], points[i1])).collect();
            let points = points.iter().map(|&p| p).collect();

            Self { is_visible: true, lines, points, radius }
        }

        pub fn points(&self, rotation: f32) -> impl Iterator<Item=Vec2> + use<'_> {
            let (s, c) = rotation.sin_cos();
            let translate = move |p: Vec2| Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
            self.points.iter().map(move |&p| translate(p))
        }

        pub fn radius(&self) -> f32 {
            self.radius 
        }

        pub fn lines(&self, rotation: f32) -> impl Iterator<Item=(Vec2, Vec2)> + use<'_> {
            let (s, c) = rotation.sin_cos();
            let translate = move |p: Vec2| Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
            self.lines.iter().map(move |&(p0, p1)| (translate(p0), translate(p1)))
        }
    }
}

mod entities {
    use std::f32::consts::PI;
    use hecs::Bundle;
    use macroquad::{
        rand::gen_range as rnd,
        math::{ vec2, Vec2, Circle },
    };
    use crate::{context::Context, draw::{TextBox, draw_buffer::Text}, gui::entities::*, utils::{Timer, TimerBuilder}};
    use super::{components::*, consts::*};
    
    pub fn spawn_missile(pos: Vec2, angle: f32) -> impl Bundle {
        (
            Missile,
            Position(pos),
            Velocity(Vec2::from_angle(angle) * MISSILE_SPEED),
            Lifespan(Timer::new(MISSILE_LIFESPAN, true)),
            Rotation(angle),               
        )
    }
    
    pub fn spawn_ship() -> impl Bundle {
        let poly = Poly::new(SHIP_POLY_POINTS, SHIP_POLY_INDICIES.iter().map(|&e| e));

        (
            ShipState::Active,
            Position(SHIP_START_POSITION),
            Velocity(Vec2::ZERO),
            LinearDamping(SHIP_LINEAR_DAMPING),
            Rotation(SHIP_START_ROTATION),
            BlasterCooldown(SHIP_BLASTER_COOLDOWN),
            Hitbox(true, HitboxType::Ship, Circle::new(0.0, 0.0, poly.radius())),
            poly,
            Hyperspace(HYPERSPACE_COOLDOWN_TIMER),
        )
    }
    
    pub fn spawn_asteroid_wave(asteroid_count: usize) -> impl IntoIterator<Item = impl Bundle + 'static> {
        (0..asteroid_count).map(|_| {
            
            // Spawn asteroid on random edge of screen
            let rand_val = rnd(0.0, 200.0);
            let spawn_pos = match rnd(0.0, 4.0) as usize {
                0 => vec2(0.0, rand_val),
                1 => vec2(200.0, rand_val),
                2 => vec2(rand_val, 0.0),
                _ => vec2(rand_val, 200.0),
            };
            let dir = Vec2::from_angle(rnd(-PI, PI));
            let speed = rnd(8.0, 16.0);
            let vel = speed * dir;
            
            spawn_asteroid(spawn_pos, Asteroid::Large, vel)
        })
    }

    pub fn spawn_asteroid(pos: Vec2, size: Asteroid, vel: Vec2) -> impl Bundle {
        let radius = size.radius();
        let hitbox = Circle::new(0.0, 0.0, radius);
        let point_count = size.point_count();
        let poly_points = (0..point_count)
            .map(|i| i as f32 / point_count as f32 * 2.0 * PI)
            .map(|a| match rnd(0, 4) {
                0 => (rnd(0.9, 1.1) * a, rnd(0.5, 0.8) * radius),
                _ => (a, radius),
            })
            .map(|(a, r)| Vec2::from_angle(a) * r)
            .collect::<Vec<_>>();
        let poly_indicies = (0..point_count - 1)
            .map(|i| [i, i + 1])
            .chain(std::iter::once([0, point_count - 1]));

        (
            size,
            Velocity(vel),
            Position(pos),
            Rotation(0.0),
            RadialVelocity(rnd(0.0, 2.0)),
            Hitbox(true, HitboxType::Asteroid, hitbox),
            Poly::new(&poly_points, poly_indicies),
        )
    }

    pub fn spawn_saucer(size: Saucer, position: Vec2) -> impl Bundle {
        let x_dir = match position.x < PLAY_AREA.center().x {
            true => Vec2::X,
            false => Vec2::NEG_X,
        };
        let vel = x_dir * match size {
            Saucer::Large => SAUCER_MOVESPEED_LARGE,
            Saucer::Small => SAUCER_MOVESPEED_SMALL,
        };
        let poly_points = {
            let scale = match size {
                Saucer::Large => 2.0,
                Saucer::Small => 1.0,
            };
            
            SAUCER_POLY_POINTS.iter().map(move |&p| p * scale).collect::<Vec<_>>()
        };
        let polygon = Poly::new(&poly_points, SAUCER_POLY_INDICIES.iter().map(|&e| e));
        let hitbox = Circle::new(0.0, 0.0, polygon.radius());
        let (aim, shot_timer) = match size {
            Saucer::Large => (Aim::Random, SAUCER_SHOT_TIMER_LARGE),
            Saucer::Small => (Aim::Target, SAUCER_SHOT_TIMER_SMALL),
        };
        
        (
            size, 
            Position(position),
            Velocity(vel),
            Hitbox(true, HitboxType::Saucer, hitbox),
            polygon, 
            Rotation(0.0),
            AutoBlaster { aim, start_delay: SAUCER_SHOT_START_DELAY, shot_timer },
            MovementAI(MOVEMENT_AI_DIRECTION_CHANGE_TIMER),
            SaucerSfxTimer(SAUCER_SFX_TIMER),
        )
    }

    // Spawns a line entity from a Polygon
    // poly_pos: position of the polygon
    // line: position of the line points relative to polygon
    pub fn spawn_line(poly_pos: Vec2, line: (Vec2, Vec2), poly_vel: Vec2) -> impl Bundle {
        let (p0, p1) = line;
        let (p0, p1) = (poly_pos + p0, poly_pos + p1); // absolute position of line
        let midpoint = Vec2::midpoint(p0, p1);
        let (p0, p1) = (p0 - midpoint, p1 - midpoint); // position of line relative to midpoint
        let vel = {
            let (min, max) = LINE_SPEED_RANGE;
            let speed = rnd(min, max);
            let angle = (midpoint - poly_pos).to_angle();
            Vec2::from_angle(angle) * speed
        };
        let (linear_damping, lifespan) = {
            let (min, max) = LINE_LINEAR_DAMPING_RANGE;
            let damping = rnd(min, max);
            let lifespan = TimerBuilder::new(max + 0.3 - damping).build();
            (damping, lifespan)
        };

        (
            Position(midpoint),
            Line(p0, p1),
            Velocity(vel + poly_vel * 1.5),
            LinearDamping(linear_damping),
            Lifespan(lifespan),
        )
    }

    pub fn spawn_hyperspace_line(p0: Vec2, p1: Vec2) -> impl Bundle {
        (
            Position(p0),
            Line(Vec2::ZERO, p1 - p0),
            LineShrinkRate(HYPERSPACE_LINE_SHRINK_RATE),
        )
    }

    pub fn spawn_ui_play_button(ctx: &mut Context) {
        let mut builder = new_play_button_builder(PLAY_AREA.center() + vec2(0.0, 30.0));

        builder.add(UiButtonType::Play);

        ctx.world.spawn(builder.build());
    }

    pub fn spawn_ui_back_button(ctx: &mut Context) {
        let mut builder = new_back_button_builder(PLAY_AREA.center() + vec2(0.0, 60.0));

        builder.add(UiButtonType::Back);

        ctx.world.spawn(builder.build());
    }

    pub fn spawn_ui_title_text(ctx: &mut Context) {
        let title_text = (
            Position(PLAY_AREA.center()),
            UiText {
                pos: Vec2::ZERO,
                text_box: TextBox::new(),
                text: Text::Str("Asteroids"),
            },
        );

        ctx.world.spawn(title_text);
    }

    pub fn spawn_ui_instructions_sprite(ctx: &mut Context) {
        let spr = ctx.assets.get_sprite("shmup_boss");
        let instructions = new_instructions_bundle(vec2(100.0, 100.0), spr);
        ctx.world.spawn(instructions);
    }
}

mod systems {
    use std::f32::consts::PI;
    use macroquad::{
        color::{GREEN, RED, WHITE}, 
        input::{KeyCode, is_key_down, is_key_pressed, is_mouse_button_pressed}, 
        math::{Circle, Rect, Vec2, vec2}, 
        rand, 
        time::get_frame_time
    };
    use hecs::{CommandBuffer, Entity, World};
    use crate::{
        Context, asteroids::{SaucerSpawnTimer, format_lives_string, format_score_string}, audio::SoundName, draw::{Sprite, draw_buffer::{DrawBuffer, Text}}, utils::{BlinkTimerResult, TimerResult}
    };
    pub use crate::{
        common::apply_velocity,
        gui::systems::*,
    };
    use super::{
        Events,
        entities,
        components::*,
        consts::*,
    };

    pub fn draw_sprites(world: &mut World, draw: &mut DrawBuffer) {
        world 
            .query_mut::<(&Sprite, &Position)>()
            .into_iter()
            .for_each(|(spr, &Position(pos))| draw.sprite(spr, pos, None));
    }

    pub fn draw_ui(ctx: &mut Context, score_text: &Text, lives_text: &Text) {
        ctx.draw.text(&UI_SCORE_TEXT_BOX, score_text, UI_SCORE_TEXT_POS);
        ctx.draw.text(&UI_LIVES_TEXT_BOX, lives_text, UI_LIVES_TEXT_POS);

        let cooldown_progress = ctx.world
            .query_mut::<(&Hyperspace, &Position, &ShipState)>()
            .into_iter()
            .find_map(|(Hyperspace(timer), &Position(pos), s)| match (s, timer.is_running()) {
                (ShipState::Active, true) => Some((timer.ratio(), pos)),
                _ => None,
            });

        if let Some((progress, pos)) = cooldown_progress {
            let r = UI_HYPERSPACE_COOLDOWN_RECT.offset(pos);
            let r2 = Rect::new(r.x, r.y, r.w * progress, r.h);
            ctx.draw.rect_lines(r, 1.0, WHITE, None);
            ctx.draw.rect(r2, WHITE, None);
        }
    }

    fn get_asteroid_saucer_circles(ctx: &mut Context) -> impl Iterator<Item=Circle> + use<'_> {
        ctx.world 
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .filter_map(|(&Hitbox(_, typ, circle), &Position(pos))| match typ {
                HitboxType::Asteroid | HitboxType::Saucer => Some(circle.offset(pos)),
                HitboxType::Ship => None,
            })
    }

    fn get_missile_circles(ctx: &mut Context) -> impl Iterator<Item=Circle> + use<'_> {
        ctx.world 
            .query_mut::<&Position>()
            .with::<&Missile>()
            .into_iter()
            .map(|&Position(pos)| Circle::new(pos.x, pos.y, 0.5))
    }

    fn get_saucer_obstacles(ctx: &mut Context) -> Vec<Circle> {
        let mut obstacles = ctx.world 
            .query_mut::<(&Position, &Hitbox)>()
            .into_iter()
            .map(|(&Position(pos), &Hitbox(.., circ))| circ.offset(pos))
            .collect::<Vec<_>>();

        obstacles.extend(get_missile_circles(ctx));

        obstacles
    }

    pub fn get_ship_obstacles(ctx: &mut Context) -> Vec<Circle> {
        let mut obstacles = Vec::new();
        obstacles.extend(get_asteroid_saucer_circles(ctx));
        obstacles.extend(get_missile_circles(ctx));
        obstacles
    }

    pub fn _draw_hyperspace_positions(ctx: &mut Context) {
        ctx.draw.rect_lines(HYPERSPACE_AREA, 1.0, RED, None);
        HYPERSPACE_POSITIONS.iter().for_each(|c| ctx.draw.circle_lines(c.point(), c.r, 1.0, GREEN, None));
    }

    // Computes distance between closest points on two circles
    fn circle_distance_squared(a: Circle, b: Circle) -> f32 {
        let center_dist = a.point().distance_squared(b.point());
        let radius = a.radius() + b.radius();
        center_dist + (radius * radius)
    }

    // Return the position farthest away from it's nearest obstacle, and that distance.
    // Takes into account the distance to an obstacle, wrapped around the screen.
    fn get_safest_position(positions: &[Circle], obstacles: &[Circle]) -> Option<(Vec2, f32)> {
        positions
            .iter()
            .filter_map(|&pos_circ| { // distance to closest circle
                obstacles
                    .iter()
                    .flat_map(|&obs_circ| wrapped_circles(obs_circ))
                    .map(|obs_circ| circle_distance_squared(pos_circ, obs_circ))
                    .reduce(f32::min)
                    .map(|min_dist| (pos_circ.point(), min_dist))
            })
            .reduce(|acc, e| match acc.1 > e.1 { // farthest distance to closest circle
                true => acc,
                false => e,
            })
    }

    fn get_safest_ship_position(positions: &[Circle], obstacles: &[Circle]) -> Vec2 {
        get_safest_position(positions, obstacles)
            .map(|(pos, _)| pos)
            .unwrap_or(SHIP_START_POSITION)
    }

    pub fn enter_hyperspace(ctx: &mut Context, obstacles: &[Circle]) {
        if is_key_pressed(KeyCode::LeftShift) == false { return }

        ctx.world
            .query_mut::<(&ShipState, &mut Hyperspace, &mut Position, &mut Velocity, &Poly, &Rotation)>()
            .into_iter()
            .filter_map(|(state, Hyperspace(timer), Position(pos), Velocity(vel), poly, &Rotation(rot))| {
                match (state, timer.is_running()) {
                    (ShipState::Active, false) => Some((timer, pos, vel, poly.points(rot))),
                    _ => None,
                }
            })
            .for_each(|(timer, pos, vel, points)| {
                timer.restart();
                let p0 = *pos;
                let p1 = get_safest_ship_position(&HYPERSPACE_POSITIONS, &obstacles);
                *pos = p1;
                *vel = Vec2::ZERO;
                points.into_iter()
                    .map(|p| entities::spawn_hyperspace_line(p + p0, p + p1))
                    .for_each(|line| ctx.command_buffer.spawn(line));
                ctx.audio.play_sound(SoundName::AsteroidsTeleport);
            });

        ctx.command_buffer.run_on(&mut ctx.world);
    }

    pub fn shrink_lines(ctx: &mut Context) {
        let dt = get_frame_time();

        ctx.world 
            .query_mut::<(&LineShrinkRate, &mut Line)>()
            .into_iter()
            .for_each(|(&LineShrinkRate(shrink), Line(p0, p1))| {
                *p0 = p0.move_towards(*p1, shrink * dt);
            });
    }

    pub fn despawn_shrunken_lines(ctx: &mut Context, events: &mut Events) {
        ctx.world 
            .query_mut::<(Entity, &Line)>()
            .with::<&LineShrinkRate>()
            .into_iter()
            .filter_map(|(id, &Line(p0, p1))| match p0 == p1 {
                true => Some(id),
                false => None,
            })
            .for_each(|id| { events.despawn.insert(id); });
    }

    pub fn run_hyperspace_timers(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&mut Hyperspace>()
            .into_iter()
            .for_each(|Hyperspace(timer)| match timer.update() {
                TimerResult::Elapsed => timer.stop(),
                TimerResult::Running | TimerResult::Stopped => (),
            });
    }

    pub fn change_movement_ai_direction(ctx: &mut Context) {
        ctx.world   
            .query_mut::<(&mut Velocity, &mut MovementAI)>()
            .into_iter()
            .filter_map(|(Velocity(vel), MovementAI(timer))| match timer.update() {
                TimerResult::Elapsed => Some(vel),
                _ => None,
            })
            .for_each(|vel| {
                let speed = vel.length();
                let angle = match (rand::gen_range(0, 3), vel.x > 0.0) {
                    (0, true) => 0.0,           // right
                    (0, false) => PI,           // left
                    (1, true) => -0.25 * PI,    // up right
                    (1, false) => -0.75 * PI,   // up left
                    (_, true) => 0.25 * PI,     // down right
                    (_, false) => 0.75 * PI,    // down left
                };

                *vel = Vec2::from_angle(angle) * speed;
            });
    }

    pub fn play_saucer_sfx(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&mut SaucerSfxTimer, &Saucer)>()
            .into_iter()
            .filter_map(|(SaucerSfxTimer(timer), saucer)| match timer.update() {
                TimerResult::Elapsed => Some(saucer.to_sound_name()),
                _ => None,
            })
            .for_each(|name| ctx.audio.play_sound(name));
    }

    pub fn despawn_offscreen_saucers(ctx: &mut Context, events: &mut Events) {
        let to_despawn = ctx.world 
            .query_mut::<(Entity, &Position, &Hitbox)>()
            .with::<&Saucer>()
            .into_iter()
            .filter_map(|(id, &Position(Vec2 { x, .. }), &Hitbox(.., Circle { r, .. }))| {
                let left = x - r < PLAY_AREA.left();
                let right = x + r > PLAY_AREA.right();
                match left || right {
                    true => Some(id),
                    false => None,
                }
            });

        events.despawn.extend(to_despawn);
    }

    pub fn _draw_saucer_spawn_positions(ctx: &mut Context, positions: &[Circle]) {
        positions.iter().for_each(|c| ctx.draw.circle_lines(c.point(), c.r, 2.0, RED, None));
    }

    // Find the position farthest from the nearest obstacle.
    // If no obstacles (should never happen), get a random position.
    // If the safest position is still shorter than the buffer, return None.
    fn get_valid_saucer_spawn_location(ctx: &mut Context, positions: &[Circle]) -> Option<Vec2> {
        match get_safest_position(positions, &get_saucer_obstacles(ctx)) {
            Some((pos, dist)) => match dist > SAUCER_SPAWN_BUFFER_RADIUS {
                true => Some(pos),
                false => None,
            },
            // No obstacles, return random position
            None => {
                let len = positions.len();
                let pos = positions[rand::gen_range(0, len - 1)].point();
                Some(pos)
            }
        }
    }
    
    pub fn run_saucer_spawn_timer(
        ctx: &mut Context,
        saucer_spawn_timer: &mut SaucerSpawnTimer,
        waves_cleared_count: usize,
    ) {
        let None = ctx.world.query_mut::<&Saucer>().into_iter().next() else { return };
        let TimerResult::Elapsed = saucer_spawn_timer.update() else { return };

        if let Some(pos) = get_valid_saucer_spawn_location(ctx, &SAUCER_SPAWN_POSITIONS) {
            // Chance of small saucer increases as waves are cleared.
            // 0/MAX chance at wave=0, MAX/MAX chance at wave>=MAX
            let roll = rand::gen_range(0, MAX_EFFECTIVE_WAVE_COUNT + 1);
            let saucer_size = match roll < waves_cleared_count {
                true => Saucer::Small,
                false => Saucer::Large,
            };
            ctx.world.spawn(entities::spawn_saucer(saucer_size, pos));
            saucer_spawn_timer.restart();
        }
    }
    
    fn active_hitbox(ent: (Entity, &Hitbox, &Position)) -> Option<(Entity, HitboxType, Circle)> {
        let (id, &Hitbox(is_active, typ, circ), &Position(pos)) = ent;
        match is_active {
            true => Some((id, typ, circ.offset(pos))),
            false => None,
        }
    }
    
    pub fn handle_hitbox_collisions(ctx: &mut Context, events: &mut Events) {
        let hitboxes = ctx.world
            .query_mut::<(Entity, &Hitbox, &Position)>()
            .into_iter()
            .filter_map(active_hitbox)
            .collect::<Vec<_>>();

        let to_damage = ctx.world
            .query_mut::<(Entity, &Hitbox, &Position)>()
            .into_iter()
            .filter_map(active_hitbox)
            .flat_map(|(id_a, typ_a, circ_a)| hitboxes.iter().filter_map(move |&(id_b, typ_b, circ_b)| {
                match (id_a == id_b, typ_a.collides_with(typ_b)) {
                    (false, true) => Some((circ_a, circ_b, id_b)),
                    _ => None,
                }
            }))
            .filter_map(|(a, b, id_b)| match wrapping_circles(b).any(|b| a.overlaps(&b)) {
                true => Some(id_b),
                false => None,
            });

        events.damage.extend(to_damage);
    }
    
    pub fn handle_missile_collisions(ctx: &mut Context, events: &mut Events) {
        let missiles = ctx.world
            .query_mut::<(Entity, &Position)>()
            .with::<&Missile>()
            .into_iter()
            .map(|(id, &Position(pos))| (id, pos))
            .collect::<Vec<_>>();

        ctx.world
            .query_mut::<(Entity, &Hitbox, &Position)>()
            .into_iter()
            .filter_map(active_hitbox)
            .flat_map(|(e_id, _, e)| missiles.iter().map(move |&(m_id, m)| (m_id, m, e_id, e)))
            .for_each(|(m_id, m, e_id, e)| if wrapping_circles(e).any(|c| c.contains(&m)) {
                events.damage.push(e_id);
                events.despawn.insert(m_id);
            });
    }
    
    pub fn run_lifespans(ctx: &mut Context, events: &mut Events) {
        let to_despawn = ctx.world
            .query_mut::<(Entity, &mut Lifespan)>()
            .into_iter()
            .filter_map(|(id, Lifespan(timer))| match timer.elapsed() {
                true => Some(id),
                false => None,
            });

        events.despawn.extend(to_despawn);
    }
    
    pub fn update_ship_blasters(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&mut BlasterCooldown, &Position, &Hitbox, &Rotation, &ShipState)>()
            .into_iter()
            .map(|(cooldown, position, hitbox, rotation, state)| {
                let (BlasterCooldown(timer), &Position(pos)) = (cooldown, position);
                let (&Hitbox(.., circ), &Rotation(rot)) = (hitbox, rotation);
                (timer, circ.offset(pos), rot, state)
            })
            .for_each(|(timer, circ, angle, state)| match (timer.update(), state) {
                (TimerResult::Elapsed, _) => timer.stop(),
                (TimerResult::Stopped, ShipState::Active) => if is_key_down(KeyCode::Space) {
                    let pos = pos_outside_hitbox(circ, angle);
                    ctx.command_buffer.spawn(entities::spawn_missile(pos, angle));
                    ctx.audio.play_sound(SoundName::AsteroidsLaser);
                    timer.restart();                
                },
                _ => (),
            });
    }
    
    pub fn steer_ship(ctx: &mut Context) {
        let steer_left = is_key_down(KeyCode::Left);
        let steer_right = is_key_down(KeyCode::Right);
        
        // If not steering at all or steering in both directions at the same time, early return.
        if !(steer_left ^ steer_right) { return }

        let sign = match steer_left {
            true => -1.0,
            false => 1.0,
        };
        let d_rot = SHIP_STEER_SPEED * get_frame_time() * sign;

        ctx.world 
            .query_mut::<&mut Rotation>()
            .with::<&ShipState>()
            .into_iter()
            .for_each(|Rotation(rot)| *rot += d_rot);
    }
    
    pub fn thrust_ship(ctx: &mut Context) {
        if !is_key_down(KeyCode::Up) { return }

        let d_thrust = SHIP_THRUST_FORCE * get_frame_time();

        ctx.world 
            .query_mut::<(&Rotation, &mut Velocity)>()
            .with::<&ShipState>()
            .into_iter()
            .for_each(|(&Rotation(rot), Velocity(vel))| {
                let (fy, fx) = rot.sin_cos();
                let angle = vec2(fx, fy);
                *vel += angle * d_thrust;
                *vel = vel.clamp(-SHIP_MAX_VEL, SHIP_MAX_VEL);
            })
    }
    
    pub fn wrap_position(ctx: &mut Context) {
        ctx.world
            .query_mut::<&mut Position>()
            .into_iter()
            .for_each(|Position(pos)| {
                if pos.x > 200.0 { pos.x = 0.0 };
                if pos.x < 0.0 { pos.x = 200.0 };
                if pos.y > 200.0 { pos.y = 0.0 };
                if pos.y < 0.0 { pos.y = 200.0 };
            });
    }
    
    pub fn apply_radial_velocity(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&mut Rotation, &RadialVelocity)>()
            .into_iter()
            .for_each(|(Rotation(rot), &RadialVelocity(rv))| *rot += rv * get_frame_time());
    }
    
    pub fn no_more_enemies(ctx: &mut Context) -> bool {
        let no_asteroids = ctx.world.query_mut::<&Asteroid>().into_iter().next().is_none();
        let no_saucers = ctx.world.query_mut::<&Saucer>().into_iter().next().is_none();
        return no_asteroids && no_saucers
    }

    pub fn shoot_auto_blasters(ctx: &mut Context, waves_cleared_count: usize) { 
        let ship_pos = ctx.world
            .query_mut::<(&Position, &ShipState)>()
            .into_iter()
            .find_map(|(&Position(pos), state)| match state {
                ShipState::Active => Some(pos),
                _ => None,
            });

        ctx.world
            .query_mut::<(&Position, &Hitbox, &mut AutoBlaster)>()
            .into_iter()
            .filter_map(|(&Position(pos), &Hitbox(.., circ), blaster)| match blaster.update() {
                TimerResult::Elapsed => Some((blaster.aim, circ.offset(pos))),
                _ => None,
            })
            .for_each(|(aim, circ)| {
                let angle = match (aim, ship_pos) {
                    (Aim::Target, Some(pos)) => {
                        let wave_count = waves_cleared_count.min(MAX_EFFECTIVE_WAVE_COUNT);
                        let progress = wave_count as f32 / MAX_EFFECTIVE_WAVE_COUNT as f32;
                        let deviation_range = AIM_TARGET_BASE_DEVIATION * (1.0 - progress);
                        let dev_range_half = deviation_range * 0.5;
                        let deviation = rand::gen_range(-dev_range_half, dev_range_half);
                        (pos - circ.point()).to_angle() + deviation
                    },
                    (Aim::Random, _) | (Aim::Target, None) => rand::gen_range(-PI, PI),
                };
                let pos = pos_outside_hitbox(circ, angle);

                ctx.command_buffer.spawn(entities::spawn_missile(pos, angle));
                ctx.audio.play_sound(SoundName::AsteroidsLaser);
            });
    }

    pub fn apply_linear_damping(ctx: &mut Context) {
        let dt = get_frame_time();
        
        ctx.world 
            .query_mut::<(&mut Velocity, &LinearDamping)>()
            .into_iter()
            .for_each(|(Velocity(vel), &LinearDamping(ld))| *vel -= *vel * ld * dt);
    }

    pub fn run_dead_ship_timer(ctx: &mut Context, ship_obstacles: &[Circle]) {
        ctx.world 
            .query_mut::<(&mut ShipState, &mut Position, &mut Rotation, &mut Velocity, &mut Poly, &mut Hyperspace)>()
            .into_iter()
            .for_each(|(state, Position(pos), Rotation(rot), Velocity(vel), poly, Hyperspace(cooldown))| {
                if let ShipState::Dead(timer) = state {
                    match timer.update() {
                        TimerResult::Elapsed => {
                            state.to_respawning();
                            poly.is_visible = true;
                            cooldown.stop(); 
                            *rot = SHIP_START_ROTATION;
                            *vel = Vec2::ZERO;                            
                            *pos = get_safest_ship_position(&HYPERSPACE_POSITIONS, ship_obstacles);
                        },
                        _ => (),
                    }
                }
            });
    }

    pub fn run_respawning_timer(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&mut ShipState, &mut Poly, &mut Hitbox)>()
            .into_iter()
            .for_each(|(state, poly, hb)| if let ShipState::Respawning(blink_timer) = state {
                match blink_timer.update() {
                    BlinkTimerResult::ToggleOn => poly.is_visible = true,
                    BlinkTimerResult::ToggleOff => poly.is_visible = false,
                    BlinkTimerResult::Complete => {
                        let Hitbox(is_hitbox_active, ..) = hb;
                        *is_hitbox_active = true;
                        *state = ShipState::Active;
                    },
                    BlinkTimerResult::Running => (),
                }
            });
    }

    pub fn handle_title_button_press(ctx: &mut Context) -> Option<UiButtonType> {
        ctx.world 
            .query_mut::<(&UiButtonType, &mut UiButton)>()
            .into_iter()
            .find_map(|(btn_type, btn)| match btn.is_pressed {
                true => {
                    btn.is_pressed = false;
                    Some(*btn_type)
                },
                false => None,
            })
    }

    pub fn flush_events(
        ctx: &mut Context, 
        events: &mut Events, 
        player_score: &mut (Text, u32), 
        player_lives: &mut (Text, u8),
    ) {
        let Context { world, command_buffer: cmd, .. } = ctx;
        let (score_text, score_num) = player_score;
        let (lives_text, lives_num) = player_lives;
        let prev_score = *score_num;

        fn spawn_polygon_lines(id: Entity, world: &mut World, cmd: &mut CommandBuffer) {
            let query = world.query_one_mut::<(&Position, &Poly, &Rotation, &Velocity)>(id);
            let (&Position(pos), poly, &Rotation(rot), &Velocity(vel)) = query.unwrap();
            let lines = poly.lines(rot).map(|p| entities::spawn_line(pos, p, vel));
            lines.for_each(|e| cmd.spawn(e));
        }

        if events.damage.len() > 0 {
            ctx.audio.play_sound(SoundName::AsteroidsBoom);
        }

        events.damage.drain(..).for_each(|id| {
            if let Ok(res) = world.query_one_mut::<(&mut Poly, &mut ShipState, &mut Hitbox)>(id) {
                let (poly, state, Hitbox(hitbox_active, ..)) = res;
                state.to_dead();
                poly.is_visible = false;
                *hitbox_active = false;

                if *lives_num > u8::MIN {
                    *lives_num -= 1; 
                    lives_text.set(format_lives_string(*lives_num));
                }

                spawn_polygon_lines(id, world, cmd);

            } else if let Ok(asteroid) = world.query_one_mut::<&Asteroid>(id) {
                let score_inc = match asteroid {
                    Asteroid::Large => SCORE_ASTEROID_LARGE,
                    Asteroid::Medium => SCORE_ASTEROID_MEDIUM,
                    Asteroid::Small => SCORE_ASTEROID_SMALL,
                };
                *score_num += score_inc;

                events.despawn.insert(id);

            } else if let Ok(saucer) = world.query_one_mut::<&Saucer>(id) {
                let score_inc = match saucer {
                    Saucer::Large => SCORE_SAUCER_LARGE,
                    Saucer::Small => SCORE_SAUCER_SMALL,
                };
                *score_num += score_inc;

                spawn_polygon_lines(id, world, cmd);

                events.despawn.insert(id);

            } else {
                panic!("Damage event not handled");
            }
        });

        events.despawn.drain().for_each(|id| {
            if world.query_one_mut::<&Missile>(id).is_ok() {
                // Nothing

            } else if world.query_one_mut::<&Line>(id).is_ok() {
                // Nothing

            } else if let Ok(res) = world.query_one_mut::<(&Asteroid, &Position, &Velocity)>(id) {
                let (&asteroid, &Position(pos), &Velocity(vel)) = res;

                // Split into smaller asteroids
                let smaller_asteroids = [PI / 4.0, -PI / 4.0]
                    .map(|a| vel.rotate(Vec2::from_angle(a)) * 2.0)
                    .into_iter()
                    .filter_map(|v| match asteroid {
                        Asteroid::Large => Some((Asteroid::Medium, v)),
                        Asteroid::Medium => Some((Asteroid::Small, v)),
                        Asteroid::Small => None,
                    })
                    .map(|(s, v)| entities::spawn_asteroid(pos, s, v));

                smaller_asteroids.for_each(|e| cmd.spawn(e));
                
                spawn_polygon_lines(id, world, cmd);

            } else if world.query_one_mut::<&Saucer>(id).is_ok() {
                // Nothing

            } else {
                panic!("Despawn event not handled!");
            }

            world.despawn(id).unwrap();
        });

        let curr_score = *score_num;

        if curr_score > prev_score {
            score_text.set(format_score_string(curr_score))
        }

        // Reward extra life
        let one_up = curr_score / SCORE_EXTRA_LIFE_THRESHOLD > prev_score / SCORE_EXTRA_LIFE_THRESHOLD;
        if  one_up && *lives_num < u8::MAX {
            *lives_num += 1;
            lives_text.set(format_lives_string(*lives_num));
            ctx.audio.play_sound(SoundName::AsteroidsOneUp);
        }

        cmd.run_on(world);
    }

    pub fn draw_wrapping_polygons(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Poly, &Position, &Rotation)>()
            .into_iter()
            .filter_map(|(poly, &Position(pos), &Rotation(rot))| match poly.is_visible {
                true => Some((poly, pos, rot)),
                false => None,
            })
            .for_each(|(poly, pos, rot)| {
                let r = poly.radius();

                poly.lines(rot)
                    .flat_map(|(p0, p1)| wrapping_positions(pos, r).map(move |o| (p0 + o, p1 + o)))
                    .for_each(|(p0, p1)| ctx.draw.line(p0, p1, 1.0, WHITE, None));
            });
    }

    pub fn draw_missiles(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Velocity)>()
            .with::<&Missile>()
            .into_iter()
            .flat_map(|(&Position(p0), &Velocity(vel))| {
                let offset = -vel.normalize() * MISSILE_TRAIL_LENGTH;
                all_positions(p0).map(|p| (p, p + offset))
            })
            .for_each(|(p0, p1)| ctx.draw.line(p0, p1, 1.0, WHITE, None));
    }

    pub fn draw_lines(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Line)>()
            .into_iter()
            .map(|(&Position(pos), &Line(p0, p1))| (pos + p0, pos + p1))
            .for_each(|(p0, p1)| ctx.draw.line(p0, p1, 1.0, WHITE, None));
    }
    
    pub fn _draw_hitboxes(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .flat_map(|(&Hitbox(.., circ), &Position(pos))| wrapping_circles(circ.offset(pos)))
            .for_each(|c| ctx.draw.circle_lines(c.point(), c.radius(), 1.0, RED, None));

        ctx.world 
            .query_mut::<&Position>()
            .with::<&Missile>()
            .into_iter()
            .for_each(|&Position(pos)| ctx.draw.circle(pos, 1.0, RED, None));
    }

    pub fn _draw_poly_bounds(ctx: &mut Context) {
        ctx.world   
            .query_mut::<(&Poly, &Position)>()
            .into_iter()
            .for_each(|(poly, &Position(pos))| ctx.draw.circle_lines(pos, poly.radius(), 1.0, GREEN, None));
    }

    pub fn _draw_wrapped_positions(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&Position>()
            .with::<&Hitbox>()
            .into_iter()
            .flat_map(|&Position(p0)| wrapped_positions(p0).map(move |p1| (p0, p1)))
            .for_each(|(p0, p1)| ctx.draw.line(p0, p1, 1.0, GREEN, None));
    }

    pub fn _debug(ctx: &mut Context) {
        let m_pos = crate::get_virtual_mouse();
        if is_key_pressed(KeyCode::Key1) {
            ctx.world.spawn(entities::spawn_saucer(Saucer::Large, m_pos));
        } else if is_key_pressed(KeyCode::Key2) {
            ctx.world.spawn(entities::spawn_saucer(Saucer::Small, m_pos));
        } else if is_mouse_button_pressed(macroquad::input::MouseButton::Left) {
            ctx.world.spawn(entities::spawn_missile(m_pos, 0.0));
        }
    }

    // Returns an iterator over all positions for object of given radius.
    // Wraps objects into 2 when partially offscreen either vertically or horizontally.
    // Wraps objects into 4 when partially offscreen in any corner.
    fn wrapping_positions(pos1: Vec2, radius: f32) -> impl Iterator<Item=Vec2> {
        let Vec2 { x, y } = pos1;
        let is_left = x - radius < PLAY_AREA.left();
        let is_right = x + radius > PLAY_AREA.right();
        let is_above = y - radius < PLAY_AREA.top();
        let is_below = y + radius > PLAY_AREA.bottom();

        let pos2 = match (is_left, is_right) {
            (true, false) => Some(pos1 + vec2(PLAY_AREA.w, 0.0)),
            (false, true) => Some(pos1 + vec2(-PLAY_AREA.w, 0.0)),
            _ => None,
        };

        let pos3 = match (is_above, is_below) {
            (true, false) => Some(pos1 + vec2(0.0, PLAY_AREA.h)),
            (false, true) => Some(pos1 + vec2(0.0, -PLAY_AREA.h)),
            _ => None,
        };

        let pos4 = match (is_left, is_right, is_above, is_below) {
            (true, false, true, false) => Some(pos1 + vec2(PLAY_AREA.w, PLAY_AREA.h)),
            (true, false, false, true) => Some(pos1 + vec2(PLAY_AREA.w, -PLAY_AREA.h)),
            (false, true, true, false) => Some(pos1 + vec2(-PLAY_AREA.w, PLAY_AREA.h)),
            (false, true, false, true) => Some(pos1 + vec2(-PLAY_AREA.w, -PLAY_AREA.h)),
            _ => None,
        };

        [Some(pos1), pos2, pos3, pos4].into_iter().filter_map(|e| e)
    }

    fn wrapping_circles(circ: Circle) -> impl Iterator<Item=Circle> {
        let r = circ.radius();
        wrapping_positions(circ.point(), r).map(move |p| Circle::new(p.x, p.y, r))
    }

    // Returns the other 3 positions wrapped around the screen, 
    // depending on the quadrant of given position.
    fn wrapped_positions(pos: Vec2) -> [Vec2; 3] {
        let center = PLAY_AREA.center();
        let is_left = pos.x < center.x;
        let is_above = pos.y < center.y;
        let dx = PLAY_AREA.w * if is_left { 1.0 } else { -1.0 };
        let dy = PLAY_AREA.h * if is_above { 1.0 } else { -1.0 };
        let pos2 = pos + vec2(dx, 0.0);
        let pos3 = pos + vec2(0.0, dy);
        let pos4 = pos + vec2(dx, dy);
        
        [pos2, pos3, pos4]
    }

    // Returns wrapped positions plus the original position for convenience
    fn all_positions(p0: Vec2) -> [Vec2; 4] {
        let [p1, p2, p3] = wrapped_positions(p0);
        [p0, p1, p2, p3]
    }

    // Iterator over the original circle and the other 3, wrapped around screen.
    fn wrapped_circles(circ: Circle) -> impl Iterator<Item=Circle> {
        let r = circ.radius();
        let others = wrapped_positions(circ.point()).map(|p| Circle::new(p.x, p.y, r));
        
        std::iter::once(circ).chain(others)
    }

    // Given a circle and an angle, return the position just outside the circle.
    fn pos_outside_hitbox(circ: Circle, angle: f32) -> Vec2 {
        let p0 = circ.point();
        let error_margin = 1.5;
        let p1 = Vec2::from_angle(angle) * (circ.radius() + error_margin);
        p0 + p1
    }
}