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
                
                systems::draw_wrapping_polygons(ctx);
                systems::draw_missiles(ctx);
                // systems::_draw_hitboxes(ctx);
                systems::_draw_poly_bounds(ctx);
                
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
        math::{Circle, Rect, Vec2}, 
    };
    pub use crate::{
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
        points: Vec<Vec2>,
        bounds: Rect,
    }

    impl Poly {
        pub fn new(points_iter: impl Iterator<Item=Vec2>) -> Self {
            let mut points = points_iter.collect::<Vec<_>>();
            
            // bounding box will enclose polygon, not matter rotation.
            // width and height will be 2x farthest point
            let bounds = {
                let r = points.iter().fold(0.0, |r, e| e.abs().max_element().max(r));
                Rect::new(-r, -r, r * 2.0, r * 2.0)
            };
            
            points.push(*points.first().unwrap());

            Self { points, bounds }
        }

        pub fn bounds(&self) -> Rect {
            self.bounds 
        }

        pub fn lines(&self, rotation: f32) -> impl Iterator<Item=(Vec2, Vec2)> + use<'_> {
            let (s, c) = rotation.sin_cos();
            let translate = move |p: Vec2| Vec2::new(p.x * c - p.y * s, p.x * s + p.y * c);
            self.points.windows(2).map(move |w| (translate(w[0]), translate(w[1])))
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
    const MISSILE_RADIUS: f32 = 1.0;
    const MISSILE_LIFESPAN: f32 = 0.6;
    const BLASTER_COOLDOWN: f32 = 0.2;
    const SHIP_POLY_POINTS: &[Vec2] = &[
        vec2(6.0, 0.0),
        vec2(-6.0, -3.0),
        vec2(-3.0, 0.0),
        vec2(-6.0, 3.0),
    ];
    const SHIP_START_LIVES: u8 = 5;
    const SHIP_RADIUS: f32 = 5.0;
    
    pub fn spawn_missile(pos: Vec2, angle: f32) -> impl Bundle {
        (
            Missile::Player,
            Position(pos),
            Velocity(Vec2::from_angle(angle) * MISSILE_SPEED),
            Lifespan(Timer::new(MISSILE_LIFESPAN, true)),
            Rotation(angle),
            Hitbox(Circle::new(0.0, 0.0, MISSILE_RADIUS)),                
        )
    }
    
    pub fn spawn_ship() -> impl Bundle {        
        (
            Position(SCREEN_RECT.center()),
            Velocity(Vec2::ZERO),
            Rotation(0.0),
            BlasterCooldown(Timer::new(BLASTER_COOLDOWN, true)),
            Hitbox(Circle::new(0.0, 0.0, SHIP_RADIUS)),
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
                0 => (rnd(0.9, 1.1) * a, rnd(0.5, 0.8) * radius),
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
        Context, SCREEN_RECT, asteroids::Events, utils::TimerResult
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

    // Draw polygons. If any polygon is outside the bounds of the screen, draw a second polygon
    // at the opposite end of the screen to give illusion of 'wrapping' polygon around.
    pub fn draw_wrapping_polygons(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Poly, &Position, &Rotation)>()
            .into_iter()
            .for_each(|(_, (poly, &Position(pos1), &Rotation(rot)))| {
                let bounds = poly.bounds().offset(pos1);
                let is_left = bounds.left() < SCREEN_RECT.left();
                let is_right = bounds.right() > SCREEN_RECT.right();
                let is_above = bounds.top() < SCREEN_RECT.top();
                let is_below = bounds.bottom() > SCREEN_RECT.bottom();
                let (mut pos2, mut pos3, mut pos4) = (None, None, None);

                match (is_left, is_right, is_above, is_below) {
                    (false, false, false, false) => (),
                    (true, false, false, false) => { // left
                        pos2 = Some(pos1 + vec2(SCREEN_RECT.w, 0.0));
                    },
                    (false, true, false, false) => { // right
                        pos2 = Some(pos1 + vec2(-SCREEN_RECT.w, 0.0));
                    },
                    (false, false, true, false) => { // above
                        pos2 = Some(pos1 + vec2(0.0, SCREEN_RECT.h));
                    },
                    (false, false, false, true) =>{ // below
                        pos2 = Some(pos1 + vec2(0.0, -SCREEN_RECT.h));
                    },
                    (true, false, true, false) => { // left and above
                        pos2 = Some(pos1 + vec2(SCREEN_RECT.w, 0.0));
                        pos3 = Some(pos1 + vec2(0.0, SCREEN_RECT.h));
                        pos4 = Some(pos1 + SCREEN_RECT.size());
                    },
                    (true, false, false, true) => { // left and below 
                        pos2 = Some(pos1 + vec2(SCREEN_RECT.w, 0.0));
                        pos3 = Some(pos1 + vec2(0.0, -SCREEN_RECT.h));
                        pos4 = Some(pos1 + vec2(SCREEN_RECT.w, -SCREEN_RECT.h));
                    },
                    (false, true, true, false) => { // right and above
                        pos2 = Some(pos1 + vec2(-SCREEN_RECT.w, 0.0));
                        pos3 = Some(pos1 + vec2(0.0, SCREEN_RECT.h));
                        pos4 = Some(pos1 + vec2(-SCREEN_RECT.w, SCREEN_RECT.h));
                    },
                    (false, true, false, true) => { // right and below
                        pos2 = Some(pos1 + vec2(-SCREEN_RECT.w, 0.0));
                        pos3 = Some(pos1 + vec2(0.0, -SCREEN_RECT.h));
                        pos4 = Some(pos1 + vec2(-SCREEN_RECT.w, -SCREEN_RECT.h));
                    },
                    _ => unreachable!(),
                }
                
                poly.lines(rot)
                    .flat_map(|line| [Some(pos1), pos2, pos3, pos4].map(|off| (off, line)))
                    .filter_map(|(off, (p0, p1))| off.map(|p| (p0 + p, p1 + p)))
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
    
    pub fn _draw_hitboxes(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&Hitbox, &Position)>()
            .into_iter()
            .map(|(_, (Hitbox(circ), &Position(pos)))| circ.offset(pos))
            .for_each(|c| ctx.draw.circle_lines(c.point(), c.radius(), 1.0, GREEN, None));
    }

    pub fn _draw_poly_bounds(ctx: &mut Context) {
        ctx.world   
            .query_mut::<(&Poly, &Position)>()
            .into_iter()
            .for_each(|(_, (poly, &Position(pos)))| ctx.draw.rect_lines(poly.bounds().offset(pos), 1.0, GREEN, None));
    }
}