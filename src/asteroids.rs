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
    Play,
    Gameover,
}

#[derive(Default)]
struct Events {
    despawn: HashSet<Entity>,
}

pub struct Asteroids {
    state: State,
    events: Events,
    player_id: hecs::Entity,
}

impl Asteroids {
    pub fn new(ctx: &mut Context) -> Self {
        let player_id = entities::spawn_ship(ctx);
        entities::spawn_asteroid_wave(ctx);
        
        Self {
            state: State::Title,
            events: Events::default(),
            player_id,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let events = &mut self.events;

        match self.state {
            State::Title => {
                ctx.draw.text(&TextBox::new(), &Text::Str("Asteroids"), SCREEN_RECT.center());
                
                if is_key_pressed(KeyCode::Space) {
                    self.state = State::Play;
                }
            }
            
            State::Play => {
                systems::update_ship_blasters(ctx, self.player_id);
                systems::apply_velocity(ctx);
                systems::apply_radial_velocity(ctx);
                systems::wrap_position(ctx);
                systems::steer_ship(ctx, self.player_id);
                systems::thrust_ship(ctx, self.player_id);
                systems::run_lifespans(ctx, events);
                systems::handle_missile_asteroid_collisions(ctx, events);
                systems::destroy_dead_asteroids(ctx);
                systems::flush_despawn_events(ctx, events);
                let player_killed = systems::handle_asteroid_ship_collisions(ctx, self.player_id);
                let player_won = systems::no_more_asteroids(ctx);
                
                systems::draw_polygons(ctx);
                systems::draw_missiles(ctx);
                // systems::_draw_hitboxes(ctx);
                
                if player_killed || player_won {
                    self.state = State::Gameover;                    
                }
                
                ctx.command_buffer.run_on(&mut ctx.world);                
            },
            
            State::Gameover => {
                ctx.draw.text(&TextBox::new(), &Text::Str("Game Over!"), SCREEN_RECT.center());
                
                if is_key_pressed(KeyCode::Space) {
                    return Some("Asteroids");
                }
            }
        }
        
        match is_key_pressed(KeyCode::Backspace) {
			true => Some("MainMenu"),
            false => None,
		}
    }
}

mod components {
    use macroquad::{color::WHITE, math::{Circle, Vec2}, rand};
    pub use crate::{
        draw::draw_buffer::DrawBuffer,
        utils::Timer,
        common::{
            Position,
            Velocity,
        },
    };
    
    pub struct Rotation(pub f32);
    pub struct RadialVelocity(pub f32);
    pub struct Hitbox(pub Circle);
    pub struct BlasterCooldown(pub Timer);
    pub struct Lifespan(pub Timer);
    pub struct Health(pub i32);

    pub enum Missile {
        Player,
        Ufo,
    }
    
    #[derive(Copy, Clone)]
    pub enum Asteroid {
        Large,
        Medium,
        Small,
    }

    impl Asteroid {
        pub fn radius(self) -> f32 {
            let r = rand::gen_range(18.0, 22.0);

            match self {
                Self::Large => r,
                Self::Medium => r * 0.6,
                Self::Small => r * 0.36,
            }
        }
    }

    #[derive(Default)]
    pub struct Poly {
        // lines: [Option<(Vec2, Vec2)>; Self::MAX_LINE_COUNT],
        points: Vec<Vec2>,
    }

    impl Poly {
        pub fn new(points_iter: impl Iterator<Item=Vec2>) -> Self {
            let mut points = points_iter.collect::<Vec<_>>();
            points.push(*points.first().unwrap());
            
            Self { points }
        }

        pub fn draw(&self, draw_buffer: &mut DrawBuffer, position: Vec2, rotation: f32) {
            let (s, c) = rotation.sin_cos();
            let translate = |p: Vec2| Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c) + position;

            self.points
                .windows(2)
                .map(|w| (translate(w[0]), translate(w[1])))
                .for_each(|(p0, p1)| draw_buffer.line(p0, p1, 1.0, WHITE, None));
        }
    }
}

mod entities {
    use std::f32::consts::TAU;

    use hecs::{ Entity, CommandBuffer };
    use macroquad::{
        rand,
        math::{ vec2, Vec2, Circle },
    };
    use crate::{ 
        Context, SCREEN_RECT, utils::Timer
    };
    use super::components::*;
    
    const MISSILE_SPEED: f32 = 200.0;
    const MISSILE_LIFESPAN: f32 = 0.6;
    const BLASTER_COOLDOWN: f32 = 0.2;
    const SHIP_POLY_LINES: &[Vec2] = &[
        vec2(10.0, 0.0),
        vec2(-10.0, -5.0),
        vec2(-10.0, 5.0),
    ];
    
    pub fn spawn_missile(cmd: &mut CommandBuffer, pos: Vec2, angle: f32) {
        let vx = angle.cos() * MISSILE_SPEED;
        let vy = angle.sin() * MISSILE_SPEED;
        let radius = 1.0;
        
        cmd.spawn(
            (
                Missile::Player,
                Position(pos),
                Velocity(vec2(vx, vy)),
                Lifespan(Timer::new(MISSILE_LIFESPAN, true)),
                Rotation(angle),
                Hitbox(Circle::new(0.0, 0.0, radius)),                
            )
        );
    }
    
    pub fn spawn_ship(ctx: &mut Context) -> Entity {
        let radius = 4.0;
        
        ctx.world.spawn(
            (
                Position(SCREEN_RECT.center()),
                Velocity(Vec2::ZERO),
                Rotation(0.0),
                BlasterCooldown(Timer::new(BLASTER_COOLDOWN, true)),
                Hitbox(Circle::new(0.0, 0.0, radius)),
                Poly::new(SHIP_POLY_LINES.iter().map(|&p| p)),
            )
        )
    }
    
    pub fn spawn_asteroid_wave(ctx: &mut Context) {        
        let asteroids = (0..1).map(|_| {
            
            // Spawn asteroid on random edge of screen
            let rand_val = rand::gen_range(0.0, 200.0);
            let spawn_pos = match rand::gen_range(0.0, 4.0) as usize {
                0 => vec2(0.0, rand_val),
                1 => vec2(200.0, rand_val),
                2 => vec2(rand_val, 0.0),
                _ => vec2(rand_val, 200.0),
            };
            
            spawn_asteroid(spawn_pos, Asteroid::Large)
        });
        
        ctx.world.spawn_batch(asteroids);
    }

    const ASTEROID_MOVESPEED_MIN: f32 = 5.0;
    const ASTEROID_MOVESPEED_MAX: f32 = 10.0;
    pub fn spawn_asteroid(pos: Vec2, size: Asteroid) -> impl hecs::Bundle {
        let dir = Vec2::from_angle(rand::gen_range(0.0, TAU));
        let speed = rand::gen_range(ASTEROID_MOVESPEED_MIN, ASTEROID_MOVESPEED_MAX);
        let vel = speed * dir;
        let radius = size.radius();
        let hitbox = Circle::new(0.0, 0.0, radius);

        let point_count = 10;
        let poly_points = (0..point_count)
            .map(|i| i as f32 / point_count as f32 * TAU)
            .map(|a| {
                let r = match rand::gen_range(0, 4) {
                    0 => rand::gen_range(0.5, 1.0) * radius,
                    _ => radius,
                };
                Vec2::from_angle(a) * r
            });

        (
            size,
            Velocity(vel),
            Position(pos),
            Rotation(0.0),
            RadialVelocity(rand::gen_range(0.0, 2.0)),
            Hitbox(hitbox),
            Poly::new(poly_points),
        )
    }
}

mod systems {
    use macroquad::{
        color::{GREEN, WHITE}, 
        input::{KeyCode, is_key_down}, 
        math::{Circle, Vec2, vec2}, 
        rand, time::get_frame_time,
    };
    use hecs::Entity;
    use crate::{
        Context, asteroids::Events, utils::TimerResult
    };
    pub use crate::common::apply_velocity;
    use super::{
        entities,
        components::*,
    };
    
    const STEER_SPEED: f32 = 5.0;
    const THRUST_FORCE: f32 = 50.0;
    const MAX_VEL_F32: f32 = 100.0;
    const MAX_VEL: Vec2 = Vec2 { x: MAX_VEL_F32, y: MAX_VEL_F32 };
    const SHIP_COLLISION_DAMAGE: i32 = 5;
    
    pub fn handle_asteroid_ship_collisions(ctx: &mut Context, player_id: Entity) -> bool {
        let asteroids: Vec<_> = ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .with::<&Asteroid>()
            .into_iter()
            .map(|(id, (Hitbox(circ), Position(pos)))| (id, circ.offset(*pos)))
            .collect();
            
        let query = ctx.world.query_one_mut::<(&Hitbox, &Position)>(player_id);
        let (Hitbox(ref circ), Position(ref pos)) = query.unwrap();
        let ship = circ.offset(*pos);
        
        match asteroids.iter().find(|(_, asteroid)| ship.overlaps(asteroid)) {
            Some((a_id, _)) => {
                let Health(ref mut hp) = ctx.world.query_one_mut::<&mut Health>(*a_id).unwrap();
                *hp -= SHIP_COLLISION_DAMAGE;
                true
            }
            None => false,
        }
    }
    
    pub fn destroy_dead_asteroids(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&Health, &Asteroid, &Velocity, &Position, &Hitbox)>();
        for (id, (Health(hp), size, Velocity(vel), Position(pos), Hitbox(Circle { r, .. }))) in query {
            if *hp > 0 { continue }
            
            ctx.command_buffer.despawn(id);
            
            let (size, hp) = match size {
                Asteroid::Large => (Asteroid::Medium, 3),
                Asteroid::Medium => (Asteroid::Small, 1),
                Asteroid::Small => continue,
            };
            
            let radius = r * 0.6;
            let hitbox = Circle::new(0.0, 0.0, radius);
            
            ctx.command_buffer.spawn(
                (
                    size,
                    Velocity(*vel * 2.0 + vel.perp()),
                    Position(*pos),
                    Rotation(0.0),
                    RadialVelocity(rand::gen_range(0.0, 6.0)),
                    Hitbox(hitbox),
                    Health(hp),
                    // DrawPoly {
                    //     sides: rand::gen_range(5.0, 9.0) as u8,
                    //     radius,
                    // },
                )
            );
            
            ctx.command_buffer.spawn(
                (
                    size,
                    Velocity(*vel * 2.0 - vel.perp()),
                    Position(*pos),
                    Rotation(0.0),
                    RadialVelocity(rand::gen_range(0.0, 6.0)),
                    Hitbox(hitbox),
                    Health(hp),
                    // DrawPoly {
                    //     sides: rand::gen_range(5.0, 9.0) as u8,
                    //     radius,
                    // },
                )
            );
        }
    }
    
    pub fn handle_missile_asteroid_collisions(ctx: &mut Context, events: &mut Events) {
        let missiles: Vec<_> = ctx.world
            .query_mut::<(&Position, &Hitbox)>()
            .with::<&Missile>()
            .into_iter()
            .map(|(id, (Position(pos), Hitbox(circ)))| (id, circ.offset(*pos)))
            .collect();
            
        let to_despawn = ctx.world
            .query_mut::<(&Position, &Hitbox)>()
            .with::<&Asteroid>()
            .into_iter()
            .map(|(id, (&Position(pos), Hitbox(circ)))| (id, circ.offset(pos)))
            .flat_map(|(a_id, a)| missiles.iter().map(move |&(m_id, m)| (m_id, m, a_id, a)))
            .filter_map(|(m_id, m, a_id, a)| match m.overlaps(&a) {
                true => Some([m_id, a_id]),
                false => None,
            })
            .flatten();

        events.despawn.extend(to_despawn);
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
    
    // Fires ship blaster, updates blaster cooldown timer 
    pub fn update_ship_blasters(ctx: &mut Context, player_id: Entity) {
        let query = ctx.world.query_one_mut::<(&mut BlasterCooldown, &Position, &Rotation)>(player_id);
        let (BlasterCooldown(ref mut timer), Position(pos), Rotation(angle)) = query.unwrap();
        
        match timer.update() {
            TimerResult::Running => (),
            TimerResult::Elapsed => timer.stop(),
            TimerResult::Stopped => if is_key_down(KeyCode::Space) {                
                entities::spawn_missile(&mut ctx.command_buffer, *pos, *angle);
                timer.restart();                
            },
        }
    }
    
    pub fn steer_ship(ctx: &mut Context, player_id: Entity) {
        let steer_left = is_key_down(KeyCode::Left);
        let steer_right = is_key_down(KeyCode::Right);
        
        // If not steering at all or steering in both directions at the same time, early return.
        if !(steer_left ^ steer_right) { return }
        
        let query = ctx.world.query_one_mut::<&mut Rotation>(player_id);
        let Rotation(ref mut rot) = query.unwrap();
        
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
        let query = ctx.world.query_mut::<&mut Position>();
        for (_, Position(ref mut pos)) in query {
            if pos.x > 200.0 { pos.x = 0.0 };            
            if pos.x < 0.0 { pos.x = 200.0 };            
            if pos.y > 200.0 { pos.y = 0.0 };
            if pos.y < 0.0 { pos.y = 200.0 };            
        }
    }
    
    pub fn apply_radial_velocity(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&mut Rotation, &RadialVelocity)>();
        for (_, (Rotation(ref mut rot), RadialVelocity(rv))) in query {
            *rot += rv * get_frame_time();
        }
    }
    
    pub fn no_more_asteroids(ctx: &mut Context) -> bool {
        ctx.world
            .query_mut::<&Asteroid>()
            .into_iter()
            .next()
            .is_none()
    }

    pub fn flush_despawn_events(ctx: &mut Context, events: &mut Events) {
        events.despawn.drain().for_each(|id| {
            if ctx.world.query_one_mut::<&Missile>(id).is_ok() { return }

            if let Ok(result) = ctx.world.query_one_mut::<(&Asteroid, &Position, &Velocity)>(id) {
                let (&asteroid, &Position(pos), &Velocity(vel)) = result;
                
                match asteroid {
                    Asteroid::Large => todo!(),
                    Asteroid::Medium => todo!(),
                    Asteroid::Small => todo!(),
                }

                return;
            }
        })
    }

    pub fn draw_polygons(ctx: &mut Context) {
        let draw = &mut ctx.draw;

        ctx.world 
            .query_mut::<(&Poly, &Position, &Rotation)>()
            .into_iter()
            .for_each(|(_, (poly, &Position(pos), &Rotation(rot)))| poly.draw(draw, pos, rot));
    }

    pub fn draw_missiles(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&Position>()
            .with::<&Missile>()
            .into_iter()
            .for_each(|(_, &Position(pos))| ctx.draw.point(pos, WHITE, None));
    }
    
    pub fn _draw_hitboxes(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .map(|(_, (Hitbox(circ), &Position(pos)))| circ.offset(pos))
            .for_each(|c| ctx.draw.circle_lines(c.point(), c.radius(), 1.0, GREEN, None));
    }
}