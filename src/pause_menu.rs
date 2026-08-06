use crate::{
    audio::Audio, context::Context, gui::{
        components::*,
        systems::*,
    },
};
use components::*;
use hecs::World;

mod consts {
    use macroquad::math::{Rect, Vec2, vec2};
    use crate::{SCREEN_RECT, draw::{FontSize, TextBox, draw_buffer::Text}, utils::rect};

    pub const UI_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
    pub const BTN_RECT: Rect = rect(vec2(52.0, 20.0));
    pub const MAIN_MENU_BTN_LABEL: Text = Text::Str("Main Menu");
    pub const MAIN_MENU_BTN_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y - 24.0);
    pub const BACK_BTN_LABEL: Text = Text::Str("Back");
    pub const BACK_BTN_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y + 24.0);
    pub const VOLUME_CONTROL_POS: Vec2 = SCREEN_RECT.center();
    pub const VOLUME_SLIDER_POS: Vec2 = vec2(18.0, 0.0);
    pub const VOLUME_LABEL_POS: Vec2 = vec2(-24.0, 0.0);
    pub const VOLUME_LABEL_TEXT: Text = Text::Str("Volume");
    pub const VOLUME_CONTROL_RECT: Rect = rect(vec2(96.0, 20.0));
    pub const TITLE_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.y + 30.0);
    pub const TITLE_TEXTBOX: TextBox = UI_TEXT_BOX.font_scale(2);
    pub const TITLE_TEXT: Text = Text::Str("Pause");
}

pub struct PauseMenu {
    pause_menu_world: World,
    is_active: bool,
}

impl PauseMenu {
    pub fn new() -> Self {
        let mut pause_menu_world = World::new();

        entities::spawn_pause_menu_title(&mut pause_menu_world);
        entities::spawn_main_menu_btn(&mut pause_menu_world);
        entities::spawn_back_btn(&mut pause_menu_world);
        entities::spawn_volume_control(&mut pause_menu_world);

        Self { 
            pause_menu_world,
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
        let Context { draw, audio, .. } = ctx;
        let pause_menu_world = &mut self.pause_menu_world;

        press_buttons(pause_menu_world);
        grab_slider(pause_menu_world);
        update_grabbed_slider_position(pause_menu_world);
        release_grabbed_slider(pause_menu_world);
        self.adjust_volume(audio);
        let res = self.handle_button_mouse_press();

        let pause_menu_world = &mut self.pause_menu_world;
        draw_ui_rects(pause_menu_world, draw);
        draw_sliders(pause_menu_world, draw);
        draw_ui_text(pause_menu_world, draw);
        highlight_mouseover_ui_rect(pause_menu_world, draw);

        res
    }

    fn handle_button_mouse_press(&mut self) -> Option<&'static str> {        
        self.pause_menu_world 
            .query_mut::<(&mut Button, &PauseMenuButton)>()
            .into_iter()
            .find_map(|(_, (btn, elem))| match btn.is_pressed {
                true => Some((btn, elem)),
                false => None,
            })
            .and_then(|(btn, elem)| {
                btn.is_pressed = false;
                self.is_active = !self.is_active;
                match elem {
                    PauseMenuButton::MainMenu => Some("MainMenu"),
                    _ => None,
                }
            })
    }

    fn adjust_volume(&mut self, audio: &mut Audio) {
        self.pause_menu_world 
            .query_mut::<&mut Slider>()
            .with::<&VolumeControl>()
            .into_iter()
            .find_map(|(_, slider)| match &slider.state {
                SliderState::Released => Some(slider),
                _ => None,
            })
            .map(|slider| {
                slider.state = SliderState::Idle;
                audio.set_volume(slider.percent);
            });
    }
}

mod components {
    pub struct PauseMenu;
    pub struct VolumeControl;
    pub enum PauseMenuButton {
        MainMenu,
        Back,
    }
}

mod entities {
    use hecs::World;
    use macroquad::math::Vec2;
    use crate::gui::components::*;
    use super::{consts::*, components::*};

    pub fn spawn_volume_control(world: &mut World) {
        let volume = (
            VolumeControl,
            Position(VOLUME_CONTROL_POS),
            Slider {
                state: SliderState::Idle,
                pos: VOLUME_SLIDER_POS,
                length: 40.0,
                percent: 1.0,
            },
            UiText {
                pos: VOLUME_LABEL_POS,
                text_box: UI_TEXT_BOX,
                text: VOLUME_LABEL_TEXT
            },
            UiRect(VOLUME_CONTROL_RECT),
            PauseMenu,
        );

        world.spawn(volume);
    }

    pub fn spawn_main_menu_btn(world: &mut World) {
        let btn = (
            Button::default(),
            PauseMenuButton::MainMenu,
            UiRect(BTN_RECT),
            Position(MAIN_MENU_BTN_POS),
            UiText {
                pos: Vec2::ZERO, 
                text_box: UI_TEXT_BOX,
                text: MAIN_MENU_BTN_LABEL,
            },
            PauseMenu,   
        );

        world.spawn(btn);
    }

    pub fn spawn_back_btn(world: &mut World) {
        let btn = (
            Button::default(),
            PauseMenuButton::Back,
            UiRect(BTN_RECT),
            Position(BACK_BTN_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: UI_TEXT_BOX,
                text: BACK_BTN_LABEL,
            },
            PauseMenu,
        );

        world.spawn(btn);
    }

    pub fn spawn_pause_menu_title(world: &mut World) {
        let title = (
            Position(TITLE_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: TITLE_TEXTBOX,
                text: TITLE_TEXT,
            },
            PauseMenu,
        );

        world.spawn(title);
    }
}