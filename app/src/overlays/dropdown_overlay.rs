// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The list a dropdown field opens, mounted
//! at the app root so no clipping container cuts it off.
//!
//! The panel keeps its final size while its viewport grows from the anchor over
//! 200ms `ease`, or shrinks back for the closing half; the rows are 26px with
//! 4px gaps, a 10px/8px inset and the 1px `controllers-border` hairline, and a
//! row eases its fill over 30ms. The panel is mounted by the shell until the
//! leave timer has played out, so the closing animation is not a snap.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::widget::{MouseArea, column, container, mouse_area, row, space, stack, text};
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Pixels, Point, Rectangle, Shadow,
    Size, Theme, Vector, mouse, window,
};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, DropdownOption, Reveal};

/// `natural-height: 18px + count * 26px + max(0, count - 1) * 4px`.
const PANEL_PADDING: f32 = 18.0;
const ROW_HEIGHT: f32 = 26.0;
const ROW_SPACING: f32 = 4.0;

/// The inner list: `padding: 8px 10px`, a 4px gap, inside the 1px border.
const LIST_PADDING: Padding = Padding {
    top: 8.0,
    right: 10.0,
    bottom: 8.0,
    left: 10.0,
};

/// `panel.border-radius: Theme.dialog-border-radius`.
const BORDER_WIDTH: f32 = 1.0;

/// `drop-shadow-color: #4500611d`, `drop-shadow-blur: 10px`.
const SHADOW: Color = Color::from_rgba8(0x45, 0x00, 0x61, 0x1d as f32 / 255.0);

/// The current entry's `#ffffff17` and the hovered row's `#ffffff1f` white
/// veils. They are composited over the panel's `base` in sRGB rather than passed
/// as translucent fills: the renderer blends in linear RGB, which makes a 9%
/// white veil look several times brighter than intended.
const CURRENT_VEIL: f32 = 23.0 / 255.0;
const HOVER_VEIL: f32 = 31.0 / 255.0;

/// `animate background { duration: 30ms }` on a row.
const ROW_FADE: Duration = Duration::from_millis(30);

/// The labels: `font-size: 12px`, `transparentize(0.1)`.
const LABEL_SIZE: f32 = 12.0;
const LABEL_ALPHA: f32 = 0.9;

/// The list a dropdown opens.
#[derive(Debug, Clone, PartialEq)]
pub struct DropdownOverlay {
    open: bool,
    current: String,
    options: Vec<DropdownOption>,
    anchor_x: f32,
    anchor_y: f32,
    anchor_width: f32,
    expand_upwards: bool,
    natural_height: f32,
}

impl DropdownOverlay {
    /// The defaults: closed, anchored at the origin and growing
    /// downwards.
    pub fn new() -> Self {
        Self {
            open: false,
            current: String::new(),
            options: Vec::new(),
            anchor_x: 0.0,
            anchor_y: 0.0,
            anchor_width: 0.0,
            expand_upwards: false,
            natural_height: 0.0,
        }
    }

    /// `Dropdown.open`.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// `Dropdown.current`: the key drawn in the filled row.
    pub fn current(mut self, current: impl Into<String>) -> Self {
        self.current = current.into();
        self
    }

    /// `Dropdown.options`.
    pub fn options(mut self, options: impl IntoIterator<Item = DropdownOption>) -> Self {
        self.options = options.into_iter().collect();
        self
    }

    /// `anchor-x`, `anchor-y` and `anchor-width`: the box the panel grows out of.
    pub fn anchor(mut self, x: f32, y: f32, width: f32) -> Self {
        self.anchor_x = x;
        self.anchor_y = y;
        self.anchor_width = width;
        self
    }

    /// `Dropdown.expand-upwards`: the panel opens above the anchor.
    pub fn expand_upwards(mut self, expand_upwards: bool) -> Self {
        self.expand_upwards = expand_upwards;
        self
    }

    /// `natural-height`, derived from the entry count.
    pub fn natural_height(mut self, natural_height: f32) -> Self {
        self.natural_height = natural_height;
        self
    }

    /// `option-count`: the number of entries in the list.
    pub fn option_count(&self) -> usize {
        self.options.len()
    }

    /// `natural-height` from the entry count.
    pub fn height_for(count: usize) -> f32 {
        PANEL_PADDING + count as f32 * ROW_HEIGHT + count.saturating_sub(1) as f32 * ROW_SPACING
    }

    /// The layer, including its outside-click shield and its reveal animation.
    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let mut rows = column![].spacing(ROW_SPACING).width(Length::Fill);

        for option in &self.options {
            let selected = option.key == self.current;
            let label = container(
                text(option.label.clone())
                    .size(Pixels(LABEL_SIZE))
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .wrapping(Wrapping::None),
            )
            .width(Length::Fill)
            .clip(true);

            let mut line = row![].spacing(8.0).align_y(iced::Alignment::Center);
            if !option.icon.is_empty() {
                line = line.push(AppIcon::new(tokens, option.icon.clone()).size(14.0));
            }

            let content: Element<'static, Message> = line
                .push(label)
                .padding(Padding {
                    top: 0.0,
                    right: 8.0,
                    bottom: 0.0,
                    left: 8.0,
                })
                .width(Length::Fill)
                .height(Length::Fixed(ROW_HEIGHT))
                .align_y(iced::Alignment::Center)
                .into();

            rows = rows.push(DropdownRow {
                tokens,
                selected,
                key: option.key.clone(),
                content,
            });
        }

        let panel = container(rows)
            .padding(LIST_PADDING)
            .width(Length::Fixed(self.anchor_width))
            .height(Length::Fixed(self.natural_height))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.base)),
                border: Border {
                    color: tokens.controllers_border,
                    width: BORDER_WIDTH,
                    radius: tokens.dialog_border_radius.into(),
                },
                shadow: Shadow::default(),
                ..container::Style::default()
            });

        // Swallows the wheel over the panel so the scroller beneath it does not
        // move.
        let panel = MouseArea::new(panel)
            .on_press(Message::Consumed)
            .on_scroll(|_| Message::Consumed);

        let panel: Element<'static, Message> = Reveal::new(panel, self.open)
            .flip_y(self.expand_upwards)
            .shadow(
                Shadow {
                    color: SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: 10.0,
                },
                tokens.dialog_border_radius,
            )
            .into();

        let positioned = container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Left)
            .align_y(iced::alignment::Vertical::Top)
            .padding(Padding {
                top: self.anchor_y.max(0.0),
                right: 0.0,
                bottom: 0.0,
                left: self.anchor_x.max(0.0),
            });

        let dismiss: Element<'static, Message> =
            mouse_area(space().width(Length::Fill).height(Length::Fill))
                .on_press(Message::Dismissed)
                .on_scroll(|_| Message::Consumed)
                .into();

        stack![dismiss, positioned]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

impl Default for DropdownOverlay {
    fn default() -> Self {
        Self::new()
    }
}

/// One row: hover/current fill with a 30ms background ease, and the press that
/// reports the key.
struct DropdownRow {
    tokens: Tokens,
    selected: bool,
    key: String,
    content: Element<'static, Message>,
}

#[derive(Debug)]
struct RowState {
    hover: Animation<f32>,
    value: f32,
    hovered: bool,
    pressed: bool,
    last: Option<bool>,
}

impl RowState {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0)
                .duration(ROW_FADE)
                .easing(Easing::Linear),
            value: 0.0,
            hovered: false,
            pressed: false,
            last: None,
        }
    }
}

impl Widget<Message, Theme, iced::Renderer> for DropdownRow {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(ROW_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<RowState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(RowState::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fixed(ROW_HEIGHT), Size::ZERO);
        let child = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(size, size),
        );

        layout::Node::with_children(size, vec![child])
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let hovered = cursor.is_over(layout.bounds());
        let state = tree.state.downcast_mut::<RowState>();

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.pressed => {
                state.pressed = false;
                shell.capture_event();

                if hovered {
                    shell.publish(Message::Chosen(self.key.clone()));
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.last != Some(hovered) {
                    state.last = Some(hovered);
                    state.hover.go_mut(f32::from(hovered), *now);
                }

                if state.hover.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        let now = Instant::now();
        state.value = if state.hover.is_animating(now) {
            state.hover.interpolate_with(|value| value, now)
        } else if hovered {
            1.0
        } else {
            0.0
        };
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::None
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<RowState>();
        let bounds = layout.bounds();
        let fill = if self.selected {
            over(self.tokens.base, Color::WHITE, CURRENT_VEIL)
        } else {
            over(self.tokens.base, Color::WHITE, HOVER_VEIL * state.value)
        };

        renderer.fill_quad(
            renderer::Quad {
                bounds,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: self.tokens.controllers_border_radius.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fill),
        );

        if let Some(child) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        }
    }
}

impl From<DropdownRow> for Element<'static, Message> {
    fn from(row: DropdownRow) -> Self {
        Self::new(row)
    }
}

/// `DropdownOverlay`'s callback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Message {
    /// A row was pressed: its key becomes `Dropdown.chosen`, the serial bumps and
    /// the list closes.
    Chosen(String),
    /// The outside shield was pressed or the wheel was swallowed.
    Dismissed,
    /// A press on the panel's own padding, or a wheel over it, was consumed so
    /// it neither closes the list nor scrolls the scroller beneath it.
    Consumed,
}

fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

fn over(base: Color, veil: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    Color {
        r: base.r * (1.0 - amount) + veil.r * amount,
        g: base.g * (1.0 - amount) + veil.g * amount,
        b: base.b * (1.0 - amount) + veil.b * amount,
        a: 1.0,
    }
}

/// The app-root dropdown's own state: which select opened the list, its options
/// and where the panel is anchored.
#[derive(Debug, Clone, Default)]
pub struct Dropdown {
    open: bool,
    options: Vec<DropdownOption>,
    current: String,
    owner: String,
    anchor: (f32, f32, f32),
    expand_upwards: bool,
}

impl Dropdown {
    /// Opens the list for `owner` at `anchor`.
    pub fn open(
        &mut self,
        options: Vec<DropdownOption>,
        current: impl Into<String>,
        owner: impl Into<String>,
        anchor: (f32, f32, f32),
    ) {
        self.open = true;
        self.options = options;
        self.current = current.into();
        self.owner = owner.into();
        self.anchor = anchor;
        self.expand_upwards = false;
    }

    /// Closes the list.
    pub fn close(&mut self) {
        self.open = false;
    }

    /// Whether any select's list is up.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Whether the list belongs to `owner`.
    pub fn is_open_for(&self, owner: &str) -> bool {
        self.open && self.owner == owner
    }

    /// The select the open list belongs to.
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The dropdown layer.
    pub fn overlay(&self, tokens: Tokens) -> Element<'static, Message> {
        DropdownOverlay::new()
            .open(self.open)
            .current(self.current.clone())
            .options(self.options.clone())
            .anchor(self.anchor.0, self.anchor.1, self.anchor.2)
            .expand_upwards(self.expand_upwards)
            .natural_height(DropdownOverlay::height_for(self.options.len()))
            .view(tokens)
    }
}

use crate::overlays::state::OverlayContext;
use crate::overlays::state::Overlays;
use crate::screens::ScreenContext;
use crate::shell::Message as ShellMessage;
use iced::Task;

impl Overlays {
    /// The app-root dropdown list's press: a chosen key goes back to the field
    /// that opened it through the owner id, and an outside press closes it.
    pub(crate) fn dropdown_overlay_message(
        &mut self,
        message: crate::overlays::dropdown_overlay::Message,
        cx: &mut OverlayContext<'_>,
    ) -> Task<ShellMessage> {
        use crate::overlays::dropdown_overlay::Message as Overlay;

        match message {
            Overlay::Chosen(key) => {
                let owner = self.dropdown.owner().to_owned();
                self.dropdown.close();

                match owner.as_str() {
                    crate::overlays::settings::settings_general::LANGUAGE_DROPDOWN => self
                        .settings_message(
                            crate::overlays::settings::controller::Message::General(
                                crate::overlays::settings::settings_general::Message::Language(key),
                            ),
                            cx,
                        ),
                    "instance-sort" => {
                        let mut scx = ScreenContext {
                            shared: &mut *cx.shared,
                            overlays: self,
                            services: &mut *cx.services,
                        };
                        cx.screens
                            .game_message(crate::screens::game::Message::SetSort(key), &mut scx)
                    }
                    "instance-group" => {
                        let mut scx = ScreenContext {
                            shared: &mut *cx.shared,
                            overlays: self,
                            services: &mut *cx.services,
                        };
                        cx.screens
                            .game_message(crate::screens::game::Message::SetGroup(key), &mut scx)
                    }
                    other => {
                        log::debug!(
                            target: "app",
                            "the dropdown owned by '{other}' chose '{key}', with no surface to route it to"
                        );

                        Task::none()
                    }
                }
            }
            Overlay::Dismissed => {
                self.dropdown.close();

                Task::none()
            }
            Overlay::Consumed => Task::none(),
        }
    }
}

#[cfg(test)]
mod tests {
    use iced::{Color, Element, Length, Theme};

    use super::{DropdownOverlay, Message};
    use crate::graphics::Tokens;
    use crate::graphics::widgets::DropdownOption;

    #[test]
    fn the_list_counts_its_options() {
        let options = DropdownOverlay::new().options([
            DropdownOption {
                key: "a".into(),
                label: "A".into(),
                icon: String::new(),
            },
            DropdownOption {
                key: "b".into(),
                label: "B".into(),
                icon: String::new(),
            },
        ]);
        assert_eq!(options.option_count(), 2);
        assert_eq!(DropdownOverlay::height_for(2), 18.0 + 52.0 + 4.0);
    }

    #[test]
    fn the_layer_fills_the_window_for_its_outside_shield() {
        let closed = DropdownOverlay::new();
        let view: Element<'_, Message, Theme> = closed.view(Tokens::default());
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
    #[test]
    fn a_row_veil_is_blended_over_the_panel_base_opaque() {
        let base = Tokens::default().base;
        let selected = super::over(base, Color::WHITE, super::CURRENT_VEIL);
        let hovered = super::over(base, Color::WHITE, super::HOVER_VEIL);

        assert_eq!(selected.a, 1.0);
        assert_eq!(hovered.a, 1.0);
        assert!(
            (selected.r - (base.r * (1.0 - super::CURRENT_VEIL) + super::CURRENT_VEIL)).abs()
                < 1e-6
        );
        assert!(hovered.r > selected.r && hovered.r < 1.0);
    }
}
