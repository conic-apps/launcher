// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/title-bar/quick-action-button.slint`: the field that opens the
//! command palette.
//!
//! The `.slint` component publishes `content-width` so the title bar can size the
//! wrapper it sits in. iced measures while laying out and cannot hand a number
//! back to a parent, so the widget shrinks to that width itself: a parent that
//! pins a width gets the `.slint` component's own `width: 100%` behaviour, and a
//! parent that does not gets the published width. `clip: true` is a layer, which
//! clips the placeholder to the same rectangle.
//!
//! The hotkey chip is painted by the widget rather than wrapped in a container:
//! its width comes from the text it holds. The glyph is the `.slint` component's
//! own `AppIcon { name: "search" }` and stays fixed, as it is there.

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::widget::text::Wrapping;
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Renderer, Shadow,
    Size, Theme, mouse,
};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

/// The field's `height`.
const HEIGHT: f32 = 26.0;

/// The search glyph: `x: 10px`, `size: 20px`.
const ICON_X: f32 = 10.0;
const ICON_SIZE: f32 = 20.0;
/// `icon-color: Theme.default-text-color.transparentize(0.1)`.
const ICON_TRANSPARENTIZE: f32 = 0.1;

/// The placeholder: `x: 36px`, `font-size: 13px`,
/// `color: …transparentize(0.2)`.
const LABEL_X: f32 = 36.0;
const LABEL_SIZE: f32 = 13.0;
const LABEL_TRANSPARENTIZE: f32 = 0.2;

/// What `content-width` adds after the placeholder while there is no hotkey.
const TRAILING: f32 = 12.0;

/// The hotkey chip: `height: 17px`, `x: root.width - self.width - 10px`,
/// `border-radius: 4px`, `width: hotkey-text.preferred-width + 12px`,
/// `background: Theme.surface-2.transparentize(0.3)`.
const CHIP_HEIGHT: f32 = 17.0;
const CHIP_INSET: f32 = 10.0;
const CHIP_RADIUS: f32 = 4.0;
const CHIP_PADDING: f32 = 12.0;
const CHIP_TRANSPARENTIZE: f32 = 0.3;

/// `content-width`'s other branch: the chip's own width, the 10px it is inset
/// by, and the 8px between it and the placeholder.
const CHIP_GAP: f32 = 18.0;

/// `hotkey-text`: `font-size: 11px`, `color: …transparentize(0.4)`.
const HOTKEY_SIZE: f32 = 11.0;
const HOTKEY_TRANSPARENTIZE: f32 = 0.4;

/// The field that opens the command palette: a glyph, the placeholder and the
/// hotkey chip, in one clipped row.
pub struct QuickActionButton<'a, Message> {
    tokens: Tokens,
    active: bool,
    on_press: Option<Message>,
    icon: Element<'a, Message>,
    placeholder: Element<'a, Message>,
    /// `None` while `hotkey` is empty, which is what `visible` on the chip is.
    chip: Option<Element<'a, Message>>,
}

impl<'a, Message> QuickActionButton<'a, Message>
where
    Message: 'a,
{
    pub fn new(tokens: Tokens, placeholder: &'a str) -> Self {
        Self {
            tokens,
            active: false,
            on_press: None,
            icon: AppIcon::new(tokens, "search")
                .size(ICON_SIZE)
                .color(transparentize(
                    tokens.default_text_color,
                    ICON_TRANSPARENTIZE,
                ))
                .view(),
            placeholder: iced::widget::text(placeholder)
                .size(Pixels(LABEL_SIZE))
                .font(tokens.body_font())
                .color(transparentize(
                    tokens.default_text_color,
                    LABEL_TRANSPARENTIZE,
                ))
                // The `.slint` `Text` is never given a width: it lays out at its
                // preferred width and the field is sized around it.
                .wrapping(Wrapping::None)
                .into(),
            chip: None,
        }
    }

    /// `hotkey`: the chip's text. Empty draws no chip and narrows the field.
    pub fn hotkey(mut self, hotkey: &'a str) -> Self {
        self.chip = (!hotkey.is_empty()).then(|| {
            iced::widget::text(hotkey)
                .size(Pixels(HOTKEY_SIZE))
                .font(self.tokens.body_font())
                .color(transparentize(
                    self.tokens.default_text_color,
                    HOTKEY_TRANSPARENTIZE,
                ))
                .wrapping(Wrapping::None)
                .into()
        });
        self
    }

    /// `active`: the fill an open command palette marks itself with.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// `background: root.active || touch.pressed ? surface-2 : touch.has-hover ?
    /// surface-1 : transparent`.
    fn fill(&self, pressed: bool, hovered: bool) -> Color {
        if self.active || pressed {
            self.tokens.surface_2
        } else if hovered {
            self.tokens.surface_1
        } else {
            Color::TRANSPARENT
        }
    }

    pub fn view(self) -> Element<'a, Message> {
        Element::new(self)
    }
}

#[derive(Debug, Default)]
struct State {
    /// The hover the last frame drew, so a change can ask for a new one.
    hovered: bool,
    /// Latched between the press and the release, so a drag away from the field
    /// cancels the click the way `TouchArea` does.
    pressed: bool,
}

impl<Message> Widget<Message, Theme, Renderer> for QuickActionButton<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(HEIGHT))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let max = limits.max();

        let icon = self.icon.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(ICON_SIZE, ICON_SIZE)),
        );

        let chip = self.chip.as_mut().map(|chip| {
            let text = chip.as_widget_mut().layout(
                &mut tree.children[2],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(max.width, CHIP_HEIGHT)),
            );

            (text.size().width + CHIP_PADDING, text.size(), text)
        });

        let trailing = chip
            .as_ref()
            .map_or(TRAILING, |(width, _, _)| width + CHIP_GAP);
        let label = self.placeholder.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(
                Size::ZERO,
                Size::new((max.width - LABEL_X - trailing).max(0.0), HEIGHT),
            ),
        );

        // `content-width: 36px + placeholder-text.preferred-width + (…)`
        let content = LABEL_X + label.size().width + trailing;
        let width = limits
            .resolve(
                Length::Shrink,
                Length::Fixed(HEIGHT),
                Size::new(content, HEIGHT),
            )
            .width;

        let icon_height = icon.size().height;
        let label_height = label.size().height;
        let icon = icon.move_to(Point::new(ICON_X, (HEIGHT - icon_height) / 2.0));
        let label = label.move_to(Point::new(LABEL_X, (HEIGHT - label_height) / 2.0));

        let mut children = vec![icon, label];

        if let Some((chip_width, text_size, text)) = chip {
            let chip_y = (HEIGHT - CHIP_HEIGHT) / 2.0;
            let chip_x = width - chip_width - CHIP_INSET;

            children.push(text.move_to(Point::new(
                chip_x + (chip_width - text_size.width) / 2.0,
                chip_y + (CHIP_HEIGHT - text_size.height) / 2.0,
            )));
        }

        layout::Node::with_children(Size::new(width, HEIGHT), children)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let mut children = vec![
            Tree::new(self.icon.as_widget()),
            Tree::new(self.placeholder.as_widget()),
        ];

        if let Some(chip) = &self.chip {
            children.push(Tree::new(chip.as_widget()));
        }

        children
    }

    fn diff(&self, tree: &mut Tree) {
        let mut children: Vec<&dyn Widget<Message, Theme, Renderer>> =
            vec![self.icon.as_widget(), self.placeholder.as_widget()];

        if let Some(chip) = &self.chip {
            children.push(chip.as_widget());
        }

        tree.diff_children(&children);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<State>();
        let drawn = (state.hovered, state.pressed);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed
                    && hovered
                    && let Some(message) = self.on_press.take()
                {
                    shell.publish(message);
                }

                state.pressed = false;
            }
            _ => {}
        }

        state.hovered = hovered;

        // The fill snaps between its four values, so the only thing to ask for is
        // a frame that draws the new one.
        if drawn != (state.hovered, state.pressed) {
            shell.request_redraw();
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
        let state = tree.state.downcast_ref::<State>();

        renderer.fill_quad(
            Quad {
                bounds,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: self.tokens.controllers_border_radius.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(self.fill(state.pressed, cursor.is_over(bounds))),
        );

        renderer.with_layer(bounds, |renderer| {
            let mut children = layout.children();

            if let Some(icon) = children.next() {
                self.icon.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    style,
                    icon,
                    cursor,
                    viewport,
                );
            }

            if let Some(label) = children.next() {
                self.placeholder.as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    style,
                    label,
                    cursor,
                    viewport,
                );
            }

            let (Some(chip), Some(text)) = (self.chip.as_ref(), children.next()) else {
                return;
            };

            // The chip is `CHIP_PADDING` wider than its text and the text is
            // centred in it, so the box starts half a padding to the text's left.
            let text_bounds = text.bounds();

            renderer.fill_quad(
                Quad {
                    bounds: Rectangle {
                        x: text_bounds.x - CHIP_PADDING / 2.0,
                        // The chip is centred in the field, and a quad is drawn in
                        // the window's own coordinates, so the field's top edge is
                        // added to the local offset.
                        y: bounds.y + (HEIGHT - CHIP_HEIGHT) / 2.0,
                        width: text_bounds.width + CHIP_PADDING,
                        height: CHIP_HEIGHT,
                    },
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: CHIP_RADIUS.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(transparentize(self.tokens.surface_2, CHIP_TRANSPARENTIZE)),
            );

            chip.as_widget().draw(
                &tree.children[2],
                renderer,
                theme,
                style,
                text,
                cursor,
                viewport,
            );
        });
    }
}

impl<'a, Message> From<QuickActionButton<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(field: QuickActionButton<'a, Message>) -> Self {
        field.view()
    }
}

/// `transparentize(factor)` multiplies the alpha rather than replacing it.
fn transparentize(mut color: Color, factor: f32) -> Color {
    color.a *= 1.0 - factor;
    color
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iced_frontend::graphics::theme::Flavor;

    fn field<'a>() -> QuickActionButton<'a, ()> {
        QuickActionButton::new(Tokens::default(), "Search")
    }

    fn latte<'a>() -> QuickActionButton<'a, ()> {
        QuickActionButton::new(Tokens::new(Flavor::Latte, false), "Search")
    }

    /// The field is 26px tall whatever the parent says, and narrow enough to be
    /// sized by its content.
    #[test]
    fn the_field_asks_for_its_own_height() {
        let size = field().size();

        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Fixed(26.0));
    }

    /// `touch.pressed` wins over `root.active`, which wins over the hover wash,
    /// because `has-hover` stays true for the whole press.
    #[test]
    fn the_fill_ranks_press_over_active_over_hover() {
        let tokens = Tokens::new(Flavor::Latte, false);

        assert_eq!(latte().fill(false, false), Color::TRANSPARENT);
        assert_eq!(latte().fill(false, true), tokens.surface_1);
        assert_eq!(latte().fill(true, true), tokens.surface_2);
        assert_eq!(latte().active(true).fill(false, false), tokens.surface_2);
        assert_eq!(latte().active(true).fill(false, true), tokens.surface_2);
    }

    /// `transparentize` is a multiplication: the placeholder reads at 80% and
    /// the chip's text at 60%, both of the same body colour.
    #[test]
    fn the_texts_are_transparentized_not_recoloured() {
        let tokens = Tokens::default();
        let label = transparentize(tokens.default_text_color, LABEL_TRANSPARENTIZE);

        assert!((label.a - 0.8).abs() < 1e-6);
        assert_eq!((label.r, label.g, label.b), {
            let text = tokens.default_text_color;
            (text.r, text.g, text.b)
        });
        assert!(
            (transparentize(tokens.default_text_color, HOTKEY_TRANSPARENTIZE).a - 0.6).abs() < 1e-6
        );
    }

    /// `content-width` adds 12px after a bare placeholder, or the chip and 18px
    /// once there is a hotkey: its own 10px inset and an 8px gap.
    #[test]
    fn the_content_width_leaves_room_for_what_it_shows() {
        assert_eq!(LABEL_X + TRAILING, 48.0);
        assert_eq!(CHIP_GAP - CHIP_INSET, 8.0);
        // The chip is its text plus 12px, and its text is centred in it.
        assert_eq!(CHIP_PADDING / 2.0, 6.0);
    }

    /// An empty hotkey is no chip at all, which is the branch `content-width`
    /// takes too.
    #[test]
    fn an_empty_hotkey_draws_no_chip() {
        assert!(field().chip.is_none());
        assert!(field().hotkey("").chip.is_none());
        assert!(field().hotkey("Ctrl+K").chip.is_some());
    }
}
