use hecs::World;
use macroquad::{
    color::{BLACK, WHITE}, input::{MouseButton, is_mouse_button_pressed}, math::{Rect, Vec2, vec2},
};
use crate::{
    SCREEN_RECT, context::Context, draw::{FontSize, TextBox}, get_virtual_mouse, utils::{rect, rect_outline},
};
use components::*;

const BTN_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
const BTN_RECT: Rect = rect(vec2(52.0, 20.0));
const MAIN_MENU_BTN_LABEL: &'static str = "Main Menu";
const MAIN_MENU_BTN_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y - 24.0);
const BACK_BTN_LABEL: &'static str = "Back";
const BACK_BTN_POS: Vec2 = SCREEN_RECT.center();

pub struct PauseMenu {
    world: World,
    is_active: bool,
}

impl PauseMenu {
    pub fn new() -> Self {
        let mut world = World::new();

        entities::spawn_main_menu_btn(&mut world);
        entities::spawn_back_btn(&mut world);
        entities::spawn_volume_control(&mut world);

        Self { 
            world,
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
        self.draw_buttons(ctx);
        self.draw_sliders(ctx);
        self.draw_ui_text(ctx);
        self.highlight_mouseover_button(ctx);
        self.handle_menu_button_mouse_press()
    }

    fn handle_menu_button_mouse_press(&mut self) -> Option<&'static str> {
        if is_mouse_button_pressed(MouseButton::Left) == false { return None }

        let mouse = get_virtual_mouse();
        
        self.world 
            .query_mut::<(&Button, &Position, &MenuElement)>()
            .into_iter()
            .find_map(|(_, (&Button(r), &Position(p), elem))| match r.offset(p).contains(mouse) {
                true => Some(elem),
                false => None,
            })
            .and_then(|elem| {
                self.is_active = !self.is_active;
                match elem {
                    MenuElement::MainMenuButton => Some("MainMenu"),
                    _ => None,
                }
            })
    }

    fn draw_buttons(&mut self, ctx: &mut Context) {
        self.world 
            .query_mut::<(&Position, &Button)>()
            .into_iter()
            .map(|(_, (&Position(pos), &Button(rect)))| rect.offset(pos))
            .for_each(|rect| ctx.draw.rect_lines(rect, 1.0, WHITE, None));
    }

    fn draw_ui_text(&mut self, ctx: &mut Context) {
        self.world 
            .query_mut::<(&Position, &UiText)>()
            .into_iter()
            .map(|(_, (&Position(p), UiText { pos, text_box, text }))| (text_box, text, p + *pos))
            .for_each(|(text_box, text, pos)| ctx.draw.text(text_box, text, pos));
    }

    fn draw_sliders(&mut self, ctx: &mut Context) {
        self.world 
            .query_mut::<(&Position, &Slider)>()
            .into_iter()
            .map(|(_, (&Position(pos), slider))| (slider.get_line(pos), slider.get_knob(pos)))
            .for_each(|((p0, p1), outer_rect)| {
                ctx.draw.line(p0, p1, 2.0, WHITE, None);
                let inner_rect = rect(outer_rect.size() - vec2(2.0, 2.0)).offset(outer_rect.center());
                ctx.draw.rect(outer_rect, WHITE, None);
                ctx.draw.rect(inner_rect, BLACK, None);
            });
    }

    fn highlight_mouseover_button(&mut self, ctx: &mut Context) {
        let mouse = get_virtual_mouse();

        self.world 
            .query_mut::<(&Position, &Button)>()
            .into_iter()
            .map(|(_, (&Position(pos), &Button(rect)))| rect.offset(pos))
            .find_map(|btn_rect| match btn_rect.contains(mouse) {
                true => Some(rect_outline(btn_rect, 2.0)),
                false => None,
            })
            .map(|rect| ctx.draw.rect_lines(rect, 1.0, WHITE, None));
    }
}

mod components {
    use macroquad::math::{Rect, Vec2};
    use crate::{draw::{TextBox, draw_buffer::Text}, utils::rect};

    pub struct Position(pub Vec2);
    pub struct Button(pub Rect);
    pub struct UiText {
        pub pos: Vec2,
        pub text_box: TextBox,
        pub text: Text,
    }
    pub struct Slider {
        pub pos: Vec2,
        pub length: f32,
        pub percent: f32,
    }
    pub enum MenuElement {
        MainMenuButton,
        BackButton,
        VolumeSider,
    }

    impl Slider {
        pub fn get_line(&self, offset: Vec2) -> (Vec2, Vec2) {
            let Vec2 { x, y } = self.pos + offset;
            let len_half = self.length * 0.5;
            (Vec2::new(x - len_half, y), Vec2::new(x + len_half, y))
        }

        pub fn get_knob(&self, offset: Vec2) -> Rect {
            const KNOB_SIZE: Vec2 = Vec2::new(5.0, 8.0);
            let x = self.pos.x - (self.length * 0.5) + self.length * self.percent;
            rect(KNOB_SIZE).offset(Vec2::new(x, self.pos.y) + offset)
        }
    }
}

mod entities {
    use hecs::World;
    use macroquad::math::{Vec2, vec2};
    use crate::{draw::draw_buffer::Text, pause_menu::BTN_RECT};
    use super::{
        BACK_BTN_LABEL, 
        BACK_BTN_POS, 
        BTN_TEXT_BOX, 
        MAIN_MENU_BTN_LABEL, 
        MAIN_MENU_BTN_POS,
        components::*,
    };

    pub fn spawn_volume_control(world: &mut World) {
        const VOLUME_CONTROL_POS: Vec2 = vec2(100.0, 124.0);

        let volume = (
            MenuElement::VolumeSider,
            Position(VOLUME_CONTROL_POS),
            Slider {
                pos: Vec2::ZERO,
                length: 40.0,
                percent: 1.0,
            },
        );

        world.spawn(volume);
    }

    pub fn spawn_main_menu_btn(world: &mut World) {
        let btn = (
            MenuElement::MainMenuButton,
            Button(BTN_RECT),
            Position(MAIN_MENU_BTN_POS),
            UiText {
                pos: Vec2::ZERO, 
                text_box: BTN_TEXT_BOX,
                text: Text::Str(MAIN_MENU_BTN_LABEL),
            }            
        );

        world.spawn(btn);
    }

    pub fn spawn_back_btn(world: &mut World) {
        let btn = (
            MenuElement::BackButton,
            Button(BTN_RECT),
            Position(BACK_BTN_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: BTN_TEXT_BOX,
                text: Text::Str(BACK_BTN_LABEL),
            }
        );

        world.spawn(btn);
    }
}