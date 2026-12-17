pub mod consts {
    use macroquad::{color::BLACK, math::{Rect, Vec2, vec2}};
    use crate::{SCREEN_RECT, draw::{DrawOrder, FontSize, TextBox}, utils::rect};    

    pub const DEFAULT_BTN_RECT: Rect = rect(vec2(54.0, 20.0));
    pub const DEFAULT_BTN_Y_POS: f32 = SCREEN_RECT.bottom() - DEFAULT_BTN_RECT.h - 8.0;
    pub const PLAY_BTN_POS: Vec2 = Vec2 {
        x: SCREEN_RECT.right() * 0.65,
        y: DEFAULT_BTN_Y_POS,
    };
    pub const BACK_BTN_POS: Vec2 = Vec2 {
        x: SCREEN_RECT.right() * 0.35,
        y: DEFAULT_BTN_Y_POS,
    };
    pub const INSTRUCTIONS_POSITION: Vec2 = Vec2 { 
        x: SCREEN_RECT.x + SCREEN_RECT.w * 0.5, 
        y: SCREEN_RECT.y + SCREEN_RECT.h * 0.44
    };
    pub const INSTRUCTIONS_SIZE: Vec2 = vec2(192.0, 120.0);
    pub const INSTRUCTIONS_SOURCE_RECT: Rect = Rect::new(0.0, 0.0, INSTRUCTIONS_SIZE.x, INSTRUCTIONS_SIZE.y);
    pub const BUTTON_TEXT_BOX: TextBox = TextBox::new()
        .font_size(FontSize::Big)
        .draw_order(GuiDrawLayers::Text.order());
    pub const SLIDER_KNOB_SIZE: Vec2 = Vec2::new(5.0, 8.0);
    pub const UI_TITLE_TEXT_TEXTBOX: TextBox = TextBox::new()
        .align(vec2(0.5, 0.0))
        .font_size(FontSize::Big)
        .font_scale(2)
        .padding(Vec2::splat(5.0))
        .draw_order(GuiDrawLayers::Text.order());
    pub const GAMEOVER_UI_POSITION: Vec2 = SCREEN_RECT.center();
    pub const GAMEOVER_UI_BG_RECT_SIZE: Vec2 = vec2(140.0, 100.0);
    pub const GAMEOVER_UI_RECT: Rect = rect(GAMEOVER_UI_BG_RECT_SIZE).offset(GAMEOVER_UI_POSITION);
    pub const GAMEOVER_BTN_Y_POS: f32 = GAMEOVER_UI_RECT.bottom() - DEFAULT_BTN_RECT.h;
    pub const GAMEOVER_PLAY_BTN_POS: Vec2 = vec2(PLAY_BTN_POS.x, GAMEOVER_BTN_Y_POS);
    pub const GAMEOVER_BACK_BTN_POS: Vec2 = vec2(BACK_BTN_POS.x, GAMEOVER_BTN_Y_POS);
    pub const GAMEOVER_TEXT_TEXTBOX: TextBox = TextBox::new()
        .font_size(FontSize::Big)
        .align(vec2(0.5, 0.0))
        .draw_order(GuiDrawLayers::Text.order());
    pub const RADIO_BTN_TEXT_BOX: TextBox = TextBox::new()
        .font_size(FontSize::Big)
        .draw_order(GuiDrawLayers::Text.order())
        .background(Some(BLACK));
    pub const GAMEOVER_UI_TEXTBOX: TextBox = TextBox::new()
        .font_size(FontSize::Big)
        .draw_order(GuiDrawLayers::Text.order());

    pub enum GuiDrawLayers {
        Background,
        Button,
        Text,
        InstructionTexture,
        InstructionScrollIndicator, 
    }

    impl GuiDrawLayers {
        pub const fn order(self) -> Option<DrawOrder> {
            Some(DrawOrder(u32::MAX, self as u32))
        }
    }
}

pub mod components {
    use hecs::Entity;
    use macroquad::{input::{KeyCode, is_key_pressed}, math::{Rect, Vec2}};
    use crate::{draw::{DrawOrder, TextBox, draw_buffer::Text}, utils::{Timer, rect}};
    use super::consts::SLIDER_KNOB_SIZE;

    pub use crate::common::Position;

    pub struct Ui;
    pub struct HighlightOnMouseover;
    pub struct Instructions;
    pub struct UiRect(pub Rect, pub Option<DrawOrder>);

    pub struct SpriteOffsetTimer {
        pub offset_inc: Vec2,
        pub timer: Timer,
    }

    #[derive(Default)]
    pub struct UiButton {
        is_pressed: bool,
    }

    impl UiButton {
        pub fn press(&mut self) {
            self.is_pressed = true;
        }

        /// Checks if the button was pressed. Doing this sets is_pressed to false, guaranteeing 
        /// the press always gets handled.
        pub fn is_pressed(&mut self) -> bool {
            let is_pressed = self.is_pressed;
            self.is_pressed = false;
            is_pressed
        }
    }

    pub struct UiText {
        pub pos: Vec2,
        pub text_box: TextBox,
        pub text: Text,
    }

    pub struct UiRadioButton {
        pub selected: bool,
        pub sibling: Entity,
    }

    #[derive(Copy, Clone)]
    pub enum UiSimpleButtonType {
        Yes,
        No,
    }

    impl UiSimpleButtonType {
        pub fn get_key_pressed() -> Option<Self> {
            let yes_press = is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::Space);
            let no_press = is_key_pressed(KeyCode::Z);
            match (yes_press, no_press) {
                (true, false) => Some(UiSimpleButtonType::Yes),
                (false, true) => Some(UiSimpleButtonType::No),
                _ => None
            }
        }
    }

    pub enum ScrollIndicator {
        Up,
        Down,
    }
    
    pub enum SliderState {
        Idle,
        Grabbed,
        Released,
    }

    pub struct Slider {
        pub state: SliderState,
        pub pos: Vec2,
        pub length: f32,
        pub percent: f32,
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
    use std::cmp::Ordering;
    use hecs::World;
    use macroquad::{
        color::{BLACK, WHITE}, 
        input::{
            MouseButton, 
            is_mouse_button_down, 
            is_mouse_button_pressed, 
            mouse_wheel
        }, 
        math::vec2, 
        time::get_frame_time,
    };
    use crate::{
        get_virtual_mouse, 
        context::Context, 
        draw::{DrawOrder, Sprite, draw_buffer::DrawBuffer}, 
        utils::{rect, rect_outline},
        audio::SoundName,
    };
    use super::components::*;

    pub fn draw_ui_rects(world: &mut World, draw: &mut DrawBuffer) {
        world 
            .query_mut::<(&Position, &UiRect)>()
            .into_iter()
            .map(|(&Position(pos), &UiRect(rect, ord))| (rect.offset(pos), ord))
            .for_each(|(rect, ord)| {
                draw.rect(rect, BLACK, ord);
                draw.rect_lines(rect, 1.0, WHITE, ord);
            });
    }

    pub fn draw_ui_text(world: &mut World, draw: &mut DrawBuffer) {
        world 
            .query_mut::<(&Position, &UiText)>()
            .into_iter()
            .map(|(&Position(p), UiText { pos, text_box, text })| (text_box, text, p + *pos))
            .for_each(|(text_box, text, pos)| draw.text(text_box, text, pos));
    }

    pub fn draw_sliders(world: &mut World, draw: &mut DrawBuffer) {
        world 
            .query_mut::<(&Position, &Slider)>()
            .into_iter()
            .map(|(&Position(pos), slider)| (slider.get_line(pos), slider.get_knob(pos)))
            .for_each(|((p0, p1), outer_rect)| {
                draw.line(p0, p1, 2.0, WHITE, None);
                let inner_rect = rect(outer_rect.size() - vec2(2.0, 2.0)).offset(outer_rect.center());
                draw.rect(outer_rect, WHITE, None);
                draw.rect(inner_rect, BLACK, None);
            });
    }

    pub fn highlight_mouseover_ui_rect(world: &mut World, draw: &mut DrawBuffer) {
        let mouse = get_virtual_mouse();

        world 
            .query_mut::<(&Position, &UiRect)>()
            .with::<&HighlightOnMouseover>()
            .into_iter()
            .map(|(&Position(pos), &UiRect(rect, ord))| (rect.offset(pos), ord))
            .find_map(|(btn_rect, ord)| match btn_rect.contains(mouse) {
                true => Some((rect_outline(btn_rect, 2.0), ord)),
                false => None,
            })
            .map(|(rect, ord)| draw.rect_lines(rect, 1.0, WHITE, ord));
    }

    pub fn grab_slider(world: &mut World) {
        if is_mouse_button_pressed(MouseButton::Left) == false { return }

        let m = get_virtual_mouse();

        world 
            .query_mut::<(&Position, &mut Slider)>()
            .into_iter()
            .find_map(|(&Position(p), slider)| match slider.get_click_area(p).contains(m) {
                true => Some(slider),
                false => None,
            })
            .map(|slider| slider.state = SliderState::Grabbed);
    }

    pub fn update_grabbed_slider_position(world: &mut World) {
        let mouse_x = get_virtual_mouse().x;

        world
            .query_mut::<(&Position, &mut Slider)>()
            .into_iter()
            .find_map(|(&Position(pos), slider)| match slider.state {
                SliderState::Grabbed => Some((mouse_x - pos.x, slider)),
                _ => None,
            })
            .map(|(x, slider)| slider.move_to(x));
    }

    pub fn release_grabbed_slider(world: &mut World) {
        if is_mouse_button_down(MouseButton::Left) { return }

        world 
            .query_mut::<&mut Slider>()
            .into_iter()
            .find_map(|Slider { state, .. }| match state {
                SliderState::Grabbed => Some(state),
                _ => None,
            })
            .map(|state| *state = SliderState::Released);
    }

    pub fn press_ui_buttons(world: &mut World) {
        if is_mouse_button_pressed(MouseButton::Left) == false { return }

        let mouse = get_virtual_mouse();
        
        world 
            .query_mut::<(&UiRect, &Position, &mut UiButton)>()
            .into_iter()
            .find_map(|(&UiRect(r, _), &Position(p), btn)| match r.offset(p).contains(mouse) {
                true => Some(btn),
                false => None,
            })
            .map(|btn| btn.press());
    }

    pub fn scroll_instructions_source_rects(world: &mut World) {
        const SCROLL_RATE: f32 = 120.0;

        let (_, wheel_y) = mouse_wheel();
        let scroll_signum = match wheel_y.total_cmp(&0.0) {
            Ordering::Equal => return,
            Ordering::Greater => -1.0,
            Ordering::Less => 1.0,
        };
        let scroll = SCROLL_RATE * scroll_signum * get_frame_time();

        world 
            .query_mut::<&mut Sprite>()
            .with::<&Instructions>()
            .into_iter()
            .map(|spr| (spr.size().y, spr.get_source_rect_mut()))
            .filter_map(|(texture_h, src_r)| src_r.map(|r| (texture_h - r.h, r)))
            .filter(|&(y_max, _)| y_max > 0.0)
            .for_each(|(y_max, r)| r.y = f32::clamp(r.y + scroll, 0.0, y_max));
    }

    pub fn toggle_instructions_scroll_indicator_visibility(ctx: &mut Context) {
        let Some((top_visibile, bot_visible)) = ctx.world
            .query_mut::<&mut Sprite>()
            .with::<&Instructions>()
            .into_iter()
            .find_map(|spr| spr.get_source_rect().map(|src_r| (spr.size().y, src_r)))
            .map(|(max_h, src_r)| (src_r.y > 0.0, src_r.bottom() < max_h))
            else { return };

        ctx.world 
            .query_mut::<(&ScrollIndicator, &mut Sprite)>()
            .into_iter()
            .for_each(|(ind, spr)| spr.set_visible(match ind {
                ScrollIndicator::Up => top_visibile,
                ScrollIndicator::Down => bot_visible,
            }));
    }
    
    pub fn handle_simple_button_press(ctx: &mut Context) -> Option<UiSimpleButtonType> {
        ctx.world 
            .query_mut::<(&UiSimpleButtonType, &mut UiButton)>()
            .into_iter()
            .find_map(|(btn_type, btn)| match btn.is_pressed() {
                true => Some(*btn_type),
                false => None,
            })
            .or_else(UiSimpleButtonType::get_key_pressed)
            .inspect(|btn| {
                let sound = match btn {
                    UiSimpleButtonType::Yes => SoundName::GuiYes,
                    UiSimpleButtonType::No => SoundName::GuiNo,
                };
                ctx.audio.play_sound(sound);
            })
    }

    pub fn press_and_handle_simple_ui_buttons(ctx: &mut Context) -> Option<UiSimpleButtonType> {
        press_ui_buttons(&mut ctx.world);
        handle_simple_button_press(ctx)
    }

    pub fn handle_radio_button_press(ctx: &mut Context) {
        let siblings_to_deselect = ctx.world 
            .query_mut::<(&mut UiRadioButton, &mut UiButton)>()
            .into_iter()
            .filter_map(|(radio_btn, btn)| match btn.is_pressed() && !radio_btn.selected {
                true => { 
                    radio_btn.selected = true;
                    ctx.audio.play_sound(SoundName::GuiNo);
                    Some(radio_btn.sibling)
                },
                false => None,
            })
            .collect::<Vec<_>>();

        siblings_to_deselect.into_iter().for_each(|id| {
            let sibling_btn = ctx.world.query_one_mut::<&mut UiRadioButton>(id).unwrap();
            sibling_btn.selected = false;
        });
    }

    pub fn offset_scroll_indicator_sprites(ctx: &mut Context) {
        ctx.world 
            .query_mut::<(&mut Sprite, &mut SpriteOffsetTimer)>()
            .with::<&ScrollIndicator>()
            .into_iter()
            .for_each(|(spr, SpriteOffsetTimer { offset_inc, timer })| if timer.elapsed() {
                *offset_inc *= -1.0;
                *spr.get_offset_mut() += *offset_inc;
            })
    }

    /// Convenience function that bundles systems which update title screen entities
    /// and returns which button the user pressed (Back or Play), if any.
    pub fn update_title_screen_schedule(ctx: &mut Context) -> Option<UiSimpleButtonType> {
        press_ui_buttons(&mut ctx.world);
        scroll_instructions_source_rects(&mut ctx.world);
        toggle_instructions_scroll_indicator_visibility(ctx);
        offset_scroll_indicator_sprites(ctx);
        handle_simple_button_press(ctx)
    }

    /// Convenice function that bundles systems which draw title screen entities.
    pub fn draw_default_ui_screen_schedule(ctx: &mut Context) {
        let Context { world, draw, .. } = ctx;
        draw_ui_sprites(world, draw);
        draw_ui_rects(world, draw);
        draw_ui_text(world, draw);
        highlight_mouseover_ui_rect(world, draw);
    }

    pub fn draw_ui_sprites(world: &mut World, draw: &mut DrawBuffer) {
        world
            .query_mut::<(&Position, &Sprite, &Option<DrawOrder>)>()
            .with::<&Ui>()
            .into_iter()
            .for_each(|(&Position(pos), spr, &ord)| draw.sprite(spr, pos, ord));
    }
}

pub mod entities {
    use hecs::{Entity, Bundle, EntityBuilder};
    use macroquad::math::{Vec2, vec2};
    use crate::{
        SCREEN_RECT,        
        context::Context,         
        draw::{Sprite, draw_buffer::Text},
        utils::{Timer, TimerBuilder, rect},
    };
    use super::{components::*, consts::*};

    pub fn new_main_menu_button_builder(position: Vec2) -> EntityBuilder {
        new_button_builder(position, "Main Menu")
    }

    pub fn new_back_button_builder(position: Vec2) -> EntityBuilder {
        new_button_builder(position, "Back")
    }

    pub fn new_play_button_builder(position: Vec2) -> EntityBuilder {
        new_button_builder(position, "Play")
    }

    fn new_button_builder(position: Vec2, label: &'static str) -> EntityBuilder {
        let mut builder = EntityBuilder::new();
        
        builder.add_bundle(
            (
                Ui,
                UiButton::default(),
                UiRect(DEFAULT_BTN_RECT, GuiDrawLayers::Button.order()),
                HighlightOnMouseover,
                Position(position),
                UiText {
                    pos: Vec2::ZERO, 
                    text_box: BUTTON_TEXT_BOX,
                    text: Text::Str(label),
                },
            )
        );

        builder
    }

    pub fn new_instructions_bundle(mut instructions_sprite: Sprite) -> impl Bundle {
        instructions_sprite.set_source_rect(Some(INSTRUCTIONS_SOURCE_RECT));

        (
            Ui,
            Instructions,
            Position(INSTRUCTIONS_POSITION),
            instructions_sprite,
            GuiDrawLayers::InstructionTexture.order(),
            UiRect(rect(INSTRUCTIONS_SIZE), GuiDrawLayers::Background.order()),
        )
    }

    pub fn new_ui_title_text_bundle(title: &'static str) -> impl Bundle {
        (
            Ui,
            Position(vec2(SCREEN_RECT.right() * 0.5, SCREEN_RECT.top())),
            UiText {
                pos: Vec2::ZERO,
                text_box: UI_TITLE_TEXT_TEXTBOX,
                text: Text::Str(title),
            },
        )
    }

    /// Convenience function to spawn a Play and Back button near the bottom of the screen,
    /// below the instructions windows. 
    pub fn spawn_default_instructions_menu_buttons(ctx: &mut Context) {
        let mut play_btn_bundle = new_play_button_builder(PLAY_BTN_POS);
        let play_btn = play_btn_bundle.add(UiSimpleButtonType::Yes).build();
        ctx.world.spawn(play_btn);

        let mut back_btn_bundle = new_back_button_builder(BACK_BTN_POS);
        let back_btn = back_btn_bundle.add(UiSimpleButtonType::No).build();
        ctx.world.spawn(back_btn);
    }

    pub fn spawn_default_gameover_menu_buttons(ctx: &mut Context) {
        let mut play_btn_bundle = new_button_builder(GAMEOVER_PLAY_BTN_POS, "Play Again");
        let play_btn = play_btn_bundle.add(UiSimpleButtonType::Yes).build();
        ctx.world.spawn(play_btn);

        let mut back_btn_bundle = new_button_builder(GAMEOVER_BACK_BTN_POS, "Main Menu");
        let back_btn = back_btn_bundle.add(UiSimpleButtonType::No).build();
        ctx.world.spawn(back_btn);
    }

    pub fn spawn_insctruction_scroll_indicators(ctx: &mut Context) {
        let [x, y] = INSTRUCTIONS_POSITION.to_array();
        let [w, h] = INSTRUCTIONS_SIZE.to_array();
        let [top_positions, bot_positions] = {
            let q_w = w * 0.25;
            let half_h = h * 0.5;
            let top_y = y - half_h;
            let bot_y = y + half_h;
            [
                [vec2(x - q_w, top_y), vec2(x, top_y), vec2(x + q_w, top_y)],
                [vec2(x - q_w, bot_y), vec2(x, bot_y), vec2(x + q_w, bot_y)],
            ]
        };

        pub const INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_INC: Vec2 = vec2(0.0, 5.0);
        pub const INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_TIMER: Timer = TimerBuilder::new(0.5).build();

        let spr = ctx.assets.get_sprite("instructions_scroll_indicator");
        let indicator_entity = |(ind, pos, spr, offset_inc)| (
            Ui,
            ind,
            Position(pos),
            spr,
            GuiDrawLayers::InstructionScrollIndicator.order(),
            SpriteOffsetTimer {
                offset_inc,
                timer: INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_TIMER,
            },
        );
        let top_indicators = top_positions
            .into_iter()
            .map(|pos| (
                ScrollIndicator::Up, 
                pos, 
                spr.clone().with_offset(INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_INC * 1.6),
                INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_INC
            ))
            .map(indicator_entity);

        let bot_indicators = bot_positions
            .into_iter()
            .map(|pos| (
                ScrollIndicator::Down,
                pos,
                spr.clone_sprite()
                    .with_flip_y(true)
                    .with_offset(-INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_INC * 1.6),
                -INSTRUCTIONS_SCROLL_INDICATOR_OFFSET_INC,
            ))
            .map(indicator_entity);

        ctx.world.spawn_batch(std::iter::chain(top_indicators, bot_indicators));
    }

    /// Convenience function to spawn the default layout for instructions screen.
    /// Title text on top, Instructions in the middle, play and back buttons on the bottom
    pub fn spawn_default_title_screen_entities(
        ctx: &mut Context, 
        title_text: &'static str, 
        instructions_sprite_name: &'static str,
    ) {
        ctx.world.spawn(new_ui_title_text_bundle(title_text));
        let instructions_spr = ctx.assets.get_sprite(instructions_sprite_name);
        let instructions = new_instructions_bundle(instructions_spr);
        ctx.world.spawn(instructions);
        spawn_default_instructions_menu_buttons(ctx);
        spawn_insctruction_scroll_indicators(ctx);
    }

    pub fn spawn_default_gameover_screen_entities(ctx: &mut Context) {
        let gameover_board = (
            Ui,
            UiRect(rect(GAMEOVER_UI_BG_RECT_SIZE), GuiDrawLayers::Background.order()),
            Position(GAMEOVER_UI_POSITION),
            UiText {
                pos: vec2(0.0, -GAMEOVER_UI_BG_RECT_SIZE.y * 0.5 + 10.0),
                text_box: GAMEOVER_TEXT_TEXTBOX,
                text: Text::Str("Game Over!"),
            },
        );

        ctx.world.spawn(gameover_board);

        spawn_default_gameover_menu_buttons(ctx);
    }

    pub fn spawn_radio_buttons(
        ctx: &mut Context, 
        top_btn_label: &'static str,
        bot_btn_label: &'static str,
        position: Vec2,
        is_top_selected: bool,
    ) -> [Entity; 2] {
        let btn_ids = ctx.world.reserve_entities(2).collect::<Vec<_>>();
        let top_btn_id = btn_ids[0];
        let bot_btn_id = btn_ids[1];

        let btn_entity = |pos, (selected, sibling), label| (
            Ui,
            Position(pos),
            UiRadioButton {
                selected,
                sibling,
            },
            UiButton::default(),
            UiRect(DEFAULT_BTN_RECT, GuiDrawLayers::Button.order()),
            HighlightOnMouseover,
            UiText {
                pos: Vec2::ZERO, 
                text_box: RADIO_BTN_TEXT_BOX,
                text: Text::Str(label),
            },
        );
        
        ctx.world.insert(
            top_btn_id, 
            btn_entity(position + vec2(0.0, -16.0), (is_top_selected, bot_btn_id), top_btn_label),
        ).unwrap();

        ctx.world.insert(
            bot_btn_id, 
            btn_entity(position + vec2(0.0, 16.0), (!is_top_selected, top_btn_id), bot_btn_label),
        ).unwrap();

        [top_btn_id, bot_btn_id]
    }
}
