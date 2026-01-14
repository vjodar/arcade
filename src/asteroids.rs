use std::collections::HashSet;
use hecs::Entity;
use macroquad::input::{
    is_key_pressed,
    KeyCode,
};
use crate::{
    Context,
    SCREEN_RECT,
    draw::{TextBox, draw_buffer::Text},
};

enum State {
    Title,
    SetupLevel,
    Play,
    Gameover,
}

#[derive(Default)]
struct Events {
    damage: Vec<Entity>,
    despawn: HashSet<Entity>,
}

pub struct Asteroids {
    state: State,
    events: Events,
    player_id: hecs::Entity,
    waves_cleared_count: usize,
}

impl Asteroids {
    pub fn new(ctx: &mut Context) -> Self {
        let player_id = ctx.world.spawn(entities::spawn_ship());
        
        Self {
            state: State::Title,
            events: Events::default(),
            player_id,
            waves_cleared_count: 0,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let events = &mut self.events;
        let player_id = self.player_id;

        match &self.state {
            State::Title => {                
                if is_key_pressed(KeyCode::Space) {
                    self.state = State::SetupLevel;
                }
            }

            State::SetupLevel => {
                let asteroid_count = usize::min(2 + self.waves_cleared_count * 2, 12);
                ctx.world.spawn_batch(entities::spawn_asteroid_wave(asteroid_count));
                ctx.world.despawn(self.player_id).unwrap();
                self.player_id = ctx.world.spawn(entities::spawn_ship());
                self.state = State::Play;
            }
            
            State::Play => {
                systems::update_ship_blasters(ctx);
                systems::apply_velocity(ctx);
                systems::apply_radial_velocity(ctx);
                systems::apply_linear_damping(ctx);
                systems::wrap_position(ctx);
                systems::steer_ship(ctx, player_id);
                systems::thrust_ship(ctx, player_id);
                systems::run_lifespans(ctx, events);
                systems::handle_missile_collisions(ctx, events);
                systems::handle_hitbox_collisions(ctx, events);
                systems::run_shot_timers(ctx, player_id);
                systems::run_dead_ship_timer(ctx);
                systems::run_respawning_timer(ctx);
                systems::flush_events(ctx, events);

                systems::_debug(ctx);
                
                if systems::no_more_enemies(ctx) {
                    self.waves_cleared_count += 1;
                    self.state = State::SetupLevel;
                } else if systems::no_more_lives(ctx, player_id) {
                    self.state = State::Gameover;                    
                }
                
                ctx.command_buffer.run_on(&mut ctx.world);                
            },
            
            State::Gameover => {                
                if is_key_pressed(KeyCode::Space) {
                    return Some("Asteroids");
                }
            }
        }

        match &self.state {
            State::Title => {                
                ctx.draw.text(&TextBox::new(), &Text::Str("Asteroids"), SCREEN_RECT.center());
            },
            State::SetupLevel => (),
            State::Play => {
                systems::draw_wrapping_polygons(ctx);
                systems::draw_missiles(ctx);
                systems::draw_lines(ctx);
                // systems::_draw_hitboxes(ctx);
                // systems::_draw_poly_bounds(ctx);
            },
            State::Gameover => {                
                ctx.draw.text(&TextBox::new(), &Text::Str("Game Over!"), SCREEN_RECT.center());
            },
        }
        
        match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
    }
}

mod components {
    use macroquad::{ 
        math::{Circle, Vec2}, 
    };
    use crate::utils::{TimerBuilder, TimerResult};
    pub use crate::{
        utils::Timer,
        common::{
            Position,
            Velocity,
        },
    };

    const SHIP_DEAD_TIMER: Timer = TimerBuilder::new(1.0).build();
    const SHIP_RESPAWN_BLINK_TIMER: Timer = TimerBuilder::new(0.2).build();
    const SHIP_RESPAWN_BLINK_COUNT: u8 = 5;
    
    pub struct Missile;
    pub struct Rotation(pub f32);
    pub struct RadialVelocity(pub f32);
    pub struct Hitbox(pub bool, pub HitboxType, pub Circle);
    pub struct BlasterCooldown(pub Timer);
    pub struct Lifespan(pub Timer);
    pub struct Lives(pub u8);
    pub struct ShotTimer(pub Timer);
    pub struct Line(pub Vec2, pub Vec2);
    pub struct LinearDamping(pub f32);

    pub enum BlinkTimerResult {
        ToggleOn,
        ToggleOff,
        Complete,
        Running,
    }

    pub struct BlinkTimer {
        toggle_timer: Timer,
        blink_count: u8,
        is_on: bool,
        is_complete: bool,
    }

    impl BlinkTimer {
        pub fn new(toggle_timer: Timer, blink_count: u8) -> Self {
            assert!(blink_count > 0);

            Self {
                toggle_timer,
                blink_count,
                is_on: true,
                is_complete: false,
            }
        }

        pub fn update(&mut self) -> BlinkTimerResult {
            if self.is_complete { return BlinkTimerResult::Complete }

            match self.toggle_timer.update() {
                TimerResult::Elapsed => {
                    self.is_on = !self.is_on;
    
                    match self.is_on {
                        true => {
                            self.blink_count -= 1;
                            if self.blink_count == 0 {
                                self.is_complete = true;
                            }
                            
                            BlinkTimerResult::ToggleOn
                        }
                        false => BlinkTimerResult::ToggleOff,
                    }
                },
                _ => BlinkTimerResult::Running,
            }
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
        radius: f32,
    }

    impl Poly {
        pub fn new(points: &[Vec2], indicies: impl IntoIterator<Item=[usize; 2]>) -> Self {            
            // radius of bounding circle
            let radius = points.iter().fold(0.0, |r, e| e.abs().max_element().max(r));
            let lines = indicies.into_iter().map(|[i0, i1]| (points[i0], points[i1])).collect();

            Self { is_visible: true, lines, radius }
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
    use std::f32::consts::TAU;
    use hecs::Bundle;
    use macroquad::{
        rand::gen_range as rnd,
        math::{ vec2, Vec2, Circle },
    };
    use crate::{ 
        SCREEN_RECT, 
        utils::{Timer, TimerBuilder},
    };
    use super::components::*;
    
    const MISSILE_SPEED: f32 = 200.0;
    const MISSILE_LIFESPAN: f32 = 0.6;
    const SHIP_BLASTER_COOLDOWN: Timer = TimerBuilder::new(0.2).build();
    const SHIP_POLY_POINTS: &[Vec2] = &[
        vec2(6.0, 0.0),
        vec2(-6.0, -3.0),
        vec2(-3.0, 0.0),
        vec2(-6.0, 3.0),
    ];
    const SHIP_POLY_INDICIES: &[[usize; 2]] = &[
        [0, 1], [1, 2], [2, 3], [3, 0]
    ];
    const SHIP_START_LIVES: u8 = 5;
    pub const SHIP_START_ROTATION: f32 = f32::to_radians(-90.0);
    pub const SHIP_START_POSITION: Vec2 = Vec2 {
        x: SCREEN_RECT.x + SCREEN_RECT.w * 0.5,
        y: SCREEN_RECT.y + SCREEN_RECT.h * 0.5,
    };
    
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
            Rotation(SHIP_START_ROTATION),
            BlasterCooldown(SHIP_BLASTER_COOLDOWN),
            Hitbox(true, HitboxType::Ship, Circle::new(0.0, 0.0, poly.radius())),
            poly,
            Lives(SHIP_START_LIVES),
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
            let dir = Vec2::from_angle(rnd(0.0, TAU));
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
            .map(|i| i as f32 / point_count as f32 * TAU)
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

    const SAUCER_MOVESPEED: f32 = 6.0;
    const SAUCER_SPAWN_Y_MIN: f32 = SCREEN_RECT.top() + SCREEN_RECT.h * 0.2;
    const SAUCER_SPAWN_Y_MAX: f32 = SCREEN_RECT.top() + SCREEN_RECT.h * 0.8;
    const SAUCER_POLY_POINTS: &[Vec2] = &[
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
    const SAUCER_POLY_INDICIES: &[[usize; 2]] = &[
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
    const SAUCER_SHOT_TIMER: Timer = TimerBuilder::new(3.0).build();
    pub fn spawn_saucer(size: Saucer) -> impl Bundle {
        let (x, x_dir) = match rnd(0, 2) {
            0 => (SCREEN_RECT.left(), Vec2::X),
            _ => (SCREEN_RECT.right(), Vec2::NEG_X),
        };
        let vel = x_dir * SAUCER_MOVESPEED;
        let y = rnd(SAUCER_SPAWN_Y_MIN, SAUCER_SPAWN_Y_MAX);
        let poly_points = {
            let scale = match size {
                Saucer::Large => 2.0,
                Saucer::Small => 1.0,
            };
            
            SAUCER_POLY_POINTS.iter().map(move |&p| p * scale).collect::<Vec<_>>()
        };
        let polygon = Poly::new(&poly_points, SAUCER_POLY_INDICIES.iter().map(|&e| e));
        let hitbox = Circle::new(0.0, 0.0, polygon.radius());
        
        (
            size, 
            Position(vec2(x, y)),
            Velocity(vel),
            Hitbox(true, HitboxType::Saucer, hitbox),
            polygon, 
            Rotation(0.0),
            ShotTimer(SAUCER_SHOT_TIMER),
        )
    }

    const LINE_SPEED_RANGE: (f32, f32) = (50.0, 80.0);
    const LINE_LINEAR_DAMPING_RANGE: (f32, f32) = (0.5, 1.0);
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
            let lifespan = TimerBuilder::new(max + 1.0 - damping).build();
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
}

mod systems {
    use std::f32::consts::PI;
    use macroquad::{
        color::{GREEN, RED, WHITE}, 
        input::{KeyCode, is_key_down, is_key_pressed}, 
        math::{Circle, Vec2, vec2},
        time::get_frame_time,
    };
    use hecs::Entity;
    use crate::{
        Context, SCREEN_RECT, utils::{TimerResult}
    };
    pub use crate::common::apply_velocity;
    use super::{
        Events,
        entities,
        components::*,
    };
    
    const STEER_SPEED: f32 = 5.0;
    const THRUST_FORCE: f32 = 80.0;
    const MAX_VEL: Vec2 = Vec2::splat(100.0);

    fn active_hitbox(ent: (Entity, (&Hitbox, &Position))) -> Option<(Entity, HitboxType, Circle)> {
        let (id, (&Hitbox(is_active, typ, circ), &Position(pos))) = ent;
        match is_active {
            true => Some((id, typ, circ.offset(pos))),
            false => None,
        }
    }
    
    pub fn handle_hitbox_collisions(ctx: &mut Context, events: &mut Events) {
        let hitboxes = ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .filter_map(active_hitbox)
            .collect::<Vec<_>>();

        let to_damage = ctx.world
            .query_mut::<(&Hitbox, &Position)>()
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
            .query_mut::<&Position>()
            .with::<&Missile>()
            .into_iter()
            .map(|(id, &Position(pos))| (id, pos))
            .collect::<Vec<_>>();

        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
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
            .query_mut::<&mut Lifespan>()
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
            .map(|(_, (cooldown, position, hitbox, rotation, state))| {
                let (BlasterCooldown(timer), &Position(pos)) = (cooldown, position);
                let (&Hitbox(.., circ), &Rotation(rot)) = (hitbox, rotation);
                (timer, circ.offset(pos), rot, state)
            })
            .for_each(|(timer, circ, angle, state)| match (timer.update(), state) {
                (TimerResult::Elapsed, _) => timer.stop(),
                (TimerResult::Stopped, ShipState::Active) => if is_key_down(KeyCode::Space) {
                    let pos = pos_outside_hitbox(circ, angle);
                    ctx.command_buffer.spawn(entities::spawn_missile(pos, angle));
                    timer.restart();                
                },
                _ => (),
            });
    }
    
    pub fn steer_ship(ctx: &mut Context, player_id: Entity) {
        let steer_left = is_key_down(KeyCode::Left);
        let steer_right = is_key_down(KeyCode::Right);
        
        // If not steering at all or steering in both directions at the same time, early return.
        if !(steer_left ^ steer_right) { return }
        
        let query = ctx.world.query_one_mut::<&mut Rotation>(player_id);
        let Rotation(rot) = query.unwrap();
        
        *rot += match steer_left {
            true => -STEER_SPEED * get_frame_time(),
            false => STEER_SPEED * get_frame_time(),
        };
    }
    
    pub fn thrust_ship(ctx: &mut Context, player_id: Entity) {
        if !is_key_down(KeyCode::Up) { return }
        
        let query = ctx.world.query_one_mut::<(&Rotation, &mut Velocity)>(player_id);
        let (Rotation(ref rot), Velocity(ref mut vel)) = query.unwrap();
        
        let fx = THRUST_FORCE * rot.cos();
        let fy = THRUST_FORCE * rot.sin();
        *vel += vec2(fx, fy) * get_frame_time();
        *vel = vel.clamp(-MAX_VEL, MAX_VEL);
    }
    
    pub fn wrap_position(ctx: &mut Context) {
        ctx.world
            .query_mut::<&mut Position>()
            .into_iter()
            .for_each(|(_, Position(pos))| {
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
            .for_each(|(_, (Rotation(rot), &RadialVelocity(rv)))| *rot += rv * get_frame_time());
    }
    
    pub fn no_more_enemies(ctx: &mut Context) -> bool {
        let no_asteroids = ctx.world.query_mut::<&Asteroid>().into_iter().next().is_none();
        let no_saucers = ctx.world.query_mut::<&Saucer>().into_iter().next().is_none();
        return no_asteroids && no_saucers
    }

    pub fn no_more_lives(ctx: &mut Context, player_id: Entity) -> bool {
        let &Lives(remaining) = ctx.world 
            .query_one_mut::<&Lives>(player_id)
            .unwrap();

        remaining == 0
    }

    pub fn run_shot_timers(ctx: &mut Context, player_id: Entity) {
        let Context { world, command_buffer: cmd, .. } = ctx;         
        let &Position(ship_pos) = world.query_one_mut::<&Position>(player_id).unwrap();

        world
            .query_mut::<(&Position, &Hitbox, &mut ShotTimer)>()
            .into_iter()
            .filter_map(|(_, (&Position(pos), &Hitbox(.., circ), ShotTimer(timer)))| match timer.update() {
                TimerResult::Elapsed => Some(circ.offset(pos)),
                _ => None,
            })
            .for_each(|circ| {
                let angle = (ship_pos - circ.point()).to_angle();
                let pos = pos_outside_hitbox(circ, angle);
                cmd.spawn(entities::spawn_missile(pos, angle));
            });
    }

    pub fn apply_linear_damping(ctx: &mut Context) {
        let dt = get_frame_time();
        
        ctx.world 
            .query_mut::<(&mut Velocity, &LinearDamping)>()
            .into_iter()
            .for_each(|(_, (Velocity(vel), &LinearDamping(ld)))| *vel -= *vel * ld * dt);
    }

    pub fn run_dead_ship_timer(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&mut ShipState, &mut Position, &mut Rotation, &mut Velocity, &mut Poly)>()
            .into_iter()
            .for_each(|(_, (state, Position(pos), Rotation(rot), Velocity(vel), poly))| {
                if let ShipState::Dead(timer) = state {
                    match timer.update() {
                        TimerResult::Elapsed => {
                            state.to_respawning();
                            *pos = entities::SHIP_START_POSITION;
                            *rot = entities::SHIP_START_ROTATION;
                            *vel = Vec2::ZERO;
                            poly.is_visible = true;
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
            .for_each(|(_, (state, poly, hb))| if let ShipState::Respawning(blink_timer) = state {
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

    pub fn flush_events(ctx: &mut Context, events: &mut Events) {
        let Context { world, command_buffer: cmd, .. } = ctx;

        events.damage.drain(..).for_each(|id| {
            if let Ok(Lives(lives)) = world.query_one_mut::<&mut Lives>(id) {
                if *lives > 0 {
                    *lives -= 1;
                }

                let query = world.query_one_mut::<(&mut Poly, &mut ShipState, &mut Hitbox)>(id);
                let (poly, state, Hitbox(hitbox_active, ..)) = query.unwrap();
                state.to_dead();
                poly.is_visible = false;
                *hitbox_active = false;

                let query = world.query_one_mut::<(&Position, &Poly, &Rotation, &Velocity)>(id);
                let (&Position(pos), poly, &Rotation(rot), &Velocity(vel)) = query.unwrap();
                let lines = poly.lines(rot).map(|p| entities::spawn_line(pos, p, vel));
                lines.for_each(|e| cmd.spawn(e));

            } else if world.query_one_mut::<&Asteroid>(id).is_ok() {
                events.despawn.insert(id);

            } else if world.query_one_mut::<&Saucer>(id).is_ok() {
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
                
                // Spawn destruction particles
                let query = world.query_one_mut::<(&Poly, &Rotation)>(id);
                let (poly, &Rotation(rot)) = query.unwrap();
                let lines = poly.lines(rot).map(|p| entities::spawn_line(pos, p, vel));
            
                lines.for_each(|e| cmd.spawn(e));

            } else if world.query_one_mut::<&Saucer>(id).is_ok() {
                let query = world.query_one_mut::<(&Position, &Poly, &Rotation, &Velocity)>(id);
                let (&Position(pos), poly, &Rotation(rot), &Velocity(vel)) = query.unwrap();
                let lines = poly.lines(rot).map(|p| entities::spawn_line(pos, p, vel));
                lines.for_each(|e| cmd.spawn(e));

            } else {
                panic!("Despawn event not handled!");
            }

            world.despawn(id).unwrap();
        });

        cmd.run_on(world);
    }

    pub fn draw_wrapping_polygons(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Poly, &Position, &Rotation)>()
            .into_iter()
            .filter_map(|(_, (poly, &Position(pos), &Rotation(rot)))| match poly.is_visible {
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
            .query_mut::<&Position>()
            .with::<&Missile>()
            .into_iter()
            .for_each(|(_, &Position(pos))| ctx.draw.point(pos, WHITE, None));
    }

    pub fn draw_lines(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Line)>()
            .into_iter()
            .map(|(_, (&Position(pos), &Line(p0, p1)))| (pos + p0, pos + p1))
            .for_each(|(p0, p1)| ctx.draw.line(p0, p1, 1.0, WHITE, None));
    }
    
    pub fn _draw_hitboxes(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .flat_map(|(_, (&Hitbox(.., circ), &Position(pos)))| wrapping_circles(circ.offset(pos)))
            .for_each(|c| ctx.draw.circle_lines(c.point(), c.radius(), 1.0, RED, None));
    }

    pub fn _draw_poly_bounds(ctx: &mut Context) {
        ctx.world   
            .query_mut::<(&Poly, &Position)>()
            .into_iter()
            .for_each(|(_, (poly, &Position(pos)))| ctx.draw.circle_lines(pos, poly.radius(), 1.0, GREEN, None));
    }

    pub fn _debug(ctx: &mut Context) {
        if is_key_pressed(KeyCode::Key1) {
            ctx.world.spawn(entities::spawn_saucer(Saucer::Large));
        } else if is_key_pressed(KeyCode::Key2) {
            ctx.world.spawn(entities::spawn_saucer(Saucer::Small));
        }
    }

    // Returns an iterator over all positions for object of given radius.
    // Wraps objects into 2 when partially offscreen either vertically or horizontally.
    // Wraps objects into 4 when partially offscreen in any corner.
    fn wrapping_positions(pos1: Vec2, radius: f32) -> impl Iterator<Item=Vec2> {
        let Vec2 { x, y } = pos1;
        let is_left = x - radius < SCREEN_RECT.left();
        let is_right = x + radius > SCREEN_RECT.right();
        let is_above = y - radius < SCREEN_RECT.top();
        let is_below = y + radius > SCREEN_RECT.bottom();

        let pos2 = match (is_left, is_right) {
            (true, false) => Some(pos1 + vec2(SCREEN_RECT.w, 0.0)),
            (false, true) => Some(pos1 + vec2(-SCREEN_RECT.w, 0.0)),
            _ => None,
        };

        let pos3 = match (is_above, is_below) {
            (true, false) => Some(pos1 + vec2(0.0, SCREEN_RECT.h)),
            (false, true) => Some(pos1 + vec2(0.0, -SCREEN_RECT.h)),
            _ => None,
        };

        let pos4 = match (is_left, is_right, is_above, is_below) {
            (true, false, true, false) => Some(pos1 + vec2(SCREEN_RECT.w, SCREEN_RECT.h)),
            (true, false, false, true) => Some(pos1 + vec2(SCREEN_RECT.w, -SCREEN_RECT.h)),
            (false, true, true, false) => Some(pos1 + vec2(-SCREEN_RECT.w, SCREEN_RECT.h)),
            (false, true, false, true) => Some(pos1 + vec2(-SCREEN_RECT.w, -SCREEN_RECT.h)),
            _ => None,
        };

        [Some(pos1), pos2, pos3, pos4].into_iter().filter_map(|e| e)
    }

    fn wrapping_circles(circ: Circle) -> impl Iterator<Item=Circle> {
        let r = circ.radius();
        wrapping_positions(circ.point(), r).map(move |p| Circle::new(p.x, p.y, r))
    }

    // Given a circle and an angle, return the position just outside the circle.
    fn pos_outside_hitbox(circ: Circle, angle: f32) -> Vec2 {
        let p0 = circ.point();
        let p1 = Vec2::from_angle(angle) * circ.radius();
        let error_margin = 0.1;
        p0 + p1 + error_margin
    }
}