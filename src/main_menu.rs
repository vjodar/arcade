use macroquad::{input::{KeyCode, get_last_key_pressed}, math::{Rect, Vec2, vec2}};
use crate::{
    SCREEN_RECT, 
    context::Context, 
    draw::{FontSize, TextBox}, 
    utils::rect,
    gui::systems as gui_systems,
};

const GRID_W: usize = 3;
const GRID_H: usize = 2;
const GRID_TOTAL: usize = GRID_W * GRID_H;
const MENU_AREA: Rect = rect(vec2(SCREEN_RECT.w, SCREEN_RECT.h * 0.80)).offset(SCREEN_RECT.center()).offset(vec2(0.0, 10.0));
const GRID_POSITIONS: [Vec2; GRID_TOTAL] = {
    let mut positions = [Vec2::ZERO; GRID_TOTAL];
    let inc_x = MENU_AREA.w / GRID_W as f32;
    let inc_y = MENU_AREA.h / GRID_H as f32;
    let start_x = MENU_AREA.x + inc_x * 0.5;
    let start_y = MENU_AREA.y + inc_y * 0.5;
    let mut i = 0;

    while i < GRID_TOTAL {
        let gx = (i % GRID_W) as f32;
        let gy = (i / GRID_W) as f32;
        let x = start_x + inc_x * gx;
        let y = start_y + inc_y * gy;
        positions[i] = vec2(x, y);
        i += 1;
    }

    positions 
};
const CARD_RECT: Rect = rect(vec2(62.0, 74.0));
const THUMBNAIL_OFFSET: Vec2 = vec2(0.0, -6.0);
const CARD_LABELS_THUMBNAILS: [[&'static str; 2]; GRID_TOTAL] = [
    ["Flappy Bird", "flappy_thumbnail"],
    ["Pong", "pong_thumbnail"],
    ["Asteroids", "asteroids_thumbnail"],
    ["Bejeweled", "bejeweled_thumbnail"],
    ["Breakout", "breakout_thumbnail"],
    ["Shmup", "shmup_thumbnail"],
];
const CARD_LABEL_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .align(vec2(0.5, 1.0))
    .padding(vec2(0.0, 2.0));
const TITLE_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .font_scale(2)
    .align(vec2(0.5, 0.0))
    .padding(vec2(0.0, 2.0));
const TITLE_TEXT_POS: Vec2 = vec2(SCREEN_RECT.center().x, 0.0);
const AUTHOR_TEXTBOX: TextBox = TITLE_TEXTBOX.font_size(FontSize::Small).font_scale(1);
const AUTHOR_TEXT_POS: Vec2 = vec2(TITLE_TEXT_POS.x, TITLE_TEXT_POS.y + 20.0);

pub struct MainMenu; 
impl MainMenu {	
    pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_text(ctx);
        entities::spawn_menu_cards(ctx);
        Self
    }

	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let Context { world, draw, .. } = ctx;
        gui_systems::press_ui_buttons(world);
        gui_systems::draw_ui_text(world, draw);
        gui_systems::highlight_mouseover_ui_rect(world, draw);
        systems::draw_card_thumbnails(world, draw);
        systems::handle_menu_card_mouse_press(world, &mut ctx.audio).or_else(menu_select)
	}
}

pub fn menu_select() -> Option<&'static str> {
    get_last_key_pressed().and_then(|k| match k {
        KeyCode::Key1 => Some("FlappyBird"),
        KeyCode::Key2 => Some("Pong"),
        KeyCode::Key3 => Some("Asteroids"),
        // KeyCode::Key4 => Some("Match3"),
        // KeyCode::Key5 => Some("Roguelike"),
        KeyCode::Q => Some("Bejeweled"),
        KeyCode::W => Some("Breakout"),
        KeyCode::E => Some("Shmup"),
        // KeyCode::A => Some("ParticleEditor"),
        // KeyCode::S => Some("ShmupConstructionKit"),
        _ => None,
    })
}

mod systems {
    use hecs::World;
    use crate::{
        audio::{Audio, SoundName},
        draw::draw_buffer::{DrawBuffer, Text}, 
        common::Position,
        gui::components::*,
    };
    use super::{THUMBNAIL_OFFSET, components::*};

    pub fn handle_menu_card_mouse_press(world: &mut World, audio: &mut Audio) -> Option<&'static str> {
        world 
            .query_mut::<(&mut UiButton, &UiText)>()
            .into_iter()
            .find_map(|(btn, UiText { text, .. })| match btn.is_pressed() {
                true => {
                    audio.play_sound(SoundName::GuiYes);
                    Some(text)
                },
                false => None,
            })
            .and_then(|label| match label {
                Text::Str("Flappy Bird") => Some("FlappyBird"),
                Text::Str(l) => Some(l),
                _ => None,
            })
    }

    pub fn draw_card_thumbnails(world: &mut World, draw: &mut DrawBuffer) {
        world 
            .query_mut::<(&Position, &Thumbnail)>()
            .into_iter()
            .for_each(|(&Position(pos), Thumbnail(spr))| draw.sprite(spr, pos + THUMBNAIL_OFFSET, None));
    }
}

mod components {
    use crate::draw::Sprite;

    pub struct Thumbnail(pub Sprite);
}

mod entities {
    use macroquad::math::Vec2;
    use crate::{
        common::Position, context::Context, draw::draw_buffer::Text, gui::{components::*, consts::GuiDrawLayers}, main_menu::{AUTHOR_TEXT_POS, AUTHOR_TEXTBOX},
    };
    use super::{
        GRID_POSITIONS, 
        CARD_LABELS_THUMBNAILS, 
        CARD_LABEL_TEXTBOX,
        CARD_RECT,
        TITLE_TEXT_POS, 
        TITLE_TEXTBOX,
        components::*,
    };

    pub fn spawn_menu_cards(ctx: &mut Context) {
        let menu_cards = GRID_POSITIONS
            .into_iter()
            .zip(CARD_LABELS_THUMBNAILS)
            .map(|(pos, [label_name, spr_name])| {
                (
                    UiButton::default(),
                    Position(pos),
                    UiText {
                        pos: Vec2::new(0.0, CARD_RECT.h * 0.5),
                        text_box: CARD_LABEL_TEXTBOX, 
                        text: Text::Str(label_name), 
                    },
                    UiRect(CARD_RECT, GuiDrawLayers::Button.order()),
                    HighlightOnMouseover,
                    Thumbnail(ctx.assets.get_sprite(spr_name))
                )
            });

        ctx.world.spawn_batch(menu_cards);
    }

    pub fn spawn_text(ctx: &mut Context) {
        let title_text = (
            Ui,
            Position(TITLE_TEXT_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: TITLE_TEXTBOX,
                text: Text::Str("Arcade52"),
            }
        );

        let author_text = (
            Ui,
            Position(AUTHOR_TEXT_POS),
            UiText {
                pos: Vec2::ZERO, 
                text_box: AUTHOR_TEXTBOX,
                text: Text::Str("TheRetroPaul"),
            },
        );

        ctx.world.spawn_batch([title_text, author_text]);
    }
}