mod emitter_definitions;
mod emitter_editor;

use macroquad::prelude::*;
use crate::{
	shmup_construction_kit::{
		emitter_editor::*,
	},
};

pub struct ShmupConstructionKit {
	emitter_editor: EmitterEditor,
}

impl ShmupConstructionKit {
	pub async fn new() -> Self {
		Self {
			emitter_editor: EmitterEditor::new(),
		}
	}
	
	pub fn update(&mut self) -> Option<&str> {
		self.emitter_editor.update();
		None
	}
}