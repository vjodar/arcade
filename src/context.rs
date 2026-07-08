use hecs::{ World, CommandBuffer };
use crate::{
    draw::draw_buffer::DrawBuffer,
    shmup::definitions::{
        ShmupDefinitions,
        shmup_definitions,
    },
    assets::Assets,
    particles::ParticleEmitter,
};

pub struct Context {
    pub shmup_definitions: ShmupDefinitions,        
    pub assets: Assets,
    pub world: World,
    pub command_buffer: CommandBuffer,
    pub particle_emitter: ParticleEmitter,
    pub draw: DrawBuffer,
}

impl Context {
    pub async fn new() -> Self {
        let assets = Assets::new().await;
        let draw = DrawBuffer::new(&assets);

        Self {
            shmup_definitions: shmup_definitions(),
            assets,
            world: World::new(),
            command_buffer: CommandBuffer::new(),
            particle_emitter: ParticleEmitter::new(),
            draw,
        }
    }
    
    pub fn reset(self) -> Self {
        Self {
            world: World::new(),
            command_buffer: CommandBuffer::new(),
            draw: self.draw,
            shmup_definitions: self.shmup_definitions,
            assets: self.assets,
            particle_emitter: self.particle_emitter,
        }
    }
}