use macroquad::prelude::*;
use crate::shmup_construction_kit::*;

pub enum EditEmitterEntryState {
	Select,
	EditId,
	EditPosition,
	EditStartTime,
}

pub enum EditPatternState {
    SelectPattern,
    EditEnemySprite,
	EditEmitterEntry {
		entry_i: usize,
		edit_emitter_entry_state: EditEmitterEntryState,
	}
}

pub enum EditEnemyState {
    SelectEnemy,
    EditSpriteId,
    EditAiId,
    EditHitbox,
}

pub enum EditScheduleState {
	Stamp(usize, Enemy, StampGrid),
	Select(Option<Rect>, Vec<usize>),
}

pub enum EditBulletSplitState {
    SelectSplit,
    EditCount,
    EditAngle,
    EditRadius,
    EditLength,
}

pub enum EditEmitterState {
    SelectEmitter,
    EditAim,
    EditShotCount,
    EditShotInterval,
    EditLoopInterval,
    EditSweepAngle,
    EditBulletSprite,
    EditBulletSpeed,
    EditBulletSplit(EditBulletSplitState),
    EditIsEnemy,
}

pub enum NewAction {
    Change,
    Insert,
}

pub enum EditActionState {
    SelectProperty,
    MovementDestination,
    MovementCurveHandle,
    MovementMovespeed,
    PauseDuration,
    FireBulletPatternIndex,
    LoopIndex,
    LoopCount,
}

pub enum EditSequenceState {
	SelectAction,
    NewAction(NewAction),
	EditAction(EditActionState),
}

pub enum EditAiState {
	SelectAi,
	EditEnemySprite,
	EditSequence {
		sequence_i: usize,
		edit_substate: EditSequenceState,
	},
}

pub enum State {
    SelectEditor,
    EditEmitters {
        substate: EditEmitterState,
        current_emitter_i: usize,
        emitter: Emitter,
    },
	EditBulletPatterns {
        substate: EditPatternState,
        current_pattern_i: usize,
        pattern: BulletPattern,
        preview_enemy: Enemy,        
    },
	EditAi {
        current_ai_i: usize,
        enemy: Enemy,
        spawn_pos: Vec2,
        movement_lines: Vec<(Vec2, Vec2)>,
        substate: EditAiState,
    },
    EditEnemies {
        substate: EditEnemyState,
        current_enemy_i: usize,
        enemy: Enemy,
    },
    EditSchedule {
		substate: EditScheduleState,
        scroll: f32,
        enemies: Vec<Enemy>,
    },
}

pub struct StampGrid {
    pub w: usize, 
    pub h: usize,    
    pub x_scale: f32,
    pub y_scale: f32,
    pub x_sheer: f32,
    pub y_sheer: f32,
    pub array: Vec<Vec2>,
}

impl StampGrid {
    pub fn new() -> Self {
        Self {
            w: 1, 
            h: 1,
            x_scale: 20.0,
            y_scale: 20.0,
            x_sheer: 0.0,
            y_sheer: 0.0,
            array: vec![Vec2::ZERO],
        }
    }
    
    pub fn rebuild(&mut self) {
        self.array = std::iter::repeat(Vec2::ZERO).take(self.w * self.h).collect();
        
        // Apply transforms
        let h = self.h as f32;
        let w = self.w as f32;
        for y in 0..self.h {
            let y = y as f32;
            let x_sheer = self.x_sheer * ((h - y) / h);
            for x in 0..self.w {
                let x = x as f32;
                let y_sheer = self.y_sheer * ((w - x) / w);
                let sheer = vec2(x_sheer, y_sheer);
                let sheer = sheer - vec2(self.x_sheer, self.y_sheer); // offset to lock top left in grid to mouse.
                let scale = vec2(self.x_scale * x, self.y_scale * y);
                self.array[(y * w + x) as usize] += scale + sheer;
            }
        }
    }
}