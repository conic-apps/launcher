// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `display/empty-state.slint`: the "nothing here" placeholder and its failure
//! variant.
//!
//! The placeholder springs in and fades out, so the widget owns the `.slint`
//! component's phase machine: `closed`, `starting` (one frame at the rest
//! values, because iced paints a freshly mounted element before any animation
//! has run, exactly as Slint does), `shown` and `leaving`.
//!
//! iced has no per-widget opacity: a widget's colours are fixed when it is
//! built, and a layer only clips. The reveal therefore multiplies into each
//! row's colour as the row is drawn, which is why the body is laid out here row
//! by row rather than handed to a `column!`.
//!
//! The glyph arrives as an [`Element`]: `display/app-icon.slint` has no port
//! yet. The colour it inherits, its 64px box and the row it is centred in are
//! the component's.

use std::borrow::Cow;
use std::time::Duration;

use crate::iced_frontend::i18n::tr;

use iced::advanced::Widget;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::widget::{Tree, tree};
use iced::animation::Easing;
use iced::time::Instant;
use iced::widget::text::Wrapping;
use iced::{
    Color, Element, Event, Length, Pixels, Point, Rectangle, Size, Theme, Transformation, mouse,
    window,
};

use crate::iced_frontend::graphics::theme::Tokens;

/// `transparentize(0.1)`.
const LABEL: f32 = 0.9;

/// `body`'s fixed width.
const BODY_WIDTH: f32 = 380.0;

/// The `.slint` `Text` row's fixed height, and the size of the title in it.
const TITLE_HEIGHT: f32 = 16.0;
const TITLE_SIZE: f32 = 16.0;

/// The description's `font-size`.
const DESCRIPTION_SIZE: f32 = 12.0;

/// The glyph's size, and the height of the row that centres it.
const ICON_SIZE: f32 = 64.0;

/// The body column's `spacing`.
const SPACING: f32 = 12.0;

/// `block-height`'s default: a measured component collapses to nothing as a
/// child of a column, which every panel's state block is.
const BLOCK_HEIGHT: f32 = 150.0;

/// The reveal a body rests at.
const REST: f32 = 0.0;
const SHOWN: f32 = 1.0;

/// `spring`: the scale the body starts from and shrinks back to.
const SPRING_REST: f32 = 0.9;

/// `start-timer`: the frame the body shows at the rest values before the reveal
/// runs.
const START_DELAY: Duration = Duration::from_millis(16);

/// The longer of the leave's two tracks.
const LEAVE_DELAY: Duration = Duration::from_millis(260);

const SHOW_DURATION: Duration = Duration::from_millis(350);
const LEAVE_DURATION: Duration = Duration::from_millis(250);

const SHOW_EASING: Easing = Easing::Custom(spring);
const LEAVE_EASING: Easing = Easing::Custom(leave);

/// `@tr("Search failed, please try again")`. The iced frontend has no message
/// catalogue yet, so the source string stands in for the translation.
const FAILED_TITLE: &str = "Search failed, please try again";

/// `@tr("No results match the current filter")`.
fn empty_title() -> &'static str {
    tr("EmptyState", "No results match the current filter")
}

/// `@tr("Click here to retry")`.
fn retry_label() -> &'static str {
    tr("EmptyState", "Click here to retry")
}

/// The "nothing here" placeholder, and the failure variant with its retry.
pub struct EmptyState<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    tokens: Tokens,
    failed: bool,
    show: bool,
    block_height: f32,
    on_retry: Option<Message>,
    icon: Element<'a, Message, Theme, Renderer>,
    title: Element<'a, Message, Theme, Renderer>,
    description: Option<Element<'a, Message, Theme, Renderer>>,
}

impl<'a, Message, Renderer> EmptyState<'a, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    /// `failed` and `description` are arguments rather than builders because
    /// they decide the body's own text widgets, and an iced element cannot be
    /// changed once it has been built.
    pub fn new(
        tokens: Tokens,
        icon: impl Into<Element<'a, Message, Theme, Renderer>>,
        failed: bool,
        description: impl Into<Cow<'a, str>>,
    ) -> Self {
        let description = description.into();

        // The description row is the failure variant's retry hint, and otherwise
        // there only when the caller has something to say.
        let description = if failed || !description.is_empty() {
            let label = if failed {
                Cow::Borrowed(retry_label())
            } else {
                description
            };

            Some(
                iced::widget::text(label)
                    .size(Pixels(DESCRIPTION_SIZE))
                    .font(tokens.body_font())
                    .width(Length::Fill)
                    .align_x(iced::alignment::Horizontal::Center)
                    .wrapping(Wrapping::Word)
                    .into(),
            )
        } else {
            None
        };

        Self {
            tokens,
            failed,
            show: false,
            block_height: BLOCK_HEIGHT,
            on_retry: None,
            icon: icon.into(),
            title: iced::widget::text(if failed { FAILED_TITLE } else { empty_title() })
                .size(Pixels(TITLE_SIZE))
                .font(tokens.body_font())
                .width(Length::Fill)
                .height(Length::Fixed(TITLE_HEIGHT))
                .align_x(iced::alignment::Horizontal::Center)
                .wrapping(Wrapping::None)
                .into(),
            description,
        }
    }

    /// `show`: whether the placeholder is up.
    pub fn show(mut self, show: bool) -> Self {
        self.show = show;
        self
    }

    /// `block-height`.
    pub fn block_height(mut self, height: f32) -> Self {
        self.block_height = height;
        self
    }

    /// `retry`: sent when the failure body is clicked.
    pub fn on_retry(mut self, message: Message) -> Self {
        self.on_retry = Some(message);
        self
    }

    /// Whether the whole failure body is the retry control.
    fn retryable(&self, state: &State) -> bool {
        self.failed && state.phase != Phase::Closed
    }
}

/// The `.slint` component's `phase` property.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Phase {
    Closed,
    Starting(Instant),
    Shown,
    Leaving(Instant),
}

/// `animate reveal, spring`: both tracks share their duration and easing, so one
/// transition drives the fade and the scale together.
#[derive(Debug)]
struct Fade {
    origin: f32,
    target: f32,
    started: Option<Instant>,
    duration: Duration,
    easing: Easing,
}

impl Fade {
    fn rest(level: f32) -> Self {
        Self {
            origin: level,
            target: level,
            started: None,
            duration: SHOW_DURATION,
            easing: SHOW_EASING,
        }
    }

    fn value(&self, now: Instant) -> f32 {
        let Some(started) = self.started else {
            return self.target;
        };

        let elapsed = now.saturating_duration_since(started).as_secs_f32();
        let progress = (elapsed / self.duration.as_secs_f32()).clamp(0.0, 1.0);

        self.origin + (self.target - self.origin) * self.easing.value(progress)
    }

    fn go(&mut self, target: f32, duration: Duration, easing: Easing, now: Instant) {
        self.origin = self.value(now);
        self.target = target;
        self.started = Some(now);
        self.duration = duration;
        self.easing = easing;
    }

    fn in_progress(&self, now: Instant) -> bool {
        self.started
            .is_some_and(|started| now.saturating_duration_since(started) < self.duration)
    }
}

#[derive(Debug)]
struct State {
    phase: Phase,
    fade: Fade,
    /// The last interpolated reveal, kept because `draw` has no `Instant`.
    progress: f32,
    last_show: bool,
    /// The body's box, recorded by `layout` for the retry's hit test.
    body: Rectangle,
    /// Latched between the press and the release, so a drag off the body
    /// cancels the retry the way `TouchArea` does.
    pressed: bool,
}

impl State {
    fn new(show: bool) -> Self {
        let level = if show { SHOWN } else { REST };

        Self {
            // `init`: a body that starts out shown never plays the reveal.
            phase: if show { Phase::Shown } else { Phase::Closed },
            fade: Fade::rest(level),
            progress: level,
            last_show: show,
            body: Rectangle::with_size(Size::ZERO),
            pressed: false,
        }
    }
}

impl<Message, Renderer> Widget<Message, Theme, Renderer> for EmptyState<'_, Message, Renderer>
where
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font>,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.block_height))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fixed(self.block_height), Size::ZERO);
        let x = (size.width - BODY_WIDTH) / 2.0;

        let icon_limits = layout::Limits::new(Size::ZERO, Size::new(ICON_SIZE, ICON_SIZE));
        let icon = self
            .icon
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, &icon_limits);
        let icon_size = icon.size();

        let title_limits = layout::Limits::new(Size::ZERO, Size::new(BODY_WIDTH, TITLE_HEIGHT));
        let title =
            self.title
                .as_widget_mut()
                .layout(&mut tree.children[1], renderer, &title_limits);

        let mut height = ICON_SIZE + SPACING + TITLE_HEIGHT;
        let description = self.description.as_mut().map(|description| {
            let limits = layout::Limits::new(
                Size::new(BODY_WIDTH, 0.0),
                Size::new(BODY_WIDTH, f32::INFINITY),
            );
            let description =
                description
                    .as_widget_mut()
                    .layout(&mut tree.children[2], renderer, &limits);

            height += SPACING + description.size().height;

            description
        });

        // A wrapper rather than a cell alignment: the glyph is centred in the
        // 64px row, and the body in the block.
        let y = (size.height - height) / 2.0;

        let mut children = vec![
            icon.move_to(Point::new(
                x + (BODY_WIDTH - icon_size.width) / 2.0,
                y + (ICON_SIZE - icon_size.height) / 2.0,
            )),
            title.move_to(Point::new(x, y + ICON_SIZE + SPACING)),
        ];

        if let Some(description) = description {
            children.push(description.move_to(Point::new(
                x,
                y + ICON_SIZE + SPACING + TITLE_HEIGHT + SPACING,
            )));
        }

        tree.state.downcast_mut::<State>().body =
            Rectangle::new(Point::new(x, y), Size::new(BODY_WIDTH, height));

        layout::Node::with_children(size, children)
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new(self.show))
    }

    fn children(&self) -> Vec<Tree> {
        let mut children = vec![
            Tree::new(self.icon.as_widget()),
            Tree::new(self.title.as_widget()),
        ];

        if let Some(description) = &self.description {
            children.push(Tree::new(description.as_widget()));
        }

        children
    }

    fn diff(&self, tree: &mut Tree) {
        let mut children = vec![self.icon.as_widget(), self.title.as_widget()];

        if let Some(description) = &self.description {
            children.push(description.as_widget());
        }

        tree.diff_children(&children);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn iced::advanced::Clipboard,
        shell: &mut iced::advanced::Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            // `changed show`, straight off the `.slint` handler: a body that is
            // closed starts one frame later, one that is fading is shown again
            // at once, and a closed or already leaving body ignores the change.
            if state.last_show != self.show {
                state.last_show = self.show;

                match (self.show, state.phase) {
                    (true, Phase::Closed) => state.phase = Phase::Starting(*now),
                    (true, _) => {
                        state.phase = Phase::Shown;
                        state.fade.go(SHOWN, SHOW_DURATION, SHOW_EASING, *now);
                    }
                    (false, Phase::Closed | Phase::Leaving(_)) => {}
                    (false, _) => {
                        state.phase = Phase::Leaving(*now);
                        state.fade.go(REST, LEAVE_DURATION, LEAVE_EASING, *now);
                    }
                }
            }

            if let Phase::Starting(started) = state.phase
                && now.saturating_duration_since(started) >= START_DELAY
            {
                state.phase = Phase::Shown;
                state.fade.go(SHOWN, SHOW_DURATION, SHOW_EASING, *now);
            }

            if let Phase::Leaving(started) = state.phase
                && now.saturating_duration_since(started) >= LEAVE_DELAY
            {
                state.phase = Phase::Closed;
            }

            state.progress = state.fade.value(*now);

            if matches!(state.phase, Phase::Starting(_) | Phase::Leaving(_))
                || state.fade.in_progress(*now)
            {
                shell.request_redraw();
            }
        }

        let over_body = self.retryable(state) && cursor.is_over(state.body);

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over_body => {
                state.pressed = true;
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                if state.pressed
                    && over_body
                    && let Some(message) = self.on_retry.take()
                {
                    shell.publish(message);
                }

                state.pressed = false;
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        _layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        let state = tree.state.downcast_ref::<State>();

        if self.retryable(state) && cursor.is_over(state.body) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();

        if state.phase == Phase::Closed {
            return;
        }

        // The spring curve overshoots, which the scale wants and an opacity
        // cannot use.
        let reveal = state.progress.clamp(0.0, 1.0);

        // The glyph and the title share their colour: red on the failure
        // variant, body text at 90% otherwise.
        let headline = if self.failed {
            self.tokens.red
        } else {
            alpha(self.tokens.default_text_color, LABEL)
        };

        let icon_style = renderer::Style {
            text_color: alpha(headline, reveal),
        };
        let title_style = renderer::Style {
            text_color: alpha(headline, reveal),
        };
        let description_style = renderer::Style {
            text_color: alpha(self.tokens.default_text_color, LABEL * reveal),
        };

        let body = state.body;
        let center = body.center();
        let scale = SPRING_REST + (1.0 - SPRING_REST) * state.progress;

        // `transform-scale: root.spring`, about the body's own centre.
        let transformation = Transformation::translate(center.x, center.y)
            * Transformation::scale(scale)
            * Transformation::translate(-center.x, -center.y);

        let mut children = layout.children();

        renderer.with_transformation(transformation, |renderer| {
            if let Some(icon) = children.next() {
                self.icon.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    &icon_style,
                    icon,
                    cursor,
                    viewport,
                );
            }

            if let Some(title) = children.next() {
                self.title.as_widget().draw(
                    &tree.children[1],
                    renderer,
                    theme,
                    &title_style,
                    title,
                    cursor,
                    viewport,
                );
            }

            if let (Some(description), Some(row)) = (self.description.as_ref(), children.next()) {
                description.as_widget().draw(
                    &tree.children[2],
                    renderer,
                    theme,
                    &description_style,
                    row,
                    cursor,
                    viewport,
                );
            }
        });
    }
}

impl<'a, Message, Renderer> From<EmptyState<'a, Message, Renderer>>
    for Element<'a, Message, Theme, Renderer>
where
    Message: 'a,
    Renderer: iced::advanced::Renderer + iced::advanced::text::Renderer<Font = iced::Font> + 'a,
{
    fn from(state: EmptyState<'a, Message, Renderer>) -> Self {
        Self::new(state)
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

/// `cubic-bezier(0.34, 1.56, 0.64, 1)`: the body rises past its size and settles
/// back into it.
fn spring(x: f32) -> f32 {
    cubic_bezier(x, 0.34, 1.56, 0.64, 1.0)
}

/// `cubic-bezier(0.215, 0.61, 0.355, 1)`: the leave, which does not overshoot.
fn leave(x: f32) -> f32 {
    cubic_bezier(x, 0.215, 0.61, 0.355, 1.0)
}

/// One CSS `cubic-bezier()`, solved for a time fraction the way a browser does:
/// the curve is parametric, so `x` is inverted by bisection before `y` is read.
fn cubic_bezier(x: f32, x1: f32, y1: f32, x2: f32, y2: f32) -> f32 {
    let mut low = 0.0;
    let mut high = 1.0;

    for _ in 0..24 {
        let mid = (low + high) / 2.0;

        if bezier(mid, x1, x2) < x {
            low = mid;
        } else {
            high = mid;
        }
    }

    bezier((low + high) / 2.0, y1, y2)
}

fn bezier(t: f32, p1: f32, p2: f32) -> f32 {
    let inverse = 1.0 - t;
    3.0 * inverse * inverse * t * p1 + 3.0 * inverse * t * t * p2 + t * t * t
}

/// `LoadingState`: the placeholder a list shows while its content is on the
/// way — a 64px tile holding the spinner, centred in a 144px band.
///
/// It is a sibling of [`EmptyState`] in `empty-state.slint` rather than a
/// variant of it, because the two are shown by different conditions: this one
/// while a fetch is in flight, that one once it has come back empty or failed.
pub fn loading_state<'a, Message>(tokens: Tokens) -> Element<'a, Message>
where
    Message: 'a,
{
    let tile = iced::widget::container(
        crate::iced_frontend::graphics::components::Loading::new(tokens)
            .size(32.0)
            .stroke_width(4.0)
            .gap(8.0),
    )
    .width(Length::Fixed(64.0))
    .height(Length::Fixed(64.0))
    .style(move |_| iced::widget::container::Style {
        background: Some(iced::Background::Color(tokens.mantle)),
        border: iced::Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
        ..iced::widget::container::Style::default()
    });

    // `padding-top/bottom: 40px` with `cross-axis-alignment: center` centres the
    // tile horizontally and leaves the 144px band's height alone.
    iced::widget::container(
        iced::widget::column![tile].align_x(iced::alignment::Horizontal::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(144.0))
    .padding(iced::Padding {
        top: 40.0,
        right: 0.0,
        bottom: 40.0,
        left: 0.0,
    })
    .into()
}
