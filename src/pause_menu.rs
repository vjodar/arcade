use hecs::World;
use macroquad::{
    color::WHITE, input::{MouseButton, is_mouse_button_pressed}, math::{Rect, Vec2, vec2},
};
use crate::{
    SCREEN_RECT, context::Context, draw::{FontSize, TextBox, draw_buffer::Text}, get_virtual_mouse, utils::{rect, rect_outline},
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
        self.highlight_mouseover_button(ctx);
        self.handle_menu_button_mouse_press()
    }

    fn handle_menu_button_mouse_press(&mut self) -> Option<&'static str> {
        if is_mouse_button_pressed(MouseButton::Left) == false { return None }

        let mouse = get_virtual_mouse();
        
        self.world 
            .query_mut::<(&MenuButton, &Position)>()
            .into_iter()
            .find_map(|(_, (btn, &Position(pos)))| match BTN_RECT.offset(pos).contains(mouse) {
                true => Some(btn),
                false => None,
            })
            .and_then(|btn| {
                self.is_active = !self.is_active;
                match btn {
                    MenuButton::Back => None,
                    MenuButton::MainMenu => Some("MainMenu"),
                }
            })
    }

    fn draw_buttons(&mut self, ctx: &mut Context) {
        self.world 
            .query_mut::<(&Position, &TextBox, &Text)>()
            .into_iter()
            .for_each(|(_, (&Position(pos), t_box, text))| {
                ctx.draw.rect_lines(BTN_RECT.offset(pos), 1.0, WHITE, None);
                ctx.draw.text(t_box, text, pos);
            });
    }

    fn highlight_mouseover_button(&mut self, ctx: &mut Context) {
        let mouse = get_virtual_mouse();

        self.world 
            .query_mut::<&Position>()
            .with::<&MenuButton>()
            .into_iter()
            .map(|(_, &Position(pos))| BTN_RECT.offset(pos))
            .find_map(|btn_rect| match btn_rect.contains(mouse) {
                true => Some(rect_outline(btn_rect, 2.0)),
                false => None,
            })
            .map(|rect| ctx.draw.rect_lines(rect, 1.0, WHITE, None));
    }
}

mod components {
    use macroquad::math::{Rect, Vec2};

    pub struct Position(pub Vec2);
    pub struct VolumeKnob(pub Rect);
    pub enum MenuButton {
        MainMenu,
        Back,
    }
}

mod entities {
    use hecs::World;
    use macroquad::math::{Rect, Vec2, vec2};
    use crate::{draw::draw_buffer::Text, utils::rect};
    use super::{
        BACK_BTN_LABEL, 
        BACK_BTN_POS, 
        BTN_TEXT_BOX, 
        MAIN_MENU_BTN_LABEL, 
        MAIN_MENU_BTN_POS,
        components::*,
    };

    pub fn spawn_volume_control(world: &mut World) {
        const VOLUME_CONTROL_POS: Vec2 = vec2(100.0, 240.0);
        const VOLUME_KNOB_RECT: Rect = rect(vec2(4.0, 6.0));

        let volume = (
            Position(VOLUME_CONTROL_POS),
            VolumeKnob(VOLUME_KNOB_RECT),
        );

        world.spawn(volume);
    }

    pub fn spawn_main_menu_btn(world: &mut World) {
        let btn = (
            MenuButton::MainMenu,
            Position(MAIN_MENU_BTN_POS),
            BTN_TEXT_BOX,
            Text::Str(MAIN_MENU_BTN_LABEL),
        );

        world.spawn(btn);
    }

    pub fn spawn_back_btn(world: &mut World) {
        let btn = (
            MenuButton::Back,
            Position(BACK_BTN_POS),
            BTN_TEXT_BOX,
            Text::Str(BACK_BTN_LABEL),
        );

        world.spawn(btn);
    }
}