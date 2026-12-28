// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The background-music card in the window's top-right corner and the playlist
//! popup beneath it.
//!
//! The overlay takes its values as fields of [`MusicPlayerOverlay`] and reports
//! each control as its own [`Message`]. The transport rules around a seek (pause
//! on press, restore on release) belong to the caller, which knows whether the
//! music was playing.

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer;
use iced::advanced::svg as core_svg;
use iced::advanced::text::{
    self as core_text, Alignment as TextAlignment, LineHeight, Paragraph as _, Shaping,
    Text as TextLayout, Wrapping,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::font::Weight;
use iced::time::Instant;
use iced::widget::Animate;
use iced::widget::{
    column, container, mouse_area, opaque, rich_text, row, space, span, stack, text,
};
use iced::{
    Background, Border, Color, Element, Event, Font, Length, Padding, Point, Rectangle, Shadow,
    Size, Theme, Vector, alignment, mouse, window,
};

use crate::graphics::icons;
use crate::graphics::layout::elide_one_line;
use crate::graphics::motion::{EASE, cubic_bezier};
use crate::graphics::theme::Tokens;
use crate::graphics::widgets::{AppIcon, Reveal, ScrollView};

const CARD_ENTER: Duration = Duration::from_millis(300);
const CARD_LEAVE: Duration = Duration::from_millis(180);
const PANEL_LEAVE: Duration = Duration::from_millis(300);
const CONTROL_FADE: Duration = Duration::from_millis(120);

fn card_enter_curve(x: f32) -> f32 {
    cubic_bezier(0.34, 1.56, 0.64, 1.0, x)
}

/// The card's width and the playlist viewport's.
const CARD_WIDTH: f32 = 340.0;

/// The card's height.
const CARD_HEIGHT: f32 = 125.0;

/// The overlay's padding and the gap between the card and the playlist.
const OVERLAY_PADDING: f32 = 16.0;
const CARD_GAP: f32 = 12.0;

/// The corner radius on both cards.
const CARD_RADIUS: f32 = 8.0;

/// The cards' drop shadow colour and blur.
const CARD_SHADOW: Color = Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: 0x4d as f32 / 255.0,
};
const CARD_SHADOW_BLUR: f32 = 24.0;

/// The border's alpha factor.
const BORDER_ALPHA: f32 = 0.5;

/// The progress bar's visual track height, hit band height, radius and alpha
/// factors.
const TRACK_HEIGHT: f32 = 4.0;
const TRACK_HIT_HEIGHT: f32 = 13.0;
const TRACK_RADIUS: f32 = 4.0;
const TRACK_ALPHA: f32 = 0.8;

/// The fill's alpha factor while buffering.
const BUFFERING_ALPHA: f32 = 0.55;

/// The player button size, the play button's larger size, corner radius and icon
/// sizes.
const BUTTON_SIZE: f32 = 34.0;
const BUTTON_PRIMARY_SIZE: f32 = 40.0;
const BUTTON_RADIUS: f32 = 10.0;
const BUTTON_ICON: f32 = 18.0;
const BUTTON_PRIMARY_ICON: f32 = 24.0;

/// The opacity of hover and press fills (`transparentize(0.3)` = 70% opaque).
const CONTROL_WASH_ALPHA: f32 = 0.7;

/// The playlist's maximum height.
const PLAYLIST_MAX_HEIGHT: f32 = 320.0;

/// The playlist row height, empty-state height and inset around track items.
const PLAYLIST_ROW_HEIGHT: f32 = 26.0;
const PLAYLIST_EMPTY_HEIGHT: f32 = 124.0;
const PLAYLIST_INSET: f32 = 12.0;

/// The empty-playlist placeholder's icon, typography and spacing.
const EMPTY_ICON_SIZE: f32 = 32.0;
const EMPTY_TITLE_SIZE: f32 = 13.0;
const EMPTY_HINT_SIZE: f32 = 12.0;
const EMPTY_HINT_WIDTH: f32 = 264.0;
const EMPTY_COPY_SPACING: f32 = 4.0;
const EMPTY_SECTION_SPACING: f32 = 8.0;

/// The playlist card's padding.
const PLAYLIST_PADDING: f32 = 8.0;

/// The track title's and clock labels' font sizes.
const TITLE_SIZE: f32 = 16.0;
const TIME_SIZE: f32 = 11.0;

/// The track info and progress area heights and the progress area's bottom
/// padding.
const TRACK_INFO_HEIGHT: f32 = 34.0;
const PROGRESS_HEIGHT: f32 = 19.0;
const PROGRESS_PADDING_BOTTOM: f32 = 6.0;

/// The controls row's height and spacing.
const CONTROLS_HEIGHT: f32 = 40.0;
const CONTROLS_SPACING: f32 = 2.0;

/// The playlist row's padding, label size and corner radius.
const PLAYLIST_ITEM_PADDING: f32 = 8.0;
const PLAYLIST_ITEM_SIZE: f32 = 12.0;
const PLAYLIST_ITEM_RADIUS: f32 = 8.0;

/// Relative line height shared by single-line elided labels.
const SINGLE_LINE_HEIGHT: f32 = 1.2;

/// The empty-state labels, translated.
fn no_music() -> &'static str {
    crate::localization::music::music_player_overlay::no_music()
}
fn empty_playlist() -> &'static str {
    crate::localization::music::music_player_overlay::empty_playlist()
}
fn empty_playlist_hint() -> &'static str {
    crate::localization::music::music_player_overlay::empty_playlist_hint()
}
fn empty_playlist_hint_link() -> &'static str {
    crate::localization::music::music_player_overlay::empty_playlist_hint_link()
}
fn empty_playlist_hint_end() -> &'static str {
    crate::localization::music::music_player_overlay::empty_playlist_hint_end()
}

/// The accessible and transport labels, translated.
fn shuffle() -> &'static str {
    crate::localization::music::music_player_overlay::shuffle()
}
fn repeat() -> &'static str {
    crate::localization::music::music_player_overlay::repeat()
}
fn previous() -> &'static str {
    crate::localization::music::music_player_overlay::previous()
}
fn next() -> &'static str {
    crate::localization::music::music_player_overlay::next()
}
fn open_folder() -> &'static str {
    crate::localization::music::music_player_overlay::open_music_folder()
}
fn playlist() -> &'static str {
    crate::localization::music::music_player_overlay::playlist()
}
fn play() -> &'static str {
    crate::localization::music::music_player_overlay::play()
}
fn pause() -> &'static str {
    crate::localization::music::music_player_overlay::pause()
}

/// One player control with 120ms animated background wash and hover ink.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerButton {
    icon: &'static str,
    size: f32,
    on: bool,
    primary: bool,
    /// The accessible label, since an icon button carries no visible text.
    label: String,
}

impl PlayerButton {
    /// The defaults: an inactive button that is not primary.
    pub fn new(icon: &'static str) -> Self {
        Self {
            icon,
            size: BUTTON_SIZE,
            on: false,
            primary: false,
            label: String::new(),
        }
    }

    /// The icon name.
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = icon;
        self
    }

    /// The button's edge.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// The control's state is active, which inks it with `mauve`.
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// The play button, drawn larger and inked with `mauve`.
    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }

    /// The accessible label.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// The accessible label; iced reports it only through the widget it builds,
    /// so it is read here rather than stored.
    pub fn accessible_label(&self) -> &str {
        &self.label
    }

    /// The button's press.
    pub fn view<'a, Message: Clone + 'a>(
        self,
        tokens: Tokens,
        on_press: Message,
    ) -> Element<'a, Message> {
        let icon_size = if self.primary {
            BUTTON_PRIMARY_ICON
        } else {
            BUTTON_ICON
        };
        let handle = icons::variant_handle(self.icon, None, false, icon_size);

        Element::new(PlayerButtonWidget {
            tokens,
            handle,
            size: self.size,
            icon_size,
            accented: self.primary || self.on,
            on_press,
        })
    }
}

struct PlayerButtonWidget<Message> {
    tokens: Tokens,
    handle: Option<core_svg::Handle>,
    size: f32,
    icon_size: f32,
    accented: bool,
    on_press: Message,
}

#[derive(Debug)]
struct ControlAnimState {
    hovered: bool,
    pressed: bool,
    hover: Animation<f32>,
    press: Animation<f32>,
    hover_value: f32,
    press_value: f32,
    hover_target: f32,
    press_target: f32,
}

impl ControlAnimState {
    fn new() -> Self {
        Self {
            hovered: false,
            pressed: false,
            hover: Animation::new(0.0).duration(CONTROL_FADE).easing(EASE),
            press: Animation::new(0.0).duration(CONTROL_FADE).easing(EASE),
            hover_value: 0.0,
            press_value: 0.0,
            hover_target: 0.0,
            press_target: 0.0,
        }
    }

    fn advance(&mut self, now: Instant) -> bool {
        let hover_target = f32::from(self.hovered);
        let press_target = f32::from(self.pressed);

        if self.hover_target != hover_target {
            self.hover_target = hover_target;
            self.hover.go_mut(hover_target, now);
        }
        if self.press_target != press_target {
            self.press_target = press_target;
            self.press.go_mut(press_target, now);
        }

        self.hover_value = self.hover.interpolate_with(|value| value, now);
        self.press_value = self.press.interpolate_with(|value| value, now);

        self.hover.is_animating(now) || self.press.is_animating(now)
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for PlayerButtonWidget<Message>
where
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ControlAnimState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ControlAnimState::new())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fixed(self.size), Length::Fixed(self.size))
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
        let bounds = layout.bounds();
        let hovered = cursor.is_over(bounds);
        let state = tree.state.downcast_mut::<ControlAnimState>();

        if state.hovered != hovered {
            state.hovered = hovered;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if hovered => {
                state.pressed = true;
                shell.request_redraw();
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.pressed => {
                state.pressed = false;
                shell.request_redraw();
                if hovered {
                    shell.publish(self.on_press.clone());
                }
                shell.capture_event();
            }
            Event::Window(window::Event::Unfocused) if state.pressed => {
                state.pressed = false;
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.advance(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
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
        use iced::advanced::Renderer as _;
        use iced::advanced::svg::Renderer as _;

        let state = tree.state.downcast_ref::<ControlAnimState>();
        let bounds = layout.bounds();
        let tokens = self.tokens;

        let hover_bg = with_alpha(tokens.surface_2, CONTROL_WASH_ALPHA * state.hover_value);
        let press_bg = with_alpha(tokens.overlay_0, CONTROL_WASH_ALPHA);
        let bg = mix_color(hover_bg, press_bg, state.press_value);

        if bg.a > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: BUTTON_RADIUS.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    shadow: Shadow::default(),
                    snap: false,
                },
                Background::Color(bg),
            );
        }

        if let Some(handle) = &self.handle {
            let ink = if self.accented {
                tokens.mauve
            } else {
                mix_color(tokens.subtext_0, tokens.text, state.hover_value)
            };
            let icon_bounds = Rectangle {
                x: bounds.x + (bounds.width - self.icon_size) / 2.0,
                y: bounds.y + (bounds.height - self.icon_size) / 2.0,
                width: self.icon_size,
                height: self.icon_size,
            };
            renderer.draw_svg(
                core_svg::Svg::new(handle.clone()).color(ink),
                icon_bounds,
                icon_bounds,
            );
        }
    }
}

/// A single-line label that elides overflow with `…` at its laid-out width.
///
/// Leaving `color` unset inherits `renderer::Style::text_color`, so a parent
/// control can animate hover ink without rebuilding the paragraph.
struct SingleLineLabel {
    text: String,
    font: Font,
    size: f32,
    height: f32,
    color: Option<Color>,
    align_x: alignment::Horizontal,
    align_y: alignment::Vertical,
}

#[derive(Default)]
struct SingleLineState {
    source: String,
    width_bits: u32,
    size_bits: u32,
    weight: Weight,
    paragraph: core_text::paragraph::Plain<<iced::Renderer as core_text::Renderer>::Paragraph>,
}

impl SingleLineState {
    fn update(
        &mut self,
        source: &str,
        font: Font,
        size: f32,
        bounds: Size,
        align_x: alignment::Horizontal,
        align_y: alignment::Vertical,
    ) {
        let width_bits = bounds.width.to_bits();
        let size_bits = size.to_bits();
        if self.source == source
            && self.width_bits == width_bits
            && self.size_bits == size_bits
            && self.weight == font.weight
        {
            return;
        }

        self.source.clear();
        self.source.push_str(source);
        self.width_bits = width_bits;
        self.size_bits = size_bits;
        self.weight = font.weight;

        let single_line: String = source
            .chars()
            .map(|ch| if matches!(ch, '\r' | '\n') { ' ' } else { ch })
            .collect();
        let shown = elide_one_line::<iced::Renderer>(
            &single_line,
            font,
            size,
            SINGLE_LINE_HEIGHT,
            bounds.width.max(0.0),
        );

        let _ = self.paragraph.update(TextLayout {
            content: shown.as_str(),
            bounds,
            size: iced::Pixels(size),
            line_height: LineHeight::Relative(SINGLE_LINE_HEIGHT),
            font,
            align_x: TextAlignment::from(align_x),
            align_y,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::None,
        });
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for SingleLineLabel {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn size_hint(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SingleLineState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SingleLineState::default())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fixed(self.height), Size::ZERO);
        let state = tree.state.downcast_mut::<SingleLineState>();
        state.update(
            &self.text,
            self.font,
            self.size,
            size,
            self.align_x,
            self.align_y,
        );
        layout::Node::new(size)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        use iced::advanced::text::Renderer as _;

        let state = tree.state.downcast_ref::<SingleLineState>();
        let bounds = layout.bounds();
        let paragraph = state.paragraph.raw();
        let anchor = bounds.anchor(
            paragraph.min_bounds(),
            paragraph.align_x(),
            paragraph.align_y(),
        );
        let color = self.color.unwrap_or(style.text_color);

        renderer.fill_paragraph(paragraph, anchor, color, bounds);
    }
}

/// One row of the playlist with 120ms hover wash and hover text ink.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaylistItem {
    name: String,
    playing: bool,
}

impl PlaylistItem {
    /// The defaults: an unplayed track.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            playing: false,
        }
    }

    /// The track name.
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }

    /// Whether the row is the current track, which inks it with `blue`.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// The row's press.
    pub fn view<Message: Clone + 'static>(
        &self,
        tokens: Tokens,
        on_press: Message,
    ) -> Element<'static, Message> {
        let label = container(Element::new(SingleLineLabel {
            text: self.name.clone(),
            font: tokens.body_font(),
            size: PLAYLIST_ITEM_SIZE,
            height: PLAYLIST_ROW_HEIGHT,
            color: None,
            align_x: alignment::Horizontal::Left,
            align_y: alignment::Vertical::Center,
        }))
        .width(Length::Fill)
        .height(Length::Fixed(PLAYLIST_ROW_HEIGHT))
        .padding(Padding::ZERO.horizontal(PLAYLIST_ITEM_PADDING));

        Element::new(PlaylistItemWidget {
            tokens,
            playing: self.playing,
            content: label.into(),
            on_press,
        })
    }
}

struct PlaylistItemWidget<Message> {
    tokens: Tokens,
    playing: bool,
    content: Element<'static, Message>,
    on_press: Message,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for PlaylistItemWidget<Message>
where
    Message: Clone,
{
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(PLAYLIST_ROW_HEIGHT))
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
        tree::Tag::of::<ControlAnimState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ControlAnimState::new())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let size = limits.resolve(Length::Fill, Length::Fixed(PLAYLIST_ROW_HEIGHT), Size::ZERO);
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
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if let Some(child) = layout.children().next() {
            self.content
                .as_widget_mut()
                .operate(&mut tree.children[0], child, renderer, operation);
        }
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
        let state = tree.state.downcast_mut::<ControlAnimState>();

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
                if hovered {
                    shell.publish(self.on_press.clone());
                }
                shell.capture_event();
            }
            Event::Window(window::Event::Unfocused) if state.pressed => {
                state.pressed = false;
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.advance(*now) {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;

        let state = tree.state.downcast_ref::<ControlAnimState>();
        let bounds = layout.bounds();
        let tokens = self.tokens;

        let bg = with_alpha(tokens.surface_1, CONTROL_WASH_ALPHA * state.hover_value);
        if bg.a > 0.0 {
            renderer.fill_quad(
                renderer::Quad {
                    bounds,
                    border: Border {
                        radius: PLAYLIST_ITEM_RADIUS.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    shadow: Shadow::default(),
                    snap: false,
                },
                Background::Color(bg),
            );
        }

        let ink = if self.playing {
            tokens.blue
        } else {
            mix_color(tokens.subtext_0, tokens.text, state.hover_value)
        };

        if let Some(child) = layout.children().next() {
            self.content.as_widget().draw(
                &tree.children[0],
                renderer,
                theme,
                &renderer::Style { text_color: ink },
                child,
                cursor,
                viewport,
            );
        }
    }
}

/// Interactive playback progress bar: 4px rounded rail centred in a comfortable
/// hit band, reporting seek ratios on press/drag and [`Message::EndDrag`] on
/// release.
struct ProgressBar {
    tokens: Tokens,
    progress: f32,
    buffering: bool,
    seekable: bool,
}

#[derive(Debug, Default)]
struct ProgressState {
    dragging: bool,
}

impl ProgressBar {
    fn ratio_at(x: f32, bounds: Rectangle) -> f32 {
        if bounds.width <= 0.0 {
            return 0.0;
        }
        ((x - bounds.x) / bounds.width).clamp(0.0, 1.0)
    }
}

impl Widget<Message, Theme, iced::Renderer> for ProgressBar {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(TRACK_HIT_HEIGHT))
    }

    fn size_hint(&self) -> Size<Length> {
        self.size()
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<ProgressState>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(ProgressState::default())
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fixed(TRACK_HIT_HEIGHT))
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_mut::<ProgressState>();

        if !self.seekable && state.dragging {
            state.dragging = false;
            shell.publish(Message::EndDrag);
            return;
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                if self.seekable && cursor.is_over(bounds) =>
            {
                if let Some(point) = cursor.position_over(bounds) {
                    state.dragging = true;
                    shell.publish(Message::SeekRatio(Self::ratio_at(point.x, bounds)));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if state.dragging => {
                if let Some(point) = cursor.land().position() {
                    shell.publish(Message::SeekRatio(Self::ratio_at(point.x, bounds)));
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.dragging => {
                state.dragging = false;
                shell.publish(Message::EndDrag);
                shell.capture_event();
            }
            Event::Window(window::Event::Unfocused) if state.dragging => {
                state.dragging = false;
                shell.publish(Message::EndDrag);
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        mouse::Interaction::None
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        use iced::advanced::Renderer as _;

        let bounds = layout.bounds();
        let tokens = self.tokens;
        let rail_y = bounds.y + (bounds.height - TRACK_HEIGHT) / 2.0;
        let rail = Rectangle::new(
            Point::new(bounds.x, rail_y),
            Size::new(bounds.width, TRACK_HEIGHT),
        );

        renderer.fill_quad(
            renderer::Quad {
                bounds: rail,
                border: Border {
                    radius: TRACK_RADIUS.into(),
                    width: 0.0,
                    color: Color::TRANSPARENT,
                },
                shadow: Shadow::default(),
                snap: false,
            },
            Background::Color(with_alpha(tokens.surface_2, TRACK_ALPHA)),
        );

        let progress = self.progress.clamp(0.0, 1.0);
        let fill_width = bounds.width * progress;
        if fill_width > 0.0 {
            let fill = if self.buffering {
                with_alpha(tokens.mauve, BUFFERING_ALPHA)
            } else {
                tokens.mauve
            };
            renderer.fill_quad(
                renderer::Quad {
                    bounds: Rectangle::new(
                        Point::new(bounds.x, rail_y),
                        Size::new(fill_width, TRACK_HEIGHT),
                    ),
                    border: Border {
                        radius: TRACK_RADIUS.into(),
                        width: 0.0,
                        color: Color::TRANSPARENT,
                    },
                    shadow: Shadow::default(),
                    snap: false,
                },
                Background::Color(fill),
            );
        }
    }
}

/// Scales the alpha by `factor`.
fn with_alpha(color: Color, factor: f32) -> Color {
    Color {
        a: color.a * factor.clamp(0.0, 1.0),
        ..color
    }
}

/// Linearly interpolates two colours.
fn mix_color(from: Color, to: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

/// The values the panel draws.
#[derive(Debug, Clone, PartialEq)]
pub struct MusicPlayerOverlay {
    open: bool,
    current_name: String,
    current_time_text: String,
    duration_text: String,
    progress: f32,
    seekable: bool,
    buffering: bool,
    playing: bool,
    shuffle: bool,
    repeat: bool,
    playlist_open: bool,
    tracks: Vec<String>,
    current_index: Option<usize>,
    window_height: Option<f32>,
}

impl MusicPlayerOverlay {
    /// The card and its playlist from the music projection and panel state.
    pub fn from_music(
        music: &crate::services::music::Music,
        panel_open: bool,
        playlist_open: bool,
        window_height: f32,
    ) -> MusicPlayerOverlay {
        MusicPlayerOverlay::new()
            .open(panel_open)
            .current_name(music.current_name().to_owned())
            .current_time_text(music.current_time_text.clone())
            .duration_text(music.duration_text.clone())
            .progress(music.progress)
            .seekable(music.duration > 0.0)
            .buffering(music.buffering)
            .playing(music.playing)
            .shuffle(music.shuffle)
            .repeat(music.repeat)
            .playlist_open(playlist_open)
            .tracks(music.tracks.clone())
            .current_index(music.current_index)
            .window_height(window_height)
    }
}

impl Default for MusicPlayerOverlay {
    fn default() -> Self {
        Self {
            open: false,
            current_name: String::new(),
            current_time_text: String::new(),
            duration_text: String::new(),
            progress: 0.0,
            seekable: false,
            buffering: false,
            playing: false,
            shuffle: false,
            repeat: false,
            playlist_open: false,
            tracks: Vec::new(),
            current_index: None,
            window_height: None,
        }
    }
}

impl MusicPlayerOverlay {
    /// The default: closed, nothing playing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the overlay is drawn.
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// The current track's name.
    pub fn current_name(mut self, name: impl Into<String>) -> Self {
        self.current_name = name.into();
        self
    }

    /// The current position as `mm:ss`.
    pub fn current_time_text(mut self, current_time_text: impl Into<String>) -> Self {
        self.current_time_text = current_time_text.into();
        self
    }

    /// The track length as `mm:ss`.
    pub fn duration_text(mut self, duration_text: impl Into<String>) -> Self {
        self.duration_text = duration_text.into();
        self
    }

    /// Playback progress, `0` at the start and `1` at the end.
    pub fn progress(mut self, progress: f32) -> Self {
        self.progress = progress;
        self
    }

    /// Whether the loaded track has a known length and accepts seeks.
    pub fn seekable(mut self, seekable: bool) -> Self {
        self.seekable = seekable;
        self
    }

    /// Whether a selection is opening or the buffer ran dry.
    pub fn buffering(mut self, buffering: bool) -> Self {
        self.buffering = buffering;
        self
    }

    /// Whether the player is playing.
    pub fn playing(mut self, playing: bool) -> Self {
        self.playing = playing;
        self
    }

    /// Whether shuffle is on.
    pub fn shuffle(mut self, shuffle: bool) -> Self {
        self.shuffle = shuffle;
        self
    }

    /// Whether repeat is on.
    pub fn repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }

    /// Whether the playlist popup is unfolded.
    pub fn playlist_open(mut self, playlist_open: bool) -> Self {
        self.playlist_open = playlist_open;
        self
    }

    /// The track names, in order.
    pub fn tracks(mut self, tracks: Vec<String>) -> Self {
        self.tracks = tracks;
        self
    }

    /// Which track is highlighted, if any.
    pub fn current_index(mut self, current_index: Option<usize>) -> Self {
        self.current_index = current_index;
        self
    }

    /// The overlay's own height, which the playlist's height clamp uses.
    pub fn window_height(mut self, window_height: f32) -> Self {
        self.window_height = Some(window_height);
        self
    }

    /// The panel is drawn only while `open`; keep it mounted while leaving so the
    /// exit animation can play.
    pub fn view(&self, tokens: Tokens) -> Element<'static, Message> {
        let open = self.open;

        let card: Element<'static, Message> = Animate::enter(opaque(self.card(tokens)), open)
            .opacity(0.0, 1.0)
            .scale(0.9, 1.0)
            .enter_duration(CARD_ENTER)
            .enter_easing(Easing::Custom(card_enter_curve))
            .leave_duration(CARD_LEAVE)
            .leave_easing(Easing::EaseOutQuad)
            .into();

        // Always mount the playlist in its `Reveal` wrapper so opening and
        // closing animate smoothly over 200ms CSS `ease` without shifting the
        // widget tree. When collapsed, `Reveal` draws nothing and lets clicks
        // pass through to the scrim underneath.
        let playlist = self.playlist(tokens);

        let content = column![card, playlist]
            .spacing(CARD_GAP)
            .padding(OVERLAY_PADDING)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Right);

        // A press on the scrim closes the panel; each open card is `opaque`, so
        // a press on a card never reaches this layer while empty space falls
        // through to it.
        let scrim = mouse_area(space().width(Length::Fill).height(Length::Fill))
            .on_press(Message::ClosePanel);

        let root: Element<'static, Message> = stack![scrim, content]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        let root: Element<'static, Message> = opaque(root);

        Animate::enter(root, open)
            .opacity(1.0, 1.0)
            .enter_duration(CARD_ENTER)
            .leave_duration(PANEL_LEAVE)
            .gate(true)
            .into()
    }

    /// The player card.
    fn card(&self, tokens: Tokens) -> Element<'static, Message> {
        let name = if self.current_name.is_empty() {
            no_music().to_owned()
        } else {
            self.current_name.clone()
        };
        let title_color = if self.buffering {
            tokens.subtext_0
        } else {
            tokens.text
        };
        let track_info: Element<'static, Message> = Element::new(SingleLineLabel {
            text: name,
            font: Font {
                weight: Weight::Semibold,
                ..tokens.body_font()
            },
            size: TITLE_SIZE,
            height: TRACK_INFO_HEIGHT,
            color: Some(title_color),
            align_x: alignment::Horizontal::Center,
            align_y: alignment::Vertical::Top,
        });

        let bar: Element<'static, Message> = Element::new(ProgressBar {
            tokens,
            progress: self.progress,
            buffering: self.buffering,
            seekable: self.seekable,
        });

        let clock = |value: &'_ str| {
            text(value.to_owned())
                .size(TIME_SIZE)
                .font(tokens.body_font())
                .color(tokens.subtext_0)
        };
        let progress_area = container(
            row![
                clock(self.current_time_text.as_str()),
                bar,
                clock(self.duration_text.as_str()),
            ]
            .spacing(8.0)
            .align_y(alignment::Vertical::Center)
            .height(Length::Fixed(PROGRESS_HEIGHT - PROGRESS_PADDING_BOTTOM)),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PROGRESS_HEIGHT))
        .padding(Padding {
            bottom: PROGRESS_PADDING_BOTTOM,
            ..Padding::ZERO
        });

        let play_icon = if self.playing {
            "pause-circle-outline"
        } else {
            "play-circle-outline"
        };
        let play_label = if self.playing { pause() } else { play() };

        let controls = row![
            PlayerButton::new("shuffle")
                .on(self.shuffle)
                .label(shuffle())
                .view(tokens, Message::ToggleShuffle),
            PlayerButton::new("repeat")
                .on(self.repeat)
                .label(repeat())
                .view(tokens, Message::CycleRepeat),
            space().width(Length::Fill),
            PlayerButton::new("play-skip-back")
                .label(previous())
                .view(tokens, Message::Previous),
            PlayerButton::new(play_icon)
                .size(BUTTON_PRIMARY_SIZE)
                .primary(true)
                .label(play_label)
                .view(tokens, Message::TogglePlay),
            PlayerButton::new("play-skip-forward")
                .label(next())
                .view(tokens, Message::Next),
            space().width(Length::Fill),
            PlayerButton::new("folder-outline")
                .label(open_folder())
                .view(tokens, Message::OpenMusicFolder),
            PlayerButton::new("list")
                .on(self.playlist_open)
                .label(playlist())
                .view(tokens, Message::TogglePlaylist),
        ]
        .spacing(CONTROLS_SPACING)
        .align_y(alignment::Vertical::Center)
        .height(Length::Fixed(CONTROLS_HEIGHT));

        let body = column![track_info, progress_area, controls].padding(OVERLAY_PADDING);

        container(body)
            .width(Length::Fixed(CARD_WIDTH))
            .height(Length::Fixed(CARD_HEIGHT))
            .style(move |_| card_style(tokens, true))
            .into()
    }

    /// The playlist popup wrapped in a 200ms height+opacity reveal.
    fn playlist(&self, tokens: Tokens) -> Element<'static, Message> {
        let content: Element<'static, Message> = if self.tracks.is_empty() {
            self.empty_playlist(tokens)
        } else {
            let mut list = column![].width(Length::Fill).spacing(0.0);
            for (index, name) in self.tracks.iter().enumerate() {
                list = list.push(self.track_row(tokens, index, name));
            }
            container(list)
                .width(Length::Fill)
                .padding(Padding {
                    top: 4.0,
                    bottom: 8.0,
                    ..Padding::ZERO
                })
                .into()
        };

        let card = container(ScrollView::new(tokens, content).view())
            .width(Length::Fixed(CARD_WIDTH))
            .padding(PLAYLIST_PADDING)
            .height(Length::Fixed(self.playlist_height()))
            .style(move |_| card_style(tokens, false));

        // `Reveal` clips the card to the growing band and draws the drop shadow
        // outside that clip so it is neither cut off nor rebuilt per frame.
        Reveal::new(opaque(card), self.playlist_open && self.open)
            .shadow(
                Shadow {
                    color: CARD_SHADOW,
                    offset: Vector::ZERO,
                    blur_radius: CARD_SHADOW_BLUR,
                },
                CARD_RADIUS,
            )
            .into()
    }

    /// The empty-folder placeholder: info icon, title and a hint whose folder
    /// phrase opens the music folder directly.
    fn empty_playlist(&self, tokens: Tokens) -> Element<'static, Message> {
        let icon = AppIcon::new(tokens, "about")
            .size(EMPTY_ICON_SIZE)
            .color(tokens.overlay_1)
            .view();

        let title = text(empty_playlist())
            .size(EMPTY_TITLE_SIZE)
            .font(Font {
                weight: Weight::Semibold,
                ..tokens.body_font()
            })
            .color(with_alpha(tokens.text, 0.9))
            .shaping(Shaping::Advanced)
            .align_x(alignment::Horizontal::Center);

        // Shrink-wrap `rich_text` inside a `max_width` container instead of
        // giving `rich_text` a fixed width: iced's `Rich` aligns rendered text
        // within its layout box but computes link hit-tests and underlines
        // from unshifted paragraph coordinates, so a wider box shifts both.
        let hint = container(
            rich_text([
                span(empty_playlist_hint()).color(tokens.subtext_0),
                span(empty_playlist_hint_link()).color(tokens.blue).link(()),
                span(empty_playlist_hint_end()).color(tokens.subtext_0),
            ])
            .size(EMPTY_HINT_SIZE)
            .font(tokens.body_font())
            .align_x(alignment::Horizontal::Center)
            .wrapping(Wrapping::Word)
            .on_link_click(|()| Message::OpenMusicFolder),
        )
        .max_width(EMPTY_HINT_WIDTH);

        let body = column![
            icon,
            column![title, hint]
                .spacing(EMPTY_COPY_SPACING)
                .align_x(alignment::Horizontal::Center),
        ]
        .spacing(EMPTY_SECTION_SPACING)
        .align_x(alignment::Horizontal::Center);

        container(body)
            .width(Length::Fill)
            .height(Length::Fixed(PLAYLIST_EMPTY_HEIGHT))
            .padding(Padding::ZERO.horizontal(12.0))
            .align_x(alignment::Horizontal::Center)
            .align_y(alignment::Vertical::Center)
            .into()
    }

    fn track_row(&self, tokens: Tokens, index: usize, name: &str) -> Element<'static, Message> {
        let playing = self.current_index == Some(index);

        PlaylistItem::new(name)
            .playing(playing)
            .view(tokens, Message::PlayIndex(index))
    }

    /// The playlist card's height, capped at the viewport's maximum.
    fn playlist_height(&self) -> f32 {
        let content = if self.tracks.is_empty() {
            PLAYLIST_EMPTY_HEIGHT
        } else {
            PLAYLIST_INSET + PLAYLIST_ROW_HEIGHT * self.tracks.len() as f32
        };
        let natural = 2.0 * PLAYLIST_PADDING + content;
        let maximum = self
            .window_height
            .map_or(PLAYLIST_MAX_HEIGHT, |height| {
                PLAYLIST_MAX_HEIGHT.min(height - 2.0 * OVERLAY_PADDING - CARD_HEIGHT - CARD_GAP)
            })
            .max(0.0);

        natural.min(maximum)
    }
}

/// The base fill, the 1px hairline border at half alpha and optional blurred
/// shadow both cards share.
fn card_style(tokens: Tokens, with_shadow: bool) -> container::Style {
    container::Style {
        background: Some(Background::Color(tokens.base)),
        border: Border {
            radius: CARD_RADIUS.into(),
            width: 1.0,
            color: with_alpha(tokens.overlay_0, BORDER_ALPHA),
        },
        shadow: if with_shadow {
            Shadow {
                color: CARD_SHADOW,
                offset: Vector::ZERO,
                blur_radius: CARD_SHADOW_BLUR,
            }
        } else {
            Shadow::default()
        },
        ..container::Style::default()
    }
}

/// The overlay's controls.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// Closes the panel, from a press on the scrim.
    ClosePanel,
    /// Toggles shuffle.
    ToggleShuffle,
    /// Cycles repeat.
    CycleRepeat,
    Previous,
    TogglePlay,
    Next,
    /// Opens the music folder.
    OpenMusicFolder,
    /// Unfolds or folds the playlist popup.
    TogglePlaylist,
    /// Plays a playlist row.
    PlayIndex(usize),
    /// The position the bar picked, from `0` to `1`.
    SeekRatio(f32),
    /// The pointer left the bar, so playback can resume.
    EndDrag,
}

/// The music binding message for one overlay press.
pub fn binding_message(message: Message) -> crate::services::music::Message {
    use crate::services::music::Message as Binding;

    match message {
        Message::ClosePanel => Binding::ClosePanel,
        Message::ToggleShuffle => Binding::ToggleShuffle,
        Message::CycleRepeat => Binding::CycleRepeat,
        Message::Previous => Binding::Previous,
        Message::TogglePlay => Binding::TogglePlay,
        Message::Next => Binding::Next,
        Message::OpenMusicFolder => Binding::OpenMusicFolder,
        Message::TogglePlaylist => Binding::TogglePlaylist,
        Message::PlayIndex(index) => Binding::PlayIndex(index),
        Message::SeekRatio(ratio) => Binding::SeekRatio(ratio),
        Message::EndDrag => Binding::EndDrag,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::theme::Flavor;

    fn tokens() -> Tokens {
        Tokens::new(Flavor::Mocha, false)
    }

    #[test]
    fn a_closed_panel_draws_nothing() {
        let panel = MusicPlayerOverlay::new();

        assert!(!panel.open);
        let _: Element<'_, Message> = panel.view(tokens());
    }

    #[test]
    fn every_control_produces_its_own_message() {
        let panel = MusicPlayerOverlay::new()
            .open(true)
            .playing(true)
            .seekable(true)
            .playlist_open(true)
            .tracks(vec!["one".into(), "two".into()])
            .current_index(Some(1));

        let _: Element<'_, Message> = panel.view(tokens());
        assert_eq!(
            panel.playlist_height(),
            2.0 * PLAYLIST_PADDING + PLAYLIST_INSET + 2.0 * PLAYLIST_ROW_HEIGHT
        );
    }

    #[test]
    fn the_empty_playlist_keeps_its_own_height() {
        let panel = MusicPlayerOverlay::new().open(true).playlist_open(true);

        assert_eq!(
            panel.playlist_height(),
            2.0 * PLAYLIST_PADDING + PLAYLIST_EMPTY_HEIGHT
        );
    }

    #[test]
    fn card_and_playlist_share_the_same_width() {
        let panel = MusicPlayerOverlay::new()
            .open(true)
            .playlist_open(true)
            .window_height(600.0);
        let tokens = tokens();

        assert_eq!(
            panel.card(tokens).as_widget().size().width,
            Length::Fixed(CARD_WIDTH)
        );
        assert_eq!(
            panel.playlist(tokens).as_widget().size().width,
            Length::Fixed(CARD_WIDTH)
        );
    }

    #[test]
    fn the_window_height_clamps_the_playlist() {
        let panel = MusicPlayerOverlay::new()
            .open(true)
            .playlist_open(true)
            .tracks(vec!["one".into(); 24])
            .window_height(400.0);

        assert_eq!(
            panel.playlist_height(),
            400.0 - 2.0 * OVERLAY_PADDING - CARD_HEIGHT - CARD_GAP
        );
    }

    #[test]
    fn progress_bar_clamps_ratio_within_bounds() {
        let bounds = Rectangle::new(Point::new(100.0, 10.0), Size::new(200.0, 13.0));
        assert_eq!(ProgressBar::ratio_at(50.0, bounds), 0.0);
        assert_eq!(ProgressBar::ratio_at(100.0, bounds), 0.0);
        assert_eq!(ProgressBar::ratio_at(200.0, bounds), 0.5);
        assert_eq!(ProgressBar::ratio_at(300.0, bounds), 1.0);
        assert_eq!(ProgressBar::ratio_at(450.0, bounds), 1.0);
    }
}
