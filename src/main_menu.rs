use macroquad::{input::{KeyCode, get_last_key_pressed}, math::{Vec2, vec2}};

use crate::{SCREEN_RECT, context::Context, draw::{FontSize, TextBox, draw_buffer::Text}};

pub struct MainMenu; 
impl MainMenu {	
	pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        // let t_box = TextBox::new().font_scale(2);
        // let text = crate::draw::draw_buffer::Text::Str("Main Menu");
        // ctx.draw.text(&t_box, &text, SCREEN_RECT.center());

        const TBOX: TextBox = TextBox::new().font_size(FontSize::Big).align(Vec2::ZERO);
        let strs = [
            "Flappy Bird",
            "Pong",
            "Asteroids",
            "Bejewled",
            "Breakout",
            "Shmup",
        ];

        strs.iter().enumerate().for_each(|(i, t)| ctx.draw.text(&TBOX, &Text::Str(t), vec2(0.0, i as f32 * 10.0)) );

        menu_select()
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