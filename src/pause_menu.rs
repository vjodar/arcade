use macroquad::{
    color::WHITE, input::{MouseButton, is_mouse_button_pressed}, math::{Rect, Vec2, vec2},
};
use crate::{
    SCREEN_RECT, context::Context, draw::{FontSize, TextBox, draw_buffer::Text}, get_virtual_mouse, utils::{rect, rect_outline},
};

// const BTN_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
// const MENU_BUTTONS: &[MenuButton] = &[
//     MenuButton {
//         button_type: ButtonType::MainMenu,
//         text: Text::Str("Main Menu"),
//         rect: rect_at(vec2(70.0, 100.0), vec2(52.0, 20.0)),
//     },
//     MenuButton {
//         button_type: ButtonType::Back,
//         text: Text::Str("Back"),
//         rect: rect_at(vec2(130.0, 100.0), vec2(52.0, 20.0)),
//     },
//     MenuButton {
//         button_type: ButtonType::VolumeDown,
//         text: Text::Str("-"),
//         rect: rect_at(vec2(80.0, 130.0), vec2(12.0, 12.0)),
//     },
//     MenuButton {
//         button_type: ButtonType::VolumeUp,
//         text: Text::Str("+"),
//         rect: rect_at(vec2(80.0, 150.0), vec2(12.0, 12.0)),
//     },
// ];

// enum ButtonType {
//     MainMenu,
//     Back,
//     VolumeUp,
//     VolumeDown,
// }

// struct MenuButton {
//     button_type: ButtonType,
//     text: Text,
//     rect: Rect,
// }

const BTN_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
const BTN_RECT: Rect = rect(vec2(52.0, 20.0));
const MENU_BUTTONS: &[(Text, Vec2)] = &[
    (
        Text::Str("Main Menu"),
        vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y - 24.0),
    ),
    (
        Text::Str("Back"),
        SCREEN_RECT.center(),
    ),
];
const VOLUME_TEXT: Text = Text::Str("Volume");
const VOLUME_TEXT_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y + 24.0);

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
        
        if is_mouse_button_pressed(MouseButton::Left) {
            let mouse = get_virtual_mouse();

            MENU_BUTTONS
                .iter()
                .find_map(|(t, pos)| match BTN_RECT.offset(*pos).contains(mouse) {
                    true => Some(t),
                    false => None,
                })
                .map(|t| match t {
                    Text::Str("Main Menu") => {
                        self.toggle();
                        res = Some("MainMenu");
                    },
                    Text::Str("Back") => self.toggle(),
                    _ => unreachable!(),
                });
        }
        
        self.draw(ctx);

        res
    }

    pub fn draw(&self, ctx: &mut Context) {
        MENU_BUTTONS.iter().for_each(|(text, pos)| {
            let btn_rect = BTN_RECT.offset(*pos);
            ctx.draw.rect_lines(btn_rect, 1.0, WHITE, None);
            ctx.draw.text(&BTN_TEXT_BOX, text, *pos);
            if btn_rect.contains(get_virtual_mouse()) {
                ctx.draw.rect_lines(rect_outline(btn_rect, 2.0), 1.0, WHITE, None);
            }
        });

        ctx.draw.text(text_box, text, pos);
    }
    
    // pub fn update(&mut self, ctx: &mut Context) -> Option<&'static str> {
    //     let res = self.handle_menu_button_clicks(ctx);
    //     self.draw(ctx);
    //     res
    // }

    // fn handle_menu_button_clicks(&mut self, ctx: &mut Context) -> Option<&'static str> {
    //     if is_mouse_button_pressed(MouseButton::Left) == false { return None }
    //     let mouse = get_virtual_mouse();

    //     MENU_BUTTONS
    //         .iter()
    //         .filter(|btn| btn.rect.contains(mouse))
    //         .next()
    //         .and_then(|btn| match btn.button_type {
    //             ButtonType::MainMenu => {
    //                 self.toggle();
    //                 Some("MainMenu")
    //             },
    //             ButtonType::Back => {
    //                 self.toggle();
    //                 None
    //             },
    //             ButtonType::VolumeUp => {
    //                 let vol = ctx.assets.get_audio_volume();
    //                 if vol < 1.0 {
    //                     ctx.assets.set_audio_volume(1.0);
    //                 }
    //                 None
    //             },
    //             ButtonType::VolumeDown => {
    //                 let vol = ctx.assets.get_audio_volume();
    //                 if vol > 0.0 {
    //                     ctx.assets.set_audio_volume(0.0);
    //                 }
    //                 None
    //             },
    //         })
    // }
    
    // pub fn draw(&self, ctx: &mut Context) {
    //     let mouse_pos = get_virtual_mouse();

    //     MENU_BUTTONS.iter().for_each(|btn| {
    //         if btn.rect.contains(mouse_pos) {
    //             let Rect { x, y, w, h } = btn.rect;
    //             let outer_rect = Rect::new(x - 2.0, y - 2.0, w + 4.0, h + 4.0);
    //             ctx.draw.rect_lines(outer_rect, 1.0, WHITE, None);
    //         }

    //         ctx.draw.rect_lines(btn.rect, 1.0, WHITE, None);
    //         ctx.draw.text(&BTN_TEXT_BOX, &btn.text, btn.rect.center());
    //     });
    // }
}