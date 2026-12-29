// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The vertical and the horizontal scroll container, each with a slim scrollbar.
//!
//! iced's [`scrollable`](mod@iced::widget::scrollable) owns the scrolling
//! engine: a wheel notch advances an eased target, trackpad and momentum deltas
//! move the offset directly, and the scrollbar's track, inset, minimum thumb,
//! hover growth and press scale are the design system's. These components
//! configure it with the design system's measurements and colours, add the
//! background-click hook, the programmatic scroll, and the read-outs a call site
//! computes against ([`content_y`] and [`content_height`] for the vertical one,
//! [`content_x`] and [`content_width`] for the horizontal one).
//!
//! The content slot is one [`Element`], so the layout around the children is
//! the caller's: a `column!` or `row!` brings the spacing, cross-axis alignment
//! and filling along the cross axis.

use iced::advanced::text;
use iced::widget::MouseArea;
use iced::widget::container;
use iced::widget::operation;
use iced::widget::scrollable::{self, AbsoluteOffset, Direction, Scrollbar, Viewport};
use iced::{Element, Length, Task, Theme};

use crate::graphics::theme::Tokens;

/// The gap between the vertical rail and the right edge.
const SCROLLBAR_INSET_RIGHT: f32 = 8.0;

/// The gap between the horizontal rail and the bottom edge.
const SCROLLBAR_INSET_BOTTOM: f32 = 4.0;

/// The rail thickness; the thumb overhangs it.
const SCROLLBAR_THICKNESS: f32 = 6.0;

/// The thumb is 8px at rest and 10px while hovered or pressed.
const THUMB_THICKNESS: f32 = 8.0;
const THUMB_THICKNESS_HOT: f32 = 10.0;

/// The thumb's 32px minimum length.
const THUMB_MIN_LENGTH: f32 = 32.0;

/// The scroll smoothing rate.
const SCROLL_LERP: f32 = 0.16;

/// The default top and bottom track insets.
const SCROLLBAR_INSET_VERTICAL: f32 = 8.0;

/// The default left and right track insets.
const SCROLLBAR_INSET_HORIZONTAL: f32 = 8.0;

/// A vertical scroll container.
///
/// The offset is the scrollable's, not this struct's: read it back through
/// [`ScrollView::on_scroll`] and the [`Viewport`] it hands over.
pub struct ScrollView<'a, Message, Renderer>
where
    Renderer: text::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    tokens: Tokens,
    id: iced::widget::Id,
    scrollbar_top: f32,
    scrollbar_bottom: f32,
    scrollbar_disabled: bool,
    height: Length,
    on_scroll: Option<Box<dyn Fn(Viewport) -> Option<Message> + 'a>>,
    on_background_clicked: Option<Message>,
}

impl<'a, Message, Renderer> ScrollView<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    pub fn new(tokens: Tokens, content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            tokens,
            id: iced::widget::Id::unique(),
            scrollbar_top: SCROLLBAR_INSET_VERTICAL,
            scrollbar_bottom: SCROLLBAR_INSET_VERTICAL,
            scrollbar_disabled: false,
            height: Length::Fill,
            on_scroll: None,
            on_background_clicked: None,
        }
    }

    /// The height the scroll area takes. [`Length::Fill`] is the default; a panel
    /// that must hug its content instead — the account summary, which grows its
    /// box to its content's preferred height — passes [`Length::Shrink`] and caps
    /// it with the container's `max_height`.
    pub fn height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }

    /// How far the track stops short of the viewport's top edge.
    pub fn scrollbar_top(mut self, top: f32) -> Self {
        self.scrollbar_top = top;
        self
    }

    /// How far the track stops short of the viewport's bottom edge.
    pub fn scrollbar_bottom(mut self, bottom: f32) -> Self {
        self.scrollbar_bottom = bottom;
        self
    }

    /// Hides the scrollbar without touching the scrolling.
    pub fn scrollbar_disabled(mut self, disabled: bool) -> Self {
        self.scrollbar_disabled = disabled;
        self
    }

    /// The id iced's scroll operations address, for the rare caller that scrolls
    /// another screen's view; otherwise the component's own is enough.
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.id = id.into();
        self
    }

    /// Reports the [`Viewport`] whenever the offset moves; [`content_y`] and
    /// [`content_height`] read the values a call site needs:
    ///
    /// ```
    /// # use crate::graphics::widgets::containers::scroll_view::{content_y, ScrollView};
    /// # use crate::graphics::Tokens;
    /// # #[derive(Clone)] enum Message { Scrolled(f32) }
    /// # fn build(tokens: Tokens, content: iced::Element<'_, Message>) -> iced::Element<'_, Message> {
    /// ScrollView::new(tokens, content)
    ///     .on_scroll(|viewport| Message::Scrolled(content_y(&viewport)))
    ///     .view()
    /// # }
    /// ```
    pub fn on_scroll(mut self, on_scroll: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(move |viewport| Some(on_scroll(viewport))));
        self
    }

    /// Reports the [`Viewport`] whenever the offset moves, publishing a message
    /// only when `on_scroll` returns [`Some`].
    pub fn on_scroll_maybe(mut self, on_scroll: impl Fn(Viewport) -> Option<Message> + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    /// A press on the scroll area that no control inside it took.
    ///
    /// iced keeps focus in the widget tree, so the call site that handles this
    /// message clears it with `operation::focusable::unfocus()`.
    pub fn on_background_clicked(mut self, message: Message) -> Self {
        self.on_background_clicked = Some(message);
        self
    }

    /// Scrolls to `y` in the [`content_y`] sign (negative scrolls down), clamped
    /// to the content. `smooth` glides there; `!smooth` jumps.
    pub fn scroll_to(&self, y: f32, smooth: bool) -> Task<Message> {
        let offset = AbsoluteOffset {
            x: None,
            y: Some(-y),
        };

        if smooth {
            operation::scroll_to_animated(self.id.clone(), offset)
        } else {
            operation::scroll_to(self.id.clone(), offset)
        }
    }

    /// The scroll container. It consumes the builder, content slot included.
    pub fn view(self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone,
    {
        let tokens = self.tokens;

        // A hidden rail keeps the scrolling and paints nothing.
        let scrollbar = if self.scrollbar_disabled {
            Scrollbar::hidden()
        } else {
            Scrollbar::new()
                .width(SCROLLBAR_THICKNESS)
                .scroller_width(THUMB_THICKNESS)
                .scroller_hover_width(THUMB_THICKNESS_HOT)
                .scroller_min_length(THUMB_MIN_LENGTH)
                .cross_inset(SCROLLBAR_INSET_RIGHT)
                .inset_start(self.scrollbar_top)
                .inset_end(self.scrollbar_bottom)
        };

        // The rail floats over the content rather than taking a column of its own.
        let height = self.height;

        let scrollable = iced::widget::scrollable(self.content)
            .direction(Direction::Vertical(scrollbar))
            .id(self.id)
            .width(Length::Fill)
            .height(height)
            .wheel_step(2.0)
            .scroll_lerp(SCROLL_LERP)
            .style(move |_, status| tokens.scrollable(status));

        let scrollable = match self.on_scroll {
            Some(on_scroll) => scrollable.on_scroll_maybe(on_scroll),
            None => scrollable,
        };

        // A press reaches this only when the content did not capture it.
        match self.on_background_clicked {
            Some(message) => MouseArea::new(scrollable).on_press(message).into(),
            None => scrollable.into(),
        }
    }
}

/// A horizontal scroll container.
///
/// The wheel is read as horizontal delta, falling back to vertical when that is
/// larger, so a vertical mouse wheel and a diagonal trackpad gesture both turn
/// it.
pub struct ScrollViewHorizontal<'a, Message, Renderer>
where
    Renderer: text::Renderer,
{
    content: Element<'a, Message, Theme, Renderer>,
    tokens: Tokens,
    id: iced::widget::Id,
    scrollbar_left: f32,
    scrollbar_right: f32,
    scrollbar_disabled: bool,
    on_scroll: Option<Box<dyn Fn(Viewport) -> Option<Message> + 'a>>,
    on_background_clicked: Option<Message>,
}

impl<'a, Message, Renderer> ScrollViewHorizontal<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: text::Renderer + 'a,
{
    pub fn new(tokens: Tokens, content: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        Self {
            content: content.into(),
            tokens,
            id: iced::widget::Id::unique(),
            scrollbar_left: SCROLLBAR_INSET_HORIZONTAL,
            scrollbar_right: SCROLLBAR_INSET_HORIZONTAL,
            scrollbar_disabled: false,
            on_scroll: None,
            on_background_clicked: None,
        }
    }

    /// How far the track stops short of the viewport's left edge.
    pub fn scrollbar_left(mut self, left: f32) -> Self {
        self.scrollbar_left = left;
        self
    }

    /// How far the track stops short of the viewport's right edge.
    pub fn scrollbar_right(mut self, right: f32) -> Self {
        self.scrollbar_right = right;
        self
    }

    /// Hides the scrollbar without touching the scrolling.
    pub fn scrollbar_disabled(mut self, disabled: bool) -> Self {
        self.scrollbar_disabled = disabled;
        self
    }

    /// The id iced's scroll operations address, for the rare caller that scrolls
    /// another screen's view; otherwise the component's own is enough.
    pub fn id(mut self, id: impl Into<iced::widget::Id>) -> Self {
        self.id = id.into();
        self
    }

    /// Reports the [`Viewport`] whenever the offset moves; [`content_x`] and
    /// [`content_width`] read the values a call site needs:
    ///
    /// ```
    /// # use crate::graphics::widgets::containers::scroll_view::{content_x, ScrollViewHorizontal};
    /// # use crate::graphics::Tokens;
    /// # #[derive(Clone)] enum Message { Scrolled(f32) }
    /// # fn build(tokens: Tokens, content: iced::Element<'_, Message>) -> iced::Element<'_, Message> {
    /// ScrollViewHorizontal::new(tokens, content)
    ///     .on_scroll(|viewport| Message::Scrolled(content_x(&viewport)))
    ///     .view()
    /// # }
    /// ```
    pub fn on_scroll(mut self, on_scroll: impl Fn(Viewport) -> Message + 'a) -> Self {
        self.on_scroll = Some(Box::new(move |viewport| Some(on_scroll(viewport))));
        self
    }

    /// Reports the [`Viewport`] whenever the offset moves, publishing a message
    /// only when `on_scroll` returns [`Some`].
    pub fn on_scroll_maybe(mut self, on_scroll: impl Fn(Viewport) -> Option<Message> + 'a) -> Self {
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    /// A press on the scroll area that no control inside it took.
    ///
    /// A view cannot clear focus itself; the message is where a call site clears
    /// it, with `operation::focusable::unfocus()`.
    pub fn on_background_clicked(mut self, message: Message) -> Self {
        self.on_background_clicked = Some(message);
        self
    }

    /// Scrolls to `x` in the [`content_x`] sign (negative scrolls right), clamped
    /// to the content. `smooth` glides there; `!smooth` jumps.
    pub fn scroll_to(&self, x: f32, smooth: bool) -> Task<Message> {
        let offset = AbsoluteOffset {
            x: Some(-x),
            y: None,
        };

        if smooth {
            operation::scroll_to_animated(self.id.clone(), offset)
        } else {
            operation::scroll_to(self.id.clone(), offset)
        }
    }

    /// The scroll container. It consumes the builder, content slot included.
    pub fn view(self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone,
    {
        let tokens = self.tokens;

        let scrollbar = if self.scrollbar_disabled {
            Scrollbar::hidden()
        } else {
            Scrollbar::new()
                .width(SCROLLBAR_THICKNESS)
                .scroller_width(THUMB_THICKNESS)
                .scroller_hover_width(THUMB_THICKNESS_HOT)
                .scroller_min_length(THUMB_MIN_LENGTH)
                .cross_inset(SCROLLBAR_INSET_BOTTOM)
                .inset_start(self.scrollbar_left)
                .inset_end(self.scrollbar_right)
        };

        let scrollable = iced::widget::scrollable(self.content)
            .direction(Direction::Horizontal(scrollbar))
            .id(self.id)
            .width(Length::Fill)
            .height(Length::Fill)
            .wheel_step(2.0)
            .scroll_lerp(SCROLL_LERP)
            .style(move |_, status| tokens.scrollable(status));

        let scrollable = match self.on_scroll {
            Some(on_scroll) => scrollable.on_scroll_maybe(on_scroll),
            None => scrollable,
        };

        match self.on_background_clicked {
            Some(message) => MouseArea::new(scrollable).on_press(message).into(),
            None => scrollable.into(),
        }
    }
}

/// The height of the scrollable content: the natural height of what was put in,
/// or the viewport when that is shorter.
pub fn content_height(viewport: &Viewport) -> f32 {
    viewport
        .content_bounds()
        .height
        .max(viewport.bounds().height)
}

/// The vertical offset: 0 at the top, negative scrolled down.
pub fn content_y(viewport: &Viewport) -> f32 {
    -viewport.absolute_offset().y
}

/// The width of the scrollable content: the natural width, or the viewport when
/// that is narrower.
pub fn content_width(viewport: &Viewport) -> f32 {
    viewport.content_bounds().width.max(viewport.bounds().width)
}

/// The horizontal offset: 0 at the left, negative scrolled right.
pub fn content_x(viewport: &Viewport) -> f32 {
    -viewport.absolute_offset().x
}
