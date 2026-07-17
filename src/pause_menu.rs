use hecs::World;
use macroquad::{
    color::{BLACK, WHITE}, 
    input::{MouseButton, is_mouse_button_down, is_mouse_button_pressed}, 
    math::vec2,
};
use crate::{
    context::Context, 
    get_virtual_mouse, 
    utils::{rect, rect_outline},
};
use components::*;

mod consts {
    use macroquad::math::{Rect, Vec2, vec2};
    use crate::{SCREEN_RECT, draw::{FontSize, TextBox, draw_buffer::Text}, utils::rect};

    pub const UI_TEXT_BOX: TextBox = TextBox::new().font_size(FontSize::Big);
    pub const BTN_RECT: Rect = rect(vec2(52.0, 20.0));
    pub const MAIN_MENU_BTN_LABEL: Text = Text::Str("Main Menu");
    pub const MAIN_MENU_BTN_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y - 24.0);
    pub const BACK_BTN_LABEL: Text = Text::Str("Back");
    pub const BACK_BTN_POS: Vec2 = vec2(SCREEN_RECT.center().x, SCREEN_RECT.center().y + 24.0);
    pub const SLIDER_KNOB_SIZE: Vec2 = Vec2::new(5.0, 8.0);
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
    world: World,
    is_active: bool,
}

impl PauseMenu {
    pub fn new() -> Self {
        let mut world = World::new();

        entities::spawn_pause_menu_title(&mut world);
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
        let res = self.handle_button_mouse_press();
        self.grab_slider();
        self.update_grabbed_slider_position();
        self.release_grabbed_slider();
        self.adjust_volume(ctx);

        self.draw_ui_rects(ctx);
        self.draw_sliders(ctx);
        self.draw_ui_text(ctx);
        self.highlight_mouseover_ui_rect(ctx);

        res
    }

    fn handle_button_mouse_press(&mut self) -> Option<&'static str> {
        if is_mouse_button_pressed(MouseButton::Left) == false { return None }

        let mouse = get_virtual_mouse();
        
        self.world 
            .query_mut::<(&UiRect, &Position, &MenuElement)>()
            .with::<&Button>()
            .into_iter()
            .find_map(|(_, (&UiRect(r), &Position(p), elem))| match r.offset(p).contains(mouse) {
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

    fn grab_slider(&mut self) {
        if is_mouse_button_pressed(MouseButton::Left) == false { return }

        let m = get_virtual_mouse();

        self.world 
            .query_mut::<(&Position, &mut Slider)>()
            .into_iter()
            .find_map(|(_, (&Position(p), slider))| match slider.get_click_area(p).contains(m) {
                true => Some(slider),
                false => None,
            })
            .map(|slider| slider.state = SliderState::Grabbed);
    }

    fn update_grabbed_slider_position(&mut self) {
        let mouse_x = get_virtual_mouse().x;

        self.world
            .query_mut::<(&Position, &mut Slider)>()
            .into_iter()
            .find_map(|(_, (&Position(pos), slider))| match slider.state {
                SliderState::Grabbed => Some((mouse_x - pos.x, slider)),
                _ => None,
            })
            .map(|(x, slider)| slider.move_to(x));
    }

    fn release_grabbed_slider(&mut self) {
        if is_mouse_button_down(MouseButton::Left) { return }

        self.world 
            .query_mut::<&mut Slider>()
            .into_iter()
            .find_map(|(_, Slider { state, .. })| match state {
                SliderState::Grabbed => Some(state),
                _ => None,
            })
            .map(|state| *state = SliderState::Released);
    }

    fn adjust_volume(&mut self, ctx: &mut Context) {
        self.world 
            .query_mut::<(&mut Slider, &MenuElement)>()
            .into_iter()
            .find_map(|(_, (slider, elem))| match (&slider.state, elem) {
                (SliderState::Released, MenuElement::VolumeSider) => Some(slider),
                _ => None,
            })
            .map(|slider| {
                slider.state = SliderState::Idle;
                ctx.assets.set_audio_volume(slider.percent);
            });
    }

    fn draw_ui_rects(&mut self, ctx: &mut Context) {
        self.world 
            .query_mut::<(&Position, &UiRect)>()
            .into_iter()
            .map(|(_, (&Position(pos), &UiRect(rect)))| rect.offset(pos))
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

    fn highlight_mouseover_ui_rect(&mut self, ctx: &mut Context) {
        let mouse = get_virtual_mouse();

        self.world 
            .query_mut::<(&Position, &UiRect)>()
            .into_iter()
            .map(|(_, (&Position(pos), &UiRect(rect)))| rect.offset(pos))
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
    use super::consts::SLIDER_KNOB_SIZE;

    pub struct Button;
    pub struct Position(pub Vec2);
    pub struct UiRect(pub Rect);
    pub struct UiText {
        pub pos: Vec2,
        pub text_box: TextBox,
        pub text: Text,
    }
    pub struct Slider {
        pub state: SliderState,
        pub pos: Vec2,
        pub length: f32,
        pub percent: f32,
    }
    pub enum SliderState {
        Idle,
        Grabbed,
        Released,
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
            let x = self.pos.x - (self.length * 0.5) + self.length * self.percent;
            rect(SLIDER_KNOB_SIZE).offset(Vec2::new(x, self.pos.y) + offset)
        }

        pub fn get_click_area(&self, offset: Vec2) -> Rect {
            let x = self.pos.x - (self.length * 0.5);
            let y = self.pos.y - SLIDER_KNOB_SIZE.y * 0.5;
            Rect::new(x, y, self.length, SLIDER_KNOB_SIZE.y).offset(offset)
        }

        pub fn move_to(&mut self, x: f32) {
            let (min, max) = self.get_line(Vec2::ZERO);
            let dx = x.clamp(min.x, max.x) - self.get_knob(Vec2::ZERO).center().x;
            self.percent += dx / self.length;
        }
    }
}

mod entities {
    use hecs::World;
    use macroquad::math::Vec2;
    use super::{
        consts::*,
        components::*,
    };

    pub fn spawn_volume_control(world: &mut World) {
        let volume = (
            MenuElement::VolumeSider,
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
        );

        world.spawn(volume);
    }

    pub fn spawn_main_menu_btn(world: &mut World) {
        let btn = (
            Button,
            MenuElement::MainMenuButton,
            UiRect(BTN_RECT),
            Position(MAIN_MENU_BTN_POS),
            UiText {
                pos: Vec2::ZERO, 
                text_box: UI_TEXT_BOX,
                text: MAIN_MENU_BTN_LABEL,
            }            
        );

        world.spawn(btn);
    }

    pub fn spawn_back_btn(world: &mut World) {
        let btn = (
            Button,
            MenuElement::BackButton,
            UiRect(BTN_RECT),
            Position(BACK_BTN_POS),
            UiText {
                pos: Vec2::ZERO,
                text_box: UI_TEXT_BOX,
                text: BACK_BTN_LABEL,
            }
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
            }
        );

        world.spawn(title);
    }
}