use std::cmp::Ordering;

use macroquad::prelude::{ 
    rand::gen_range, 
    Vec2, Rect,
    measure_text, TextDimensions,
};
use hecs::{ Entity, World, CommandBuffer };
use crate::{ 
    Context, 
    bejeweled::scoreboard::ScoreBoard, 
    draw::draw_buffer::Text,
};
use super::{
    components::*,
    grid::GridPosition,
};
pub use crate::gui::{entities::*, components::*, consts::GAMEOVER_UI_TEXTBOX};

pub fn spawn_piece(ctx: &mut Context, g_pos: GridPosition, piece_id: Option<usize>) -> Entity {
    let sprite_names = ctx.assets.get_sprite_names("bejeweled_pieces");        
    let id = piece_id.unwrap_or_else(|| gen_range(0, sprite_names.len()));
    let sprite = ctx.assets.get_sprite(sprite_names[id]);
    
    let piece = (
        PieceId(id),
        PieceState::Idle,
        Position(g_pos.into()),
        g_pos,
        sprite,
    );
    
    ctx.world.spawn(piece)
}

pub fn spawn_falling_piece(ctx: &mut Context, g_pos: GridPosition, piece_id: Option<usize>) -> Entity {
    let sprite_names = ctx.assets.get_sprite_names("bejeweled_pieces");        
    let id = piece_id.unwrap_or_else(|| gen_range(0, sprite_names.len()));
    let sprite = ctx.assets.get_sprite(sprite_names[id]);
    
    let piece = (
        PieceId(id),
        PieceState::Fall,
        Position(g_pos.above().into()),
        g_pos,
        Move { target: g_pos.into(), speed: 0.0 },
        sprite,
    );
    
    ctx.world.spawn(piece)
}

pub fn spawn_star_rays(cmd: &mut CommandBuffer, g_pos: GridPosition) {
    RAY_SIGNUMS
        .iter()
        .map(|&signum| match signum {
            [0.0, _] => (signum, RAY_THICKNESS.y, RAY_SHOOT_DURATION.y),
            [_, 0.0] => (signum, RAY_THICKNESS.x, RAY_SHOOT_DURATION.x),
            _ => unreachable!(),
        })
        .map(|(signum, ray_thickness, shoot_duration)| (
            Ray(g_pos.into(), g_pos.into(), ray_thickness),
            RayState::Shoot(Timer::new(shoot_duration, true)),
            Velocity(Vec2::from_array(signum) * RAY_MOVESPEED),
        ))
        .for_each(|ray| cmd.spawn(ray));
}

pub fn spawn_activator(cmd: &mut CommandBuffer, pos: Vec2, ray_vel: Vec2) {
    let Vec2 { x, y } = ray_vel;
    let target = match (x.total_cmp(&0.0_f32), y.total_cmp(&0.0_f32)) {
        (Ordering::Equal, Ordering::Less) => Vec2::new(pos.x, PLAY_AREA.top()),
        (Ordering::Equal, Ordering::Greater) => Vec2::new(pos.x, PLAY_AREA.bottom()),
        (Ordering::Less, Ordering::Equal) => Vec2::new(PLAY_AREA.left(), pos.y),
        (Ordering::Greater, Ordering::Equal) => Vec2::new(PLAY_AREA.right(), pos.y),
        _ => unreachable!(),
    };
    
    let activator = (
        Activator,
        Position(pos),
        Move { target, speed: ACTIVATOR_MOVESPEED },
    );
    
    cmd.spawn(activator);
}

pub fn spawn_adapt_missile(world: &mut World, g_pos: GridPosition, target_id: Entity) {
    let query = world.query_one_mut::<(&PieceId, &Position)>(target_id);
    let (&PieceId(target_pid), &Position(target_pos)) = query.unwrap();
    let targets = world
        .query_mut::<(Entity, &PieceId)>()
        .into_iter()
        .filter_map(|(id, &PieceId(pid))| match (target_id == id, target_pid == pid) {
            (false, true) => Some(id),
            _ => None,
        })
        .collect::<Vec<_>>();

    let adapt_missile = match world.query_one_mut::<&SpecialPiece>(target_id).ok() {
        None => AdaptMissile::Default,
        Some(SpecialPiece::Bomb {..}) => AdaptMissile::Bomb,
        Some(SpecialPiece::Star {..}) => AdaptMissile::Star,
        Some(SpecialPiece::Adapt {..}) => unreachable!(),
    };
    
    let missile = (
        adapt_missile,
        MissileTargets {
            current: Some(target_id),
            rest: targets,
        },
        Position(g_pos.into()),
        Move { target: target_pos, speed: ADAPT_MISSILE_SPEED },
        EmitterTimer(ADAPT_MISSILE_EMITTER_TIMER),
    );
    
    world.spawn(missile);
}
    
pub fn spawn_score_text(cmd: &mut CommandBuffer, score: &'static str, pos: Vec2) {
    let target = pos + SCORE_TEXT_MOVE_TARGET_OFFSET;
    
    let score_text = (
        Score {
            text: Text::Str(score),
            hang_timer: Timer::new(SCORE_TEXT_HANG_TIME, true),
        },
        SCORE_TEXT_BOX,
        Position(pos),
        Move { target, speed: SCORE_TEXT_MOVESPEED },
    );
    
    cmd.spawn(score_text);
}

pub fn spawn_text_bar(ctx: &mut Context, text: &'static str) {
    let w = PLAY_AREA.w;
    let center = PLAY_AREA.center();
    let rect = Rect::new(-1.0, center.y, w + 2.0, 0.0);
    let (font, font_size) = ctx.assets.get_font(TEXT_BAR_TEXT.font_size);
    let TextDimensions { width, .. } = measure_text(text, font, font_size, 1.0);
    let text_pos = Vec2::new(w + width * 0.5, center.y);
    
    let text_bar = (
        TextBarState::Spawn,
        TextBar { rect, text: Text::Str(text), pos: text_pos, width },
    );
    
    ctx.world.spawn(text_bar);
}

pub fn spawn_gameover_ui_entities(ctx: &mut Context, scoreboard: &ScoreBoard) {
    let levels_text = (
        Ui,
        Position(GAMEOVER_UI_LEVELS_TEXT_POS),
        UiText {
            pos: Vec2::ZERO,
            text_box: GAMEOVER_UI_TEXTBOX,
            text: Text::string(format!("Levels Completed: {}", scoreboard.levels_completed)),
        }
    );

    let score_text = (
        Ui,
        Position(GAMEOVER_UI_SCORE_TEXT_POS),
        UiText {
            pos: Vec2::ZERO,
            text_box: GAMEOVER_UI_TEXTBOX,
            text: scoreboard.score_text.clone(),
        },
    );

    ctx.world.spawn_batch([levels_text, score_text]);
}