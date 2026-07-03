use macroquad::{
    color::WHITE, 
    input::{MouseButton, is_mouse_button_pressed}, 
    math::{Rect, vec2},
};
use crate::{
    context::Context, 
    draw::{FontSize, TextBox, draw_buffer::Text},
    get_virtual_mouse, 
    utils::rect_centered,
};

const BTN_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
const MENU_BUTTONS: &[MenuButton] = &[
    MenuButton {
        button_type: ButtonType::MainMenu,
        text: Text::Str("Main Menu"),
        rect: rect_centered(vec2(70.0, 100.0), vec2(52.0, 20.0)),
    },
    MenuButton {
        button_type: ButtonType::Back,
        text: Text::Str("Back"),
        rect: rect_centered(vec2(130.0, 100.0), vec2(52.0, 20.0)),
    },
];

enum ButtonType {
    MainMenu,
    Back,
    VolumeUp,
    VolumeDown,
}

struct MenuButton {
    button_type: ButtonType,
    text: Text,
    rect: Rect,
}

pub struct PauseMenu {
    is_active: bool,
}

impl PauseMenu {
    pub fn new() -> Self {
        Self { 
            is_active: false,
        }
    }
    
    pub fn is_active(&self) -> bool {
        self.is_active
    }
    
    pub fn toggle(&mut self) {
        self.is_active = !self.is_active;
    }
    
    pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
        let mut res = None;

        MENU_BUTTONS
            .iter()
            .filter(|btn| btn.rect.contains(get_virtual_mouse()))
            .for_each(|MenuButton { button_type, rect, .. }| {
                let &Rect { x, y, w, h } = rect;
                let outer_rect = Rect::new(x - 2.0, y - 2.0, w + 4.0, h + 4.0);
                ctx.draw.rect_lines(outer_rect, 1.0, WHITE, None);

                if is_mouse_button_pressed(MouseButton::Left) == false { return }

                match button_type {
                    ButtonType::MainMenu => {
                        self.toggle();
                        res = Some("MainMenu");
                    },
                    ButtonType::Back => self.toggle(),
                    ButtonType::VolumeUp => todo!(),
                    ButtonType::VolumeDown => todo!(),
                }
            });

        self.draw(ctx);

        res
    }
    
    pub fn draw(&self, ctx: &mut Context) {
        MENU_BUTTONS.iter().for_each(|btn| {
            ctx.draw.rect_lines(btn.rect, 1.0, WHITE, None);
            ctx.draw.text(&BTN_TEXT_BOX, &btn.text, btn.rect.center());
        });
    }
}