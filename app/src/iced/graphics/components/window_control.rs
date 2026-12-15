// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/window-control.slint`: one of the platform's own window controls,
//! and the buttons Linux draws itself because it has none.
//!
//! `SystemWindowControl` is non-client area on Windows: the system hit tests and
//! clicks it and reports the pointer through `hovered`/`pressed`, so the component
//! has no callback and reacts to no press of its own. The two ramps that remain
//! need the passage of time, which a style closure is never handed, so the widget
//! owns them.
//!
//! Slint stacks two rectangles whose `opacity` carries the fill ramp and draws the
//! two glyphs with an opacity each; iced has no per-element opacity, so the ramp
//! multiplies into each fill's alpha and both are drawn as quads, while the glyphs
//! go through `image::Image`'s own per-draw opacity.
//!
//! `LinuxWindowControlButton` receives SVG path data and draws it with a `Path`
//! element. iced's `canvas` needs a path that has already been built and the
//! workspace has no runtime path-data parser, so the commands are handed over
//! verbatim inside a one-path SVG document drawn by the `svg` widget — the same
//! resvg pipeline the `svg` feature already pays for. The ink is that widget's
//! colour filter, which keeps one document per glyph rather than one per theme.

use std::time::Duration;

use crate::iced_frontend::graphics::widgets::button;
use iced::advanced::image;
use iced::advanced::image::Renderer as _;
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::animation::{Animation, Easing};
use iced::time::Instant;
use iced::widget::svg;
use iced::{
    Background, Border, Color, ContentFit, Element, Event, Length, Rectangle, Renderer, Shadow,
    Size, Theme, mouse, window,
};

use crate::iced_frontend::graphics::theme::Tokens;

/// `width: 46px`. The height is `100%`, so the bar decides it.
const WIDTH: f32 = 46.0;

/// `animate hover-level { duration: 120ms; … }` and
/// `animate press-level { duration: 60ms; … }`: two numbers so the press can ride
/// on top of the hover quicker than it arrives.
const HOVER_DURATION: Duration = Duration::from_millis(120);
const PRESS_DURATION: Duration = Duration::from_millis(60);

/// `easing: ease-out` is `cubic-bezier(0, 0, 0.58, 1)`, which `lilt` has no
/// variant for.
const EASE_OUT: Easing = Easing::Custom(ease_out);

/// `LinuxWindowControlButton`: `width`/`height: 18px`, `border-radius: 9px`, and
/// the `Path` inside it, drawn at 14px from a 512-unit view box with a 1px
/// stroke.
const SIDE: f32 = 18.0;
const GLYPH: f32 = 14.0;
const VIEWBOX: u32 = 512;
const STROKE: f32 = 1.0;

/// One of the platform's own window controls, as the platform draws it.
#[derive(Debug, Clone)]
pub struct WindowControl {
    /// 0 minimize, 1 maximize (or restore), 2 close.
    pub index: i32,
    /// The glyph at rest, in the caption's own ink.
    pub glyph: image::Handle,
    /// The same glyph in the ink that reads on `plate`.
    pub plate_glyph: image::Handle,
    /// Whether this control's fill is an opaque plate rather than a translucent
    /// wash, so its glyph changes ink. Only close is.
    pub plate: bool,
    /// The fill behind the glyph on hover.
    pub hover_fill: Color,
    /// What the press adds on top of `hover_fill`. Compositing `a` and `b` gives
    /// `a + b - a·b`, so the increment is `(pressed - hover) / (1 - hover)`;
    /// `src/native/windows/caption.rs` computes it.
    pub press_fill: Color,
}

/// A platform window control: a plate of the platform's own colour with the
/// platform's own glyph on it.
pub struct SystemWindowControl {
    control: WindowControl,
    hovered: i32,
    pressed: i32,
}

impl SystemWindowControl {
    /// The `.slint` component reads no theme token — its colours are the
    /// caption's — so it takes none.
    pub fn new(control: WindowControl) -> Self {
        Self {
            control,
            hovered: -1,
            pressed: -1,
        }
    }

    /// `hovered`: the index the pointer is over, and `-1` for none.
    pub fn hovered(mut self, hovered: i32) -> Self {
        self.hovered = hovered;
        self
    }

    /// `pressed`: the index the pointer pressed, and `-1` for none.
    pub fn pressed(mut self, pressed: i32) -> Self {
        self.pressed = pressed;
        self
    }
}

#[derive(Debug)]
struct State {
    hover: Animation<f32>,
    press: Animation<f32>,
    /// The last interpolated `(hover-level, press-level)`, kept because `draw`
    /// has no `Instant` to interpolate with.
    level: (f32, f32),
    /// The `(hovered, pressed)` the ramps were last pointed at.
    last: Option<(bool, bool)>,
}

impl State {
    fn new() -> Self {
        Self {
            hover: Animation::new(0.0)
                .duration(HOVER_DURATION)
                .easing(EASE_OUT),
            press: Animation::new(0.0)
                .duration(PRESS_DURATION)
                .easing(EASE_OUT),
            level: (0.0, 0.0),
            last: None,
        }
    }
}

impl<Message> Widget<Message, Theme, Renderer> for SystemWindowControl {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fill)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::Node::new(limits.resolve(Length::Fixed(WIDTH), Length::Fill, Size::new(WIDTH, 0.0)))
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::new())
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
        let state = tree.state.downcast_mut::<State>();
        let target = (
            self.hovered == self.control.index,
            self.pressed == self.control.index,
        );

        // A ramp that has not started yet still has to reach the screen: the
        // transition itself is begun by the frame this asks for.
        if state.last != Some(target) {
            shell.request_redraw();
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            match state.last {
                // A control that is already hovered when it first draws shows the
                // fill at once; Slint does not animate a binding's first
                // evaluation either.
                None => {
                    state.hover = Animation::new(target.0 as u8 as f32)
                        .duration(HOVER_DURATION)
                        .easing(EASE_OUT);
                    state.press = Animation::new(target.1 as u8 as f32)
                        .duration(PRESS_DURATION)
                        .easing(EASE_OUT);
                    state.last = Some(target);
                }
                Some(last) if last != target => {
                    state.hover.go_mut(target.0 as u8 as f32, *now);
                    state.press.go_mut(target.1 as u8 as f32, *now);
                    state.last = Some(target);
                }
                Some(_) => {}
            }

            if state.hover.is_animating(*now) || state.press.is_animating(*now) {
                shell.request_redraw();
            }
        }

        let now = Instant::now();

        state.level = (
            state.hover.interpolate_with(|value| value, now),
            state.press.interpolate_with(|value| value, now),
        );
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
        let bounds = layout.bounds();
        let state = tree.state.downcast_ref::<State>();
        let (hover_level, press_level) = state.level;

        // `level: root.hover-level + root.press-level`, running 0, 1, 2.
        let level = hover_level + press_level;
        let (hover, press) = fills(level);

        for (fill, opacity) in [
            (self.control.hover_fill, hover),
            (self.control.press_fill, press),
        ] {
            if opacity <= 0.0 {
                continue;
            }

            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border::default(),
                    shadow: Shadow::default(),
                    snap: true,
                },
                Background::Color(with_alpha(fill, opacity)),
            );
        }

        // The glyph in whichever ink the fill needs: only close changes ink, and
        // the others keep one image at full opacity so they are not composited
        // twice mid-transition, which would thin the glyph out.
        let (resting, plated) = inks(self.control.plate, level);

        draw_image(renderer, &self.control.glyph, bounds, resting);

        if self.control.plate {
            draw_image(renderer, &self.control.plate_glyph, bounds, plated);
        }
    }
}

impl<'a, Message> From<SystemWindowControl> for Element<'a, Message> {
    fn from(control: SystemWindowControl) -> Self {
        Element::new(control)
    }
}

/// The controls the app draws itself, because Linux has none of its own. Unlike
/// [`SystemWindowControl`] this is an ordinary button with a callback.
pub struct LinuxWindowControlButton<Message> {
    tokens: Tokens,
    icon: svg::Handle,
    on_press: Option<Message>,
}

impl<Message> LinuxWindowControlButton<Message>
where
    Message: Clone,
{
    /// `icon-commands`: the glyph's SVG path data, in a 512-unit view box.
    pub fn new(tokens: Tokens, icon_commands: &str) -> Self {
        Self {
            tokens,
            icon: glyph(icon_commands),
            on_press: None,
        }
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view<'b>(self) -> Element<'b, Message>
    where
        Message: 'b,
    {
        let tokens = self.tokens;

        let icon = svg(self.icon)
            .width(Length::Fixed(GLYPH))
            .height(Length::Fixed(GLYPH))
            .content_fit(ContentFit::Contain)
            // `stroke: Theme.default-text-color`, applied to the whole document:
            // it holds one stroked path and no fill.
            .style(move |_, _| svg::Style {
                color: Some(tokens.default_text_color),
            });

        // `background: touch.pressed ? Theme.overlay-0
        //   : touch.has-hover ? Theme.surface-2
        //   : Theme.surface-1`
        let fill = move |_: &Theme, status: button::Status| {
            let color = match status {
                button::Status::Pressed => tokens.overlay_0,
                button::Status::Hovered => tokens.surface_2,
                button::Status::Active | button::Status::Disabled => tokens.surface_1,
            };

            button::Style {
                background: Some(Background::Color(color)),
                text_color: tokens.text,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: (SIDE / 2.0).into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        };

        let button = button(icon)
            .width(Length::Fixed(SIDE))
            .height(Length::Fixed(SIDE))
            .padding(0)
            .style(fill);

        match self.on_press {
            Some(message) => button.on_press(message).into(),
            None => button.into(),
        }
    }
}

impl<'a, Message> From<LinuxWindowControlButton<Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(button: LinuxWindowControlButton<Message>) -> Self {
        button.view()
    }
}

/// The two fill layers' opacities: the hover layer takes the first unit of
/// `level`, `clamp(level - 1, 0, 1)` the second.
fn fills(level: f32) -> (f32, f32) {
    (level.clamp(0.0, 1.0), (level - 1.0).clamp(0.0, 1.0))
}

/// The resting glyph's ink and the plate glyph's: `plate` swaps them, and the
/// rest of the controls keep one image at full opacity.
fn inks(plate: bool, level: f32) -> (f32, f32) {
    if plate {
        let level = level.clamp(0.0, 1.0);

        (1.0 - level, level)
    } else {
        (1.0, 0.0)
    }
}

fn draw_image(renderer: &mut Renderer, handle: &image::Handle, bounds: Rectangle, opacity: f32) {
    // `image-fit: fill`: the artwork is rendered at this rectangle's device size,
    // so it is stretched to the control rather than kept at its own aspect.
    renderer.draw_image(
        image::Image::new(handle.clone())
            .opacity(opacity)
            .snap(true),
        bounds,
        bounds,
    );
}

/// The `.slint` `Path` as an SVG document: the commands go in verbatim, and the
/// stroke width is converted from the element pixels Slint measures it in to the
/// view box units the document scales by.
fn glyph(commands: &str) -> svg::Handle {
    svg::Handle::from_memory(glyph_document(commands).into_bytes())
}

fn glyph_document(commands: &str) -> String {
    // The ink is black and the widget's colour filter paints over it, so the
    // document is one per glyph rather than one per theme.
    let stroke = STROKE * VIEWBOX as f32 / GLYPH;

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{GLYPH}" height="{GLYPH}" viewBox="0 0 {VIEWBOX} {VIEWBOX}"><path d="{commands}" fill="none" stroke="#000000" stroke-width="{stroke}" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
    )
}

/// `cubic-bezier(0, 0, 0.58, 1)`, CSS's `ease-out`, solved for the value at time
/// fraction `x`.
fn ease_out(x: f32) -> f32 {
    const X1: f32 = 0.0;
    const Y1: f32 = 0.0;
    const X2: f32 = 0.58;
    const Y2: f32 = 1.0;

    // The curve is parametric, so `x(t)` is inverted by bisection and `y(t)` read
    // off the same `t`.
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

/// `Color.with-alpha(opacity)` scales the colour's own alpha by the element's
/// opacity, which is what a Slint `Rectangle` with `opacity` paints.
fn with_alpha(mut color: Color, opacity: f32) -> Color {
    color.a *= opacity.clamp(0.0, 1.0);
    color
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The control is 46px wide and as tall as the bar puts it.
    #[test]
    fn the_control_is_a_fixed_width_column() {
        let control = SystemWindowControl::new(WindowControl {
            index: 2,
            glyph: image::Handle::from_bytes(Vec::new()),
            plate_glyph: image::Handle::from_bytes(Vec::new()),
            plate: true,
            hover_fill: Color::WHITE,
            press_fill: Color::BLACK,
        });

        let size = <SystemWindowControl as Widget<(), Theme, Renderer>>::size(&control);

        assert_eq!(size.width, Length::Fixed(WIDTH));
        assert_eq!(size.height, Length::Fill);
    }

    /// `level` runs 0, 1, 2: the hover layer takes the first unit and the press
    /// layer the second, so a press rides on top of a finished hover.
    #[test]
    fn the_level_splits_between_the_two_fills() {
        assert_eq!(fills(0.0), (0.0, 0.0));
        assert_eq!(fills(0.5), (0.5, 0.0));
        assert_eq!(fills(1.0), (1.0, 0.0));
        assert_eq!(fills(1.5), (1.0, 0.5));
        assert_eq!(fills(2.0), (1.0, 1.0));
    }

    /// Only the plate control swaps its glyph, and it swaps over the same first
    /// unit of the ramp.
    #[test]
    fn the_plate_is_the_only_control_that_changes_ink() {
        assert_eq!(inks(false, 0.0), (1.0, 0.0));
        assert_eq!(inks(false, 2.0), (1.0, 0.0));
        assert_eq!(inks(true, 0.0), (1.0, 0.0));
        assert_eq!(inks(true, 0.5), (0.5, 0.5));
        assert_eq!(inks(true, 1.0), (0.0, 1.0));
        assert_eq!(inks(true, 2.0), (0.0, 1.0));
    }

    /// The ramp multiplies the caption's own alpha instead of replacing it.
    #[test]
    fn the_fill_keeps_the_alpha_the_caption_chose() {
        let wash = Color {
            a: 0.5,
            ..Color::WHITE
        };

        assert!((with_alpha(wash, 0.5).a - 0.25).abs() < 1e-6);
    }

    /// `ease-out` starts and ends on its ends and never runs backwards.
    #[test]
    fn the_ease_out_curve_only_ever_rises() {
        assert!(ease_out(0.0).abs() < 1e-4);
        assert!((ease_out(1.0) - 1.0).abs() < 1e-4);

        let mut previous = ease_out(0.0);

        for step in 1..=100 {
            let value = ease_out(step as f32 / 100.0);

            assert!(value >= previous - 1e-4, "{value} < {previous} at {step}");
            previous = value;
        }
    }

    /// The document keeps the path data and converts the stroke to the 1px the
    /// `.slint` `Path` asks for at a 14px glyph.
    #[test]
    fn the_glyph_document_carries_the_commands_and_the_stroke() {
        let document = glyph_document("M128 256H384");

        assert!(document.contains(r#"d="M128 256H384""#));
        assert!(document.contains(r#"viewBox="0 0 512 512""#));
        assert!(document.contains(r#"stroke-linecap="round""#));
        assert!(document.contains(&format!(
            "stroke-width=\"{}\"",
            STROKE * VIEWBOX as f32 / GLYPH
        )));
    }
}
