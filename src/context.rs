use hecs::{ World, CommandBuffer };
use crate::{
    draw::draw_buffer::DrawBuffer,
    shmup::definitions::{
        ShmupDefinitions,
        shmup_definitions,
    },
    assets::Assets,
    audio::Audio,
    particles::ParticleEmitter,
};

pub struct Context {
    pub shmup_definitions: ShmupDefinitions,        
    pub assets: Assets,
    pub world: World,
    pub menu_world: World,
    pub command_buffer: CommandBuffer,
    pub particle_emitter: ParticleEmitter,
    pub draw: DrawBuffer,
    pub audio: Audio,
}

impl Context {
    pub async fn new() -> Self {
        let assets = Assets::new().await;
        let draw = DrawBuffer::new(&assets);
        let audio = Audio::new(&assets);

        Self {
            shmup_definitions: shmup_definitions(),
            assets,
            world: World::new(),
            menu_world: World::new(),
            command_buffer: CommandBuffer::new(),
            particle_emitter: ParticleEmitter::new(),
            draw,
            audio,
        }
    }
    
    pub fn reset(mut self) -> Self {
        self.clear_menu_world();
        
        Self {
            world: World::new(),
            command_buffer: CommandBuffer::new(),
            ..self
        }
    }

    fn clear_menu_world(&mut self) {
        self.menu_world
            .query_mut::<&crate::pause_menu::PauseMenu>()
            .into_iter()
            .for_each(|(id, _)| self.command_buffer.despawn(id));

        self.command_buffer.run_on(&mut self.menu_world);
    }
}