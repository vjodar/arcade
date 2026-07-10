use macroquad::{color::WHITE, input::{KeyCode, get_last_key_pressed}, math::{Rect, Vec2, vec2}};
use crate::{SCREEN_RECT, context::Context, draw::{FontSize, TextBox, draw_buffer::Text}, get_virtual_mouse, utils::rect_centered};

const GRID_W: usize = 3;
const GRID_H: usize = 2;
const GRID_TOTAL: usize = GRID_W * GRID_H;
const MENU_AREA: Rect = rect_centered(SCREEN_RECT.center(), vec2(SCREEN_RECT.w, SCREEN_RECT.h * 0.80));
const GRID_POSITIONS: [Vec2; GRID_TOTAL] = {
    let mut positions = [Vec2::ZERO; GRID_TOTAL];
    let inc_x = MENU_AREA.w / GRID_W as f32;
    let inc_y = MENU_AREA.h / GRID_H as f32;
    let start_x = MENU_AREA.x + inc_x * 0.5;
    let start_y = MENU_AREA.y + inc_y * 0.5;
    let (mut i, mut iy, mut ix) = (0, 0, 0);

    while iy < GRID_H {
        let y = start_y + inc_y * iy as f32;
        while ix < GRID_W {
            let x = start_x + inc_x * ix as f32;
            positions[i] = vec2(x, y);
            i += 1;
            ix += 1;
        }
        iy += 1;
        ix = 0;
    }

    positions 
};
const THUMBNAIL_SIZE: Vec2 = Vec2::splat(60.0);
const THUMBNAIL_LABELS: [&'static str; GRID_TOTAL] = [
    "Flappy Bird",
    "Pong",
    "Asteroids",
    "Bejeweled",
    "Breakout",
    "Shmup",
];
const THUMBNAL_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .align(vec2(0.5, 0.0))
    .padding(vec2(0.0, 2.0));
const TITLE_TEXTBOX: TextBox = TextBox::new()
    .font_size(FontSize::Big)
    .font_scale(2)
    .align(vec2(0.5, 0.0))
    .padding(vec2(0.0, 2.0));

pub struct MainMenu; 
impl MainMenu {	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        self.draw(ctx);
        menu_select()
	}

    fn draw(&self, ctx: &mut Context) {
        let mouse = get_virtual_mouse();
        ctx.draw.text(&TITLE_TEXTBOX, &Text::Str("Arcade 52!"), vec2(SCREEN_RECT.center().x, 0.0));
        GRID_POSITIONS
            .into_iter()
            .zip(THUMBNAIL_LABELS)
            .map(|(pos, label)| (rect_centered(pos, THUMBNAIL_SIZE), Text::Str(label)))
            .for_each(|(rect, label)| {
                if rect.contains(mouse) {
                    let Rect { x, y, w, h } = rect;
                    let r2 = Rect::new(x - 2.0, y - 2.0, w + 4.0, h + 4.0);
                    ctx.draw.rect_lines(r2, 1.0, WHITE, None);
                }

                ctx.draw.rect_lines(rect, 1.0, WHITE, None);
                ctx.draw.text(&THUMBNAL_TEXTBOX, &label, vec2(rect.center().x, rect.bottom()));
            });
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