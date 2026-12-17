// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/game/instance-list-dropdown.slint`: the sort and group selectors of
//! the instance list's toolbar.
//!
//! The head is the `.slint` component's: a surface-1 label chip, the selected
//! option's label and a 14px chevron, in one surface-0 box with a 4px radius.
//! The menu is iced's `pick_list`: it owns opening, closing, the pointer, the
//! keyboard and the panel, so the port has no `Dropdown` global to route a
//! `choose-serial` through and no anchor to compute.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `pick_list` draws its own field, which is a text and a handle in one row,
//!   so the chip and the 13px selection cannot be its content. The head is the
//!   layer under a `pick_list` whose field is transparent and `Length::Fill`,
//!   which keeps the clicks, the menu and the keyboard in iced's widget while
//!   the pixels are the `.slint`'s. Its padding makes that invisible field
//!   exactly [`HEIGHT`] tall, so the whole head is live.
//! * The chevron is a small canvas widget that flips over 200ms `ease-in-out`
//!   (a vertical scale from +100% to -100%) with the `.slint` opacity dip.
//! * `overflow: elide` on the selected label: iced shapes no ellipsis, so the
//!   label is one unwrapped line that the box clips.
//! * `dropdown-id` names the dropdown to the `Dropdown` global so the global's
//!   chosen key finds its way back. `pick_list` hands the choice to its own
//!   closure, so the id is kept for the caller's bookkeeping and nothing else.
//! * `out property <bool> opened` is read by the screen, which hands it to the
//!   chevron; iced's `pick_list` reports open and close as [`Message::Opened`].

use iced::advanced::Widget;
use iced::advanced::graphics::geometry::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::{LineHeight, Shaping};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell};
use iced::animation::{Animation, Easing};
use iced::widget::overlay::menu;
use iced::widget::pick_list::{self, Handle, Icon, PickList};
use iced::widget::{Stack, canvas, container, row, text};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Pixels, Rectangle, Shadow,
    Size, Theme, Vector, mouse, window,
};

use crate::graphics::Tokens;
use crate::graphics::components::DropdownOption;

/// `height: 25px`.
const HEIGHT: f32 = 25.0;

/// `border-radius: 4px`, on the root and on the label chip.
const RADIUS: f32 = 4.0;

/// `font-size: 13px` on the chip's label and on the selection.
const TEXT_SIZE: f32 = 13.0;

/// The line height iced's `pick_list` defaults to, taken as the text's height so
/// that [`FIELD_PADDING_Y`] can produce [`HEIGHT`].
const LINE_HEIGHT: f32 = 1.3;

/// The label chip's `padding-left` and `padding-right`.
const LABEL_PADDING_X: f32 = 12.0;

/// The selected box's `padding-left` and `padding-right`.
const SELECTED_PADDING_X: f32 = 12.0;

/// `AppIcon { size: 14px }`, the chevron.
const CHEVRON_SIZE: f32 = 14.0;

/// `Theme.default-text-color.transparentize(0.1)` on the chip, the selection and
/// the chevron.
const LABEL_ALPHA: f32 = 0.9;

/// The padding that makes iced's field [`HEIGHT`] tall with its text centred.
const FIELD_PADDING_Y: f32 = (HEIGHT - TEXT_SIZE * LINE_HEIGHT) / 2.0;

/// `option-touch.has-hover ? #ffffff1f`, from
/// `overlays/dropdown-overlay.slint`: the same panel `DropdownSelect` draws.
const MENU_HOVERED: u8 = 0x1f;

/// `drop-shadow-blur: 10px` on that panel.
const MENU_SHADOW_BLUR: f32 = 10.0;

/// This dropdown's messages.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// `select(string)`: the key of the option that was picked.
    Select(String),
    /// The `opened` out property: the menu was opened or closed.
    Opened(bool),
}

/// A sort or group selector.
pub struct InstanceListDropdown {
    label: String,
    selected: String,
    options: Vec<DropdownOption>,
    selected_key: String,
    dropdown_id: String,
    opened: bool,
}

impl InstanceListDropdown {
    /// The `.slint` component's defaults: an empty label and selection, no
    /// options, no key and the `instance-list` id.
    pub fn new(options: Vec<DropdownOption>) -> Self {
        Self {
            label: String::new(),
            selected: String::new(),
            options,
            selected_key: String::new(),
            dropdown_id: "instance-list".to_string(),
            opened: false,
        }
    }

    /// `label`: the chip's text, `@tr("Sort")` or `@tr("Group")`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `selected`: the display text of the current choice.
    pub fn selected(mut self, selected: impl Into<String>) -> Self {
        self.selected = selected.into();
        self
    }

    /// `selected-key`: the key the menu marks as current.
    pub fn selected_key(mut self, selected_key: impl Into<String>) -> Self {
        self.selected_key = selected_key.into();
        self
    }

    /// `dropdown-id`, kept for the caller: the port's menu does not route
    /// through a global.
    pub fn dropdown_id(mut self, dropdown_id: impl Into<String>) -> Self {
        self.dropdown_id = dropdown_id.into();
        self
    }

    /// `opened`: the chevron turns over while the menu is down.
    pub fn opened(mut self, opened: bool) -> Self {
        self.opened = opened;
        self
    }

    /// The id this dropdown was given; the `.slint` property is what the
    /// `Dropdown` global keyed on.
    pub fn id(&self) -> &str {
        &self.dropdown_id
    }

    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let field = self.field(tokens);

        Stack::new()
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .push(self.head(tokens))
            .push(field)
            .into()
    }

    /// The chip, the selection and the chevron: the pixels of the head.
    fn head(&self, tokens: Tokens) -> Element<'static, Message> {
        let label = alpha(tokens.default_text_color, LABEL_ALPHA);

        // `label-box`'s `padding-top`/`padding-bottom` centre a 13px text in a
        // 25px row, which is also what `vertical-stretch: 0` leaves it at.
        let chip = container(
            text(self.label.clone())
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .color(label),
        )
        .height(Length::Fixed(HEIGHT))
        .padding(Padding {
            top: 0.0,
            right: LABEL_PADDING_X,
            bottom: 0.0,
            left: LABEL_PADDING_X,
        })
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_| filled(tokens.surface_1, RADIUS));

        let chevron: Element<'static, Message> = Element::new(FlipChevron {
            tokens,
            opened: self.opened,
        });

        let selected = container(
            text(self.selected.clone())
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .color(label)
                .wrapping(iced::widget::text::Wrapping::None),
        )
        .width(Length::Fill)
        .clip(true);

        let selection = container(row![selected, chevron].align_y(iced::Alignment::Center))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: SELECTED_PADDING_X,
                bottom: 0.0,
                left: SELECTED_PADDING_X,
            })
            .align_y(iced::alignment::Vertical::Center)
            .clip(true);

        container(row![chip, selection].height(Length::Fixed(HEIGHT)))
            .width(Length::Fill)
            .height(Length::Fixed(HEIGHT))
            .style(move |_| filled(tokens.surface_0, RADIUS))
            .into()
    }

    /// iced's `pick_list`, drawn transparent and laid over the head so the
    /// clicks, the menu and the keyboard stay iced's.
    fn field(&self, tokens: Tokens) -> Element<'static, Message> {
        let selected = self
            .options
            .iter()
            .find(|option| option.key == self.selected_key)
            .cloned();

        PickList::new(self.options.clone(), selected, |option: DropdownOption| {
            Message::Select(option.key)
        })
        .width(Length::Fill)
        .padding(Padding {
            top: FIELD_PADDING_Y,
            right: 0.0,
            bottom: FIELD_PADDING_Y,
            left: 0.0,
        })
        .text_size(Pixels(TEXT_SIZE))
        .font(tokens.body_font())
        .handle(handle())
        .style(|_, _| pick_list::Style {
            text_color: Color::TRANSPARENT,
            placeholder_color: Color::TRANSPARENT,
            handle_color: Color::TRANSPARENT,
            background: Background::Color(Color::TRANSPARENT),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 0.0.into(),
            },
        })
        .menu_style(move |_| menu_style(tokens))
        .on_open(Message::Opened(true))
        .on_close(Message::Opened(false))
        .into()
    }
}

/// `AppIcon { name: "chevron-down"; transform-scale-y: (1.0 - 2.0 * flip) * 100%;
/// opacity: 1.0 - 0.3 * (1.0 - abs(1.0 - 2.0 * flip)) }`, animated over 200ms
/// `ease-in-out`.
struct FlipChevron {
    tokens: Tokens,
    opened: bool,
}

#[derive(Debug)]
struct FlipState {
    progress: Animation<f32>,
    value: f32,
    target: f32,
}

impl FlipState {
    fn new(opened: bool) -> Self {
        let value = f32::from(opened);

        Self {
            progress: Animation::new(value)
                .duration(std::time::Duration::from_millis(200))
                .easing(Easing::EaseInOut),
            value,
            target: value,
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for FlipChevron {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(CHEVRON_SIZE), Length::Fixed(CHEVRON_SIZE))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(
            limits,
            Length::Fixed(CHEVRON_SIZE),
            Length::Fixed(CHEVRON_SIZE),
        )
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<FlipState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(FlipState::new(self.opened))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else {
            return;
        };

        let state = tree.state.downcast_mut::<FlipState>();
        let target = f32::from(self.opened);

        if state.target != target {
            state.target = target;
            state.progress.go_mut(target, *now);
        }

        state.value = state.progress.interpolate_with(|value| value, *now);

        if state.progress.is_animating(*now) {
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<FlipState>();
        let bounds = layout.bounds();
        let scale_y = 1.0 - 2.0 * state.value;
        let opacity = 1.0 - 0.3 * (1.0 - (1.0 - 2.0 * state.value).abs());
        let color = alpha(fade_label(self.tokens), opacity);

        let Some(glyph) = crate::graphics::icons::glyph("chevron-down") else {
            return;
        };

        let mut frame = canvas::Frame::new(&*renderer, Size::new(CHEVRON_SIZE, CHEVRON_SIZE));
        let center = frame.center();
        frame.translate(Vector::new(center.x, center.y));
        frame.scale_nonuniform(Vector::new(1.0, scale_y));
        frame.translate(Vector::new(-center.x, -center.y));

        let scale = CHEVRON_SIZE / glyph.viewbox;
        frame.scale(scale);
        frame.fill(&glyph.fill, color);

        if let Some(width) = glyph.stroke_width {
            frame.stroke(
                &glyph.stroke,
                canvas::Stroke::default()
                    .with_color(color)
                    .with_width(width * scale)
                    .with_line_cap(canvas::LineCap::Round)
                    .with_line_join(canvas::LineJoin::Round),
            );
        }

        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_geometry(frame.into_geometry());
        });
    }
}

fn fade_label(tokens: Tokens) -> Color {
    alpha(tokens.default_text_color, LABEL_ALPHA)
}

/// The head draws the chevron, so the field's own handle is the one iced insists
/// on and nobody sees.
fn handle() -> Handle<Font> {
    Handle::Static(Icon {
        font: Font::DEFAULT,
        code_point: ' ',
        size: Some(Pixels(CHEVRON_SIZE)),
        line_height: LineHeight::default(),
        shaping: Shaping::Basic,
    })
}

/// `overlays/dropdown-overlay.slint`, the panel both dropdowns open: the values
/// are `DropdownSelect`'s port, repeated here because a menu style belongs to
/// the widget that opens it.
fn menu_style(tokens: Tokens) -> menu::Style {
    menu::Style {
        background: Background::Color(tokens.base),
        border: Border {
            color: tokens.controllers_border,
            width: 1.0,
            radius: tokens.dialog_border_radius.into(),
        },
        text_color: alpha(tokens.default_text_color, LABEL_ALPHA),
        selected_text_color: alpha(tokens.default_text_color, LABEL_ALPHA),
        selected_background: Background::Color(alpha(
            Color::WHITE,
            f32::from(MENU_HOVERED) / 255.0,
        )),
        shadow: Shadow {
            color: Color::from_rgba8(0x45, 0x00, 0x61, f32::from(0x1d_u8) / 255.0),
            offset: Vector::ZERO,
            blur_radius: MENU_SHADOW_BLUR,
        },
    }
}

fn filled(color: Color, radius: f32) -> iced::widget::container::Style {
    iced::widget::container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        ..iced::widget::container::Style::default()
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
