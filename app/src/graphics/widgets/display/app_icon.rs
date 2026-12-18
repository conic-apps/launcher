// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `graphics/display/app-icon.slint`: one glyph from the icon set, drawn as a
//! cached vector image.

use iced::widget::{Space, svg};
use iced::{Color, ContentFit, Element, Length, Size, Theme};

use crate::graphics::icons;
use crate::graphics::theme::Tokens;

/// An icon from the set, tinted and scaled to the size asked for.
pub struct AppIcon<'a, Message> {
    tokens: Tokens,
    name: std::borrow::Cow<'a, str>,
    size: f32,
    color: Option<Color>,
    stroke_width: Option<f32>,
    no_fill: bool,
    /// `view` is generic over the message so an icon can sit anywhere in a tree;
    /// nothing here produces one.
    _message: std::marker::PhantomData<Message>,
}

impl<'a, Message> AppIcon<'a, Message> {
    pub fn new(tokens: Tokens, name: impl Into<std::borrow::Cow<'a, str>>) -> Self {
        Self {
            tokens,
            name: name.into(),
            size: 20.0,
            color: None,
            stroke_width: None,
            no_fill: false,
            _message: std::marker::PhantomData,
        }
    }

    /// Icon edge in pixels. The `.slint` component's default is 20px.
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    /// `icon-color`: the tint of both passes.
    pub fn color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    /// Overrides the stroke width the icon's own file declares, in frame
    /// pixels. `0` draws no stroke at all, which is `TitleBarActionButton`'s
    /// default.
    pub fn stroke_width_units(mut self, width: f32) -> Self {
        self.stroke_width = Some(width);
        self
    }

    /// `no-fill`: drops the fill pass and keeps the stroke, which is what a few
    /// icons need to read as an outline at small sizes.
    pub fn no_fill(mut self, no_fill: bool) -> Self {
        self.no_fill = no_fill;
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: 'a,
    {
        let color = self
            .color
            .unwrap_or_else(|| opaque(self.tokens.default_text_color, 0.9));

        let Some(handle) = icons::variant_handle(
            self.name.as_ref(),
            self.stroke_width,
            self.no_fill,
            self.size,
        ) else {
            return Space::new()
                .width(Length::Fixed(self.size))
                .height(Length::Fixed(self.size))
                .into();
        };

        svg::Svg::new(handle)
            .width(Length::Fixed(self.size))
            .height(Length::Fixed(self.size))
            .content_fit(ContentFit::Contain)
            .style(move |_: &Theme, _| svg::Style { color: Some(color) })
            .into()
    }
}

/// The size an icon is drawn at, for callers that need to lay it out twice.
pub fn icon_size(size: f32) -> Size {
    Size::new(size, size)
}

fn opaque(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

impl<'a, Message> From<AppIcon<'a, Message>> for Element<'a, Message>
where
    Message: 'a,
{
    fn from(icon: AppIcon<'a, Message>) -> Self {
        icon.view()
    }
}

#[cfg(test)]
mod tests {
    use super::AppIcon;
    use crate::graphics::Tokens;
    use iced::Length;

    /// The box an icon asks for is its `size`, whatever the parent gives it: the
    /// glyph is drawn at `size` inside the box it is handed, so a tight parent can
    /// stretch the box without stretching the picture.
    #[test]
    fn an_icon_asks_for_its_own_size() {
        let view: iced::Element<'_, ()> = AppIcon::new(Tokens::default(), "settings")
            .size(18.0)
            .view();

        assert_eq!(view.as_widget().size_hint().width, Length::Fixed(18.0));
        assert_eq!(view.as_widget().size_hint().height, Length::Fixed(18.0));
    }
}
