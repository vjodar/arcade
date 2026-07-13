use macroquad::{color::WHITE, input::{KeyCode, MouseButton, get_last_key_pressed, is_mouse_button_pressed}, math::{Rect, Vec2, vec2}};
use crate::{SCREEN_RECT, context::Context, draw::{FontSize, TextBox, draw_buffer::Text}, get_virtual_mouse, utils::{rect}};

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
const THUMBNAIL_RECT: Rect = rect(Vec2::splat(60.0)).offset(vec2(0.0, -6.0));
const CARD_LABELS: [&'static str; GRID_TOTAL] = [
    "Flappy Bird",
    "Pong",
    "Asteroids",
    "Bejeweled",
    "Breakout",
    "Shmup",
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

pub struct MainMenu; 
impl MainMenu {	
    pub fn new(ctx: &mut Context) -> Self {
        entities::spawn_menu_cards(ctx);
        Self
    }

	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let mut res = None;
        
        if is_mouse_button_pressed(MouseButton::Left) {
            res = GRID_POSITIONS
                .into_iter()
                .zip(CARD_LABELS)
                .filter_map(|(pos, label)| match CARD_RECT.offset(pos).contains(get_virtual_mouse()) {
                    true => Some(label),
                    false => None,
                })
                .map(|label| match label {
                    "Flappy Bird" => "FlappyBird",
                    l => l,
                })
                .next();
        }
        
        // self.draw(ctx);
        
        res.or_else(menu_select)
	}

    // fn draw(&self, ctx: &mut Context) {
    //     ctx.draw.text(&TITLE_TEXTBOX, &Text::Str("Arcade 52!"), vec2(SCREEN_RECT.center().x, 0.0));
    //     GRID_POSITIONS
    //         .into_iter()
    //         .zip(CARD_LABELS)
    //         .map(|(pos, label)| (CARD_RECT.offset(pos), Text::Str(label)))
    //         .for_each(|(rect, label)| {
    //             if rect.contains(get_virtual_mouse()) {
    //                 let Rect { x, y, w, h } = rect;
    //                 let r2 = Rect::new(x - 2.0, y - 2.0, w + 4.0, h + 4.0);
    //                 ctx.draw.rect_lines(r2, 1.0, WHITE, None);
    //             }
    //             ctx.draw.rect_lines(THUMBNAIL_RECT.offset(rect.center()), 1.0, WHITE, None);
    //             ctx.draw.text(&CARD_LABEL_TEXTBOX, &label, vec2(rect.center().x, rect.bottom()));
    //         });
    // }

    fn draw_menu_cards(ctx: &mut Context) {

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

mod components {
    use macroquad::math::{Vec2};
    use crate::draw::{TextBox, draw_buffer::Text};

    pub struct MenuCard;
    pub struct Position(pub Vec2);
    pub struct MenuText(pub TextBox, pub Text, pub Vec2);
}

mod entities {
    use macroquad::math::vec2;
    use crate::{context::Context, draw::draw_buffer::Text};
    use super::{
        GRID_POSITIONS, 
        CARD_LABELS, 
        CARD_LABEL_TEXTBOX,
        CARD_RECT,
        components::*,
    };

    pub fn spawn_menu_cards(ctx: &mut Context) {
        let menu_cards = GRID_POSITIONS
            .into_iter()
            .zip(CARD_LABELS)
            .map(|(pos, label)| {
                (
                    MenuCard,
                    Position(pos),
                    MenuText(
                        CARD_LABEL_TEXTBOX, 
                        Text::Str(label), 
                        vec2(pos.x, pos.y + CARD_RECT.h),
                    ),
                )
            });

        ctx.world.spawn_batch(menu_cards);
    }
}