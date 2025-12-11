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

pub struct Asteroids {
    state: State,
    player_id: hecs::Entity,
}

impl Asteroids {
    pub fn new(ctx: &mut Context) -> Self {
        let player_id = entities::spawn_ship(ctx);
        entities::spawn_asteroid_wave(ctx);
        
        Self {
            state: State::Title,
            player_id,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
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
                systems::run_lifespans(ctx);
                systems::handle_missile_asteroid_collisions(ctx);
                systems::destroy_dead_asteroids(ctx);
                let player_killed = systems::handle_asteroid_ship_collisions(ctx, self.player_id);
                let player_won = systems::no_more_asteroids(ctx);
                
                systems::draw_polygons(ctx);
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
    use macroquad::math::Circle;
    pub use crate::{
        utils::Timer,
        common::{
            Position,
            Velocity,
        },
    };
    
    pub struct Missile;
    pub struct Rotation(pub f32);
    pub struct RadialVelocity(pub f32);
    pub struct Hitbox(pub Circle);
    pub struct BlasterCooldown(pub Timer);
    pub struct Lifespan(pub Timer);
    pub struct Health(pub i32);
    
    #[derive(Copy, Clone)]
    pub enum Asteroid {
        Large,
        Medium,
        Small,
    }
    
    pub struct DrawPoly {
        pub sides: u8,
        pub radius: f32,
    }
}

mod entities {
    use hecs::{ Entity, CommandBuffer };
    use macroquad::{
        rand,
        math::{ vec2, Vec2, Circle },
    };
    use crate::{ 
        Context, 
        utils::Timer,
    };
    use super::components::*;
    
    const MISSILE_SPEED: f32 = 200.0;
    const MIDDILE_LIFESPAN: f32 = 0.6;
    const BLASTER_COOLDOWN: f32 = 0.2;
    
    pub fn spawn_missile(cmd: &mut CommandBuffer, pos: Vec2, angle: f32) {
        let vx = angle.cos() * MISSILE_SPEED;
        let vy = angle.sin() * MISSILE_SPEED;
        let radius = 1.0;
        
        cmd.spawn(
            (
                Missile,
                Position(pos),
                Velocity(vec2(vx, vy)),
                Lifespan(Timer::new(MIDDILE_LIFESPAN, true)),
                Rotation(angle),
                Hitbox(Circle::new(0.0, 0.0, radius)),
                DrawPoly {
                    sides: 3,
                    radius,
                }
            )
        );
    }
    
    pub fn spawn_ship(ctx: &mut Context) -> Entity {
        let radius = 4.0;
        
        ctx.world.spawn(
            (
                Position(vec2(100.0, 100.0)),
                Velocity(Vec2::ZERO),
                Rotation(0.0),
                BlasterCooldown(Timer::new(BLASTER_COOLDOWN, true)),
                Hitbox(Circle::new(0.0, 0.0, radius)),
                DrawPoly {
                    sides: 3,
                    radius,
                },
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
            
            let vx = rand::gen_range(-1.0, 1.0);
            let vy = rand::gen_range(-1.0, 1.0);
            let vel = vec2(vx, vy).normalize() * 10.0;
            let radius = rand::gen_range(8.0, 12.0);
            let hitbox = Circle::new(0.0, 0.0, radius);
            
            (
                Asteroid::Large,
                Velocity(vel),
                Position(spawn_pos),
                Rotation(0.0),
                RadialVelocity(rand::gen_range(0.0, 6.0)),
                Hitbox(hitbox),
                Health(5),
                DrawPoly {
                    sides: rand::gen_range(5.0, 9.0) as u8,
                    radius,
                },
            )
        });
        
        ctx.world.spawn_batch(asteroids);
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
        utils::TimerResult,
        Context,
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
                    DrawPoly {
                        sides: rand::gen_range(5.0, 9.0) as u8,
                        radius,
                    },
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
                    DrawPoly {
                        sides: rand::gen_range(5.0, 9.0) as u8,
                        radius,
                    },
                )
            );
        }
    }
    
    pub fn handle_missile_asteroid_collisions(ctx: &mut Context) {
        let missiles: Vec<_> = ctx.world
            .query_mut::<(&Position, &Hitbox)>()
            .with::<&Missile>()
            .into_iter()
            .map(|(id, (Position(pos), Hitbox(circ)))| (id, circ.offset(*pos)))
            .collect();
            
        let query = ctx.world.query_mut::<(&Position, &Hitbox, &mut Health)>().with::<&Asteroid>();
        for (_, (Position(ref pos), Hitbox(ref circ), Health(ref mut hp))) in query {
            let a = circ.offset(*pos);
            if let Some((missile_id, _)) = missiles.iter().find(|(_, m)| a.overlaps(m)) {
                *hp -= 1;
                ctx.command_buffer.despawn(*missile_id);
            }
        }
    }
    
    pub fn run_lifespans(ctx: &mut Context) {
        let query = ctx.world.query_mut::<&mut Lifespan>();
        for (id, Lifespan(ref mut timer)) in query {
            if let TimerResult::Elapsed = timer.update() {
                ctx.command_buffer.despawn(id);
            }
        }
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
        !ctx.world
            .query_mut::<&Asteroid>()
            .into_iter()
            .any(|_| true)
    }
    
    pub fn draw_polygons(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&DrawPoly, &Position, &Rotation)>();
        for (_, (&DrawPoly { sides, radius }, &Position(pos), &Rotation(rot))) in query {
            ctx.draw.poly_lines(pos, sides, radius, rot, 1.5, WHITE, None);
        }
    }
    
    pub fn _draw_hitboxes(ctx: &mut Context) {
        for (_, (Hitbox(circ), &Position(pos))) in ctx.world.query_mut::<(&Hitbox, &Position)>() {
            let Circle { x, y, r } = circ.offset(pos);
            ctx.draw.circle_lines(vec2(x, y), r, 1.0, GREEN, None);
        }
    }
}