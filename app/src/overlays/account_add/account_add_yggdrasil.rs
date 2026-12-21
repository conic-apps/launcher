// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! "Sign in with Yggdrasil", the add-account overlay's third-party screen.
//!
//! The flow first asks only for the server's API root; the caller checks that
//! it answers before mounting the username and password form. After signing in
//! it either stores the single profile directly or shows the chooser.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, container, image, row, text};
use iced::{Border, Color, Element, Length, Padding, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::Link;
use crate::graphics::widgets::containers::scroll_view::ScrollView;
use crate::graphics::widgets::controls::checkbox::Checkbox;
use crate::graphics::widgets::controls::input::Input;
use crate::graphics::widgets::controls::loading::Loading;
use crate::overlays::account_add::action_button::{Action, action_button};
use crate::overlays::pressable_fill::PressableFill;

/// The supporting text's `font-size` and `line-height-factor`.
const DESCRIPTION_SIZE: f32 = 13.5;
const DESCRIPTION_LINE_FACTOR: f32 = 1.35;
const BODY_ALPHA: f32 = 0.86;
/// The sub-label's and server line's `font-size`.
const HINT_SIZE: f32 = 12.0;
const SERVER_LABEL_SIZE: f32 = 13.0;
/// The fields fill the narrow panel.
const INPUT_WIDTH: Length = Length::Fill;
/// The status and error cards' corner radius.
const CARD_RADIUS: f32 = 10.0;
/// The rows' `padding-top` under the supporting text.
const PROFILES_TOP: f32 = 8.0;
/// The buttons' `padding-top`, and the gaps between two of them.
const BUTTON_TOP: f32 = 12.0;
/// The wait screen's box.
const PROCESSING_HEIGHT: f32 = 180.0;
/// The spinner's box and its padding.
const LOADING_SIZE: f32 = 40.0;
const LOADING_STROKE: f32 = 5.0;
const LOADING_GAP: f32 = 12.0;
/// The chooser: a row is 44px in a list that stops growing at 234px, 8px apart,
/// inside 2px of vertical and 4px of horizontal padding.
const PROFILE_HEIGHT: f32 = 44.0;
const PROFILE_RADIUS: f32 = 10.0;
const PROFILE_GAP: f32 = 8.0;
const LIST_TOP: f32 = 2.0;
const LIST_SIDE: f32 = 4.0;
const LIST_MAX_HEIGHT: f32 = 234.0;
/// Where a row puts its checkbox, its head and its name.
const CHECKBOX_SLOT: f32 = 24.0;
const ROW_INSET: f32 = 10.0;
const HEAD_SIZE: f32 = 28.0;
const NAME_TOP: f32 = 10.0;
/// The row's `animate background { duration: 150ms }`.
const ROW_FADE: std::time::Duration = std::time::Duration::from_millis(150);
/// `opacity: added ? 0.4 : 1.0`.
const ADDED_ALPHA: f32 = 0.42;

/// One profile the auth server answered with, as a chooser row.
#[derive(Debug, Clone)]
pub struct YggdrasilProfileItem {
    /// The profile's name, as the auth server reports it.
    pub name: String,
    /// Whether the launcher already holds this profile, shown as " (added)".
    pub added: bool,
    /// Whether the row is checked.
    pub selected: bool,
    /// The head the caller cut out of the profile's skin.
    pub avatar: Option<image::Handle>,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The API-root field changed.
    ApiRoot(String),
    /// "Continue": check that the API root answers before asking for credentials.
    ConfirmApiRoot,
    /// `yggdrasil-username`.
    Username(String),
    /// `yggdrasil-password`.
    Password(String),
    /// "Verify and add profile".
    Submit,
    /// The auth service line was clicked.
    OpenServerHomepage,
    /// `yggdrasil-add-profiles`.
    AddProfiles,
    /// `toggle-yggdrasil-profile`, by row.
    ToggleProfile(usize),
}

/// "Sign in with Yggdrasil".
pub struct AccountAddYggdrasil<'a> {
    view: &'a str,
    api_root: &'a str,
    username: &'a str,
    password: &'a str,
    error: &'a str,
    server_name: &'a str,
    server_homepage: &'a str,
    profiles: &'a [YggdrasilProfileItem],
    has_selection: bool,
}

impl<'a> AccountAddYggdrasil<'a> {
    /// The `.slint` component's defaults: the API-root page, empty.
    pub fn new() -> Self {
        Self {
            view: "api-root",
            api_root: "",
            username: "",
            password: "",
            error: "",
            server_name: "",
            server_homepage: "",
            profiles: &[],
            has_selection: false,
        }
    }

    /// `yggdrasil-view`: `"api-root"`, `"checking"`, `"credentials"`,
    /// `"processing"`, `"error"` or `"profiles"`.
    pub fn view_name(mut self, view: &'a str) -> Self {
        self.view = view;
        self
    }

    /// `yggdrasil-api-root`.
    pub fn api_root(mut self, api_root: &'a str) -> Self {
        self.api_root = api_root;
        self
    }

    /// `yggdrasil-username`.
    pub fn username(mut self, username: &'a str) -> Self {
        self.username = username;
        self
    }

    /// `yggdrasil-password`.
    pub fn password(mut self, password: &'a str) -> Self {
        self.password = password;
        self
    }

    /// `yggdrasil-error`: the lookup or sign-in failure.
    pub fn error(mut self, error: &'a str) -> Self {
        self.error = error;
        self
    }

    /// `yggdrasil-server-name`: the `meta.serverName` the API root answered
    /// with, or the API root itself.
    pub fn server_name(mut self, server_name: &'a str) -> Self {
        self.server_name = server_name;
        self
    }

    /// The auth server's homepage from `meta.links.homepage`, or empty.
    pub fn server_homepage(mut self, server_homepage: &'a str) -> Self {
        self.server_homepage = server_homepage;
        self
    }

    /// `yggdrasil-profiles`.
    pub fn profiles(mut self, profiles: &'a [YggdrasilProfileItem]) -> Self {
        self.profiles = profiles;
        self
    }

    /// `yggdrasil-has-selection`.
    pub fn has_selection(mut self, has_selection: bool) -> Self {
        self.has_selection = has_selection;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        match self.view {
            "checking" => self.checking(tokens),
            "credentials" => self.credentials(tokens),
            "processing" => self.processing(tokens),
            "error" => self.error_view(tokens),
            "profiles" => self.profiles_view(tokens),
            _ => self.api_root_view(tokens),
        }
    }

    fn api_root_view(&self, tokens: Tokens) -> Element<'a, Message> {
        let can_submit = !self.api_root.trim().is_empty();

        let mut content = column![
            Input::new(tokens)
                .input_width(INPUT_WIDTH)
                .placeholder(
                    crate::i18n::account::account_add_yggdrasil::auth_server_address_api_root()
                )
                .value(self.api_root)
                .on_input(Message::ApiRoot)
                .on_edited(Message::ConfirmApiRoot)
                .view()
        ]
        .spacing(10)
        .width(Length::Fill);

        if !self.error.is_empty() {
            content = content.push(
                text(self.error)
                    .size(HINT_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.red)
                    .wrapping(Wrapping::Word)
                    .line_height(LineHeight::Relative(1.35))
                    .width(Length::Fill),
            );
        }

        content = content.push(action_button(
            tokens,
            crate::i18n::account::account_add_yggdrasil::continue_action(),
            Action::Primary,
            None,
            can_submit,
            Message::ConfirmApiRoot,
        ));

        content.into()
    }

    fn credentials(&self, tokens: Tokens) -> Element<'a, Message> {
        let can_submit = !self.username.trim().is_empty() && !self.password.trim().is_empty();

        let mut body = column![].width(Length::Fill).spacing(10);

        if !self.server_name.is_empty() {
            body = body.push(server_label(tokens, self.server_name, self.server_homepage));
        }

        body = body
            .push(
                Input::new(tokens)
                    .input_width(INPUT_WIDTH)
                    .placeholder(crate::i18n::account::account_add_yggdrasil::username())
                    .value(self.username)
                    .on_input(Message::Username)
                    .view(),
            )
            .push(
                Input::new(tokens)
                    .input_width(INPUT_WIDTH)
                    .placeholder(crate::i18n::account::account_add_yggdrasil::password())
                    .value(self.password)
                    .secure(true)
                    .on_input(Message::Password)
                    .on_edited(Message::Submit)
                    .view(),
            )
            .push({
                let insecure = is_insecure(self.api_root);
                let action = action_button(
                    tokens,
                    crate::i18n::account::account_add_yggdrasil::verify_and_add_profile(),
                    if insecure {
                        Action::Danger
                    } else {
                        Action::Primary
                    },
                    None,
                    can_submit,
                    Message::Submit,
                );

                if insecure {
                    column![
                        text(crate::i18n::account::account_add_yggdrasil::insecure_credentials_warning())
                            .size(DESCRIPTION_SIZE)
                            .font(tokens.body_font())
                            .color(tokens.red)
                            .wrapping(Wrapping::Word)
                            .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
                            .width(Length::Fill),
                        action,
                    ]
                    .spacing(10)
                    .width(Length::Fill)
                } else {
                    column![action].width(Length::Fill)
                }
            });

        body.into()
    }

    fn checking(&self, tokens: Tokens) -> Element<'a, Message> {
        self.busy(
            tokens,
            crate::i18n::account::account_add_yggdrasil::connecting_to_server(),
            150.0,
        )
    }

    fn processing(&self, tokens: Tokens) -> Element<'a, Message> {
        self.busy(
            tokens,
            crate::i18n::account::account_add_yggdrasil::checking_credentials(),
            PROCESSING_HEIGHT,
        )
    }

    fn busy(&self, tokens: Tokens, message: &'a str, height: f32) -> Element<'a, Message> {
        let spinner = row![
            Loading::new(tokens)
                .size(LOADING_SIZE)
                .stroke_width(LOADING_STROKE)
                .gap(LOADING_GAP)
        ]
        .align_y(alignment::Vertical::Center)
        .padding(Padding::new(8.0));

        container(
            column![
                container(spinner).center_x(Length::Fill),
                text(message)
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, BODY_ALPHA))
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
            ]
            .spacing(10)
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .padding(Padding::from(18))
        .align_y(alignment::Vertical::Center)
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(fade(tokens.surface_0, 0.28))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: CARD_RADIUS.into(),
            },
            ..container::Style::default()
        })
        .into()
    }

    fn error_view(&self, tokens: Tokens) -> Element<'a, Message> {
        container(
            text(self.error)
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(tokens.red)
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center)
                .wrapping(Wrapping::Word)
                .line_height(LineHeight::Relative(1.35)),
        )
        .width(Length::Fill)
        .padding(Padding::from(16))
        .style(move |_| container::Style {
            background: Some(iced::Background::Color(fade(tokens.red, 0.08))),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
    }

    fn profiles_view(&self, tokens: Tokens) -> Element<'a, Message> {
        let list = column(
            self.profiles
                .iter()
                .enumerate()
                .map(|(index, profile)| profile_row(tokens, index, profile))
                .collect::<Vec<_>>(),
        )
        .spacing(PROFILE_GAP)
        .padding(Padding {
            top: LIST_TOP,
            right: LIST_SIDE,
            bottom: LIST_TOP,
            left: LIST_SIDE,
        })
        .width(Length::Fill);

        let list: Element<'a, Message> = ScrollView::new(tokens, list).view();

        // As tall as its 44px rows, up to 234px.
        let wrapper = container(list)
            .width(Length::Fill)
            .height(Length::Fixed(list_height(self.profiles.len())));

        column![
            text(crate::i18n::account::account_add_yggdrasil::this_account_has_more_than_one_profile_choose_the_ones_to_add())
            .size(DESCRIPTION_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, BODY_ALPHA))
            .wrapping(Wrapping::Word)
            .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
            .width(Length::Fill),
            Space::new().height(Length::Fixed(PROFILES_TOP)),
            wrapper,
            column![
                action_button(
                    tokens,
                    crate::i18n::account::account_add_yggdrasil::add_profiles(),
                    Action::Primary,
                    None,
                    self.has_selection,
                    Message::AddProfiles,
                ),
            ]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }
}

impl Default for AccountAddYggdrasil<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// One row of the chooser: a checked box, the head, and the name.
fn profile_row<'a>(
    tokens: Tokens,
    index: usize,
    profile: &'a YggdrasilProfileItem,
) -> Element<'a, Message> {
    let alpha = if profile.added { ADDED_ALPHA } else { 1.0 };

    let head: Element<'a, Message> = match &profile.avatar {
        Some(handle) => image::Image::new(handle.clone())
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fixed(HEAD_SIZE))
            .border_radius(HEAD_SIZE / 2.0)
            .into(),
        None => Space::new()
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fixed(HEAD_SIZE))
            .into(),
    };

    let name = if profile.added {
        format!(
            "{}{}",
            profile.name,
            crate::i18n::account::account_add_yggdrasil::added()
        )
    } else {
        profile.name.clone()
    };

    let content = row![
        container(
            Checkbox::new(tokens)
                .checked(profile.selected)
                .checkbox_enabled(false)
        )
        .width(Length::Fixed(CHECKBOX_SLOT))
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center),
        container(head)
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center),
        container(
            text(name)
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(fade(fade(tokens.default_text_color, BODY_ALPHA), alpha))
                .wrapping(Wrapping::None)
        )
        .padding(Padding::ZERO.left(NAME_TOP))
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center),
    ]
    .align_y(alignment::Vertical::Center)
    .width(Length::Fill);

    PressableFill::new(content)
        .rest(if profile.selected {
            fade(tokens.surface_1, 0.78 * alpha)
        } else {
            fade(tokens.surface_0, 0.42 * alpha)
        })
        .hover(fade(tokens.surface_1, 0.72 * alpha))
        .press(fade(tokens.surface_2, 0.82 * alpha))
        .border(Border {
            color: if profile.selected {
                tokens.lavender
            } else {
                Color::TRANSPARENT
            },
            width: if profile.selected { 1.0 } else { 0.0 },
            radius: PROFILE_RADIUS.into(),
        })
        .size(Length::Fill, PROFILE_HEIGHT)
        .padding(Padding::ZERO.left(ROW_INSET))
        .duration(ROW_FADE)
        .enabled(!profile.added)
        .on_press(Message::ToggleProfile(index))
        .into()
}

fn server_label<'a>(tokens: Tokens, name: &'a str, homepage: &'a str) -> Element<'a, Message> {
    let template = crate::i18n::account::account_add_yggdrasil::signing_in_to();
    let (prefix, suffix) = template.split_once("{}").unwrap_or((template, ""));
    let color = fade(tokens.default_text_color, 0.86);

    let mut line = row![].spacing(0).align_y(alignment::Vertical::Center);

    if !prefix.is_empty() {
        line = line.push(
            text(prefix)
                .size(SERVER_LABEL_SIZE)
                .font(tokens.body_font())
                .color(color),
        );
    }

    line = if homepage.is_empty() {
        line.push(
            text(name)
                .size(SERVER_LABEL_SIZE)
                .font(tokens.body_font())
                .color(color),
        )
    } else {
        line.push(
            Link::new(tokens, name.to_owned())
                .size(SERVER_LABEL_SIZE)
                .font(tokens.body_font())
                .on_press(Message::OpenServerHomepage),
        )
    };

    if !suffix.is_empty() {
        line = line.push(
            text(suffix)
                .size(SERVER_LABEL_SIZE)
                .font(tokens.body_font())
                .color(color),
        );
    }

    container(line)
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Center)
        .into()
}

/// `height: min(234px, 4px + length*44px + max(0, length - 1)*8px)`.
fn list_height(rows: usize) -> f32 {
    let gaps = rows.saturating_sub(1) as f32;

    (LIST_TOP * 2.0 + rows as f32 * PROFILE_HEIGHT + gaps * PROFILE_GAP).min(LIST_MAX_HEIGHT)
}

fn is_insecure(api_root: &str) -> bool {
    url::Url::parse(api_root).is_ok_and(|url| url.scheme() == "http")
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}

#[cfg(test)]
mod tests {
    use super::{LIST_MAX_HEIGHT, PROFILE_GAP, PROFILE_HEIGHT, list_height};

    /// The list is its rows plus the 8px between them and its 2px of vertical
    /// padding, and stops at 234px however many rows there are.
    #[test]
    fn an_http_root_is_treated_as_insecure() {
        use super::is_insecure;

        assert!(is_insecure("http://example.com/api"));
        assert!(!is_insecure("https://example.com/api"));
        assert!(!is_insecure(""));
    }

    #[test]
    fn the_list_grows_with_its_rows_up_to_the_234px_cap() {
        assert!((list_height(0) - 4.0).abs() < 0.001);
        assert!((list_height(1) - (4.0 + PROFILE_HEIGHT)).abs() < 0.001);
        assert!((list_height(2) - (4.0 + 2.0 * PROFILE_HEIGHT + PROFILE_GAP)).abs() < 0.001);
        assert!((list_height(100) - LIST_MAX_HEIGHT).abs() < 0.001);
    }
}
