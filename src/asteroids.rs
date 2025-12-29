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
    damage: Vec<Entity>,
    despawn: HashSet<Entity>,
}

pub struct Asteroids {
    state: State,
    events: Events,
    player_id: hecs::Entity,
}

impl Asteroids {
    pub fn new(ctx: &mut Context) -> Self {
        let player_id = ctx.world.spawn(entities::spawn_ship());
        ctx.world.spawn_batch(entities::spawn_asteroid_wave());
        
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
                systems::flush_events(ctx, events);
                systems::handle_asteroid_ship_collisions(ctx, self.player_id, events);
                
                systems::draw_polygons(ctx);
                systems::draw_missiles(ctx);
                // systems::_draw_hitboxes(ctx);
                
                if systems::no_more_lives(ctx, self.player_id) || systems::no_more_asteroids(ctx) {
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
    use macroquad::{
        color::WHITE, 
        math::{Circle, Vec2}, 
        rand::gen_range as rnd,
    };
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
    pub struct Lives(pub u8);

    pub enum Missile {
        Player,
        // Ufo,
    }
    
    #[derive(Copy, Clone)]
    pub enum Asteroid {
        Large,
        Medium,
        Small,
    }

    impl Asteroid {
        pub fn radius(self) -> f32 {
            let r = rnd(18.0, 22.0);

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
    use hecs::Bundle;
    use macroquad::{
        rand::gen_range as rnd,
        math::{ vec2, Vec2, Circle },
    };
    use crate::{ 
        SCREEN_RECT, 
        utils::Timer,
    };
    use super::components::*;
    
    const MISSILE_SPEED: f32 = 200.0;
    const MISSILE_LIFESPAN: f32 = 0.6;
    const BLASTER_COOLDOWN: f32 = 0.2;
    const SHIP_POLY_POINTS: &[Vec2] = &[
        vec2(10.0, 0.0),
        vec2(-10.0, -5.0),
        vec2(-10.0, 5.0),
    ];
    const SHIP_START_LIVES: u8 = 5;
    
    pub fn spawn_missile(pos: Vec2, angle: f32) -> impl Bundle {
        let vx = angle.cos() * MISSILE_SPEED;
        let vy = angle.sin() * MISSILE_SPEED;
        let radius = 1.0;        
        
        (
            Missile::Player,
            Position(pos),
            Velocity(vec2(vx, vy)),
            Lifespan(Timer::new(MISSILE_LIFESPAN, true)),
            Rotation(angle),
            Hitbox(Circle::new(0.0, 0.0, radius)),                
        )
    }
    
    pub fn spawn_ship() -> impl Bundle {
        let radius = 4.0;
        
        (
            Position(SCREEN_RECT.center()),
            Velocity(Vec2::ZERO),
            Rotation(0.0),
            BlasterCooldown(Timer::new(BLASTER_COOLDOWN, true)),
            Hitbox(Circle::new(0.0, 0.0, radius)),
            Poly::new(SHIP_POLY_POINTS.iter().map(|&p| p)),
            Lives(SHIP_START_LIVES),
        )
    }
    
    pub fn spawn_asteroid_wave() -> impl IntoIterator<Item = impl Bundle + 'static> {
        (0..1).map(|_| {
            
            // Spawn asteroid on random edge of screen
            let rand_val = rnd(0.0, 200.0);
            let spawn_pos = match rnd(0.0, 4.0) as usize {
                0 => vec2(0.0, rand_val),
                1 => vec2(200.0, rand_val),
                2 => vec2(rand_val, 0.0),
                _ => vec2(rand_val, 200.0),
            };
            let dir = Vec2::from_angle(rnd(0.0, TAU));
            let speed = rnd(5.0, 10.0);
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
                0 => (rnd(0.9, 1.1) * a, rnd(0.5, 1.0) * radius),
                _ => (a, radius),
            })
            .map(|(a, r)| Vec2::from_angle(a) * r);

        (
            size,
            Velocity(vel),
            Position(pos),
            Rotation(0.0),
            RadialVelocity(rnd(0.0, 2.0)),
            Hitbox(hitbox),
            Poly::new(poly_points),
        )
    }
}

mod systems {
    use std::f32::consts::PI;
    use macroquad::{
        color::{GREEN, WHITE}, 
        input::{KeyCode, is_key_down}, 
        math::{Vec2, vec2},
        time::get_frame_time,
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
    const MAX_VEL: Vec2 = Vec2::splat(100.0);
    
    pub fn handle_asteroid_ship_collisions(ctx: &mut Context, player_id: Entity, events: &mut Events) {
        let asteroids: Vec<_> = ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .with::<&Asteroid>()
            .into_iter()
            .map(|(id, (Hitbox(circ), Position(pos)))| (id, circ.offset(*pos)))
            .collect();
            
        let query = ctx.world.query_one_mut::<(&Hitbox, &Position)>(player_id);
        let (Hitbox(circ), &Position(pos)) = query.unwrap();
        let ship = circ.offset(pos);
        
        if let Some(&(a_id, _)) = asteroids.iter().find(|(_, asteroid)| ship.overlaps(asteroid)) {
            events.damage.extend([a_id, player_id])
        }
    }
    
    pub fn handle_missile_asteroid_collisions(ctx: &mut Context, events: &mut Events) {
        let missiles: Vec<_> = ctx.world
            .query_mut::<(&Position, &Hitbox)>()
            .with::<&Missile>()
            .into_iter()
            .map(|(id, (Position(pos), Hitbox(circ)))| (id, circ.offset(*pos)))
            .collect();
            
        ctx.world
            .query_mut::<(&Position, &Hitbox)>()
            .with::<&Asteroid>()
            .into_iter()
            .map(|(id, (&Position(pos), Hitbox(circ)))| (id, circ.offset(pos)))
            .flat_map(|(a_id, a)| missiles.iter().map(move |&(m_id, m)| (m_id, m, a_id, a)))
            .for_each(|(m_id, m, a_id, a)| if m.overlaps(&a) {
                events.damage.push(a_id);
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
    
    // Fires ship blaster, updates blaster cooldown timer 
    pub fn update_ship_blasters(ctx: &mut Context, player_id: Entity) {
        let query = ctx.world.query_one_mut::<(&mut BlasterCooldown, &Position, &Rotation)>(player_id);
        let (BlasterCooldown(timer), &Position(pos), &Rotation(angle)) = query.unwrap();
        
        match timer.update() {
            TimerResult::Running => (),
            TimerResult::Elapsed => timer.stop(),
            TimerResult::Stopped => if is_key_down(KeyCode::Space) {                
                ctx.command_buffer.spawn(entities::spawn_missile(pos, angle));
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
    
    pub fn no_more_asteroids(ctx: &mut Context) -> bool {
        ctx.world
            .query_mut::<&Asteroid>()
            .into_iter()
            .next()
            .is_none()
    }

    pub fn no_more_lives(ctx: &mut Context, player_id: Entity) -> bool {
        let &Lives(remaining) = ctx.world 
            .query_one_mut::<&Lives>(player_id)
            .unwrap();

        remaining == 0
    }

    pub fn flush_events(ctx: &mut Context, events: &mut Events) {
        let world = &mut ctx.world;

        events.damage.drain(..).for_each(|id| {
            if let Ok(Lives(lives)) = world.query_one_mut::<&mut Lives>(id) {
                if *lives > 0 {
                    *lives -= 1;
                }

            } else if let Ok(_) = world.query_one_mut::<&Asteroid>(id) {
                events.despawn.insert(id);

            } else {
                panic!("Damage event not handled");
            }
        });

        events.despawn.drain().for_each(|id| {
            if world.query_one_mut::<&Missile>(id).is_ok() {
                // Nothing
            } else if let Ok(res) = world.query_one_mut::<(&Asteroid, &Position, &Velocity)>(id) {
                let (&asteroid, &Position(pos), &Velocity(vel)) = res;
                let spawn_iter = [PI / 4.0, -PI / 4.0]
                    .map(|a| vel.rotate(Vec2::from_angle(a)) * 2.0)
                    .into_iter()
                    .filter_map(|v| match asteroid {
                        Asteroid::Large => Some((Asteroid::Medium, v)),
                        Asteroid::Medium => Some((Asteroid::Small, v)),
                        Asteroid::Small => None,
                    })
                    .map(|(s, v)| entities::spawn_asteroid(pos, s, v));

                world.spawn_batch(spawn_iter);

            } else {
                panic!("Despawn event not handled!");
            }

            world.despawn(id).unwrap();
        });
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