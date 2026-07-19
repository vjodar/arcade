use macroquad::{input::{KeyCode, get_last_key_pressed}, math::{Rect, Vec2, vec2}};
use crate::{SCREEN_RECT, context::Context, draw::{FontSize, TextBox}, utils::rect};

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

pub struct MainMenu; 
impl MainMenu {	
    pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_title_text(ctx);
        entities::spawn_menu_cards(ctx);
        Self
    }

	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {        
        // systems::_draw_menu_card_rects(ctx);
        systems::draw_menu_card_text(ctx);
        systems::draw_card_thumbnails(ctx);
        systems::highlight_mouseover_card(ctx); 
        systems::handle_menu_card_mouse_press(ctx).or_else(menu_select)
	}
}

pub fn menu_select() -> Option<&'static str> {
    get_last_key_pressed().and_then(|k| match k {
        KeyCode::Key1 => Some("FlappyBird"),
        KeyCode::Key2 => Some("Pong"),
        KeyCode::Key3 => Some("Asteroids"),
        KeyCode::Key4 => Some("Match3"),
        KeyCode::Key5 => Some("Roguelike"),
        KeyCode::Q => Some("Bejeweled"),
        KeyCode::W => Some("Breakout"),
        KeyCode::E => Some("Shmup"),
        KeyCode::A => Some("ParticleEditor"),
        KeyCode::S => Some("ShmupConstructionKit"),
        _ => None,
    })
}

mod systems {
    use macroquad::{color::WHITE, input::{MouseButton, is_mouse_button_pressed}};
    use crate::{
        context::Context, 
        draw::draw_buffer::Text, 
        get_virtual_mouse,
        utils::rect_outline,
    };
    use super::{CARD_RECT, THUMBNAIL_OFFSET, components::*};

    pub fn handle_menu_card_mouse_press(ctx: &mut Context) -> Option<&'static str> {
        if is_mouse_button_pressed(MouseButton::Left) == false { return None }
        let mouse = get_virtual_mouse();

        ctx.world 
            .query_mut::<(&Position, &MenuText)>()
            .into_iter()
            .map(|(_, (&Position(pos), &MenuText(_, text, _)))| (CARD_RECT.offset(pos), text))
            .find_map(|(card_rect, text)| match card_rect.contains(mouse) {
                true => Some(text),
                false => None,
            })
            .map(|label| match label {
                "Flappy Bird" => "FlappyBird",
                l => l,
            })
    }

    pub fn draw_menu_card_text(ctx: &mut Context) {
        ctx.world
            .query_mut::<(&MenuText, &Position)>()
            .into_iter()
            .map(|(_, (MenuText(t_box, text, off), &Position(pos)))| (t_box, text, pos + *off))
            .for_each(|(t_box, text, pos)| ctx.draw.text(t_box, &Text::Str(text), pos));
    }

    pub fn _draw_menu_card_rects(ctx: &mut Context) {
        ctx.world 
            .query_mut::<&Position>()
            .with::<&MenuCard>()
            .into_iter()
            .map(|(_, &Position(pos))| CARD_RECT.offset(pos))
            .for_each(|rect| ctx.draw.rect_lines(rect, 1.0, WHITE, None));
    }

    pub fn draw_card_thumbnails(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&Position, &Thumbnail)>()
            .with::<&MenuCard>()
            .into_iter()
            .for_each(|(_, (&Position(pos), Thumbnail(spr)))| ctx.draw.sprite(spr, pos + THUMBNAIL_OFFSET, None));
    }

    pub fn highlight_mouseover_card(ctx: &mut Context) {
        let mouse = get_virtual_mouse();

        ctx.world 
            .query_mut::<&Position>()
            .with::<&MenuCard>()
            .into_iter()
            .map(|(_, &Position(pos))| CARD_RECT.offset(pos))
            .find_map(|card_rect| match card_rect.contains(mouse) {
                true => Some(rect_outline(card_rect, 2.0)),
                false => None,
            })
            .map(|outline| ctx.draw.rect_lines(outline, 1.0, WHITE, None));
    }
}

mod components {
    use macroquad::math::Vec2;
    use crate::draw::{Sprite, TextBox};

    pub struct Title;
    pub struct MenuCard;
    pub struct Position(pub Vec2);
    pub struct MenuText(pub TextBox, pub &'static str, pub Vec2);
    pub struct Thumbnail(pub Sprite);
}

mod entities {
    use macroquad::math::Vec2;
    use crate::{context::Context, main_menu::{TITLE_TEXT_POS, TITLE_TEXTBOX}};
    use super::{
        GRID_POSITIONS, 
        CARD_LABELS_THUMBNAILS, 
        CARD_LABEL_TEXTBOX,
        CARD_RECT,
        components::*,
    };

    pub fn spawn_menu_cards(ctx: &mut Context) {
        let menu_cards = GRID_POSITIONS
            .into_iter()
            .zip(CARD_LABELS_THUMBNAILS)
            .map(|(pos, [label_name, spr_name])| {
                (
                    MenuCard,
                    Position(pos),
                    MenuText(
                        CARD_LABEL_TEXTBOX, 
                        label_name, 
                        Vec2::new(0.0, CARD_RECT.h * 0.5),
                    ),
                    Thumbnail(ctx.assets.get_sprite(spr_name))
                )
            });

        ctx.world.spawn_batch(menu_cards);
    }

    pub fn spawn_title_text(ctx: &mut Context) {
        let title_text = (
            Title,
            Position(TITLE_TEXT_POS),
            MenuText(
                TITLE_TEXTBOX,
                "Arcade 52!",
                Vec2::ZERO,
            ),
        );

        ctx.world.spawn(title_text);
    }
}