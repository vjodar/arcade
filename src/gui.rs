mod consts {
    use macroquad::math::Vec2;
    
    pub const SLIDER_KNOB_SIZE: Vec2 = Vec2::new(5.0, 8.0);
}

pub mod components {
    use macroquad::math::{Rect, Vec2};
    use crate::{draw::{TextBox, draw_buffer::Text}, utils::rect};
    use super::consts::SLIDER_KNOB_SIZE;

    pub struct VolumeControl;
    pub struct Position(pub Vec2);
    pub struct UiRect(pub Rect);
    #[derive(Default)]
    pub struct Button {
        pub is_pressed: bool,
    }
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
    pub enum PauseMenuButton {
        MainMenu,
        Back,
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

pub mod systems {
    use macroquad::{
        color::{BLACK, WHITE}, 
        input::{MouseButton, is_mouse_button_down, is_mouse_button_pressed}, 
        math::vec2,
    };
    use crate::{context::Context, get_virtual_mouse, utils::{rect, rect_outline}};
    use super::components::*;

    pub fn draw_ui_rects(ctx: &mut Context) {
        ctx.menu_world 
            .query_mut::<(&Position, &UiRect)>()
            .into_iter()
            .map(|(_, (&Position(pos), &UiRect(rect)))| rect.offset(pos))
            .for_each(|rect| ctx.draw.rect_lines(rect, 1.0, WHITE, None));
    }

    pub fn draw_ui_text(ctx: &mut Context) {
        ctx.menu_world 
            .query_mut::<(&Position, &UiText)>()
            .into_iter()
            .map(|(_, (&Position(p), UiText { pos, text_box, text }))| (text_box, text, p + *pos))
            .for_each(|(text_box, text, pos)| ctx.draw.text(text_box, text, pos));
    }

    pub fn draw_sliders(ctx: &mut Context) {
        ctx.menu_world 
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

    pub fn highlight_mouseover_ui_rect(ctx: &mut Context) {
        let mouse = get_virtual_mouse();

        ctx.menu_world 
            .query_mut::<(&Position, &UiRect)>()
            .into_iter()
            .map(|(_, (&Position(pos), &UiRect(rect)))| rect.offset(pos))
            .find_map(|btn_rect| match btn_rect.contains(mouse) {
                true => Some(rect_outline(btn_rect, 2.0)),
                false => None,
            })
            .map(|rect| ctx.draw.rect_lines(rect, 1.0, WHITE, None));
    }

    pub fn grab_slider(ctx: &mut Context) {
        if is_mouse_button_pressed(MouseButton::Left) == false { return }

        let m = get_virtual_mouse();

        ctx.menu_world 
            .query_mut::<(&Position, &mut Slider)>()
            .into_iter()
            .find_map(|(_, (&Position(p), slider))| match slider.get_click_area(p).contains(m) {
                true => Some(slider),
                false => None,
            })
            .map(|slider| slider.state = SliderState::Grabbed);
    }

    pub fn update_grabbed_slider_position(ctx: &mut Context) {
        let mouse_x = get_virtual_mouse().x;

        ctx.menu_world
            .query_mut::<(&Position, &mut Slider)>()
            .into_iter()
            .find_map(|(_, (&Position(pos), slider))| match slider.state {
                SliderState::Grabbed => Some((mouse_x - pos.x, slider)),
                _ => None,
            })
            .map(|(x, slider)| slider.move_to(x));
    }

    pub fn release_grabbed_slider(ctx: &mut Context) {
        if is_mouse_button_down(MouseButton::Left) { return }

        ctx.menu_world 
            .query_mut::<&mut Slider>()
            .into_iter()
            .find_map(|(_, Slider { state, .. })| match state {
                SliderState::Grabbed => Some(state),
                _ => None,
            })
            .map(|state| *state = SliderState::Released);
    }

    pub fn press_buttons(ctx: &mut Context) {
        if is_mouse_button_pressed(MouseButton::Left) == false { return }

        let mouse = get_virtual_mouse();
        
        ctx.menu_world 
            .query_mut::<(&UiRect, &Position, &mut Button)>()
            .into_iter()
            .find_map(|(_, (&UiRect(r), &Position(p), btn))| match r.offset(p).contains(mouse) {
                true => Some(btn),
                false => None,
            })
            .map(|btn| btn.is_pressed = true);
    }
}
