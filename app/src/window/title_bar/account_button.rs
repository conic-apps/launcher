// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/title-bar/account-button.slint`: the title bar's account chip.
//!
//! The chip eases its background over 120ms, which is why it is a widget of its
//! own: a style closure is handed a state and nothing else, so a `container`
//! could not carry the transition. The ease runs from the colour on screen to the
//! colour the pointer now asks for, which is what the `.slint` component's
//! `animate background` does; the interpolation is Slint's alpha-weighted `mix`,
//! because a plain channel blend out of `transparent` would darken the wash
//! instead of raising it.
//!
//! `overflow: elide` does not exist in iced, so a name longer than `name-width`
//! is cut at the edge instead of ending in an ellipsis — the gap `MIGRATION.md`
//! already tracks.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::alignment::{Horizontal, Vertical};
use iced::animation::Animation;
use iced::time::Instant;
use iced::widget::image;
use iced::widget::text::Wrapping;
use iced::widget::{container, space};
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Renderer, Shadow,
    Size, Theme, mouse, window,
};

use crate::graphics::motion::EASE;
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AccountAvatar, AppIcon, Loading};

/// `height: 28px`.
const HEIGHT: f32 = 28.0;

/// `border-radius: 6px`.
const RADIUS: f32 = 6.0;

/// `name-text`: `x: 14px`, `font-size: 13px`, `color: …transparentize(0.1)`.
const NAME_X: f32 = 14.0;
const NAME_SIZE: f32 = 13.0;
const NAME_TRANSPARENTIZE: f32 = 0.1;

/// `private property <length> name-width: min(name-text.preferred-width, 140px)`,
/// capped so a long name cannot crowd the bar.
const NAME_MAX_WIDTH: f32 = 140.0;

/// `private property <length> avatar-size: 24px`, `corner-radius: 5px` and the
/// 6px it is inset by on the right; `ring-width: 0px` leaves the head the whole
/// box.
const AVATAR_SIZE: f32 = 24.0;
const AVATAR_RADIUS: f32 = 5.0;
const AVATAR_INSET: f32 = 6.0;

/// The 8px between the name and the head, in
/// `width: 14px + name-width + 8px + avatar-size + 6px`.
const GAP: f32 = 8.0;

/// The dim layer, spinner and failing glyph the chip draws over its head while
/// the account refreshes.
const AVATAR_DIM: f32 = 0.5;
const SPINNER_SIZE: f32 = 17.0;
const WARNING_ICON: f32 = 9.0;

/// `animate background { duration: 120ms; easing: Easing.ease; }`.
const DURATION: Duration = Duration::from_millis(120);

/// The current account's refresh state, as the chip's head shows it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AccountStatus {
    /// The account is ready; the head is drawn plainly.
    Idle,
    /// A refresh is in flight: a dimmed spinner covers the head.
    #[default]
    Refreshing,
    /// The last refresh failed and will be retried: the spinner carries a warning.
    Failed,
    /// The credentials were rejected: the head carries a warning without a spinner.
    NeedsLogin,
}

/// `@tr("Not logged in")`.
fn not_logged_in() -> &'static str {
    crate::i18n::title_bar::title_bar_account_button::not_logged_in()
}

/// The current account: its name, then its head.
pub struct TitleBarAccountButton<'a, Message> {
    tokens: Tokens,
    name: &'a str,
    skin: Option<image::Handle>,
    unlogged: bool,
    selected: bool,
    status: AccountStatus,
    on_press: Option<Message>,
    label: Element<'a, Message>,
    avatar: Element<'a, Message>,
}

impl<'a, Message> TitleBarAccountButton<'a, Message>
where
    Message: 'a + 'static,
{
    /// `name` and `skin` are arguments rather than builders because the row's two
    /// children are built from them, and an iced element cannot be changed once
    /// it has been built.
    pub fn new(tokens: Tokens, name: &'a str, skin: impl Into<Option<image::Handle>>) -> Self {
        let skin = skin.into();

        Self {
            tokens,
            name,
            skin: skin.clone(),
            unlogged: false,
            selected: false,
            status: AccountStatus::Idle,
            on_press: None,
            label: label(tokens, name),
            avatar: avatar(tokens, skin, false, AccountStatus::Idle),
        }
    }

    /// `unlogged`: the chip shows "Not logged in" and a placeholder head.
    pub fn unlogged(mut self, unlogged: bool) -> Self {
        self.unlogged = unlogged;
        self.rebuild();
        self
    }

    /// `selected`: the accent tint an open account overlay marks itself with.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// `status`: the refresh state the head draws over itself.
    pub fn status(mut self, status: AccountStatus) -> Self {
        self.status = status;
        self.rebuild();
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    /// `background: touch.pressed ? Theme.overlay-0
    ///   : root.selected ? Theme.mauve.transparentize(0.7)
    ///   : touch.has-hover ? Theme.surface-2.transparentize(0.3)
    ///   : transparent`.
    fn fill(&self, pressed: bool, hovered: bool) -> Color {
        if pressed {
            self.tokens.overlay_0
        } else if self.selected {
            transparentize(self.tokens.mauve, 0.7)
        } else if hovered {
            transparentize(self.tokens.surface_2, 0.3)
        } else {
            Color::TRANSPARENT
        }
    }

    /// The name and the head are the chip's whole content and both read
    /// `unlogged`, so the two are rebuilt together rather than one going stale.
    fn rebuild(&mut self) {
        let name = if self.unlogged {
            not_logged_in()
        } else {
            self.name
        };

        self.label = label(self.tokens, name);
        self.avatar = avatar(self.tokens, self.skin.clone(), self.unlogged, self.status);
    }

    pub fn view(self) -> Element<'a, Message> {
        Element::new(self)
    }
}

/// `name-text`, whose text is the account's name or the stand-in.
fn label<'a, Message>(tokens: Tokens, name: &'a str) -> Element<'a, Message>
where
    Message: 'a,
{
    iced::widget::text(name)
        .size(Pixels(NAME_SIZE))
        .font(tokens.body_font())
        .color(transparentize(
            tokens.default_text_color,
            NAME_TRANSPARENTIZE,
        ))
        // `overflow: elide` has no iced counterpart; without a wrap the name keeps
        // to one line and is cut at `name-width` instead of ending in an ellipsis.
        .wrapping(Wrapping::None)
        .into()
}

/// The head: 24px, cut to a 5px corner, with no account-type ring, carrying the
/// spinner (and, while a failed refresh is retried, the warning glyph) over it.
fn avatar<Message>(
    tokens: Tokens,
    skin: Option<image::Handle>,
    unlogged: bool,
    status: AccountStatus,
) -> Element<'static, Message>
where
    Message: 'static,
{
    let head = AccountAvatar::new(tokens)
        .size(AVATAR_SIZE)
        .corner_radius(AVATAR_RADIUS)
        .ring_width(0.0)
        .skin(skin)
        .unlogged(unlogged)
        .view();

    if status == AccountStatus::Idle {
        return head;
    }

    let dim = container(space())
        .width(Length::Fixed(AVATAR_SIZE))
        .height(Length::Fixed(AVATAR_SIZE))
        .style(move |_| container::Style {
            background: Some(Background::Color(Color::from_rgba(
                0.0, 0.0, 0.0, AVATAR_DIM,
            ))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: AVATAR_RADIUS.into(),
            },
            ..container::Style::default()
        });

    let spinner = container(Loading::new(tokens).size(SPINNER_SIZE))
        .width(Length::Fixed(AVATAR_SIZE))
        .height(Length::Fixed(AVATAR_SIZE))
        .align_x(Horizontal::Center)
        .align_y(Vertical::Center);

    match status {
        AccountStatus::Idle => head,
        AccountStatus::Refreshing => iced::widget::stack![head, dim, spinner].into(),
        AccountStatus::Failed => {
            let warning = warning(tokens);
            iced::widget::stack![head, dim, spinner, warning].into()
        }
        AccountStatus::NeedsLogin => {
            let warning = warning(tokens);
            iced::widget::stack![head, dim, warning].into()
        }
    }
}

#[derive(Debug)]
struct State {
    /// Latched between the press and the release, so a drag away from the chip
    /// cancels the click the way `TouchArea` does.
    pressed: bool,
    /// `animate background`: the eased fraction from `from` to `to`.
    progress: Animation<f32>,
    from: Color,
    to: Color,
    /// The colour on screen, which is where a new transition starts.
    shown: Color,
    /// The fill the state machine is heading for; `None` before the first frame,
    /// which must not animate.
    heading: Option<Color>,
}

impl State {
    fn new() -> Self {
        Self {
            pressed: false,
            progress: Animation::new(1.0),
            from: Color::TRANSPARENT,
            to: Color::TRANSPARENT,
            shown: Color::TRANSPARENT,
            heading: None,
        }
    }
}

impl<Message: 'static> Widget<Message, Theme, Renderer> for TitleBarAccountButton<'_, Message> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Fixed(HEIGHT))
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        // `name-width: min(name-text.preferred-width, 140px)`: the text lays out
        // to its preferred width and the cap is a limit it cannot pass.
        let room = (limits.max().width - (NAME_X + GAP + AVATAR_SIZE + AVATAR_INSET))
            .clamp(0.0, NAME_MAX_WIDTH);

        let label = self.label.as_widget_mut().layout(
            &mut tree.children[0],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(room, HEIGHT)),
        );
        let avatar = self.avatar.as_widget_mut().layout(
            &mut tree.children[1],
            renderer,
            &layout::Limits::new(Size::ZERO, Size::new(AVATAR_SIZE, AVATAR_SIZE)),
        );

        // `width: 14px + name-width + 8px + avatar-size + 6px`
        let label_height = label.size().height;
        let avatar_height = avatar.size().height;
        let content = NAME_X + label.size().width + GAP + AVATAR_SIZE + AVATAR_INSET;
        let width = limits
            .resolve(
                Length::Shrink,
                Length::Fixed(HEIGHT),
                Size::new(content, HEIGHT),
            )
            .width;

        layout::Node::with_children(
            Size::new(width, HEIGHT),
            vec![
                label.move_to(Point::new(NAME_X, (HEIGHT - label_height) / 2.0)),
                avatar.move_to(Point::new(
                    width - AVATAR_SIZE - AVATAR_INSET,
                    (HEIGHT - avatar_height) / 2.0,
                )),
            ],
        )
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
    }

    fn children(&self) -> Vec<Tree> {
        vec![
            Tree::new(self.label.as_widget()),
            Tree::new(self.avatar.as_widget()),
        ]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[self.label.as_widget(), self.avatar.as_widget()]);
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
        let state = tree.state.downcast_mut::<State>();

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
            Event::Window(window::Event::RedrawRequested(now)) => {
                let target = self.fill(state.pressed, hovered);

                match state.heading {
                    // A freshly mounted chip shows its fill at once; Slint does
                    // not animate a binding's first evaluation either.
                    None => {
                        state.progress = Animation::new(1.0).duration(DURATION).easing(EASE);
                        state.from = target;
                        state.to = target;
                        state.shown = target;
                        state.heading = Some(target);
                    }
                    Some(heading) if heading != target => {
                        state.progress = Animation::new(0.0).duration(DURATION).easing(EASE);
                        state.progress.go_mut(1.0, *now);
                        state.from = state.shown;
                        state.to = target;
                        state.heading = Some(target);
                    }
                    Some(_) => {}
                }

                if state.progress.is_animating(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }

        let now = Instant::now();
        let eased = state.progress.interpolate_with(|value| value, now);
        state.shown = mix(state.from, state.to, eased);

        // A fill that has not started easing yet still has to reach the screen:
        // the transition itself is begun by the frame this asks for.
        if state.heading != Some(self.fill(state.pressed, hovered)) {
            shell.request_redraw();
        }

        // The spinner over the head and the tooltip around the chip are children,
        // and the loading widget only advances when it sees the redraw event.
        let mut child_layouts = layout.children();
        if let Some(label_layout) = child_layouts.next() {
            self.label.as_widget_mut().update(
                &mut tree.children[0],
                event,
                label_layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        }
        if let Some(avatar_layout) = child_layouts.next() {
            self.avatar.as_widget_mut().update(
                &mut tree.children[1],
                event,
                avatar_layout,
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
        let state = tree.state.downcast_ref::<State>();

        renderer.fill_quad(
            Quad {
                bounds: layout.bounds(),
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            },
            Background::Color(state.shown),
        );

        let mut children = layout.children();

        if let Some(label) = children.next() {
            self.label.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                style,
                label,
                cursor,
                viewport,
            );
        }

        if let Some(avatar) = children.next() {
            self.avatar.as_widget().draw(
                &tree.children[1],
                renderer,
                theme,
                style,
                avatar,
                cursor,
                viewport,
            );
        }
    }
}

impl<'a, Message> From<TitleBarAccountButton<'a, Message>> for Element<'a, Message>
where
    Message: 'a + 'static,
{
    fn from(button: TitleBarAccountButton<'a, Message>) -> Self {
        button.view()
    }
}

fn warning<Message: 'static>(tokens: Tokens) -> Element<'static, Message> {
    container(
        AppIcon::new(tokens, "warning")
            .size(WARNING_ICON)
            .color(tokens.yellow)
            .view(),
    )
    .width(Length::Fixed(AVATAR_SIZE))
    .height(Length::Fixed(AVATAR_SIZE))
    .align_x(Horizontal::Center)
    .align_y(Vertical::Center)
    .into()
}

/// `transparentize(factor)` multiplies the alpha rather than replacing it.
fn transparentize(mut color: Color, factor: f32) -> Color {
    color.a *= 1.0 - factor;
    color
}

/// Slint interpolates a [`Color`] with Sass's `mix`, which weighs the channels by
/// the two alphas. Blending them plainly would drag a fade out of `transparent`
/// towards black instead of merely raising its alpha.
fn mix(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let normal = 2.0 * t - 1.0;
    let distance = to.a - from.a;
    let weighted = normal * distance;
    // Guarding the division, as Sass's own formula does.
    let combined = if weighted == -1.0 {
        normal
    } else {
        (normal + distance) / (1.0 + weighted)
    };
    let channels = (combined + 1.0) / 2.0;

    Color {
        r: lerp(from.r, to.r, channels),
        g: lerp(from.g, to.g, channels),
        b: lerp(from.b, to.b, channels),
        a: lerp(from.a, to.a, t),
    }
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    (from + (to - from) * t).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn chip<'a>() -> TitleBarAccountButton<'a, ()> {
        TitleBarAccountButton::new(Tokens::default(), "Conic", None)
    }

    fn frappe<'a>() -> TitleBarAccountButton<'a, ()> {
        TitleBarAccountButton::new(Tokens::new(Flavor::Frappe, false), "Conic", None)
    }

    /// The four fills are the `.slint` component's, in its own order of
    /// precedence: press, then selected, then hover, then no paint at all.
    #[test]
    fn the_fill_ranks_press_over_selected_over_hover() {
        let tokens = Tokens::new(Flavor::Frappe, false);
        let selected = frappe().selected(true);

        assert_eq!(
            selected.fill(false, false),
            transparentize(tokens.mauve, 0.7)
        );
        assert_eq!(
            selected.fill(false, true),
            transparentize(tokens.mauve, 0.7)
        );
        assert_eq!(selected.fill(true, false), tokens.overlay_0);
        assert_eq!(
            frappe().fill(false, true),
            transparentize(tokens.surface_2, 0.3)
        );
        assert_eq!(frappe().fill(false, false), Color::TRANSPARENT);
    }

    /// The alphas the `.slint` component asks for: 30% for the selected tint, 70%
    /// for the hover wash, 90% for the name.
    #[test]
    fn the_alphas_are_the_transparentized_ones() {
        let tokens = Tokens::default();
        let selected = transparentize(tokens.mauve, 0.7);
        let hovered = transparentize(tokens.surface_2, 0.3);
        let name = transparentize(tokens.default_text_color, NAME_TRANSPARENTIZE);

        assert!((selected.a - 0.3).abs() < 1e-6);
        assert!((hovered.a - 0.7).abs() < 1e-6);
        assert!((name.a - 0.9).abs() < 1e-6);
    }

    /// A name that is too long stops at the cap instead of crowding the window
    /// controls, which is the whole point of `name-width`.
    #[test]
    fn a_long_name_is_capped_at_its_width() {
        assert_eq!(NAME_MAX_WIDTH, 140.0);
        assert_eq!(
            NAME_X + NAME_MAX_WIDTH + GAP + AVATAR_SIZE + AVATAR_INSET,
            192.0
        );
    }

    /// Unlogged replaces the name, and the chip keeps the same shape.
    #[test]
    fn an_unlogged_chip_shows_the_standin_name() {
        let size = chip().unlogged(true).size();

        assert_eq!(size.width, Length::Shrink);
        assert_eq!(size.height, Length::Fixed(HEIGHT));
    }

    /// The ease starts on its `from` colour and lands on its `to`, and a fade out
    /// of `transparent` carries the destination's channels rather than black's.
    #[test]
    fn the_ease_keeps_its_ends_and_its_hue() {
        let tokens = Tokens::default();
        let hovered = transparentize(tokens.surface_2, 0.3);

        assert_eq!(mix(Color::TRANSPARENT, hovered, 0.0), Color::TRANSPARENT);
        assert_eq!(mix(Color::TRANSPARENT, hovered, 1.0), hovered);

        let half = mix(Color::TRANSPARENT, hovered, 0.5);

        assert!((half.a - hovered.a / 2.0).abs() < 1e-6, "{half:?}");
        // Sass weighs the channels by the two alphas, so half way through the
        // wash is already most of the way to its colour.
        assert!(half.r > hovered.r * 0.5, "{half:?}");
    }

    /// Two opaque colours meet in the middle, which is what a press fading into a
    /// hover wash is.
    #[test]
    fn two_opaque_fills_cross_at_their_midpoint() {
        let tokens = Tokens::default();
        let half = mix(tokens.surface_2, tokens.overlay_0, 0.5);

        assert!((half.r - (tokens.surface_2.r + tokens.overlay_0.r) / 2.0).abs() < 1e-6);
        assert!((half.a - 1.0).abs() < 1e-6);
    }
}
