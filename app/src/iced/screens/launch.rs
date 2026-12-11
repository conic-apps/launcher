// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/launch-screen.slint`: the launch in progress — avatar, instance name
//! and version, the progress panel, the account summary and a cancel button, in
//! a centred column.
//!
//! The `.slint` runs a two-beat entrance and a hero avatar that flies in from the
//! title bar's account chip. Both are property animations over a `Timer` pair, and
//! a `view` sweeps neither, so the port draws the entrance's end state: the column
//! at rest and the avatar already landed in its 52px slot. The geometry the flight
//! interpolates (`24px`/`8px` to `48px`, the -22px start above the window, the
//! 0.17s hold) is in the `.slint` and in `web/src/pages`' absence here; what a
//! caller would need to replay it is [`Intro`].
//!
//! What a `view` cannot express, and what stands in:
//!
//! * `opacity: root.entry-opacity` and the `entry-rise`/`entry-sink` offsets on
//!   the name, the version row, the progress panel, the account grid and the
//!   cancel button: iced dims no subtree, so they are drawn at rest.
//! * The 300ms height change of the progress panel between 58px and 50px, and the
//!   `background`/`transform-scale` of the cancel button over 200ms: the values are
//!   exact, the interpolation is not.
//! * `LaunchState.description()` is a function on a global, so the port carries it
//!   as [`LaunchData::description`]: the same wording, with the substitutions the
//!   `.slint` builds. The `@tr` around it is the i18n runtime's, which is an open
//!   decision recorded in `iced-ui/MIGRATION.md`.
//! * `clip: true` on the progress panel, which cuts a description longer than its
//!   340px: the label is elided instead, which is what `overflow: elide` asks for.

use std::borrow::Cow;

use crate::iced_frontend::graphics::components::{AccountAvatar, Progress};
use crate::iced_frontend::graphics::{ContainerClass, Tokens};
use crate::iced_frontend::i18n::tr;

use iced::alignment::Vertical;
use iced::widget::{Space, column, container, row, text};
use iced::{Alignment, Border, Color, Element, Length, Padding, Task};

use super::setup::pointer_fill::PointerFill;
use crate::iced_frontend::app::Message as AppMessage;
use crate::iced_frontend::shared::Shared;

/// The avatar slot the hero lands in.
const AVATAR_SLOT: f32 = 52.0;
/// The avatar's `size` once beat one is over.
const HERO_SIZE: f32 = 48.0;
/// The gap between the column's blocks, in order: 16px before the name, 16px
/// before the version row, 16px before the progress panel, 40px before the
/// account grid and 36px before the cancel button.
const NAME_GAP: f32 = 16.0;
const INFO_GAP: f32 = 16.0;
const PROGRESS_GAP: f32 = 16.0;
const LOGIN_GAP: f32 = 40.0;
const BUTTON_GAP: f32 = 36.0;
/// `y: (parent.height - self.height) / 2 - 16px`: the column is centred, then
/// lifted by 16px.
const COLUMN_RISE: f32 = 16.0;

/// The name's `font-size` and its 32px box.
const NAME_SIZE: f32 = 32.0;
const NAME_BOX: f32 = 32.0;
/// The version row's `font-size`, its 16px box and its 16px `spacing`.
const INFO_SIZE: f32 = 16.0;
const INFO_BOX: f32 = 16.0;
const INFO_SPACING: f32 = 16.0;
/// `default-text-color.transparentize(0.1)`.
const TEXT_ALPHA: f32 = 0.9;

/// The progress panel: 340px wide, 58px tall or 50px when its error border shows,
/// 8px radius, `overlay-2` at 0.16 and a 2px red error border.
const PROGRESS_WIDTH: f32 = 340.0;
const PROGRESS_HEIGHT: f32 = 58.0;
const PROGRESS_ERROR_HEIGHT: f32 = 50.0;
const PROGRESS_RADIUS: f32 = 8.0;
const PROGRESS_ALPHA: f32 = 0.16;
const PROGRESS_ERROR_BORDER: f32 = 2.0;
/// Its 16/32px padding, and the 14px description with the 10px gap under it.
const PROGRESS_PADDING_Y: f32 = 16.0;
const PROGRESS_PADDING_X: f32 = 32.0;
const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_BOX: f32 = 14.0;
const DESCRIPTION_GAP: f32 = 10.0;

/// The account grid: two right-aligned labels and their values, 12px apart
/// horizontally and 6px vertically, each row 13px tall at 0.8 or full alpha.
const LOGIN_LABEL_SIZE: f32 = 13.0;
const LOGIN_LABEL_BOX: f32 = 13.0;
const LOGIN_SPACING_X: f32 = 12.0;
const LOGIN_SPACING_Y: f32 = 6.0;
const LOGIN_LABEL_ALPHA: f32 = 0.8;

/// The cancel button: 240x30, `controllers-border-radius`, a 1px `red` border and
/// `surface-0` that fills with `red` on hover.
const BUTTON_WIDTH: f32 = 240.0;
const BUTTON_HEIGHT: f32 = 30.0;
const BUTTON_RADIUS: f32 = 6.0;
const BUTTON_LABEL_SIZE: f32 = 11.0;

/// The launch's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `LaunchState.cancel()`.
    Cancel,
}

/// The entrance the `.slint` plays. A caller that wants to replay it keeps this
/// and sweeps it; the screen draws its end state.
#[allow(dead_code)] // the launch flow that replays the entrance is not wired yet
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Intro {
    /// `0`: the hero is at 24px beside the account chip (from the game screen) or
    /// 8px at the centre, and the column is dimmed.
    Start,
    /// `1`: the hero has flown to the centre and holds for 0.17s.
    Hold,
    /// `2`: the hero has risen into its slot and the blocks are at rest — what
    /// [`LaunchScreen::view`] draws.
    #[default]
    AtRest,
}

/// `LaunchState.progress-kind`, which selects the description's wording.
#[allow(dead_code)] // the launch flow that seeds it is not wired yet
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressKind {
    /// `"preparing"`, the default.
    #[default]
    Preparing,
    /// `"download-files"`.
    DownloadFiles,
    /// `"preparing-launch"`.
    PreparingLaunch,
    /// `"generate-script"`.
    GenerateScript,
    /// `"wait-for-launch"`.
    WaitForLaunch,
    /// `"game-started"`.
    GameStarted,
    /// `"error"`.
    Error,
}

impl ProgressKind {
    /// The name the `.slint` compares against.
    #[allow(dead_code)] // the launch flow that seeds it is not wired yet
    pub const fn name(self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::DownloadFiles => "download-files",
            Self::PreparingLaunch => "preparing-launch",
            Self::GenerateScript => "generate-script",
            Self::WaitForLaunch => "wait-for-launch",
            Self::GameStarted => "game-started",
            Self::Error => "error",
        }
    }

    /// The inverse of [`ProgressKind::name`].
    #[allow(dead_code)] // the launch flow that seeds it is not wired yet
    pub fn from_name(name: &str) -> Self {
        match name {
            "download-files" => Self::DownloadFiles,
            "preparing-launch" => Self::PreparingLaunch,
            "generate-script" => Self::GenerateScript,
            "wait-for-launch" => Self::WaitForLaunch,
            "game-started" => Self::GameStarted,
            "error" => Self::Error,
            _ => Self::Preparing,
        }
    }
}

/// `LaunchState`, as a value: what the launch flow seeds when it opens the screen.
#[derive(Debug, Clone, Default)]
pub struct LaunchData {
    /// `has-instance`: without it the screen is empty.
    pub has_instance: bool,
    /// `instance-name`.
    pub instance_name: String,
    /// `minecraft-version`.
    pub minecraft_version: String,
    /// `has-loader`.
    pub has_loader: bool,
    /// `loader-type`.
    pub loader_type: String,
    /// `loader-version`.
    pub loader_version: String,
    /// `account-avatar`.
    pub account_avatar: Option<iced::widget::image::Handle>,
    /// `account-kind`.
    pub account_kind: String,
    /// `profile-name`.
    pub profile_name: String,
    /// `error`.
    pub error: bool,
    /// `progress-kind`.
    pub progress_kind: ProgressKind,
    /// `progress-current`.
    pub progress_current: String,
    /// `progress-total`.
    pub progress_total: String,
    /// `error-message`.
    pub error_message: String,
    /// `progress-loading`.
    pub progress_loading: bool,
    /// `progress-value`.
    pub progress_value: f32,
    /// `progress-max`.
    pub progress_max: f32,
}

impl LaunchData {
    /// `LaunchState.description()`: the line over the progress bar, or the error
    /// in its place.
    pub fn description(&self) -> Cow<'_, str> {
        match self.progress_kind {
            ProgressKind::DownloadFiles => Cow::Owned(crate::iced_frontend::i18n::tr_args(
                "LaunchView",
                "Downloading game files {} / {}",
                &[&self.progress_current, &self.progress_total],
            )),
            ProgressKind::PreparingLaunch => {
                Cow::Borrowed(tr("LaunchView", tr("LaunchView", "Preparing to launch")))
            }
            ProgressKind::GenerateScript => Cow::Borrowed(tr(
                "LaunchView",
                tr("LaunchView", "Generating launch script"),
            )),
            ProgressKind::WaitForLaunch => Cow::Borrowed(tr(
                "LaunchView",
                tr("LaunchView", "Waiting for game process to start"),
            )),
            ProgressKind::GameStarted => {
                Cow::Borrowed(tr("LaunchView", tr("LaunchView", "Game started")))
            }
            ProgressKind::Error => Cow::Owned(
                crate::iced_frontend::i18n::tr("LaunchView", "Error: {}")
                    .replace("{}", &self.error_message),
            ),
            ProgressKind::Preparing => Cow::Borrowed(tr("LaunchView", "Preparing")),
        }
    }
}

/// The launch screen.
pub struct LaunchScreen {
    /// `LaunchState`.
    data: LaunchData,
    /// The entrance the caller may replay; the screen draws its end state.
    #[allow(dead_code)] // the launch flow that replays it is not wired yet
    intro: Intro,
    /// `Navigation.previous-screen == "game"`, which picks beat one's start.
    #[allow(dead_code)] // the launch flow that replays it is not wired yet
    from_game: bool,
}

impl LaunchScreen {
    /// The screen at its defaults: no instance, and the intro at rest.
    pub fn new(_shared: &Shared) -> Self {
        Self {
            data: LaunchData::default(),
            intro: Intro::default(),
            from_game: false,
        }
    }

    /// `LaunchState`, seeded when the launch flow opens the screen.
    #[allow(dead_code)] // the launch flow that seeds it is not wired yet
    pub fn data(mut self, data: LaunchData) -> Self {
        self.data = data;
        self
    }

    /// The entrance stage, for a caller that replays it.
    #[allow(dead_code)] // the launch flow that seeds it is not wired yet
    pub fn intro(mut self, intro: Intro) -> Self {
        self.intro = intro;
        self
    }

    /// `Navigation.previous-screen == "game"`: the hero flies in from the account
    /// chip rather than growing at the centre.
    #[allow(dead_code)] // the launch flow that seeds it is not wired yet
    pub fn hero_from_chip(mut self, from_game: bool) -> Self {
        self.from_game = from_game;
        self
    }

    pub fn update(&mut self, message: Message, _shared: &mut Shared) -> Task<AppMessage> {
        match message {
            // `LaunchState.cancel()`: the launch flow owns what cancelling means,
            // so the screen only publishes the press.
            Message::Cancel => Task::done(AppMessage::Launch(Message::Cancel)),
        }
    }

    pub fn view<'v>(&'v self, shared: &'v Shared) -> Element<'v, AppMessage> {
        let tokens = shared.tokens;
        // The flow's projection, refreshed by the shell once per update.
        let data = &shared.launch;

        if !data.has_instance {
            return container(Space::new())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| tokens.container(ContainerClass::Transparent))
                .into();
        }

        let body = column![
            self.avatar(tokens, data),
            Space::new().height(Length::Fixed(NAME_GAP)),
            self.name(tokens, data),
            Space::new().height(Length::Fixed(INFO_GAP)),
            self.info(tokens, data),
            Space::new().height(Length::Fixed(PROGRESS_GAP)),
            self.progress(tokens, data),
            Space::new().height(Length::Fixed(LOGIN_GAP)),
            self.account(tokens, data),
            Space::new().height(Length::Fixed(BUTTON_GAP)),
            self.cancel(tokens, data),
        ]
        .align_x(Alignment::Center)
        .width(Length::Shrink);

        container(
            container(body)
                .width(Length::Shrink)
                .height(Length::Shrink)
                // `y: (parent.height - self.height) / 2 - 16px`.
                .padding(Padding {
                    top: 0.0,
                    bottom: COLUMN_RISE * 2.0,
                    left: 0.0,
                    right: 0.0,
                }),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_| tokens.container(ContainerClass::Transparent))
        .into()
    }

    /// The 52px empty slot the hero lands in, with the 48px avatar already at
    /// rest inside it.
    fn avatar<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        let avatar: Element<'_, AppMessage> = AccountAvatar::new(tokens)
            .size(HERO_SIZE)
            .skin(data.account_avatar.clone())
            .kind(&data.account_kind)
            .view()
            .map(AppMessage::Launch);

        container(avatar)
            .width(Length::Fixed(AVATAR_SLOT))
            .height(Length::Fixed(AVATAR_SLOT))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }

    /// `instance-name` at 32px.
    fn name<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        container(
            text(data.instance_name.clone())
                .size(NAME_SIZE)
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, TEXT_ALPHA))
                .align_y(Vertical::Center),
        )
        .height(Length::Fixed(NAME_BOX))
        .into()
    }

    /// `Minecraft {version}` and, with a loader, `{type} {version}` 16px apart.
    fn info<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        let faded = with_alpha(tokens.default_text_color, TEXT_ALPHA);

        let mut info = row![]
            .spacing(INFO_SPACING)
            .align_y(Vertical::Center)
            .height(Length::Fixed(INFO_BOX));

        info = info.push(
            text(format!("Minecraft {}", data.minecraft_version))
                .size(INFO_SIZE)
                .font(tokens.body_font())
                .color(faded)
                .align_y(Vertical::Center),
        );

        if data.has_loader {
            info = info.push(
                text(format!("{} {}", data.loader_type, data.loader_version))
                    .size(INFO_SIZE)
                    .font(tokens.body_font())
                    .color(faded)
                    .align_y(Vertical::Center),
            );
        }

        info.into()
    }

    /// The 340px panel: the description, and the bar under it unless the launch
    /// failed.
    fn progress<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        let description_color = if data.error {
            tokens.red
        } else {
            with_alpha(tokens.default_text_color, TEXT_ALPHA)
        };

        let mut lines = column![]
            .spacing(DESCRIPTION_GAP)
            .align_x(Alignment::Center)
            .width(Length::Fill);

        lines = lines.push(
            container(
                text(data.description().into_owned())
                    .size(DESCRIPTION_SIZE)
                    .font(tokens.body_font())
                    .color(description_color)
                    .wrapping(iced::advanced::text::Wrapping::None),
            )
            .width(Length::Fill)
            .height(Length::Fixed(DESCRIPTION_BOX))
            .center_x(Length::Fill)
            .center_y(Length::Fill),
        );

        if !data.error {
            lines = lines.push(
                Element::from(
                    Progress::new(tokens)
                        .loading(data.progress_loading)
                        .value(data.progress_value)
                        .max(data.progress_max),
                )
                .map(AppMessage::Launch),
            );
        }

        container(lines)
            .width(Length::Fixed(PROGRESS_WIDTH))
            .height(Length::Fixed(if data.error {
                PROGRESS_ERROR_HEIGHT
            } else {
                PROGRESS_HEIGHT
            }))
            .padding(Padding {
                top: PROGRESS_PADDING_Y,
                bottom: PROGRESS_PADDING_Y,
                left: PROGRESS_PADDING_X,
                right: PROGRESS_PADDING_X,
            })
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(move |_| container::Style {
                background: Some(with_alpha(tokens.overlay_2, PROGRESS_ALPHA).into()),
                border: Border {
                    color: if data.error {
                        tokens.red
                    } else {
                        Color::TRANSPARENT
                    },
                    width: if data.error {
                        PROGRESS_ERROR_BORDER
                    } else {
                        0.0
                    },
                    radius: iced::border::Radius::new(PROGRESS_RADIUS),
                },
                ..container::Style::default()
            })
            .into()
    }

    /// The two right-aligned labels and their values.
    fn account<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        let label_color = with_alpha(tokens.default_text_color, TEXT_ALPHA);
        let label_alpha = with_alpha(tokens.default_text_color, TEXT_ALPHA * LOGIN_LABEL_ALPHA);

        let cell = |text_value: String, color: Color, width: Option<f32>| {
            let mut cell = container(
                text(text_value)
                    .size(LOGIN_LABEL_SIZE)
                    .font(tokens.body_font())
                    .color(color),
            )
            .height(Length::Fixed(LOGIN_LABEL_BOX))
            .align_y(Vertical::Center);

            if let Some(width) = width {
                cell = cell.width(Length::Fixed(width));
            }

            cell
        };

        // The `.slint` sizes the grid to its widest row and right-aligns the
        // labels; a `row` cannot stretch a cell to the column's width, so both
        // labels take the wider one's width.
        let label_width = LOGIN_LABEL_SIZE * 10.0;

        let grid = column![
            row![
                container(cell(
                    tr("LaunchView", tr("LaunchView", "Auth service")).to_owned(),
                    label_alpha,
                    Some(label_width),
                ))
                .align_x(Alignment::End)
                .width(Length::Fixed(label_width)),
                Space::new().width(Length::Fixed(LOGIN_SPACING_X)),
                cell(data.account_kind.clone(), label_color, None),
            ]
            .align_y(Vertical::Center),
            Space::new().height(Length::Fixed(LOGIN_SPACING_Y)),
            row![
                container(cell(
                    tr("LaunchView", tr("LaunchView", "Profile name")).to_owned(),
                    label_alpha,
                    Some(label_width),
                ))
                .align_x(Alignment::End)
                .width(Length::Fixed(label_width)),
                Space::new().width(Length::Fixed(LOGIN_SPACING_X)),
                cell(data.profile_name.clone(), label_color, None),
            ]
            .align_y(Vertical::Center),
        ]
        .align_x(Alignment::Start)
        .width(Length::Shrink);

        grid.into()
    }

    /// The 240x30 cancel button: a `red` border on `surface-0`, filled with `red`
    /// while hovered.
    fn cancel<'d>(&'d self, tokens: Tokens, _data: &'d LaunchData) -> Element<'d, AppMessage> {
        let label = text(tr("LaunchView", "Cancel launch"))
            .size(BUTTON_LABEL_SIZE)
            .font(tokens.body_font())
            .color(tokens.red);

        let button = PointerFill::new(
            container(label)
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .size(BUTTON_WIDTH, BUTTON_HEIGHT)
        .rest(tokens.surface_0)
        .hover(tokens.red)
        .press(tokens.red)
        .border(Border {
            color: tokens.red,
            width: 1.0,
            radius: iced::border::Radius::new(BUTTON_RADIUS),
        })
        .on_press(Message::Cancel);

        Element::new(button).map(AppMessage::Launch)
    }
}

/// `Theme.<color>.with-alpha(α)`.
fn with_alpha(color: Color, alpha: f32) -> Color {
    Color {
        a: color.a * alpha,
        ..color
    }
}

#[cfg(test)]
mod tests {
    use super::{LaunchData, ProgressKind};

    #[test]
    fn every_progress_kind_round_trips_through_its_name() {
        for kind in [
            ProgressKind::Preparing,
            ProgressKind::DownloadFiles,
            ProgressKind::PreparingLaunch,
            ProgressKind::GenerateScript,
            ProgressKind::WaitForLaunch,
            ProgressKind::GameStarted,
            ProgressKind::Error,
        ] {
            assert_eq!(ProgressKind::from_name(kind.name()), kind);
        }
    }

    #[test]
    fn the_description_names_the_kind_and_its_numbers() {
        let data = LaunchData {
            progress_kind: ProgressKind::DownloadFiles,
            progress_current: "3".to_owned(),
            progress_total: "9".to_owned(),
            ..LaunchData::default()
        };
        assert_eq!(data.description(), "Downloading game files 3 / 9");
    }

    #[test]
    fn the_error_kind_prints_the_message_beside_the_screen_s_word() {
        let data = LaunchData {
            progress_kind: ProgressKind::Error,
            error_message: "no Java runtime".to_owned(),
            ..LaunchData::default()
        };
        assert_eq!(data.description(), "Error: no Java runtime");
    }

    #[test]
    fn the_default_kind_says_preparing() {
        assert_eq!(LaunchData::default().description(), "Preparing");
    }
}
