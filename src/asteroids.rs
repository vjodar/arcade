use macroquad::input::{
    is_key_pressed,
    KeyCode,
};
use crate::{
    Context,
};

enum State {
    Play,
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
            state: State::Play,
            player_id,
        }
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&str> {
        systems::update_ship_blasters(ctx, self.player_id);
        systems::apply_velocity(ctx);
        systems::apply_radial_velocity(ctx);
        systems::wrap_position(ctx);
        systems::steer_ship(ctx, self.player_id);
        systems::thrust_ship(ctx, self.player_id);
        systems::draw_polygons(ctx);       
        
        systems::_draw_hitboxes(ctx);
        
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
    
    pub struct Rotation(pub f32);
    pub struct RadialVelocity(pub f32);
    pub struct Hitbox(pub Circle);
    pub struct BlasterCooldown(pub Timer);
    
    pub struct DrawPoly {
        pub sides: u8,
        pub radius: f32,
    }
}

mod entities {
    use hecs::Entity;
    use macroquad::{
        rand,
        math::{ vec2, Vec2, Circle },
    };
    use crate::{ 
        Context, 
        utils::Timer,
    };
    use super::components::*;
    
    pub fn spawn_ship(ctx: &mut Context) -> Entity {
        ctx.world.spawn(
            (
                Position(vec2(100.0, 100.0)),
                Velocity(Vec2::ZERO),
                Rotation(0.0),
                BlasterCooldown(Timer::new(0.5, false)),
                DrawPoly {
                    sides: 3,
                    radius: 4.0,
                },
            )
        )
    }
    
    pub fn spawn_asteroid_wave(ctx: &mut Context) {        
        let asteroids = (0..10).map(|_| {
            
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
                Velocity(vel),
                Position(spawn_pos),
                Rotation(0.0),
                RadialVelocity(rand::gen_range(0.0, 6.0)),
                Hitbox(hitbox),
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
    use macroquad::prelude::*;
    use hecs::Entity;
    use crate::{
        utils::TimerResult,
        Context,
    };
    pub use crate::common::apply_velocity;
    use super::components::*;
    
    const STEER_SPEED: f32 = 5.0;
    const THRUST_FORCE: f32 = 50.0;
    const MAX_VEL_F32: f32 = 100.0;
    const MAX_VEL: Vec2 = Vec2 { x: MAX_VEL_F32, y: MAX_VEL_F32 };
    
    // Fires ship blaster, updates blaster cooldown timer 
    pub fn update_ship_blasters(ctx: &mut Context, player_id: Entity) {
        let query = ctx.world.query_one_mut::<(&mut BlasterCooldown, &Position, &Rotation)>(player_id);
        let (BlasterCooldown(ref mut timer), Position(pos), Rotation(angle)) = query.unwrap();
        
        match timer.update() {
            TimerResult::Running => (),
            TimerResult::Elapsed => timer.stop(),
            TimerResult::Stopped => if is_key_down(KeyCode::Space) {
                println!("fire!");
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
    
    pub fn draw_polygons(ctx: &mut Context) {
        let query = ctx.world.query_mut::<(&DrawPoly, &Position, &Rotation)>();
        for (_, (DrawPoly { sides, radius }, Position(pos), Rotation(rot))) in query {
            let [x, y] = pos.to_array();
            macroquad::shapes::draw_poly_lines(x, y, *sides, *radius, *rot, 1.0, WHITE, None);
        }
    }
    
    pub fn _draw_hitboxes(ctx: &mut Context) {
        for (_, (Hitbox(circ), Position(pos))) in ctx.world.query_mut::<(&Hitbox, &Position)>() {
            let Circle { x, y, r } = circ.offset(*pos);
            draw_circle_lines(x, y, r, 1.0, GREEN, None);
        }
    }
}