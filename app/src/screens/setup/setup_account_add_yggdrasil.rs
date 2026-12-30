// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! "Sign in with Yggdrasil", the add-account step's second screen, in its form,
//! processing, error and profile chooser states.
//!
//! iced has no per-element opacity, so an added chooser row's alpha multiplies
//! into its fills and name; the checkbox and head keep full strength.

use iced::advanced::text::{LineHeight, Wrapping};
use iced::widget::{Space, column, container, image, row, text};
use iced::{Color, Element, Length, Padding, alignment};

use crate::graphics::Tokens;
use crate::graphics::widgets::{Button, Checkbox, Input, Loading, ScrollView};
use crate::overlays::account_add::YggdrasilView;

use crate::graphics::widgets::controls::pressable_fill::{
    FillDurations as Durations, PressableFill,
};

const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_LINE_FACTOR: f32 = 1.3;
const LABEL_ALPHA: f32 = 0.9;
const HINT_SIZE: f32 = 12.0;
const HINT_ALPHA: f32 = 0.5;
const ROW_LABEL_SIZE: f32 = 13.0;
const SERVER_NAME_WIDTH: f32 = 200.0;
const INPUT_WIDTH: f32 = 300.0;
const FORM_TOP: f32 = 8.0;
const FORM_SPACING: f32 = 8.0;
const BUTTON_TOP: f32 = 12.0;
const BUTTON_GAP: f32 = 16.0;
const BACK_BUTTON_WIDTH: f32 = 100.0;
const PROCESSING_HEIGHT: f32 = 180.0;
const ERROR_HEIGHT: f32 = 120.0;
const LOADING_SIZE: f32 = 40.0;
const LOADING_STROKE: f32 = 5.0;
const LOADING_GAP: f32 = 12.0;
const PROFILE_HEIGHT: f32 = 44.0;
const PROFILE_RADIUS: f32 = 8.0;
const PROFILE_GAP: f32 = 8.0;
const LIST_TOP: f32 = 2.0;
const LIST_SIDE: f32 = 4.0;
const LIST_MAX_HEIGHT: f32 = 234.0;
const CHECKBOX_SLOT: f32 = 28.0;
const ROW_INSET: f32 = 10.0;
const HEAD_SIZE: f32 = 28.0;
const NAME_TOP: f32 = 10.0;
const ROW_DURATION: std::time::Duration = std::time::Duration::from_millis(150);
const ADDED_ALPHA: f32 = 0.4;

/// One row of the profile chooser.
#[derive(Debug, Clone)]
pub struct Profile {
    /// The profile's name, as the auth server reports it.
    pub name: String,
    /// Whether the launcher already holds this profile, shown as " (added)".
    pub added: bool,
    /// Whether the row is checked.
    pub selected: bool,
    /// The head Rust cut out of the profile's skin.
    pub avatar: Option<image::Handle>,
}

/// This screen's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// The API-root field changed.
    ApiRoot(String),
    Username(String),
    Password(String),
    /// "Verify and add profile".
    Submit,
    /// The "Back" buttons.
    Back,
    /// Store the selected profiles.
    AddProfiles,
    /// Toggle a chooser row.
    ToggleProfile(usize),
}

/// "Sign in with Yggdrasil".
pub struct SetupAccountAddYggdrasil<'a> {
    view: YggdrasilView,
    api_root: &'a str,
    username: &'a str,
    password: &'a str,
    error: &'a str,
    server_name: &'a str,
    profiles: &'a [Profile],
    can_submit: bool,
    has_selection: bool,
}

impl<'a> SetupAccountAddYggdrasil<'a> {
    pub fn new() -> Self {
        Self {
            view: YggdrasilView::Form,
            api_root: "",
            username: "",
            password: "",
            error: "",
            server_name: "",
            profiles: &[],
            can_submit: false,
            has_selection: false,
        }
    }

    /// Which screen is shown.
    pub fn view_state(mut self, view: YggdrasilView) -> Self {
        self.view = view;
        self
    }

    pub fn api_root(mut self, api_root: &'a str) -> Self {
        self.api_root = api_root;
        self
    }

    pub fn username(mut self, username: &'a str) -> Self {
        self.username = username;
        self
    }

    pub fn password(mut self, password: &'a str) -> Self {
        self.password = password;
        self
    }

    pub fn error(mut self, error: &'a str) -> Self {
        self.error = error;
        self
    }

    /// The server name the API root answered with.
    pub fn server_name(mut self, server_name: &'a str) -> Self {
        self.server_name = server_name;
        self
    }

    pub fn profiles(mut self, profiles: &'a [Profile]) -> Self {
        self.profiles = profiles;
        self
    }

    pub fn can_submit(mut self, can_submit: bool) -> Self {
        self.can_submit = can_submit;
        self
    }

    pub fn has_selection(mut self, has_selection: bool) -> Self {
        self.has_selection = has_selection;
        self
    }

    pub fn view(&self, tokens: Tokens) -> Element<'a, Message> {
        match self.view {
            YggdrasilView::Processing => self.processing(tokens),
            YggdrasilView::Error => self.error_view(tokens),
            YggdrasilView::Profiles => self.profiles_view(tokens),
            YggdrasilView::Form
            | YggdrasilView::ApiRoot
            | YggdrasilView::Checking
            | YggdrasilView::Credentials => self.form(tokens),
        }
    }

    fn form(&self, tokens: Tokens) -> Element<'a, Message> {
        let label = fade(tokens.default_text_color, LABEL_ALPHA);

        let server = column![
            text(
                crate::localization::account::account_add_yggdrasil::auth_server_address_api_root()
            )
            .size(ROW_LABEL_SIZE)
            .font(tokens.body_font())
            .color(label),
            if self.server_name.is_empty() {
                Element::from(Space::new())
            } else {
                text(
                    crate::localization::account::account_add_yggdrasil::auth_service()
                        .replace("{}", self.server_name),
                )
                .size(HINT_SIZE)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, HINT_ALPHA))
                .width(Length::Fixed(SERVER_NAME_WIDTH))
                .wrapping(Wrapping::None)
                .into()
            },
        ]
        .spacing(2)
        .align_x(alignment::Horizontal::Left);

        let form = column![
            row![
                server,
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .value(self.api_root)
                    .on_input(Message::ApiRoot)
                    .view(),
            ]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                field_label(
                    tokens,
                    crate::localization::account::account_add_yggdrasil::username()
                ),
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .value(self.username)
                    .on_input(Message::Username)
                    .view(),
            ]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
            row![
                field_label(
                    tokens,
                    crate::localization::account::account_add_yggdrasil::password()
                ),
                Space::new().width(Length::Fill),
                Input::new(tokens)
                    .input_width(Length::Fixed(INPUT_WIDTH))
                    .value(self.password)
                    .secure(true)
                    .on_input(Message::Password)
                    .view(),
            ]
            .align_y(alignment::Vertical::Center)
            .width(Length::Fill),
        ]
        .spacing(FORM_SPACING)
        .padding(Padding {
            top: FORM_TOP,
            ..Padding::ZERO
        })
        .width(Length::Fill);

        column![
            text(crate::localization::account::account_add_yggdrasil::sign_in_to_a_minecraft_account_through_a_third_party_yggdrasil_auth_server_for_skin_sites_self_hosted_auth_servers_and_other_unofficial_account_systems())
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(label)
                .wrapping(Wrapping::Word)
                .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
                .width(Length::Fill),
            form,
            row![Button::new(tokens, crate::localization::account::account_add_yggdrasil::verify_and_add_profile())
                .fill_width()
                .background(tokens.latte_lavender)
                .text_color(Color::BLACK)
                .enabled(self.can_submit)
                .on_press(Message::Submit)]
            .padding(Padding {
                top: BUTTON_TOP,
                ..Padding::ZERO
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }

    fn processing(&self, tokens: Tokens) -> Element<'a, Message> {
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
                text(crate::localization::account::account_add_yggdrasil::checking_credentials())
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
            ]
            .spacing(8)
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(PROCESSING_HEIGHT))
        .align_y(alignment::Vertical::Center)
        .into()
    }

    fn error_view(&self, tokens: Tokens) -> Element<'a, Message> {
        container(
            column![
                text(self.error)
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(tokens.red)
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center)
                    .wrapping(Wrapping::Word),
                Button::new(
                    tokens,
                    crate::localization::account::account_add_yggdrasil::back()
                )
                .width(Some(BACK_BUTTON_WIDTH))
                .on_press(Message::Back),
            ]
            .spacing(16)
            .padding(Padding {
                bottom: 8.0,
                ..Padding::ZERO
            })
            .align_x(alignment::Horizontal::Center)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fixed(ERROR_HEIGHT))
        .align_y(alignment::Vertical::Center)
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

        let wrapper = container(list)
            .width(Length::Fill)
            .height(Length::Fixed(list_height(self.profiles.len())));

        column![
            text(crate::localization::account::account_add_yggdrasil::this_account_has_more_than_one_profile_choose_the_ones_to_add())
            .size(DESCRIPTION_SIZE)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA))
            .wrapping(Wrapping::Word)
            .line_height(LineHeight::Relative(DESCRIPTION_LINE_FACTOR))
            .width(Length::Fill),
            Space::new().height(Length::Fixed(8.0)),
            wrapper,
            row![
                Button::new(tokens, crate::localization::account::account_add_yggdrasil::back())
                    .fill_width()
                    .on_press(Message::Back),
                Space::new().width(Length::Fixed(BUTTON_GAP)),
                Button::new(tokens, crate::localization::account::account_add_yggdrasil::add_profiles())
                    .fill_width()
                    .background(tokens.latte_lavender)
                    .text_color(Color::BLACK)
                    .enabled(self.has_selection)
                    .on_press(Message::AddProfiles),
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

impl Default for SetupAccountAddYggdrasil<'_> {
    fn default() -> Self {
        Self::new()
    }
}

/// One row of the chooser: a checked box, the head, and the name.
fn profile_row<'a>(tokens: Tokens, index: usize, profile: &'a Profile) -> Element<'a, Message> {
    let alpha = if profile.added { ADDED_ALPHA } else { 1.0 };

    // The box and head sit at the top of the 44px row while the name centres.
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
            crate::localization::account::account_add_yggdrasil::added()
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
        .align_y(alignment::Vertical::Top),
        container(head)
            .width(Length::Fixed(HEAD_SIZE))
            .height(Length::Fill)
            .align_y(alignment::Vertical::Top),
        container(
            text(name)
                .size(DESCRIPTION_SIZE)
                .font(tokens.body_font())
                .color(fade(fade(tokens.default_text_color, LABEL_ALPHA), alpha))
                .wrapping(Wrapping::None)
                .align_y(alignment::Vertical::Center)
        )
        .padding(Padding::ZERO.left(NAME_TOP))
        .height(Length::Fill)
        .align_y(alignment::Vertical::Center),
    ]
    .align_y(alignment::Vertical::Top)
    .width(Length::Fill);

    PressableFill::new(content)
        .rest(fade(tokens.surface_1, alpha))
        .hover(fade(tokens.surface_2, alpha))
        .press(fade(tokens.overlay_0, alpha))
        .border(iced::Border {
            color: if profile.selected {
                tokens.latte_lavender
            } else {
                Color::TRANSPARENT
            },
            width: if profile.selected { 1.0 } else { 0.0 },
            radius: PROFILE_RADIUS.into(),
        })
        .size(Length::Fill, PROFILE_HEIGHT)
        .padding(Padding::ZERO.left(ROW_INSET))
        .enabled(!profile.added)
        .on_press(Message::ToggleProfile(index))
        .durations(Durations::uniform(ROW_DURATION))
        .into()
}

/// The chooser list's height, capped at its maximum.
fn list_height(rows: usize) -> f32 {
    if rows == 0 {
        return LIST_TOP * 2.0;
    }

    let gaps = rows.saturating_sub(1) as f32;

    (LIST_TOP * 2.0 + rows as f32 * PROFILE_HEIGHT + gaps * PROFILE_GAP).min(LIST_MAX_HEIGHT)
}

fn field_label<'a>(tokens: Tokens, label: &'a str) -> Element<'a, Message> {
    text(label)
        .size(ROW_LABEL_SIZE)
        .font(tokens.body_font())
        .color(fade(tokens.default_text_color, LABEL_ALPHA))
        .into()
}

fn fade(mut color: Color, alpha: f32) -> Color {
    color.a *= alpha;
    color
}
