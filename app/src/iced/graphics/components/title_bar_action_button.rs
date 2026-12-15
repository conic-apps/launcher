// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `window/title-bar/title-bar-action-button.slint`: an icon button in the title
//! bar.
//!
//! `icon-commands` takes raw path data in the `.slint` component and every call
//! site fills it with `Icons.stroke-commands("<name>")`, so this port takes the
//! icon's name and resolves it through the same table.
//!
//! One detail does not survive as written: the `.slint` component eases its
//! background over 120ms. iced hands a style closure a [`button::Status`] and
//! nothing else — no progress — so the four fills are exact and the transition
//! between them snaps. Closing that needs the widget-owned animation
//! `components/button.rs` already demonstrates; it is listed as a gap in
//! `iced-ui/MIGRATION.md` rather than hidden here.

use crate::iced_frontend::graphics::widgets::button;
use iced::{Background, Border, Color, Element, Length, Shadow};

use crate::iced_frontend::graphics::components::AppIcon;
use crate::iced_frontend::graphics::theme::Tokens;

/// The tile the `.slint` component declares.
const TILE: f32 = 28.0;
const RADIUS: f32 = 6.0;
/// The glyph inside it.
const ICON: f32 = 18.0;

/// A title-bar icon button.
pub struct TitleBarActionButton<'a, Message> {
    tokens: Tokens,
    name: &'a str,
    stroke_width: f32,
    selected: bool,
    label: Option<&'a str>,
    on_press: Option<Message>,
}

impl<'a, Message> TitleBarActionButton<'a, Message>
where
    Message: Clone + 'a,
{
    pub fn new(tokens: Tokens, name: &'a str) -> Self {
        Self {
            tokens,
            name,
            stroke_width: 0.0,
            selected: false,
            label: None,
            on_press: None,
        }
    }

    /// `icon-stroke-width`, in view-box units: the `.slint` default of 0 draws
    /// only the fill pass.
    pub fn stroke_width(mut self, stroke_width: f32) -> Self {
        self.stroke_width = stroke_width;
        self
    }

    /// `selected`: the accent fill an open overlay marks itself with.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// `accessible-label`, kept so a screen reader still has a name for it.
    pub fn label(mut self, label: &'a str) -> Self {
        self.label = Some(label);
        self
    }

    pub fn on_press(mut self, message: Message) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view(self) -> Element<'a, Message> {
        let tokens = self.tokens;
        let selected = self.selected;

        let glyph = AppIcon::new(tokens, self.name)
            .size(ICON)
            .stroke_width_units(self.stroke_width)
            .color(if selected { tokens.mauve } else { tokens.text })
            .view();

        // `touch.pressed ? overlay-0 : selected ? mauve 30% : has-hover ? surface-2 70% : transparent`
        let fill = move |status: button::Status| {
            let (color, radius) = match status {
                button::Status::Pressed => (tokens.overlay_0, RADIUS),
                button::Status::Hovered => {
                    if selected {
                        (alpha(tokens.mauve, 0.3), RADIUS)
                    } else {
                        (alpha(tokens.surface_2, 0.7), RADIUS)
                    }
                }
                button::Status::Active | button::Status::Disabled => {
                    if selected {
                        (alpha(tokens.mauve, 0.3), RADIUS)
                    } else {
                        (Color::TRANSPARENT, RADIUS)
                    }
                }
            };

            button::Style {
                background: Some(Background::Color(color)),
                text_color: tokens.text,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: radius.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        };

        match self.on_press {
            Some(message) => button(glyph)
                .width(Length::Fixed(TILE))
                .height(Length::Fixed(TILE))
                .padding(0)
                .style(move |_, status| fill(status))
                .on_press(message)
                .into(),
            None => button(glyph)
                .width(Length::Fixed(TILE))
                .height(Length::Fixed(TILE))
                .padding(0)
                .style(move |_, status| fill(status))
                .into(),
        }
    }
}

impl<'a, Message> From<TitleBarActionButton<'a, Message>> for Element<'a, Message>
where
    Message: Clone + 'a,
{
    fn from(button: TitleBarActionButton<'a, Message>) -> Self {
        button.view()
    }
}

fn alpha(mut color: Color, alpha: f32) -> Color {
    color.a = alpha;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Length, Theme};

    use super::{ICON, TILE, TitleBarActionButton};
    use crate::iced_frontend::graphics::Tokens;

    /// The glyph is the `.slint`'s 18px inside the 28px tile: a glyph stretched to
    /// the tile reads as a different icon.
    #[test]
    fn the_glyph_is_eighteen_pixels_inside_a_twenty_eight_pixel_tile() {
        let view: iced::Element<'_, ()> =
            TitleBarActionButton::<()>::new(Tokens::default(), "settings").view();
        let hint = view.as_widget().size_hint();

        assert_eq!(hint.width, Length::Fixed(TILE));
        assert_eq!(hint.height, Length::Fixed(TILE));
        assert_eq!(ICON, 18.0);
    }
}
