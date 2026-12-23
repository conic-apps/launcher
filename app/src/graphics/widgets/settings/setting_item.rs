// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/setting-item.slint`: one row of a settings screen.
//!
//! A row is a 40×28 icon box, a title row (the title, its tag chips, a reset
//! button and the loading spinner), an optional description, and the caller's
//! trailing control. Only a navigable or clickable row takes the pointer's
//! fills and reports `clicked`; the other rows are inert until the caller drives
//! `hovered` / `pressed`.
//!
//! It is a widget of its own because the `.slint` row animates its fill between
//! the three `setting-item-background` tokens, and because the row, the reset
//! button and the trailing control all see the same pointer: a press on the
//! reset reports `reset`, not `clicked`.
//!
//! Four things the `.slint` does and iced cannot, and what stands in for them:
//!
//! * `opacity` — there is no per-widget opacity, so the 60% of `item-disabled`
//!   multiplies into every colour this file paints or bakes into a text or icon.
//!   The trailing control is the caller's element, so the caller has to hand it
//!   the same state.
//! * `overflow: elide` and `max-lines` — a one-line pinned description is
//!   measured and ended with `…` here, while multi-line descriptions and titles
//!   are clipped to their box because iced shapes no ellipsis of its own.
//! * The tooltip the `.slint` hangs on an elided title; it is gated on a
//!   measurement only layout knows, and iced fixes a tooltip's text when the
//!   element is built. The pinned description's tooltip is the row's own overlay
//!   below, anchored to the description box and measured at its width.
//! * The 100ms fade of the loading spinner: `Loading` fixes its colour when it
//!   is built, so the spinner appears and disappears at once.
//!
//! A click clears the focus manager in the `.slint`. iced has no window-wide
//! focus to clear, so a screen that needs it runs
//! `iced::widget::operation::focusable::unfocus()` when the row's message
//! arrives.

use std::borrow::Cow;
use std::time::Duration;

use iced::advanced::graphics::geometry;
use iced::advanced::image;
use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Shaping, Text as TextLayout, Wrapping,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::Instant;
use iced::widget::canvas;
use iced::widget::container;
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Padding, Pixels, Point,
    Rectangle, Shadow, Size, Theme, Vector, mouse, touch, window,
};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Loading;

/// The `HorizontalLayout`'s padding: ten above and below the content, so the
/// row's height is the tallest part plus these.
const PADDING_TOP: f32 = 10.0;
const PADDING_BOTTOM: f32 = 10.0;
const PADDING_LEFT: f32 = 14.0;
const PADDING_RIGHT: f32 = 16.0;

/// `icon-box`: 28px of icon in a 40px box; the 12px left over and the layout's
/// 8px `spacing` are the gap to the text column.
const ICON_BOX_WIDTH: f32 = 40.0;
const ICON_BOX_HEIGHT: f32 = 28.0;
/// The `AppIcon`'s `size`.
const ICON_SIZE: f32 = 26.0;
const CUSTOM_ICON_SIZE: f32 = 28.0;
/// `border-radius: custom-icon-rounded ? 10000px : 0px`: a radius past half the
/// box is the circle it draws, so half the box is what this file stores.
const CUSTOM_ICON_RADIUS: f32 = CUSTOM_ICON_SIZE / 2.0;
const ICON_SPACING: f32 = 8.0;

/// The title row's `spacing`, between any two of the title, a tag, the reset
/// button and the loading box.
const TITLE_SPACING: f32 = 4.0;
const TITLE_SIZE: f32 = 13.0;

/// The tag chips: `height: 17px`, `width: preferred-width + 14px`, a 1px
/// `Theme.blue` border and a full-radius corner.
const TAG_HEIGHT: f32 = 17.0;
const TAG_FONT_SIZE: f32 = 11.0;
const TAG_PADDING: f32 = 7.0;

/// The reset button, its hover fill and its `refresh` glyph.
const RESET_SIZE: f32 = 20.0;
const RESET_RADIUS: f32 = 3.0;
const RESET_ICON: f32 = 16.0;
/// `#ffffff1c`.
const RESET_HOVER: Color = Color::from_rgba(1.0, 1.0, 1.0, 28.0 / 255.0);
const RESET_PRESSED_ALPHA: f32 = 0.8;

/// `loading-box`, and the `transform-scale: 80%` the spinner is drawn at inside
/// it. iced has no per-element scale, but a spinner is a circle: drawing it at
/// 80% of its box is the same picture as scaling a 15px one.
const LOADING_BOX: f32 = 15.0;
const LOADING_SIZE: f32 = LOADING_BOX * 0.8;
const LOADING_STROKE: f32 = 8.0;
const LOADING_GAP: f32 = 8.0;

/// The chevron of a navigable row and the transparent 4px box after it.
const CHEVRON_SIZE: f32 = 17.0;
const CHEVRON_SPACING: f32 = 4.0;

/// The text column's `spacing`.
const TEXT_SPACING: f32 = 2.0;
const DESCRIPTION_SIZE: f32 = 12.0;
/// `with-alpha(0.509)` of the body text colour.
const DESCRIPTION_ALPHA: f32 = 0.509;
/// `line-height-factor: 1.1`.
const DESCRIPTION_LINE_FACTOR: f32 = 1.1;
/// `description-line-height`: the box each pinned line is given.
const DESCRIPTION_LINE_HEIGHT: f32 = 18.0;
/// The first line's own height inside the 18px box; the pinned description's
/// text is clipped here so a second line never shows through the rest of it.
const DESCRIPTION_LINE_PIXELS: f32 = DESCRIPTION_SIZE * DESCRIPTION_LINE_FACTOR;

/// `description-tooltip.slint`'s reveal: 200ms `cubic-bezier(0.215, 0.61,
/// 0.355, 1)`, a 16ms start frame and a 240ms leave before the panel unmounts.
const TOOLTIP_REVEAL: Duration = Duration::from_millis(200);
const TOOLTIP_START_HOLD: Duration = Duration::from_millis(16);
const TOOLTIP_LEAVE: Duration = Duration::from_millis(240);
const TOOLTIP_EASING: Easing = Easing::Custom(tooltip_ease);

/// The description tooltip's panel: `frame-width: 2px`, `padding-h: 10px`,
/// `padding-v: 8px`, radius 8 and its shadow.
const TOOLTIP_FRAME: f32 = 2.0;
const TOOLTIP_PADDING_H: f32 = 10.0;
const TOOLTIP_PADDING_V: f32 = 8.0;
const TOOLTIP_RADIUS: f32 = 8.0;
const TOOLTIP_EDGE_MARGIN: f32 = 8.0;
const TOOLTIP_LABEL_ALPHA: f32 = 0.9;
const TOOLTIP_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x71 as f32 / 255.0);
/// Slint's `drop-shadow-blur: 16px` is a CSS blur (Gaussian sigma 8px), while
/// iced ramps its shadow linearly over the whole blur radius; 16px reads
/// noticeably heavier next to the panel, so 12px matches the near falloff.
const TOOLTIP_SHADOW_BLUR: f32 = 12.0;

/// `group-radius`: the group cannot round or clip its rows, so the two rows at
/// its edges round their own corners.
const GROUP_RADIUS: f32 = 8.0;

/// `transparentize(0.1)`, the alpha of every label in the row.
const LABEL_ALPHA: f32 = 0.9;
/// `opacity: item-disabled ? 0.6 : 1.0`.
const DISABLED_ALPHA: f32 = 0.6;

/// The row's `animate background { duration: 50ms }`. Slint's default easing is
/// linear, which is what [`Easing::Linear`] is.
const DURATION: Duration = Duration::from_millis(50);

/// One row of a settings screen.
pub struct SettingItem<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + image::Renderer<Handle = image::Handle>,
{
    tokens: Tokens,
    title: Cow<'a, str>,
    tags: Vec<Cow<'a, str>>,
    description: Cow<'a, str>,
    icon: Cow<'a, str>,
    icon_outline: bool,
    custom_icon: Option<image::Handle>,
    custom_icon_rounded: bool,
    navigable: bool,
    clickable: bool,
    resetable: bool,
    loading: bool,
    hovered: bool,
    pressed: bool,
    item_disabled: bool,
    group_first: bool,
    group_last: bool,
    description_lines: i32,
    on_press: Option<Message>,
    on_reset: Option<Message>,

    /// The custom icon as an `image` widget, which is the only form iced draws a
    /// bitmapped source in. The named icon is drawn by this file instead: it is
    /// a path from [`crate::graphics::icons`], and [`crate::graphics::widgets::AppIcon`] would
    /// pin the row to iced's own renderer.
    icon_view: Option<Element<'a, Message, Theme, Renderer>>,
    title_view: Option<Element<'a, Message, Theme, Renderer>>,
    tag_views: Vec<Element<'a, Message, Theme, Renderer>>,
    loading_view: Option<Element<'a, Message, Theme, Renderer>>,
    description_view: Option<Element<'a, Message, Theme, Renderer>>,
    trailing: Option<Element<'a, Message, Theme, Renderer>>,
}

impl<'a, Message, Renderer> SettingItem<'a, Message, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    /// A row whose title is `title`; every other part has its own builder.
    pub fn new(tokens: Tokens, title: impl Into<Cow<'a, str>>) -> Self {
        let title = title.into();

        let mut item = Self {
            tokens,
            title,
            tags: Vec::new(),
            description: Cow::Borrowed(""),
            icon: Cow::Borrowed(""),
            icon_outline: false,
            custom_icon: None,
            custom_icon_rounded: false,
            navigable: false,
            clickable: false,
            resetable: false,
            loading: false,
            hovered: false,
            pressed: false,
            item_disabled: false,
            group_first: false,
            group_last: false,
            description_lines: 0,
            on_press: None,
            on_reset: None,
            icon_view: None,
            title_view: None,
            tag_views: Vec::new(),
            loading_view: None,
            description_view: None,
            trailing: None,
        };

        item.refresh_texts();

        item
    }

    /// `title`: the row's first line, and the row that the tags, the reset
    /// button and the spinner hang from.
    pub fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self {
        self.title = title.into();
        self.refresh_texts();
        self.refresh_loading();
        self
    }

    /// `tags`: the chips appended to the title, e.g. a runtime's versions.
    pub fn tags<I, S>(mut self, tags: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<Cow<'a, str>>,
    {
        self.tags = tags.into_iter().map(Into::into).collect();
        self.refresh_texts();
        self
    }

    /// `description`: the second line, drawn only when it is not empty.
    pub fn description(mut self, description: impl Into<Cow<'a, str>>) -> Self {
        self.description = description.into();
        self.refresh_texts();
        self
    }

    /// `icon`: the name of a glyph from the icon set.
    pub fn icon(mut self, icon: impl Into<Cow<'a, str>>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `icon-outline`: draw the icon and the chevron stroke-only.
    pub fn icon_outline(mut self, icon_outline: bool) -> Self {
        self.icon_outline = icon_outline;
        self
    }

    /// `custom-icon`: a bitmapped glyph that replaces the named one.
    pub fn custom_icon(mut self, handle: image::Handle) -> Self {
        self.custom_icon = Some(handle);
        self.refresh_icon();
        self
    }

    /// `custom-icon-rounded`.
    pub fn custom_icon_rounded(mut self, rounded: bool) -> Self {
        self.custom_icon_rounded = rounded;
        self.refresh_icon();
        self
    }

    /// `navigable`: the row leads somewhere, so it shows a chevron and takes
    /// the pointer's fills.
    pub fn navigable(mut self, navigable: bool) -> Self {
        self.navigable = navigable;
        self
    }

    /// `clickable`: a row that is clicked but leads nowhere — a collapse header
    /// — so it takes the fills without the chevron.
    pub fn clickable(mut self, clickable: bool) -> Self {
        self.clickable = clickable;
        self
    }

    /// `resetable`: shows the reset button, which reports `reset`.
    pub fn resetable(mut self, resetable: bool) -> Self {
        self.resetable = resetable;
        self
    }

    /// `loading`: shows the spinner after the title while the row's value is
    /// still on its way.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self.refresh_loading();
        self
    }

    /// `hovered`: the fill of a row the caller knows the pointer is on. The row
    /// tracks its own pointer when it is navigable or clickable, so this is for
    /// the ones that are neither.
    pub fn hovered(mut self, hovered: bool) -> Self {
        self.hovered = hovered;
        self
    }

    /// `pressed`, the same for a row whose press lives in the caller.
    pub fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// `item-disabled`: dims the row and stops it taking the pointer.
    pub fn item_disabled(mut self, item_disabled: bool) -> Self {
        self.item_disabled = item_disabled;
        self.refresh_texts();
        self.refresh_icon();
        self.refresh_loading();
        self
    }

    /// `group-first`: the row is the first of its group, so it rounds its top
    /// corners.
    pub fn group_first(mut self, group_first: bool) -> Self {
        self.group_first = group_first;
        self
    }

    /// `group-last`: the row is the last of its group, so it rounds its bottom
    /// corners.
    pub fn group_last(mut self, group_last: bool) -> Self {
        self.group_last = group_last;
        self
    }

    /// `description-lines`: pin the description to this many lines, `0` for its
    /// natural height. A pinned row measures the same whatever its description
    /// says, which is what makes a repeated row measurable.
    pub fn description_lines(mut self, description_lines: i32) -> Self {
        self.description_lines = description_lines;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// `reset`.
    pub fn on_reset(mut self, message: Message) -> Self {
        self.on_reset = Some(message);
        self
    }

    /// `@children`: the control the row's value lives in. iced has one slot
    /// where the `.slint` has any number of elements, so several controls go in
    /// as one `row!`.
    pub fn trailing(mut self, trailing: impl Into<Element<'a, Message, Theme, Renderer>>) -> Self {
        self.trailing = Some(trailing.into());
        self
    }

    /// `opacity: item-disabled ? 0.6 : 1.0`, as the factor every colour here is
    /// multiplied by.
    fn dim(&self) -> f32 {
        if self.item_disabled {
            DISABLED_ALPHA
        } else {
            1.0
        }
    }

    /// `icon != "" || custom-icon.width > 0`: whether the row has an icon box.
    fn has_icon(&self) -> bool {
        !self.icon.is_empty() || self.custom_icon.is_some()
    }

    /// The title, its tags and the description, rebuilt whenever something they
    /// are coloured by changes: an element cannot be recoloured once built.
    fn refresh_texts(&mut self) {
        let dim = self.dim();

        self.title_view =
            (!self.title.is_empty()).then(|| title_view(self.tokens, self.title.clone(), dim));

        // `if root.title != ""` wraps the whole title row, tags included.
        self.tag_views = if self.title.is_empty() {
            Vec::new()
        } else {
            self.tags
                .iter()
                .map(|tag| tag_view(self.tokens, tag.clone(), dim))
                .collect()
        };

        self.description_view = (!self.description.is_empty())
            .then(|| description_view(self.tokens, self.description.clone(), dim));
    }

    fn refresh_icon(&mut self) {
        self.icon_view = self.custom_icon.as_ref().map(|handle| {
            let radius = if self.custom_icon_rounded {
                CUSTOM_ICON_RADIUS
            } else {
                0.0
            };

            iced::widget::image(handle.clone())
                .width(CUSTOM_ICON_SIZE)
                .height(CUSTOM_ICON_SIZE)
                .content_fit(ContentFit::Fill)
                .border_radius(radius)
                .opacity(self.dim())
                .into()
        });
    }

    fn refresh_loading(&mut self) {
        // `loading-box` sits in the title row, so it has nowhere to go without a
        // title.
        self.loading_view = (self.loading && !self.title.is_empty()).then(|| {
            Loading::new(self.tokens)
                .size(LOADING_SIZE)
                .stroke_width(LOADING_STROKE)
                .gap(LOADING_GAP)
                .icon_color(fade(
                    self.tokens.default_text_color,
                    LABEL_ALPHA * self.dim(),
                ))
                .into()
        });
    }

    /// Where each part of the row sits among its children, which the optional
    /// parts make vary.
    fn slots(&self) -> Slots {
        let icon = 0;
        let mut index = usize::from(self.icon_view.is_some());

        let title = index;
        index += usize::from(self.title_view.is_some());

        let tags = index;
        index += self.tag_views.len();

        let loading = index;
        index += usize::from(self.loading_view.is_some());

        let description = index;
        index += usize::from(self.description_view.is_some());

        let trailing = index;
        index += usize::from(self.trailing.is_some());

        Slots {
            icon,
            title,
            tags,
            loading,
            description,
            trailing,
            len: index,
        }
    }

    /// The children in tree order, with the absent ones already dropped.
    fn widgets(&self) -> Vec<&dyn Widget<Message, Theme, Renderer>> {
        let mut widgets: Vec<&dyn Widget<Message, Theme, Renderer>> =
            Vec::with_capacity(self.slots().len);

        if let Some(icon) = &self.icon_view {
            widgets.push(icon.as_widget());
        }

        if let Some(title) = &self.title_view {
            widgets.push(title.as_widget());
        }

        for tag in &self.tag_views {
            widgets.push(tag.as_widget());
        }

        if let Some(loading) = &self.loading_view {
            widgets.push(loading.as_widget());
        }

        if let Some(description) = &self.description_view {
            widgets.push(description.as_widget());
        }

        if let Some(trailing) = &self.trailing {
            widgets.push(trailing.as_widget());
        }

        widgets
    }

    fn widgets_mut(&mut self) -> Vec<&mut dyn Widget<Message, Theme, Renderer>> {
        let mut widgets: Vec<&mut dyn Widget<Message, Theme, Renderer>> =
            Vec::with_capacity(self.slots().len);

        if let Some(icon) = &mut self.icon_view {
            widgets.push(icon.as_widget_mut());
        }

        if let Some(title) = &mut self.title_view {
            widgets.push(title.as_widget_mut());
        }

        for tag in &mut self.tag_views {
            widgets.push(tag.as_widget_mut());
        }

        if let Some(loading) = &mut self.loading_view {
            widgets.push(loading.as_widget_mut());
        }

        if let Some(description) = &mut self.description_view {
            widgets.push(description.as_widget_mut());
        }

        if let Some(trailing) = &mut self.trailing {
            widgets.push(trailing.as_widget_mut());
        }

        widgets
    }
}

/// The parts, moved from the row's own coordinates into the window's.
///
/// `layout` builds the row at the origin and the parent moves the node, so what it
/// records is local; a clip layer and a cursor are both in window coordinates.
fn absolute(parts: Parts, origin: Point) -> Parts {
    fn moved(rect: Rectangle, origin: Point) -> Rectangle {
        Rectangle {
            x: rect.x + origin.x,
            y: rect.y + origin.y,
            ..rect
        }
    }

    Parts {
        icon: moved(parts.icon, origin),
        column: moved(parts.column, origin),
        description: moved(parts.description, origin),
        reset: moved(parts.reset, origin),
        chevron: moved(parts.chevron, origin),
        description_truncated: parts.description_truncated,
    }
}

/// The index of each part among the row's children.
#[derive(Debug, Clone, Copy)]
struct Slots {
    icon: usize,
    title: usize,
    tags: usize,
    loading: usize,
    description: usize,
    trailing: usize,
    len: usize,
}

/// The boxes the layout works out and the draw and update passes then need.
#[derive(Debug, Clone, Copy, Default)]
struct Parts {
    /// The 40×28 box the named icon is drawn in.
    icon: Rectangle,
    /// The text column: the `.slint` elides inside it, so the port clips there.
    column: Rectangle,
    /// The pinned description's box: its hover target and the tooltip's anchor.
    description: Rectangle,
    /// Whether the pinned description has more text than its lines show.
    description_truncated: bool,
    /// The reset button; empty when the row has none.
    reset: Rectangle,
    /// The chevron; empty when the row does not lead anywhere.
    chevron: Rectangle,
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    /// The last interpolated `(hover, press)` progress, kept because `draw` has
    /// no `Instant` to interpolate with.
    progress: (f32, f32),
    /// Latched between the press and the release, so a drag away from the row
    /// cancels the click the way `TouchArea` does.
    row_pressed: bool,
    reset_pressed: bool,
    last: Option<(bool, bool)>,
    parts: Parts,
    /// The pointer is on a clipped pinned description.
    description_hover: bool,
    /// The pointer is on the description tooltip's panel.
    over_panel: bool,
    /// The description tooltip's `closed`/`starting`/`shown`/`leaving` machine.
    tooltip: Tooltip,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0)
                .duration(DURATION)
                .easing(Easing::Linear),
            press: Animation::new(0.0)
                .duration(DURATION)
                .easing(Easing::Linear),
            progress: (0.0, 0.0),
            row_pressed: false,
            reset_pressed: false,
            last: None,
            parts: Parts::default(),
            description_hover: false,
            over_panel: false,
            tooltip: Tooltip::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TooltipPhase {
    Closed,
    Starting,
    Shown,
    Leaving,
}

#[derive(Debug)]
struct Tooltip {
    phase: TooltipPhase,
    open: Animation<f32>,
    painted: f32,
    wanted: bool,
    hold_until: Option<Instant>,
    leave_until: Option<Instant>,
}

impl Tooltip {
    fn new() -> Self {
        Self {
            phase: TooltipPhase::Closed,
            open: Animation::new(0.0)
                .duration(TOOLTIP_REVEAL)
                .easing(TOOLTIP_EASING),
            painted: 0.0,
            wanted: false,
            hold_until: None,
            leave_until: None,
        }
    }

    fn visible(&self) -> bool {
        self.phase != TooltipPhase::Closed
    }

    /// `changed wanted` plus the two timers and the height/opacity animation
    /// from `description-tooltip.slint`.
    fn update<Message>(&mut self, wanted: bool, event: &Event, shell: &mut Shell<'_, Message>) {
        let now = match event {
            Event::Window(window::Event::RedrawRequested(now)) => *now,
            _ => Instant::now(),
        };

        if wanted != self.wanted {
            self.wanted = wanted;

            if wanted {
                match self.phase {
                    TooltipPhase::Closed => {
                        self.phase = TooltipPhase::Starting;
                        let until = now + TOOLTIP_START_HOLD;
                        self.hold_until = Some(until);
                        shell.request_redraw_at(until);
                    }
                    TooltipPhase::Leaving => {
                        self.phase = TooltipPhase::Shown;
                        self.leave_until = None;
                        self.open.go_mut(1.0, now);
                        shell.request_redraw();
                    }
                    TooltipPhase::Starting | TooltipPhase::Shown => {}
                }
            } else if !matches!(self.phase, TooltipPhase::Closed | TooltipPhase::Leaving) {
                self.phase = TooltipPhase::Leaving;
                let until = now + TOOLTIP_LEAVE;
                self.leave_until = Some(until);
                self.open.go_mut(0.0, now);
                shell.request_redraw();
                shell.request_redraw_at(until);
            }
        }

        if self.phase == TooltipPhase::Starting && self.hold_until.is_some_and(|until| now >= until)
        {
            self.phase = TooltipPhase::Shown;
            self.hold_until = None;
            self.open.go_mut(1.0, now);
            shell.request_redraw();
        }

        let moving = self.open.is_animating(now);
        let target = if self.phase == TooltipPhase::Shown {
            1.0
        } else {
            0.0
        };
        self.painted = if moving {
            self.open.interpolate_with(|value| value, now)
        } else {
            target
        };

        if moving {
            shell.request_redraw();
        }

        if self.phase == TooltipPhase::Leaving && self.leave_until.is_some_and(|until| now >= until)
        {
            self.phase = TooltipPhase::Closed;
            self.hold_until = None;
            self.leave_until = None;
            self.painted = 0.0;
        }
    }
}

impl<'a, Message, Renderer> Widget<Message, Theme, Renderer> for SettingItem<'a, Message, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let slots = self.slots();
        let width = limits.max().width;
        let content_width = (width - PADDING_LEFT - PADDING_RIGHT).max(0.0);

        // The trailing control keeps the width it asks for and the text column
        // takes what is left, which is what `horizontal-stretch: 0` on its
        // `HorizontalLayout` does.
        let trailing = self.trailing.as_mut().map(|trailing| {
            trailing.as_widget_mut().layout(
                &mut tree.children[slots.trailing],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(content_width, f32::INFINITY)),
            )
        });
        let trailing_width = trailing
            .as_ref()
            .map_or(0.0, |trailing| trailing.bounds().width);
        let has_trailing = self.trailing.is_some();
        let trailing_box = if self.navigable {
            CHEVRON_SIZE + if has_trailing { CHEVRON_SPACING } else { 0.0 } + trailing_width
        } else {
            trailing_width
        };

        let has_icon = self.has_icon();
        let icon_width = if has_icon {
            ICON_BOX_WIDTH + ICON_SPACING
        } else {
            0.0
        };
        let column_width = (content_width - icon_width - trailing_box).max(0.0);
        let column_left = PADDING_LEFT + icon_width;

        let icon = self.icon_view.as_mut().map(|icon| {
            icon.as_widget_mut().layout(
                &mut tree.children[slots.icon],
                renderer,
                &layout::Limits::new(Size::ZERO, Size::new(CUSTOM_ICON_SIZE, CUSTOM_ICON_SIZE)),
            )
        });

        // The title row. The title is its only stretch item, so the tags, the
        // reset button and the loading box keep their natural width.
        let has_title = !self.title.is_empty();
        let mut title_node = None;
        let mut title_height = 0.0f32;
        let mut tag_nodes = Vec::with_capacity(self.tag_views.len());
        let mut row_height = 0.0f32;
        let mut title_width = 0.0f32;

        if has_title {
            for (offset, tag) in self.tag_views.iter_mut().enumerate() {
                let node = tag.as_widget_mut().layout(
                    &mut tree.children[slots.tags + offset],
                    renderer,
                    &layout::Limits::new(
                        Size::new(0.0, TAG_HEIGHT),
                        Size::new(column_width, TAG_HEIGHT),
                    ),
                );

                row_height = row_height.max(node.size().height);
                tag_nodes.push(node);
            }

            let tag_widths: Vec<f32> = tag_nodes.iter().map(|tag| tag.size().width).collect();

            if self.resetable {
                row_height = row_height.max(RESET_SIZE);
            }

            if self.loading {
                row_height = row_height.max(LOADING_BOX);
            }

            title_width =
                (column_width - reserved_width(&tag_widths, self.resetable, self.loading)).max(0.0);

            if let Some(title) = self.title_view.as_mut() {
                let node = title.as_widget_mut().layout(
                    &mut tree.children[slots.title],
                    renderer,
                    &layout::Limits::new(
                        Size::new(title_width, 0.0),
                        Size::new(title_width, f32::INFINITY),
                    ),
                );

                title_height = node.size().height;
                row_height = row_height.max(title_height);
                title_node = Some(node);
            }
        }

        let loading = if has_title {
            self.loading_view.as_mut().map(|loading| {
                loading.as_widget_mut().layout(
                    &mut tree.children[slots.loading],
                    renderer,
                    &layout::Limits::new(Size::ZERO, Size::new(LOADING_BOX, LOADING_BOX)),
                )
            })
        } else {
            None
        };

        // `description-lines` pins the box a line is given; the natural one is
        // as tall as the wrapped text. The text is laid out at its natural height
        // so its second line is known to exist; the draw pass clips it to the
        // visible lines.
        let pinned = self.description_lines > 0;
        let pinned_height = self.description_lines.max(0) as f32 * DESCRIPTION_LINE_HEIGHT;

        // A one-line description is the path rows: measure the whole string at
        // the column's width and end it with an ellipsis when it does not fit.
        // The ellipsis is what tells the pointer there is a full value behind the
        // row; the tooltip below shows the original string.
        let elided = if self.description_lines == 1 && !self.description.is_empty() {
            let shown =
                elide_one_line::<Renderer>(renderer, self.tokens, &self.description, column_width);
            let elided = shown != self.description.as_ref();
            if elided {
                self.description_view =
                    Some(description_view(self.tokens, Cow::Owned(shown), self.dim()));
            }
            elided
        } else {
            false
        };

        let description = self.description_view.as_mut().map(|description| {
            description.as_widget_mut().layout(
                &mut tree.children[slots.description],
                renderer,
                &layout::Limits::new(
                    Size::new(column_width, 0.0),
                    Size::new(column_width, f32::INFINITY),
                ),
            )
        });
        let description_natural_height = description
            .as_ref()
            .map_or(0.0, |description| description.size().height);
        let description_height = if pinned {
            pinned_height
        } else {
            description_natural_height
        };
        let description_truncated = pinned
            && (elided
                || description_natural_height
                    > self.description_lines as f32 * DESCRIPTION_LINE_PIXELS + 0.5);

        let column_height = if has_title { row_height } else { 0.0 }
            + if description.is_some() {
                (if has_title { TEXT_SPACING } else { 0.0 }) + description_height
            } else {
                0.0
            };

        let content_height = column_height
            .max(if has_icon { ICON_BOX_HEIGHT } else { 0.0 })
            .max(
                trailing
                    .as_ref()
                    .map_or(0.0, |trailing| trailing.bounds().height),
            );
        let height = (content_height + PADDING_TOP + PADDING_BOTTOM).max(limits.min().height);
        let content_height = (height - PADDING_TOP - PADDING_BOTTOM).max(content_height);

        let column_top = PADDING_TOP + (content_height - column_height) / 2.0;
        // The title row is the first half of the text column, not a block of its
        // own centred over the whole row: centring it there read the title down
        // into the description underneath it.
        let row_top = column_top;

        let icon_box = Rectangle {
            x: PADDING_LEFT,
            y: PADDING_TOP + (content_height - ICON_BOX_HEIGHT) / 2.0,
            width: ICON_BOX_WIDTH,
            height: ICON_BOX_HEIGHT,
        };

        let description_top = column_top
            + (if has_title {
                row_height + TEXT_SPACING
            } else {
                0.0
            });

        let mut parts = Parts {
            icon: icon_box,
            column: Rectangle {
                x: column_left,
                y: column_top,
                width: column_width,
                height: column_height,
            },
            description: if description.is_some() && pinned {
                Rectangle {
                    x: column_left,
                    y: description_top,
                    width: column_width,
                    height: pinned_height,
                }
            } else {
                Rectangle::default()
            },
            description_truncated,
            ..Parts::default()
        };

        let mut children = Vec::with_capacity(slots.len);

        if let Some(icon) = icon {
            let inset = (ICON_BOX_WIDTH - CUSTOM_ICON_SIZE) / 2.0;
            children.push(icon.move_to(Point::new(icon_box.x + inset, icon_box.y)));
        }

        if let Some(title) = title_node {
            children.push(title.move_to(Point::new(
                column_left,
                row_top + (row_height - title_height) / 2.0,
            )));
        }

        let mut x = column_left + title_width;

        for tag in tag_nodes {
            let size = tag.size();

            x += TITLE_SPACING;
            children.push(tag.move_to(Point::new(x, row_top + (row_height - size.height) / 2.0)));
            x += size.width;
        }

        if has_title && self.resetable {
            x += TITLE_SPACING;
            parts.reset = Rectangle {
                x,
                y: row_top + (row_height - RESET_SIZE) / 2.0,
                width: RESET_SIZE,
                height: RESET_SIZE,
            };
            x += RESET_SIZE;
        }

        if let Some(loading) = loading {
            let inset = (LOADING_BOX - LOADING_SIZE) / 2.0;

            x += TITLE_SPACING;
            children.push(loading.move_to(Point::new(
                x + inset,
                row_top + (row_height - LOADING_SIZE) / 2.0,
            )));
        }

        if let Some(description) = description {
            children.push(description.move_to(Point::new(column_left, description_top)));
        }

        if self.navigable {
            parts.chevron = Rectangle {
                x: width - PADDING_RIGHT - trailing_box,
                y: PADDING_TOP + (content_height - CHEVRON_SIZE) / 2.0,
                width: CHEVRON_SIZE,
                height: CHEVRON_SIZE,
            };
        }

        if let Some(trailing) = trailing {
            let height = trailing.bounds().height;

            children.push(trailing.move_to(Point::new(
                width - PADDING_RIGHT - trailing_width,
                PADDING_TOP + (content_height - height) / 2.0,
            )));
        }

        tree.state.downcast_mut::<State>().parts = parts;

        layout::Node::with_children(Size::new(width, height), children)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        self.widgets().into_iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.widgets());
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
            let children: Vec<Layout<'_>> = layout.children().collect();

            for (index, (widget, child)) in self.widgets_mut().into_iter().zip(children).enumerate()
            {
                widget.operate(&mut tree.children[index], child, renderer, operation);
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
        let parts = absolute(
            tree.state.downcast_ref::<State>().parts,
            layout.bounds().position(),
        );
        let hovered = !self.item_disabled && cursor.is_over(layout.bounds());
        let over_reset = self.resetable
            && parts.reset.width > 0.0
            && !self.item_disabled
            && cursor.is_over(parts.reset);
        let over_description = self.description_lines > 0
            && parts.description_truncated
            && !self.item_disabled
            && cursor.is_over(parts.description);

        // A disabled row is covered by a bare `TouchArea` in the `.slint`, so
        // nothing under it sees the pointer either — but the cover does not stop
        // time, so the rest of the stream still reaches the row's children.
        if !self.item_disabled || !is_pointer(event) {
            let children: Vec<Layout<'_>> = layout.children().collect();

            for (index, (widget, child)) in self.widgets_mut().into_iter().zip(children).enumerate()
            {
                widget.update(
                    &mut tree.children[index],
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

        let state = tree.state.downcast_mut::<State>();

        if state.description_hover != over_description {
            state.description_hover = over_description;
            shell.request_redraw();
        }

        let tooltip_wanted = !self.item_disabled
            && self.description_lines > 0
            && parts.description_truncated
            && (state.description_hover || state.over_panel)
            && !self.description.is_empty();
        state.tooltip.update(tooltip_wanted, event, shell);
        if !state.tooltip.visible() {
            state.over_panel = false;
        }

        // A press a child already took belongs to that child, not to the row.
        if !self.item_disabled && !shell.is_event_captured() {
            match event {
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over_reset => {
                    state.reset_pressed = true;
                }
                Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                    state.row_pressed = true;
                }
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    if state.reset_pressed
                        && over_reset
                        && let Some(message) = self.on_reset.clone()
                    {
                        shell.publish(message);
                    }

                    if state.row_pressed
                        && hovered
                        && (self.navigable || self.clickable)
                        && let Some(message) = self.on_press.clone()
                    {
                        shell.publish(message);
                    }

                    state.row_pressed = false;
                    state.reset_pressed = false;
                }
                _ => {}
            }
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let target = (
                self.hovered || ((self.navigable || self.clickable) && hovered),
                self.pressed || ((self.navigable || self.clickable) && state.row_pressed),
            );

            if state.last != Some(target) {
                state.hover.go_mut(target.0 as u8 as f32, *now);
                state.press.go_mut(target.1 as u8 as f32, *now);
                state.last = Some(target);
            }

            if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                shell.request_redraw();
            }
        }

        let current = (
            self.hovered || ((self.navigable || self.clickable) && hovered),
            self.pressed || ((self.navigable || self.clickable) && state.row_pressed),
        );
        if state.last != Some(current) {
            shell.request_redraw();
        }

        let now = iced::time::Instant::now();

        state.progress = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.item_disabled {
            return mouse::Interaction::default();
        }

        let parts = absolute(
            tree.state.downcast_ref::<State>().parts,
            layout.bounds().position(),
        );

        if self.resetable && cursor.is_over(parts.reset) {
            return mouse::Interaction::None;
        }

        // A control in the row keeps its own pointer, which is why the row's
        // comes after its children's.
        let children: Vec<Layout<'_>> = layout.children().collect();

        for (index, (widget, child)) in self.widgets().into_iter().zip(children).enumerate() {
            let interaction =
                widget.mouse_interaction(&tree.children[index], child, cursor, viewport, renderer);

            if interaction != mouse::Interaction::default() {
                return interaction;
            }
        }

        if (self.navigable || self.clickable) && cursor.is_over(layout.bounds()) {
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
        let state = tree.state.downcast_ref::<State>();
        let (hover, press) = state.progress;
        let tokens = &self.tokens;
        let dim = self.dim();
        let parts = absolute(state.parts, layout.bounds().position());

        // `background: pressed ? active : hovered ? hover : base`, with the
        // 50ms animation showing as one mix per step.
        let fill = mix(
            tokens.setting_item_background,
            tokens.setting_item_background_hover,
            hover,
        );
        let fill = mix(fill, tokens.setting_item_background_active, press);

        renderer.fill_quad(
            renderer::Quad {
                bounds: layout.bounds(),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: group_radius(self.group_first, self.group_last),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(fade(fill, dim)),
        );

        // The custom icon is a child; a named one is a path from the icon set,
        // drawn here.
        if self.icon_view.is_none() && self.has_icon() && !self.icon.is_empty() {
            icons::draw_glyph(
                renderer,
                Rectangle {
                    x: parts.icon.x + (ICON_BOX_WIDTH - ICON_SIZE) / 2.0,
                    y: parts.icon.y + (ICON_BOX_HEIGHT - ICON_SIZE) / 2.0,
                    width: ICON_SIZE,
                    height: ICON_SIZE,
                },
                &self.icon,
                ICON_SIZE,
                fade(tokens.default_text_color, LABEL_ALPHA * dim),
                self.icon_outline,
            );
        }

        let slots = self.slots();
        let widgets = self.widgets();
        let children: Vec<Layout<'_>> = layout.children().collect();

        if let (Some(icon), Some(child)) = (self.icon_view.as_ref(), children.first()) {
            icon.as_widget().draw(
                &tree.children[slots.icon],
                renderer,
                theme,
                style,
                *child,
                cursor,
                viewport,
            );
        }

        // Every text in the column is cut at its box; the pinned one-line
        // description itself already carries its ellipsis from `layout`.
        let start = usize::from(self.icon_view.is_some());
        let end = children
            .len()
            .saturating_sub(usize::from(self.trailing.is_some()));

        for index in start..end {
            let (Some(widget), Some(child)) = (widgets.get(index), children.get(index)) else {
                continue;
            };

            let mut clip = parts.column;
            if index == slots.description && self.description_lines > 0 {
                clip = parts.description;
                clip.height = (self.description_lines as f32 * DESCRIPTION_LINE_PIXELS)
                    .min(parts.description.height);
            }

            let Some(child_viewport) = viewport.intersection(&clip) else {
                continue;
            };

            widget.draw(
                &tree.children[index],
                renderer,
                theme,
                style,
                *child,
                cursor,
                &child_viewport,
            );
        }

        // `reset-button` lives in the title row, so a row without a title has no
        // reset to draw.
        if self.resetable && parts.reset.width > 0.0 {
            let reset = parts.reset;

            if cursor.is_over(reset) && !self.item_disabled {
                renderer.fill_quad(
                    renderer::Quad {
                        bounds: reset,
                        border: Border {
                            color: Color::TRANSPARENT,
                            width: 0.0,
                            radius: RESET_RADIUS.into(),
                        },
                        shadow: Shadow::default(),
                        snap: true,
                    },
                    Background::Color(fade(RESET_HOVER, dim)),
                );
            }

            // `opacity: pressed ? 0.8 : 1`, on the button rather than its glyph,
            // which for a fill and a glyph in one box is the same alpha on both.
            let alpha = LABEL_ALPHA
                * dim
                * if state.reset_pressed {
                    RESET_PRESSED_ALPHA
                } else {
                    1.0
                };

            icons::draw_glyph(
                renderer,
                Rectangle {
                    x: reset.x + (RESET_SIZE - RESET_ICON) / 2.0,
                    y: reset.y + (RESET_SIZE - RESET_ICON) / 2.0,
                    width: RESET_ICON,
                    height: RESET_ICON,
                },
                "refresh",
                RESET_ICON,
                fade(tokens.default_text_color, alpha),
                false,
            );
        }

        if self.navigable {
            icons::draw_glyph(
                renderer,
                parts.chevron,
                "chevron-forward",
                CHEVRON_SIZE,
                fade(tokens.default_text_color, LABEL_ALPHA * dim),
                self.icon_outline,
            );
        }

        if let (Some(trailing), Some(child)) = (self.trailing.as_ref(), children.last()) {
            trailing.as_widget().draw(
                &tree.children[slots.trailing],
                renderer,
                theme,
                style,
                *child,
                cursor,
                viewport,
            );
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let tokens = self.tokens;
        let description_text = self.description.clone().into_owned();
        let description_lines = self.description_lines;

        let Tree {
            state, children, ..
        } = tree;
        let mut overlays = Vec::new();

        for ((widget, child_tree), child_layout) in self
            .widgets_mut()
            .into_iter()
            .zip(children.iter_mut())
            .zip(layout.children())
        {
            if let Some(overlay) =
                widget.overlay(child_tree, child_layout, renderer, viewport, translation)
            {
                overlays.push(overlay);
            }
        }

        let state = state.downcast_mut::<State>();
        let shown =
            state.tooltip.visible() && description_lines > 0 && !description_text.is_empty();

        if shown {
            let origin = layout.bounds().position() + translation;
            let parts = absolute(state.parts, origin);
            let anchor = parts.description;

            if anchor.width > 0.0 && anchor.height > 0.0 {
                overlays.push(overlay::Element::new(Box::new(DescriptionOverlay {
                    tokens,
                    text: description_text,
                    anchor_x: anchor.x,
                    anchor_y: anchor.y,
                    anchor_width: anchor.width,
                    progress: state.tooltip.painted,
                    panel: Rectangle::default(),
                    over_panel: &mut state.over_panel,
                })));
            }
        }

        (!overlays.is_empty()).then(|| overlay::Group::with_children(overlays).overlay())
    }
}

/// The full text behind a clipped pinned description, anchored to the
/// description's box the way the `.slint` `DescriptionTooltip` is.
struct DescriptionOverlay<'a> {
    tokens: Tokens,
    text: String,
    anchor_x: f32,
    anchor_y: f32,
    anchor_width: f32,
    progress: f32,
    panel: Rectangle,
    over_panel: &'a mut bool,
}

impl DescriptionOverlay<'_> {
    fn inner_width(&self) -> f32 {
        (self.anchor_width - 2.0 * (TOOLTIP_FRAME + TOOLTIP_PADDING_H)).max(0.0)
    }

    fn lines<Renderer>(&self, inner_width: f32) -> Vec<String>
    where
        Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
    {
        wrap_lines::<Renderer>(self.tokens, &self.text, inner_width)
    }

    fn panel_for(&self, label_height: f32, bounds: Size) -> Rectangle {
        let inset = TOOLTIP_FRAME + TOOLTIP_PADDING_V;
        let collapsed = DESCRIPTION_LINE_HEIGHT + 2.0 * inset;
        let natural = collapsed.max(label_height + 2.0 * inset);
        let progress = self.progress.clamp(0.0, 1.0);
        let panel_height = collapsed + (natural - collapsed) * progress;
        let expand_upwards = self.anchor_y + natural > bounds.height - TOOLTIP_EDGE_MARGIN;
        let y = if expand_upwards {
            self.anchor_y + DESCRIPTION_LINE_HEIGHT - panel_height
        } else {
            self.anchor_y
        };
        let x = self.anchor_x.max(0.0);
        let width = self.anchor_width.min((bounds.width - x).max(0.0));

        Rectangle::new(Point::new(x, y), Size::new(width, panel_height))
    }
}

impl<Message, Renderer> overlay::Overlay<Message, Theme, Renderer> for DescriptionOverlay<'_>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    fn layout(&mut self, _renderer: &Renderer, bounds: Size) -> layout::Node {
        let inner_width = self.inner_width();
        let label_height = self.lines::<Renderer>(inner_width).len() as f32
            * DESCRIPTION_SIZE
            * DESCRIPTION_LINE_FACTOR;
        self.panel = self.panel_for(label_height, bounds);

        layout::Node::new(bounds)
    }

    fn update(
        &mut self,
        event: &Event,
        _layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let over = cursor.is_over(self.panel);
        if *self.over_panel != over {
            *self.over_panel = over;
            shell.request_redraw();
        }

        if over
            && matches!(
                event,
                Event::Mouse(mouse::Event::ButtonPressed(_))
                    | Event::Touch(touch::Event::FingerPressed { .. })
            )
        {
            shell.capture_event();
        }
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
    ) {
        // The runtime rebuilds every overlay from the widget before drawing and
        // does not call `layout` on that new instance, so nothing measured in
        // `layout` may be relied on here. Rebuild the lines and the panel box
        // from the anchors; this is the only tooltip that wraps.
        let progress = self.progress.clamp(0.0, 1.0);
        if progress <= 0.0 {
            return;
        }

        let inner_width = self.inner_width();
        let line_height = DESCRIPTION_SIZE * DESCRIPTION_LINE_FACTOR;
        let lines = self.lines::<Renderer>(inner_width);
        let label_height = lines.len() as f32 * line_height;
        let panel = self.panel_for(label_height, layout.bounds().size());

        renderer.fill_quad(
            renderer::Quad {
                bounds: panel,
                border: Border {
                    color: with_alpha(self.tokens.blue, progress),
                    width: TOOLTIP_FRAME,
                    radius: TOOLTIP_RADIUS.into(),
                },
                shadow: Shadow {
                    color: with_alpha(TOOLTIP_SHADOW, progress),
                    offset: Vector::ZERO,
                    blur_radius: TOOLTIP_SHADOW_BLUR,
                },
                snap: true,
            },
            Background::Color(with_alpha(self.tokens.surface_0, progress)),
        );

        let color = with_alpha(
            self.tokens.default_text_color,
            TOOLTIP_LABEL_ALPHA * progress,
        );
        let x = panel.x + TOOLTIP_FRAME + TOOLTIP_PADDING_H;
        let top = panel.y + TOOLTIP_FRAME + TOOLTIP_PADDING_V;

        // `fill_paragraph` stores a weak reference to its paragraph, and this
        // overlay is dropped before the renderer flushes; only `fill_text` owns
        // its content long enough to outlive the draw call.
        for (index, line) in lines.into_iter().enumerate() {
            if line.is_empty() {
                continue;
            }

            renderer.fill_text(
                TextLayout {
                    content: line,
                    bounds: Size::new(inner_width, line_height),
                    size: Pixels(DESCRIPTION_SIZE),
                    line_height: LineHeight::Relative(DESCRIPTION_LINE_FACTOR),
                    font: self.tokens.body_font(),
                    align_x: Alignment::Left,
                    align_y: iced::alignment::Vertical::Top,
                    shaping: Shaping::Advanced,
                    wrapping: Wrapping::None,
                },
                Point::new(x, top + index as f32 * line_height),
                color,
                panel,
            );
        }
    }
}

impl<'a, Message, Renderer> From<SettingItem<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: Clone + 'a,
    Renderer: iced::advanced::Renderer
        + iced::advanced::text::Renderer<Font = iced::Font>
        + geometry::Renderer
        + image::Renderer<Handle = image::Handle>
        + 'a,
{
    fn from(item: SettingItem<'a, Message, Renderer>) -> Self {
        Self::new(item)
    }
}

/// What the title row's parts after the title take: the tag chips, the reset
/// button and the loading box, each with the spacing that precedes it. The title
/// is the row's only stretch item, so this is what it does not get.
fn reserved_width(tags: &[f32], resetable: bool, loading: bool) -> f32 {
    let mut width: f32 = tags.iter().sum();
    let mut count = tags.len() as f32;

    if resetable {
        width += RESET_SIZE;
        count += 1.0;
    }

    if loading {
        width += LOADING_BOX;
        count += 1.0;
    }

    width + count * TITLE_SPACING
}

/// `border-top-left-radius: group-first ? 8px : 0px` and the three others: the
/// rows round the group's own corners because the group cannot.
fn group_radius(first: bool, last: bool) -> Radius {
    Radius {
        top_left: if first { GROUP_RADIUS } else { 0.0 },
        top_right: if first { GROUP_RADIUS } else { 0.0 },
        bottom_right: if last { GROUP_RADIUS } else { 0.0 },
        bottom_left: if last { GROUP_RADIUS } else { 0.0 },
    }
}

/// Wraps `text` into lines no wider than `width`, breaking at whitespace and,
/// for a token that cannot fit, between characters like `WordOrGlyph`.
fn wrap_lines<Renderer>(tokens: Tokens, text: &str, width: f32) -> Vec<String>
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
{
    wrap_with(text, width, |candidate| {
        measure_paragraph::<Renderer>(tokens, candidate)
    })
}

fn wrap_with(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> Vec<String> {
    if width <= 0.0 {
        return Vec::new();
    }

    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        let paragraph = paragraph.strip_suffix('\r').unwrap_or(paragraph);
        if paragraph.is_empty() {
            lines.push(String::new());
            continue;
        }

        let mut rest = paragraph;
        while !rest.is_empty() {
            if measure(rest) <= width {
                lines.push(rest.to_owned());
                break;
            }

            let ends: Vec<usize> = rest
                .char_indices()
                .map(|(start, ch)| start + ch.len_utf8())
                .collect();
            let (mut low, mut high) = (0usize, ends.len());
            while low < high {
                let middle = (low + high).div_ceil(2);
                if measure(&rest[..ends[middle - 1]]) <= width {
                    low = middle;
                } else {
                    high = middle - 1;
                }
            }
            let fitted = if low == 0 { ends[0] } else { ends[low - 1] };

            let next_is_space = rest[fitted..]
                .chars()
                .next()
                .is_some_and(char::is_whitespace);
            let (line_end, next_start) = if next_is_space {
                (fitted, fitted)
            } else if let Some(index) = rest[..fitted]
                .char_indices()
                .rev()
                .find_map(|(index, ch)| ch.is_whitespace().then_some(index))
            {
                (
                    index,
                    index + rest[index..].chars().next().map_or(0, char::len_utf8),
                )
            } else {
                (fitted, fitted)
            };

            let line = rest[..line_end].trim_end();
            if !line.is_empty() {
                lines.push(line.to_owned());
            }

            rest = rest[next_start..].trim_start();
        }
    }

    lines
}

/// The width of `text` as one unwrapped line, measured with the same face and
/// size the description draws with.
fn measure_line<Renderer>(renderer: &Renderer, tokens: Tokens, text: &str) -> f32
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
{
    let _ = renderer;
    measure_paragraph::<Renderer>(tokens, text)
}

fn measure_paragraph<Renderer>(tokens: Tokens, text: &str) -> f32
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
{
    let paragraph =
        <Renderer::Paragraph as iced::advanced::text::Paragraph>::with_text(TextLayout {
            content: text,
            bounds: Size::new(1_000_000.0, 1_000_000.0),
            size: Pixels(DESCRIPTION_SIZE),
            line_height: LineHeight::Relative(DESCRIPTION_LINE_FACTOR),
            font: tokens.body_font(),
            align_x: Alignment::Left,
            align_y: iced::alignment::Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        });
    paragraph.min_width()
}

/// Fits `text` on one line inside `width`, ending the result with `…` when it
/// does not. The ellipsis itself has to fit; a width narrower than one glyph
/// draws nothing rather than overflowing.
fn elide_one_line<Renderer>(renderer: &Renderer, tokens: Tokens, text: &str, width: f32) -> String
where
    Renderer: iced::advanced::text::Renderer<Font = iced::Font>,
{
    elide_with(text, width, |candidate| {
        measure_line(renderer, tokens, candidate)
    })
}

fn elide_with(text: &str, width: f32, mut measure: impl FnMut(&str) -> f32) -> String {
    if width <= 0.0 {
        return String::new();
    }
    if measure(text) <= width {
        return text.to_owned();
    }

    let ellipsis = "…";
    if measure(ellipsis) > width {
        return String::new();
    }

    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0usize, chars.len());
    while low < high {
        let middle = (low + high).div_ceil(2);
        let mut candidate: String = chars[..middle].iter().collect();
        candidate.push_str(ellipsis);

        if measure(&candidate) <= width {
            low = middle;
        } else {
            high = middle - 1;
        }
    }

    let mut fitted: String = chars[..low].iter().collect();
    fitted.push_str(ellipsis);
    fitted
}

fn tooltip_ease(x: f32) -> f32 {
    const X1: f32 = 0.215;
    const Y1: f32 = 0.61;
    const X2: f32 = 0.355;
    const Y2: f32 = 1.0;

    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier(mid, X1, X2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, Y1, Y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;

    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

fn title_view<'a, Message: 'a, Renderer>(
    tokens: Tokens,
    title: Cow<'a, str>,
    dim: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    // `overflow: elide`: one line, cut at the box the row gives it rather than
    // at the column, so a long title cannot run into its own tags.
    iced::widget::container(
        iced::widget::text(title)
            .size(Pixels(TITLE_SIZE))
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA * dim))
            .width(Length::Fill)
            .wrapping(Wrapping::None),
    )
    .width(Length::Fill)
    .clip(true)
    .into()
}

fn tag_view<'a, Message: 'a, Renderer>(
    tokens: Tokens,
    tag: Cow<'a, str>,
    dim: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    let label = iced::widget::text(tag)
        .size(Pixels(TAG_FONT_SIZE))
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, LABEL_ALPHA * dim))
        .wrapping(Wrapping::None);
    let border = fade(tokens.blue, dim);

    iced::widget::container(label)
        .height(Length::Fixed(TAG_HEIGHT))
        .padding(Padding::from([0.0, TAG_PADDING]))
        .align_y(iced::alignment::Vertical::Center)
        .style(move |_theme| container::Style {
            text_color: None,
            background: Some(Background::Color(Color::TRANSPARENT)),
            border: Border {
                color: border,
                width: 1.0,
                radius: Radius::from(TAG_HEIGHT / 2.0),
            },
            shadow: Shadow::default(),
            snap: true,
        })
        .into()
}

fn description_view<'a, Message: 'a, Renderer>(
    tokens: Tokens,
    description: Cow<'a, str>,
    dim: f32,
) -> Element<'a, Message, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    iced::widget::text(description)
        .size(Pixels(DESCRIPTION_SIZE))
        .font(tokens.body_font())
        .color(with_alpha(
            tokens.default_text_color,
            DESCRIPTION_ALPHA * dim,
        ))
        .line_height(DESCRIPTION_LINE_FACTOR)
        .wrapping(Wrapping::Word)
        .width(Length::Fill)
        .into()
}

/// `opacity` multiplies the whole subtree in the `.slint`; with no per-widget
/// opacity here, it multiplies into each colour instead.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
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

/// Whether the event is pointer input, which is what a disabled row withholds
/// from its children.
fn is_pointer(event: &Event) -> bool {
    matches!(event, Event::Mouse(_) | Event::Touch(_))
}

#[cfg(test)]
mod tests {
    use super::{RESET_SIZE, TITLE_SPACING, group_radius, reserved_width};
    use crate::graphics::theme::Tokens;
    use crate::graphics::widgets::SettingItem;
    use iced::widget::text;
    use iced::{Element, Theme};

    /// The bounds a row asks of its renderer are heavy; iced's own meets them.
    #[test]
    fn a_row_builds_from_iced_renderer() {
        let tokens = Tokens::default();

        let row: Element<'_, (), Theme> = SettingItem::new(tokens, "Memory")
            .description("Allocated to the game")
            .tags(["1.21", "Zulu"])
            .icon("javafx")
            .resetable(true)
            .loading(true)
            .navigable(true)
            .group_first(true)
            .group_last(true)
            .on_press(())
            .on_reset(())
            .trailing(text("control"))
            .into();

        let _ = row;
    }

    #[test]
    fn only_the_group_edges_are_rounded() {
        let middle = group_radius(false, false);
        assert_eq!(
            (middle.top_left, middle.bottom_right),
            (0.0, 0.0),
            "a row in the middle of a group has square corners"
        );

        let first = group_radius(true, false);
        assert_eq!((first.top_left, first.top_right), (8.0, 8.0));
        assert_eq!((first.bottom_left, first.bottom_right), (0.0, 0.0));

        let last = group_radius(false, true);
        assert_eq!((last.top_left, last.top_right), (0.0, 0.0));
        assert_eq!((last.bottom_left, last.bottom_right), (8.0, 8.0));

        let alone = group_radius(true, true);
        assert_eq!((alone.top_left, alone.bottom_right), (8.0, 8.0));
    }

    #[test]
    fn a_title_keeps_every_pixel_nothing_else_takes() {
        assert_eq!(reserved_width(&[], false, false), 0.0);

        // Each part after the title brings its own spacing with it.
        assert_eq!(reserved_width(&[30.0], false, false), 30.0 + TITLE_SPACING);
        assert_eq!(
            reserved_width(&[30.0, 20.0], false, false),
            50.0 + 2.0 * TITLE_SPACING
        );
        assert_eq!(reserved_width(&[], true, false), RESET_SIZE + TITLE_SPACING);
    }
    #[test]
    fn a_tooltip_wraps_words_and_splits_long_tokens() {
        let measure = |text: &str| text.chars().count() as f32 * 10.0;

        assert_eq!(
            super::wrap_with("alpha beta gamma", 100.0, measure),
            ["alpha beta", "gamma"]
        );
        assert_eq!(
            super::wrap_with("/Users/example/Library", 80.0, measure),
            ["/Users/e", "xample/L", "ibrary"]
        );
        assert_eq!(
            super::wrap_with("first\n\nlast", 100.0, measure),
            ["first", "", "last"]
        );
    }

    #[test]
    fn a_long_path_is_elided_to_fit_its_line() {
        let measure = |text: &str| text.chars().count() as f32 * 10.0;
        let wide = super::elide_with(
            "/Users/example/Library/Application Support/app.conicmc.launcher",
            120.0,
            measure,
        );
        assert!(wide.ends_with('…'));
        assert!(measure(&wide) <= 120.0);

        let short = super::elide_with("/tmp", 120.0, measure);
        assert_eq!(short, "/tmp");
    }
}
