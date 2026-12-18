// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `containers/scroll-view.slint` and `containers/scroll-view-horizontal.slint`:
//! the vertical and the horizontal scroll container, each with a slim scrollbar.
//!
//! iced's [`scrollable`](mod@iced::widget::scrollable) already owns the scrolling —
//! the wheel, the thumb drag, the offset's clamp to the content, and a rail that
//! appears once the content overflows — so both components wrap it and add only
//! what iced has no setting for: the `.slint` rail's measurements and colours,
//! the background-click hook, the programmatic scroll, and the read-outs a call
//! site computes against ([`content_y`] and [`content_height`] for the vertical
//! one, [`content_x`] and [`content_width`] for the horizontal one).
//!
//! Three behaviours do not survive the composition. The `.slint` eases its
//! offset towards the wheel's target, and freezes that glide when a dropdown
//! opens; iced moves the offset by what the gesture delivered, so there is
//! neither a glide to ease nor one to freeze, and [`ScrollView::scroll_to`]
//! jumps. The `.slint` reads its offset as a binding, where iced reports a
//! [`Viewport`] only when the offset moves and the content overflows. And the
//! vertical container swallows a wheel over its area even with nothing to scroll,
//! where iced leaves an unscrolled wheel to the scrollable around it.
//!
//! The content slot is one [`Element`], so the `VerticalLayout` / `HorizontalLayout`
//! each `.slint` component puts around its `@children` is the caller's: a
//! `column!` or `row!` that brings the spacing, the cross-axis alignment, and the
//! `Fill` the `.slint` expresses as `width: parent.width` (vertical) or
//! `height: parent.height` (horizontal).

use iced::advanced::text;
use iced::widget::MouseArea;
use iced::widget::container;
use iced::widget::operation;
use iced::widget::scrollable::{self, AbsoluteOffset, Direction, Scrollbar, Viewport};
use iced::{Background, Border, Color, Element, Length, Shadow, Task, Theme};

use crate::graphics::theme::Tokens;

/// `scrollbar-inset-right`: the gap between the vertical rail and the edge it
/// hugs. iced's `Scrollbar::margin` spreads its value on both sides of the rail,
/// which lands the rail within a pixel of the `.slint`'s gap.
const SCROLLBAR_INSET_RIGHT: f32 = 8.0;

/// `scrollbar-inset-bottom`, the horizontal rail's version of the same gap.
const SCROLLBAR_INSET_BOTTOM: f32 = 4.0;

/// `scrollbar-width` and `scrollbar-height`: the rail is narrower than the thumb,
/// which overhangs it.
const SCROLLBAR_THICKNESS: f32 = 6.0;

/// The `.slint` gives the thumb 8px at rest and 10px while hovered or pressed;
/// iced fixes the scroller's thickness when the rail is built, so the port keeps
/// the resting one.
const THUMB_THICKNESS: f32 = 8.0;

/// `border-radius: 999px` on an 8px thumb — a pill, which is a 4px radius.
const THUMB_RADIUS: f32 = 4.0;

/// `opacity: 0.35`, the thumb's resting alpha over `Theme.text`.
const THUMB_OPACITY: f32 = 0.35;

/// `opacity: track-touch.pressed ? 0.55 : track-touch.has-hover ? 0.55 : 0.35`.
const THUMB_OPACITY_HOT: f32 = 0.55;

/// The default of `scrollbar-top` and `scrollbar-bottom`.
const SCROLLBAR_INSET_VERTICAL: f32 = 8.0;

/// The default of `scrollbar-left` and `scrollbar-right`.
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
    on_scroll: Option<Box<dyn Fn(Viewport) -> Message + 'a>>,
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

    /// The height the scroll area takes. The `.slint`'s `height: 100%` is the
    /// default; a panel that must hug its content instead — the account summary,
    /// whose `.slint` grows its box to `content.preferred-height` — passes
    /// [`Length::Shrink`] and caps it with the container's `max_height`.
    pub fn height(mut self, height: Length) -> Self {
        self.height = height;
        self
    }

    /// `scrollbar-top`: how far the track stops short of the viewport's top edge.
    ///
    /// iced runs the rail the whole length of that edge and has no inset along
    /// it, so the property and its default are here for a call site moving over;
    /// nothing in the port can move the rail.
    pub fn scrollbar_top(mut self, top: f32) -> Self {
        self.scrollbar_top = top;
        self
    }

    /// `scrollbar-bottom`; see [`ScrollView::scrollbar_top`].
    pub fn scrollbar_bottom(mut self, bottom: f32) -> Self {
        self.scrollbar_bottom = bottom;
        self
    }

    /// `scrollbar-disabled`: hides the scrollbar without touching the scrolling.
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

    /// `content-y` and `content-height`, read off the [`Viewport`] iced reports
    /// when the offset moves:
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
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    /// `background-clicked`: a press on the scroll area that no control inside it
    /// took.
    ///
    /// The `.slint` component also clears the focus manager here; iced keeps focus
    /// in the widget tree, so the call site that handles this message clears it
    /// with `operation::focusable::unfocus()`.
    pub fn on_background_clicked(mut self, message: Message) -> Self {
        self.on_background_clicked = Some(message);
        self
    }

    /// `scroll-to`: puts `y` — the `content-y` sign, so negative scrolls down —
    /// at the top of the viewport, clamped to the content.
    ///
    /// The `.slint` eases this move when asked to; iced's scroll operation jumps,
    /// so the port carries the target alone.
    pub fn scroll_to(&self, y: f32) -> Task<Message> {
        // The clamp is iced's, which is the `.slint`'s `changed max-scroll`
        // correction done for the port: shrinking content can never leave the
        // offset past the end.
        operation::scroll_to(
            self.id.clone(),
            AbsoluteOffset {
                x: None,
                y: Some(-y),
            },
        )
    }

    /// The scroll container. It consumes the builder, content slot included.
    pub fn view(self) -> Element<'a, Message, Theme, Renderer>
    where
        Message: Clone,
    {
        let tokens = self.tokens;

        // `visible: !scrollbar-disabled && max-scroll > 0.5px`: a hidden rail
        // keeps the scrolling and paints nothing, and a shown one appears only
        // once the content overflows.
        let scrollbar = if self.scrollbar_disabled {
            Scrollbar::hidden()
        } else {
            Scrollbar::new()
                .width(SCROLLBAR_THICKNESS)
                .scroller_width(THUMB_THICKNESS)
                .margin(SCROLLBAR_INSET_RIGHT)
        };

        // `width: 100%; height: 100%; clip: true`. No `spacing`: the `.slint`
        // rail floats over the content rather than taking a column of its own.
        let height = self.height;

        let scrollable = iced::widget::scrollable(self.content)
            .direction(Direction::Vertical(scrollbar))
            .id(self.id)
            .width(Length::Fill)
            .height(height)
            .wheel_step(2.0)
            .style(move |_, status| rail_style(&tokens, status));

        let scrollable = match self.on_scroll {
            Some(on_scroll) => scrollable.on_scroll(on_scroll),
            None => scrollable,
        };

        // A press reaches this only when the content did not capture it, the rule
        // the `.slint` gets from a grabbed `TouchArea`.
        match self.on_background_clicked {
            Some(message) => MouseArea::new(scrollable).on_press(message).into(),
            None => scrollable.into(),
        }
    }
}

/// A horizontal scroll container.
///
/// A trackpad only turns it with its horizontal component, and a notched wheel
/// only while Ctrl is held. iced's horizontal scrollable moves by whatever
/// `delta.x` a gesture carries, so a vertical one already falls through to the
/// panel the way `reject` sends it there; a diagonal gesture turns the rail here
/// where the `.slint` would still reject it, and the Ctrl-and-wheel pairing has
/// no counterpart, because iced cannot turn a vertical notch into a horizontal
/// delta.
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
    on_scroll: Option<Box<dyn Fn(Viewport) -> Message + 'a>>,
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

    /// `scrollbar-left`: how far the track stops short of the viewport's left
    /// edge.
    ///
    /// iced runs the rail the whole length of that edge and has no inset along
    /// it, so the property and its default are here for a call site moving over;
    /// nothing in the port can move the rail.
    pub fn scrollbar_left(mut self, left: f32) -> Self {
        self.scrollbar_left = left;
        self
    }

    /// `scrollbar-right`; see [`ScrollViewHorizontal::scrollbar_left`].
    pub fn scrollbar_right(mut self, right: f32) -> Self {
        self.scrollbar_right = right;
        self
    }

    /// `scrollbar-disabled`: hides the scrollbar without touching the scrolling.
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

    /// `content-x` and `content-width`, read off the [`Viewport`] iced reports
    /// when the offset moves:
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
        self.on_scroll = Some(Box::new(on_scroll));
        self
    }

    /// A press on the scroll area that no control inside it took.
    ///
    /// The `.slint` component handles this press only to clear the focus manager,
    /// which a view cannot do in iced; the message is where a call site clears it,
    /// with `operation::focusable::unfocus()`.
    pub fn on_background_clicked(mut self, message: Message) -> Self {
        self.on_background_clicked = Some(message);
        self
    }

    /// `scroll-to`: puts `x` — the `content-x` sign, so negative scrolls right —
    /// at the left of the viewport, clamped to the content.
    ///
    /// The `.slint` eases this move when asked to; iced's scroll operation jumps,
    /// so the port carries the target alone.
    pub fn scroll_to(&self, x: f32) -> Task<Message> {
        operation::scroll_to(
            self.id.clone(),
            AbsoluteOffset {
                x: Some(-x),
                y: None,
            },
        )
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
                .margin(SCROLLBAR_INSET_BOTTOM)
        };

        // `width: 100%; height: 100%; clip: true`, and the rail floats over the
        // content as it does in `ScrollView`.
        let scrollable = iced::widget::scrollable(self.content)
            .direction(Direction::Horizontal(scrollbar))
            .id(self.id)
            .width(Length::Fill)
            .height(Length::Fill)
            .wheel_step(2.0)
            .style(move |_, status| rail_style(&tokens, status));

        let scrollable = match self.on_scroll {
            Some(on_scroll) => scrollable.on_scroll(on_scroll),
            None => scrollable,
        };

        match self.on_background_clicked {
            Some(message) => MouseArea::new(scrollable).on_press(message).into(),
            None => scrollable.into(),
        }
    }
}

/// `content-height`: the height of the scrollable content — the natural height
/// of what was put in, or the viewport when that is shorter.
pub fn content_height(viewport: &Viewport) -> f32 {
    viewport
        .content_bounds()
        .height
        .max(viewport.bounds().height)
}

/// `content-y`: the offset in the `Flickable` sign — 0 at the top, negative
/// scrolled down.
pub fn content_y(viewport: &Viewport) -> f32 {
    -viewport.absolute_offset().y
}

/// `content-width`: the width of the scrollable content — the natural width, or
/// the viewport when that is narrower.
pub fn content_width(viewport: &Viewport) -> f32 {
    viewport.content_bounds().width.max(viewport.bounds().width)
}

/// `content-x`: the offset in the `Flickable` sign — 0 at the left, negative
/// scrolled right.
pub fn content_x(viewport: &Viewport) -> f32 {
    -viewport.absolute_offset().x
}

fn rail_style(tokens: &Tokens, status: scrollable::Status) -> scrollable::Style {
    // iced reports the whole viewport as hovered or dragged where the `.slint`
    // knows only the track's own hover, so the thumb lights a little earlier
    // here; both states still take the 0.55 the `.slint` gives them.
    let hot = !matches!(status, scrollable::Status::Active { .. });

    let scroller = scrollable::Scroller {
        background: Background::Color(alpha(
            tokens.text,
            if hot {
                THUMB_OPACITY_HOT
            } else {
                THUMB_OPACITY
            },
        )),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: THUMB_RADIUS.into(),
        },
    };

    // `background: transparent` on the `.slint` track: only the thumb is painted.
    let rail = scrollable::Rail {
        background: None,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 0.0.into(),
        },
        scroller,
    };

    scrollable::Style {
        container: container::Style::default(),
        vertical_rail: rail,
        horizontal_rail: rail,
        gap: None,
        // Neither `.slint` component offers a middle-click auto-scroll, so this
        // only has to name the colours the overlay would draw with.
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(tokens.surface_2),
            border: Border {
                color: tokens.controllers_border,
                width: 1.0,
                radius: 6.0.into(),
            },
            shadow: Shadow::default(),
            icon: tokens.default_text_color,
        },
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}
