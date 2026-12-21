// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `settings/settings-footer.slint`: the app's name, version, copyright and the
//! Mojang disclaimer, below the drawer's last section.
//!
//! The logo is `@image-url("../../assets/logo-flat.svg")` `colorize`d with
//! `Theme.text`, so the caller passes an SVG handle and the footer tints it.
//! The disclaimer is one rich-text paragraph with its single link inline,
//! matching the `.slint` `StyledText`.

use iced::advanced::text::Wrapping;
use iced::widget::text::Span;
use iced::widget::{Column, Space, container, rich_text, svg, text};
use iced::{Element, Length, Padding};

use crate::graphics::theme::Tokens;

/// The `padding-top: 16px`.
const PADDING_TOP: f32 = 16.0;

/// `spacer-logo`, `spacer-version` and `spacer-copyright`.
const SPACER_LOGO: f32 = 8.0;
const SPACER_VERSION: f32 = 2.0;
const SPACER_COPYRIGHT: f32 = 6.0;

/// The logo box: `width: 24px`, `height: self.preferred-height`.
const LOGO_WIDTH: f32 = 24.0;

/// The three fixed lines: `12px`/`600` for the name, `9px` for the rest.
const NAME_SIZE: f32 = 12.0;
const FINE_SIZE: f32 = 9.0;

/// `transparentize(0.1)`, the alpha of every line.
const LABEL_ALPHA: f32 = 0.9;

/// `width: parent.width - 96px`.
const DISCLAIMER_INSET: f32 = 96.0;

/// `Conic Launcher`.
fn name() -> &'static str {
    crate::i18n::app::app::conic_launcher()
}

/// `Copyright 2022-2026 ConicMC developers. All rights reserved.`
const COPYRIGHT: &str = "Copyright 2022-2026 ConicMC developers. All rights reserved.";

/// The disclaimer, split around its one link.
fn disclaimer() -> &'static str {
    crate::i18n::settings::settings_about::conic_launcher_is_not_an_official_minecraft_product_and_is_not_approved_or_associated_with_mojang_studios_minecraft_is_a_trademark_of_mojang_ab_any_use_of_the_minecraft_brand_in_this_project_complies_with_the_mojang_studios()
}
fn disclaimer_link() -> &'static str {
    crate::i18n::settings::settings_about::brand_and_asset_guidelines()
}
fn disclaimer_end() -> &'static str {
    crate::i18n::settings::settings_about::period()
}

/// The link's target, which `AppConfig.open-url` receives.
pub const GUIDELINES_URL: &str = "https://www.minecraft.net/en-us/usage-guidelines";

/// The settings drawer's footer.
pub struct Footer<'a> {
    app_version: &'a str,
    logo: Option<svg::Handle>,
}

impl<'a> Footer<'a> {
    pub fn new(app_version: &'a str) -> Self {
        Self {
            app_version,
            logo: None,
        }
    }

    /// `AppConfig.app-version`.
    pub fn app_version(mut self, app_version: &'a str) -> Self {
        self.app_version = app_version;
        self
    }

    /// `@image-url("../../assets/logo-flat.svg")`.
    pub fn logo(mut self, logo: svg::Handle) -> Self {
        self.logo = Some(logo);
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'_, Message> {
        let ink = {
            let mut color = tokens.default_text_color;
            color.a = LABEL_ALPHA;
            color
        };
        let logo_ink = tokens.text;
        let name_font = iced::Font {
            weight: iced::font::Weight::Semibold,
            ..tokens.body_font()
        };
        let fine_font = tokens.body_font();

        let mut column = Column::new()
            .width(Length::Fill)
            .align_x(iced::Center)
            .padding(Padding {
                top: PADDING_TOP,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            });

        if let Some(handle) = self.logo.clone() {
            column = column.push(
                svg(handle)
                    .width(Length::Fixed(LOGO_WIDTH))
                    .content_fit(iced::ContentFit::Contain)
                    .style(move |_, _| svg::Style {
                        color: Some(logo_ink),
                    }),
            );
            column = column.push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_LOGO)),
            );
        }

        let spans = [
            Span::new(disclaimer()).color(ink),
            Span::new(disclaimer_link())
                .color(tokens.blue)
                .link(GUIDELINES_URL),
            Span::new(disclaimer_end()).color(ink),
        ];
        let disclaimer = rich_text(spans)
            .size(FINE_SIZE)
            .font(tokens.body_font())
            .width(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .wrapping(Wrapping::Word)
            .on_link_click(Message::OpenUrl);

        column = column
            .push(
                text(name())
                    .size(NAME_SIZE)
                    .font(name_font)
                    .color(ink)
                    .width(Length::Fill)
                    .align_x(iced::Center),
            )
            .push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_VERSION)),
            )
            .push(
                text(self.app_version)
                    .size(FINE_SIZE)
                    .font(fine_font)
                    .color(ink)
                    .width(Length::Fill)
                    .align_x(iced::Center),
            )
            .push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_COPYRIGHT)),
            )
            .push(
                text(COPYRIGHT)
                    .size(FINE_SIZE)
                    .font(fine_font)
                    .color(ink)
                    .width(Length::Fill)
                    .align_x(iced::Center),
            )
            .push(
                Space::new()
                    .width(Length::Fill)
                    .height(Length::Fixed(SPACER_COPYRIGHT)),
            )
            .push(container(disclaimer).width(Length::Fill).padding(Padding {
                top: 0.0,
                right: DISCLAIMER_INSET / 2.0,
                bottom: 0.0,
                left: DISCLAIMER_INSET / 2.0,
            }));

        column.into()
    }
}

/// `Footer`'s one callback: `AppConfig.open-url(link)` from the disclaimer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Message {
    /// `AppConfig.open-url(…)`.
    OpenUrl(&'static str),
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length};

    use super::{Footer, GUIDELINES_URL, Message};
    use crate::graphics::theme::Tokens;

    /// The footer is a full-width block, so the drawer's column measures it.
    #[test]
    fn the_footer_fills_its_width() {
        let footer = Footer::new("0.1.0");
        let section: Element<'_, Message> = footer.view(Tokens::default());

        assert_eq!(section.as_widget().size_hint().width, Length::Fill);
    }

    /// The disclaimer links where the `.slint` sends it.
    #[test]
    fn the_disclaimer_links_the_brand_guidelines() {
        assert_eq!(
            GUIDELINES_URL,
            "https://www.minecraft.net/en-us/usage-guidelines"
        );
    }
}
