// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Description tooltip overlay, text wrapping/eliding, and row styling helpers
//! for [`super::SettingItem`].

use std::time::Duration;

use iced::advanced::layout::{self, Layout};
use iced::advanced::overlay;
use iced::advanced::renderer;
use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Shaping, Text as TextLayout, Wrapping,
};
use iced::advanced::{Clipboard, Shell};
use iced::animation::{Animation, Easing};
use iced::border::Radius;
use iced::time::Instant;
use iced::{
    Background, Border, Color, Event, Pixels, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
    touch, window,
};

use super::{
    DESCRIPTION_LINE_FACTOR, DESCRIPTION_LINE_HEIGHT, DESCRIPTION_SIZE, LOADING_BOX, RESET_SIZE,
    TITLE_SPACING,
};
use crate::graphics::theme::Tokens;

/// The description tooltip's reveal: 200ms, a 16ms start frame and a 240ms
/// leave before the panel unmounts.
const TOOLTIP_REVEAL: Duration = Duration::from_millis(200);
const TOOLTIP_START_HOLD: Duration = Duration::from_millis(16);
const TOOLTIP_LEAVE: Duration = Duration::from_millis(240);
const TOOLTIP_EASING: Easing = Easing::Custom(tooltip_ease);

/// The description tooltip's panel: 2px frame, padding, radius and shadow.
const TOOLTIP_FRAME: f32 = 2.0;
const TOOLTIP_PADDING_H: f32 = 10.0;
const TOOLTIP_PADDING_V: f32 = 8.0;
const TOOLTIP_RADIUS: f32 = 8.0;
const TOOLTIP_EDGE_MARGIN: f32 = 8.0;
const TOOLTIP_LABEL_ALPHA: f32 = 0.9;
const TOOLTIP_SHADOW: Color = Color::from_rgba(0.0, 0.0, 0.0, 0x71 as f32 / 255.0);
/// iced ramps its shadow linearly over the whole blur radius while a Gaussian
/// falls off faster; 12px matches the near falloff.
const TOOLTIP_SHADOW_BLUR: f32 = 12.0;

/// The group cannot round or clip its rows, so the two rows at its edges round
/// their own corners.
const GROUP_RADIUS: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TooltipPhase {
    Closed,
    Starting,
    Shown,
    Leaving,
}

#[derive(Debug)]
pub(super) struct Tooltip {
    phase: TooltipPhase,
    open: Animation<f32>,
    pub(super) painted: f32,
    wanted: bool,
    hold_until: Option<Instant>,
    leave_until: Option<Instant>,
}

impl Tooltip {
    pub(super) fn new() -> Self {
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

    pub(super) fn visible(&self) -> bool {
        self.phase != TooltipPhase::Closed
    }

    /// The two timers and the height/opacity animation of the description
    /// tooltip.
    pub(super) fn update<Message>(
        &mut self,
        wanted: bool,
        event: &Event,
        shell: &mut Shell<'_, Message>,
    ) {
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

/// The full text behind a clipped pinned description, anchored to the
/// description's box.
pub(super) struct DescriptionOverlay<'a> {
    pub(super) tokens: Tokens,
    pub(super) text: String,
    pub(super) anchor_x: f32,
    pub(super) anchor_y: f32,
    pub(super) anchor_width: f32,
    pub(super) progress: f32,
    pub(super) panel: Rectangle,
    pub(super) over_panel: &'a mut bool,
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

/// What the title row's parts after the title take: the tag chips, the reset
/// button and the loading box, each with the spacing that precedes it. The title
/// is the row's only stretch item, so this is what it does not get.
pub(super) fn reserved_width(tags: &[f32], resetable: bool, loading: bool) -> f32 {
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

/// The rows round the group's own corners because the group cannot.
pub(super) fn group_radius(first: bool, last: bool) -> Radius {
    Radius {
        top_left: if first { GROUP_RADIUS } else { 0.0 },
        top_right: if first { GROUP_RADIUS } else { 0.0 },
        bottom_right: if last { GROUP_RADIUS } else { 0.0 },
        bottom_left: if last { GROUP_RADIUS } else { 0.0 },
    }
}

/// Wraps `text` into lines no wider than `width`, breaking at whitespace and,
/// for a token that cannot fit, between characters.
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
pub(super) fn elide_one_line<Renderer>(
    renderer: &Renderer,
    tokens: Tokens,
    text: &str,
    width: f32,
) -> String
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

/// iced has no per-widget opacity, so a subtree's opacity multiplies into each
/// color instead.
pub(super) fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

pub(super) fn with_alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

pub(super) fn mix(from: Color, to: Color, t: f32) -> Color {
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

#[cfg(test)]
mod tests {
    use super::{RESET_SIZE, TITLE_SPACING, elide_with, group_radius, reserved_width, wrap_with};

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
            wrap_with("alpha beta gamma", 100.0, measure),
            ["alpha beta", "gamma"]
        );
        assert_eq!(
            wrap_with("/Users/example/Library", 80.0, measure),
            ["/Users/e", "xample/L", "ibrary"]
        );
        assert_eq!(
            wrap_with("first\n\nlast", 100.0, measure),
            ["first", "", "last"]
        );
    }

    #[test]
    fn a_long_path_is_elided_to_fit_its_line() {
        let measure = |text: &str| text.chars().count() as f32 * 10.0;
        let wide = elide_with(
            "/Users/example/Library/Application Support/app.conicmc.launcher",
            120.0,
            measure,
        );
        assert!(wide.ends_with('…'));
        assert!(measure(&wide) <= 120.0);

        let short = elide_with("/tmp", 120.0, measure);
        assert_eq!(short, "/tmp");
    }
}
