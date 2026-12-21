// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `controls/dropdown-select.slint`: the field the language picker uses, and
//! the shared trigger the instance-list selectors also wrap.
//!
//! The field itself is a custom widget because the list is not drawn beneath it:
//! the app-root `overlays/dropdown-overlay.slint` owns the panel, its animation
//! and its style. The field reports an open action with its window anchor, or a
//! close action when the list it owns is already open, and its chevron turns over
//! over 200ms `ease-in-out` with the same opacity dip as the `.slint`.

use std::rc::Rc;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg::{Renderer as _, Svg as SvgImage};
use iced::advanced::text::Wrapping;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::widget::{container, row, text};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Pixels, Point, Rectangle,
    Shadow, Size, Theme, Vector, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;

/// `height: 28px`.
const HEIGHT: f32 = 28.0;

/// `font-size: 12px`.
const TEXT_SIZE: f32 = 12.0;

/// `padding-left: 8px` and `padding-right: 8px` on the field's row.
const TEXT_INSET: f32 = 8.0;

/// `select-width: 240px`.
const SELECT_WIDTH: f32 = 240.0;

/// `AppIcon { size: 14px }`, the chevron.
const CHEVRON_SIZE: f32 = 14.0;

/// `Theme.default-text-color.transparentize(0.1)`, the label and the chevron.
const LABEL: f32 = 0.9;

/// `animate background { duration: 70ms }`, linear as Slint's default easing.
const HOVER_DURATION: std::time::Duration = std::time::Duration::from_millis(70);

/// `animate chevron-flip { duration: 200ms; easing: ease-in-out }`.
const CHEVRON_DURATION: std::time::Duration = std::time::Duration::from_millis(200);

/// An option of the dropdown: the key a selection reports, the label it shows
/// and the icon the `.slint` overlay draws beside the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DropdownOption {
    pub key: String,
    pub label: String,
    pub icon: String,
}

impl std::fmt::Display for DropdownOption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.label)
    }
}

/// The window-space anchor of the panel a dropdown opens below its field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DropdownAnchor {
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

/// What a dropdown field reports: open at this anchor, or close the open list.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DropdownAction {
    Open(DropdownAnchor),
    Close,
}

/// A dropdown select field.
pub struct DropdownSelect<'a, Message> {
    tokens: Tokens,
    options: &'a [DropdownOption],
    placeholder: &'a str,
    select_width: f32,
    value: &'a str,
    opened: bool,
    on_action: Rc<dyn Fn(DropdownAction) -> Message + 'a>,
}

impl<'a, Message> DropdownSelect<'a, Message> {
    /// The `.slint` component's defaults: no placeholder, 240px wide, no value
    /// and an `on_action` that receives [`DropdownAction::Open`] or
    /// [`DropdownAction::Close`].
    pub fn new(
        tokens: Tokens,
        options: &'a [DropdownOption],
        on_action: impl Fn(DropdownAction) -> Message + 'a,
    ) -> Self {
        Self {
            tokens,
            options,
            placeholder: "",
            select_width: SELECT_WIDTH,
            value: "",
            opened: false,
            on_action: Rc::new(on_action),
        }
    }

    /// `placeholder`, shown while `value` names no option — an empty value, the
    /// "follow system" one, shows it too.
    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// `select-width`.
    pub fn select_width(mut self, width: f32) -> Self {
        self.select_width = width;
        self
    }

    /// `value`: the key of the picked option.
    pub fn value(mut self, value: &'a str) -> Self {
        self.value = value;
        self
    }

    /// `is-open`: `Dropdown.open && Dropdown.owner == dropdown-id`, which turns
    /// the chevron over.
    pub fn opened(mut self, opened: bool) -> Self {
        self.opened = opened;
        self
    }

    /// The field element, anchored to the app-root dropdown list.
    pub fn view<Renderer>(&self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone + 'a,
        Renderer: iced::advanced::Renderer
            + iced::advanced::text::Renderer<Font = Font>
            + iced::advanced::svg::Renderer
            + 'a,
    {
        let tokens = self.tokens;
        let label = self
            .options
            .iter()
            .find(|option| option.key == self.value)
            .map_or(self.placeholder, |option| option.label.as_str());
        let label = container(
            text(label)
                .size(Pixels(TEXT_SIZE))
                .font(tokens.body_font())
                .color(alpha(tokens.default_text_color, LABEL))
                .wrapping(Wrapping::None),
        )
        .width(Length::Fill)
        .clip(true);

        let chevron: Element<'a, Message, Theme, Renderer> =
            DropdownChevron::new(tokens, CHEVRON_SIZE)
                .opened(self.opened)
                .into();
        let content: Element<'a, Message, Theme, Renderer> = row![label, chevron]
            .align_y(iced::Alignment::Center)
            .padding(Padding {
                top: 0.0,
                right: TEXT_INSET,
                bottom: 0.0,
                left: TEXT_INSET,
            })
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        DropdownTrigger::field(
            tokens,
            Length::Fixed(self.select_width),
            HEIGHT,
            self.opened,
            content,
            Rc::clone(&self.on_action),
        )
        .into()
    }
}

/// The clickable box a dropdown field is drawn in: the field's background,
/// border, hover wash, press opacity and the anchor it reports when pressed.
///
/// The instance-list selector uses [`DropdownTrigger::bare`], which keeps its
/// own head pixels and takes only the press and anchor from here.
pub struct DropdownTrigger<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    tokens: Option<Tokens>,
    width: Length,
    height: f32,
    opened: bool,
    content: Element<'a, Message, Theme, Renderer>,
    on_action: Rc<dyn Fn(DropdownAction) -> Message + 'a>,
}

impl<'a, Message, Renderer> DropdownTrigger<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    /// A field with the `.slint` `value-box` chrome.
    pub fn field(
        tokens: Tokens,
        width: Length,
        height: f32,
        opened: bool,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        on_action: Rc<dyn Fn(DropdownAction) -> Message + 'a>,
    ) -> Self {
        Self {
            tokens: Some(tokens),
            width,
            height,
            opened,
            content: content.into(),
            on_action,
        }
    }

    /// A bare clickable area whose child draws its own pixels.
    pub fn bare(
        width: Length,
        height: f32,
        opened: bool,
        content: impl Into<Element<'a, Message, Theme, Renderer>>,
        on_action: Rc<dyn Fn(DropdownAction) -> Message + 'a>,
    ) -> Self {
        Self {
            tokens: None,
            width,
            height,
            opened,
            content: content.into(),
            on_action,
        }
    }
}

#[derive(Debug)]
struct TriggerState {
    hover: Animation<f32>,
    value: f32,
    hovered: bool,
    pressed: bool,
    last: Option<bool>,
}

impl TriggerState {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0)
                .duration(HOVER_DURATION)
                .easing(Easing::Linear),
            value: 0.0,
            hovered: false,
            pressed: false,
            last: None,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for DropdownTrigger<'_, Message, Renderer>
where
    Message: Clone,
    Renderer: iced::advanced::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(self.width, Length::Fixed(self.height))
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
        tree::Tag::of::<TriggerState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(TriggerState::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(self.width, Length::Fixed(self.height), Size::ZERO);
        let child = self.content.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(size, size),
        );

        layout::Node::with_children(size, vec![child])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            if let Some(child) = layout.children().next() {
                self.content.as_widget_mut().operate(
                    &mut tree.children[0],
                    child,
                    renderer,
                    operation,
                );
            }
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);

        {
            let state = tree.state.downcast_mut::<TriggerState>();

            if state.hovered != hovered {
                state.hovered = hovered;
                shell.request_redraw();
            }

            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                    state.pressed = true;
                    shell.capture_event();
                    shell.request_redraw();
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    if state.pressed =>
                {
                    state.pressed = false;
                    shell.capture_event();
                    shell.request_redraw();

                    if hovered {
                        let action = if self.opened {
                            DropdownAction::Close
                        } else {
                            DropdownAction::Open(DropdownAnchor {
                                x: bounds.x,
                                y: bounds.y + bounds.height + 4.0,
                                width: bounds.width,
                            })
                        };
                        shell.publish((self.on_action)(action));
                    }
                }
                Event::Window(window::Event::RedrawRequested(now)) => {
                    let target = f32::from(hovered);
                    if state.last != Some(hovered) {
                        state.last = Some(hovered);
                        state.hover.go_mut(target, *now);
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

        // The chevron is this widget's child and animates from `RedrawRequested`;
        // without forwarding events it would never turn over.
        if let Some(child) = layout.children().next() {
            self.content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                child,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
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
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<TriggerState>();
        let child_layout = layout.children().next();
        let (Some(child), Some(tokens)) = (child_layout, self.tokens) else {
            if let Some(child) = child_layout {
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
            return;
        };

        let draw = |renderer: &mut Renderer| {
            let fill = mix(
                tokens.controllers_background,
                tokens.controllers_background_hover,
                state.value,
            );
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        color: tokens.controllers_border,
                        width: 1.0,
                        radius: tokens.controllers_border_radius.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(fill),
            );
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                child,
                cursor,
                viewport,
            );
        };

        if state.pressed {
            renderer.with_group(bounds, renderer::Group::opacity(0.8), draw);
        } else {
            draw(renderer);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<iced::advanced::overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message, Renderer> From<DropdownTrigger<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(trigger: DropdownTrigger<'a, Message, Renderer>) -> Self {
        Self::new(trigger)
    }
}

/// The 14px chevron that turns over while its dropdown is open.
///
/// `AppIcon { name: "chevron-down"; transform-scale-y: (1 - 2 * flip) * 100%;
/// opacity: 1 - 0.3 * (1 - abs(1 - 2 * flip)) }`, 200ms `ease-in-out`.
pub struct DropdownChevron {
    tokens: Tokens,
    size: f32,
    opened: bool,
}

impl DropdownChevron {
    pub fn new(tokens: Tokens, size: f32) -> Self {
        Self {
            tokens,
            size,
            opened: false,
        }
    }

    pub fn opened(mut self, opened: bool) -> Self {
        self.opened = opened;
        self
    }
}

#[derive(Debug)]
struct ChevronState {
    progress: Animation<f32>,
    value: f32,
    target: f32,
}

impl ChevronState {
    fn new(opened: bool) -> Self {
        let value = f32::from(opened);

        Self {
            progress: Animation::new(value)
                .duration(CHEVRON_DURATION)
                .easing(Easing::EaseInOut),
            value,
            target: value,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for DropdownChevron
where
    Renderer: iced::advanced::Renderer + iced::advanced::svg::Renderer,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ChevronState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ChevronState::new(self.opened))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<ChevronState>();
        let target = f32::from(self.opened);

        if state.target != target {
            let now = match event {
                Event::Window(window::Event::RedrawRequested(now)) => *now,
                _ => Instant::now(),
            };
            state.target = target;
            state.progress.go_mut(target, now);
            shell.request_redraw();
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            state.value = if state.progress.is_animating(*now) {
                state.progress.interpolate_with(|value| value, *now)
            } else {
                state.target
            };

            if state.progress.is_animating(*now) {
                shell.request_redraw();
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<ChevronState>();
        let bounds = layout.bounds();
        let scale_y = 1.0 - 2.0 * state.value;
        let opacity = 1.0 - 0.3 * (1.0 - (1.0 - 2.0 * state.value).abs());
        let color = alpha(alpha(self.tokens.default_text_color, LABEL), opacity);

        let Some(handle) = icons::scaled_handle("chevron-down", scale_y) else {
            return;
        };

        let local = Rectangle::new(Point::ORIGIN, Size::new(self.size, self.size));
        let svg = SvgImage::new(handle).color(color);
        renderer.with_translation(Vector::new(bounds.x, bounds.y), |renderer| {
            renderer.draw_svg(svg, local, local);
        });
    }
}

impl<'a, Message, Renderer> From<DropdownChevron> for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::svg::Renderer + 'a,
{
    fn from(chevron: DropdownChevron) -> Self {
        Self::new(chevron)
    }
}

fn alpha(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Theme};

    use super::{DropdownOption, DropdownSelect};
    use crate::graphics::Tokens;

    #[test]
    fn the_field_is_as_wide_as_its_property_asks() {
        let element: Element<'_, (), Theme, iced::Renderer> =
            DropdownSelect::new(Tokens::default(), &[], |_| ()).view();

        assert_eq!(element.as_widget().size_hint().width, Length::Fixed(240.0));
    }

    #[test]
    fn an_option_shows_its_label_not_its_key() {
        let option = DropdownOption {
            key: "zh_TW".to_owned(),
            label: "繁體中文".to_owned(),
            icon: String::new(),
        };

        assert_eq!(option.to_string(), "繁體中文");
    }
}
