use hecs::Entity;
use crate::{
    assets::Assets,
    shmup::definitions::ShmupDefinitions,
    shmup_construction_kit::*,
};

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

pub enum EditEnemyBaseState {
    SelectEnemyBase,
    EditSpriteId,
    EditHitbox,
    EditHealth,
    EditFinalExplosion,
    EditDyingExplosions,
    EditDeathScore,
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
    /// Insert another AI into current sequence. Will update loop indexes appropriately
    InsertAI(usize),
}

pub enum EditAiState {
	SelectAi,
    EditSpawnOffsetY,
	EditEnemySprite,
	EditSequence {
		sequence_i: usize,
		edit_substate: EditSequenceState,
	},
}

pub enum StampState {
    EnemyIndex,
    Position,
    Size,
    Scale,
    Sheer,
}

pub enum EditSelectionRectState {
    RectTopLeft(Vec2),
    RectBottomRight(Vec2, Vec2),
}

pub enum SelectState {
    EditSelectionRect(EditSelectionRectState),
    EditSelectedEnemies,
}

pub enum EditScheduleState {
    Scroll,
	Stamp(StampState, Vec<(Vec2, Vec2)>),
	Select(SelectState),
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
        preview_enemy: Entity,        
    },
	EditAi {
        current_ai_i: usize,
        enemy: Entity,
        spawn_pos: Vec2,
        movement_lines: Vec<(Vec2, Vec2)>,
        substate: EditAiState,
    },
    EditEnemyBases {
        substate: EditEnemyBaseState,
        current_enemy_i: usize,
        enemy: Entity,
    },
    EditEnemies {
        current_enemy_i: usize,
        enemy: Entity,
        movement_lines: Vec<(Vec2, Vec2)>,
    },
    EditSchedule {
		substate: EditScheduleState,
        scroll: f32,
        enemies: Vec<Entity>,
        stamp_grid: StampGrid,
        selected_ids: Vec<usize>,
    },
}

pub struct StampGrid {
    pub position: Vec2,
    pub size: [usize; 2],
    pub scale: Vec2,
    pub sheer: Vec2,
    pub array: Vec<Vec2>,
    pub enemy_i: usize,
    pub enemy_sprite: Sprite,
}

impl StampGrid {
    pub fn new(enemy_i: usize, defs: &ShmupDefinitions, assets: &Assets) -> Self {
		let (enemy_sprite, ..) = Enemy::new(0, Vec2::ZERO, defs, assets, 0);
		
        Self {
            position: SCREEN_RECT.center(),
            size: [1, 1],
            scale: vec2(20.0, 20.0),
            sheer: Vec2::ZERO,
            array: vec![Vec2::ZERO],
            enemy_i,
            enemy_sprite,
        }
    }
    
    pub fn rebuild(&mut self) {
        let [width, height] = self.size;
        self.array = std::iter::repeat(Vec2::ZERO).take(width * height).collect();
        
        // Apply transforms
        let (w, h) = (width as f32, height as f32);
        for y in 0..height {
            let y = y as f32;
            let x_sheer = self.sheer.x * ((h - y) / h);
            for x in 0..width {
                let x = x as f32;
                let y_sheer = self.sheer.y * ((w - x) / w);
                let sheer = vec2(x_sheer, y_sheer);
                let sheer = self.sheer - sheer; // offset to lock top left of grid in place
                let scale = self.scale * vec2(x, y);
                self.array[(y * w + x) as usize] += scale + sheer;
            }
        }
    }
    
    pub fn draw(&self, draw_buffer: &mut DrawBuffer) {
        let mut counter = 0;
        let mut draw_order = || {
            counter += 1;
            Some(DrawOrder(1, counter))
        };
        
        let sprite = &self.enemy_sprite;
        self.position_iter().for_each(|position| {
            draw_buffer.sprite(&sprite, position, draw_order());
            
            let Vec2 { x, y } = position - sprite.size() * 0.5;
            let [w, h] = sprite.size().to_array();
            draw_buffer.rect_lines(Rect::new(x, y, w, h), 2.0, LIME, draw_order());
        })
    }

    pub fn position_iter(&self) -> impl Iterator<Item=Vec2> + use<'_> {
        self.array.iter().map(|&offset| self.position + offset)
    }
    
    pub fn set_enemy_i(
        &mut self, 
        enemy_i: usize, 
        defs: &ShmupDefinitions, 
        assets: &Assets,
    ) {
		let (sprite, ..) = Enemy::new(enemy_i, Vec2::ZERO, defs, assets, 0);
        self.enemy_i = enemy_i;
        self.enemy_sprite = sprite;
    }
}