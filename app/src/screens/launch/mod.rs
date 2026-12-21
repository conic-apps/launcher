// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `screens/launch-screen.slint`: the launch in progress — avatar, instance name
//! and version, the progress panel, the account summary and a cancel button, in
//! a centred column.
//!
//! The entrance is two beats: the avatar appears at the centre of the screen with
//! a fade and an `EaseOutBack` scale, then after 470ms rises into the column's
//! 52px slot while the other blocks fade in and rise or sink from their 24px
//! offsets. The `.slint` flew the avatar in from the title bar when the launch
//! came from the game screen; that leg is gone.
//!
//! `LaunchState.description()` is a function on a global, so the port carries it
//! as [`LaunchData::description`]: the same wording, with the substitutions the
//! `.slint` builds. The account grid measures its labels, the progress panel
//! eases its height between 58px and 50px, and the cancel button owns its
//! entrance, its 200ms hover/press transition and its hit target.

use std::borrow::Cow;
use std::time::Duration;

use crate::graphics::widgets::{AccountAvatar, Progress};
use crate::graphics::{ContainerClass, Tokens};

pub mod controller;

mod account_grid;
mod cancel_button;
mod progress_panel;

use account_grid::AccountGrid;
use cancel_button::CancelButton;
use progress_panel::{PROGRESS_ERROR_HEIGHT, PROGRESS_HEIGHT, ProgressPanel};

use iced::alignment::Vertical;
use iced::animation::Easing;
use iced::widget::{Animate, Space, column, container, row, text};
use iced::{Alignment, Color, Element, Length, Padding, Task};

use crate::shared::Shared;
use crate::shell::Message as AppMessage;

/// The avatar slot the hero lands in.
const AVATAR_SLOT: f32 = 52.0;
/// The avatar's `size` once beat one is over.
const HERO_SIZE: f32 = 48.0;
/// The scale beat one starts from: Slint grew the avatar from 8px to 48px.
const HERO_START_SCALE: f32 = 8.0 / HERO_SIZE;
/// Beat one's duration, chosen for `EaseOutBack` to read as a pop rather than a
/// snap.
const BEAT_ONE_DURATION: Duration = Duration::from_millis(350);
/// Beat two starts 470ms after the screen opens, leaving the avatar a short hold
/// after beat one before it rises.
pub(super) const BEAT_TWO_DELAY: Duration = Duration::from_millis(470);
/// Both the hero's rise and the other blocks' entrance take 300ms.
pub(super) const BEAT_TWO_DURATION: Duration = Duration::from_millis(300);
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

/// The progress panel's 14px description with a 10px gap under it.
const DESCRIPTION_SIZE: f32 = 14.0;
const DESCRIPTION_BOX: f32 = 14.0;
const DESCRIPTION_GAP: f32 = 10.0;

/// The account grid's rows are 13px tall and 6px apart; the labels and their
/// values are 12px apart horizontally.
const LOGIN_LABEL_BOX: f32 = 13.0;
const LOGIN_SPACING_Y: f32 = 6.0;
const LOGIN_HEIGHT: f32 = LOGIN_LABEL_BOX * 2.0 + LOGIN_SPACING_Y;

/// The cancel button's 30px box, used to offset the avatar from the screen
/// centre before beat two.
const BUTTON_HEIGHT: f32 = 30.0;

/// The other blocks rise from below the column; the summary and cancel button
/// sink from above.
const ENTRY_RISE: f32 = 24.0;
pub(super) const ENTRY_SINK: f32 = -24.0;

/// `cubic-bezier(0.165, 0.84, 0.44, 1)`, beat two's curve.
pub(super) fn entry_curve(x: f32) -> f32 {
    crate::graphics::motion::cubic_bezier(0.165, 0.84, 0.44, 1.0, x)
}

const ENTRY_EASING: Easing = Easing::Custom(entry_curve);

/// The launch's messages.
#[derive(Debug, Clone)]
pub enum Message {
    /// `LaunchState.cancel()`.
    Cancel,
}

/// `LaunchState.progress-kind`, which selects the description's wording.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressKind {
    /// `"waiting-tasks"`: the task centre is busy and the launch is waiting for
    /// the exclusive lane.
    WaitingTasks,
    /// `"preparing"`, the default.
    #[default]
    Preparing,
    /// `"refresh-account"`.
    RefreshAccount,
    /// `"verify-files"`.
    VerifyFiles,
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
    #[allow(dead_code)]
    pub const fn name(self) -> &'static str {
        match self {
            Self::WaitingTasks => "waiting-tasks",
            Self::Preparing => "preparing",
            Self::RefreshAccount => "refresh-account",
            Self::VerifyFiles => "verify-files",
            Self::DownloadFiles => "download-files",
            Self::PreparingLaunch => "preparing-launch",
            Self::GenerateScript => "generate-script",
            Self::WaitForLaunch => "wait-for-launch",
            Self::GameStarted => "game-started",
            Self::Error => "error",
        }
    }

    /// The inverse of [`ProgressKind::name`]; an unknown stage falls back to
    /// `Preparing`, as the `.slint`'s `description()` does.
    pub fn from_name(name: &str) -> Self {
        match name {
            "waiting-tasks" => Self::WaitingTasks,
            "refresh-account" => Self::RefreshAccount,
            "verify-files" => Self::VerifyFiles,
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
    /// `has-account`: without it the avatar draws the logged-out ring.
    pub has_account: bool,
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
            ProgressKind::WaitingTasks => {
                Cow::Borrowed(crate::i18n::launch::launch_view::waiting_for_other_tasks_to_finish())
            }
            ProgressKind::RefreshAccount => {
                Cow::Borrowed(crate::i18n::launch::launch_view::refreshing_account())
            }
            ProgressKind::VerifyFiles => {
                Cow::Borrowed(crate::i18n::launch::launch_view::verifying_game_files())
            }
            ProgressKind::DownloadFiles => Cow::Owned(crate::i18n::fill(
                crate::i18n::launch::launch_view::downloading_game_files(),
                &[&self.progress_current, &self.progress_total],
            )),
            ProgressKind::PreparingLaunch => {
                Cow::Borrowed(crate::i18n::launch::launch_view::preparing_to_launch())
            }
            ProgressKind::GenerateScript => {
                Cow::Borrowed(crate::i18n::launch::launch_view::generating_launch_script())
            }
            ProgressKind::WaitForLaunch => {
                Cow::Borrowed(crate::i18n::launch::launch_view::waiting_for_game_process_to_start())
            }
            ProgressKind::GameStarted => {
                Cow::Borrowed(crate::i18n::launch::launch_view::game_started())
            }
            ProgressKind::Error => Cow::Owned(
                crate::i18n::launch::launch_view::error().replace("{}", &self.error_message),
            ),
            ProgressKind::Preparing => Cow::Borrowed(crate::i18n::launch::launch_view::preparing()),
        }
    }
}

/// The launch screen.
pub struct LaunchScreen;

impl LaunchScreen {
    /// The screen; it draws the flow's projection from [`Shared::launch`].
    pub fn new(_shared: &Shared) -> Self {
        Self
    }

    pub fn update(&mut self, message: Message, _shared: &mut Shared) -> Task<AppMessage> {
        match message {
            // `LaunchState.cancel()`: the launch flow owns what cancelling means,
            // so the shell maps this press to the flow's own cancel.
            Message::Cancel => Task::none(),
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
            self.avatar(tokens, data, avatar_center_offset(data)),
            Space::new().height(Length::Fixed(NAME_GAP)),
            fade_in(self.name(tokens, data), ENTRY_RISE),
            Space::new().height(Length::Fixed(INFO_GAP)),
            fade_in(self.info(tokens, data), ENTRY_RISE),
            Space::new().height(Length::Fixed(PROGRESS_GAP)),
            fade_in(self.progress(tokens, data), ENTRY_RISE),
            Space::new().height(Length::Fixed(LOGIN_GAP)),
            fade_in(self.account(tokens, data), ENTRY_SINK),
            Space::new().height(Length::Fixed(BUTTON_GAP)),
            self.cancel(tokens),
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

    /// The 52px slot the hero lands in: the outer animation carries the avatar
    /// from the screen's centre to the slot while the inner one fades and scales
    /// it in at the centre.
    fn avatar<'d>(
        &'d self,
        tokens: Tokens,
        data: &'d LaunchData,
        center_offset: f32,
    ) -> Element<'d, AppMessage> {
        let avatar: Element<'d, AppMessage> = AccountAvatar::new(tokens)
            .size(HERO_SIZE)
            .skin(data.account_avatar.clone())
            .kind(&data.account_kind)
            .unlogged(!data.has_account)
            .view()
            .map(AppMessage::Launch);

        let avatar: Element<'d, AppMessage> = Animate::enter(avatar, true)
            .opacity(0.0, 1.0)
            .scale(HERO_START_SCALE, 1.0)
            .duration(BEAT_ONE_DURATION)
            .easing(Easing::EaseOutBack)
            .into();

        let slot = container(avatar)
            .width(Length::Fixed(AVATAR_SLOT))
            .height(Length::Fixed(AVATAR_SLOT))
            .align_x(Alignment::Center)
            .align_y(Vertical::Center);

        // Opacity is pinned so the outer animation only carries the delayed
        // translation; the inner animation owns the fade.
        Animate::enter(slot, true)
            .opacity(1.0, 1.0)
            .translate((0.0, center_offset), (0.0, 0.0))
            .delay(BEAT_TWO_DELAY)
            .duration(BEAT_TWO_DURATION)
            .easing(ENTRY_EASING)
            .into()
    }

    /// `instance-name` at 32px.
    fn name<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        container(
            text(data.instance_name.clone())
                .size(NAME_SIZE)
                .font(tokens.body_font())
                .color(with_alpha(tokens.default_text_color, TEXT_ALPHA))
                .line_height(1.0)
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
                .line_height(1.0)
                .align_y(Vertical::Center),
        );

        if data.has_loader {
            info = info.push(
                text(format!("{} {}", data.loader_type, data.loader_version))
                    .size(INFO_SIZE)
                    .font(tokens.body_font())
                    .color(faded)
                    .line_height(1.0)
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
                    .line_height(1.0)
                    .wrapping(iced::advanced::text::Wrapping::None),
            )
            .width(Length::Fill)
            .height(Length::Fixed(DESCRIPTION_BOX))
            .align_x(Alignment::Center)
            .align_y(Vertical::Center),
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

        let panel: Element<'d, AppMessage> = ProgressPanel::new(tokens, data.error, lines).into();
        panel
    }

    /// The two right-aligned labels and their values.
    fn account<'d>(&'d self, tokens: Tokens, data: &'d LaunchData) -> Element<'d, AppMessage> {
        let grid: Element<'d, AppMessage> = AccountGrid::new(
            tokens,
            crate::i18n::launch::launch_view::auth_service().to_owned(),
            data.account_kind.clone(),
            crate::i18n::launch::launch_view::profile_name().to_owned(),
            data.profile_name.clone(),
        )
        .into();
        grid
    }

    /// The 240x30 cancel button: a `red` border on `surface-0`, filled with `red`
    /// while hovered and scaled to 98% while pressed.
    fn cancel<'d>(&'d self, tokens: Tokens) -> Element<'d, AppMessage> {
        let button: Element<'d, Message> = CancelButton::new(
            tokens,
            crate::i18n::launch::launch_view::cancel_launch(),
            Message::Cancel,
        )
        .into();
        button.map(AppMessage::Launch)
    }
}

/// The fade and 24px slide the column's blocks enter with, 470ms after mount.
fn fade_in<'a>(content: Element<'a, AppMessage>, offset: f32) -> Element<'a, AppMessage> {
    Animate::enter(content, true)
        .opacity(0.0, 1.0)
        .offset(0.0, offset)
        .delay(BEAT_TWO_DELAY)
        .duration(BEAT_TWO_DURATION)
        .easing(ENTRY_EASING)
        .into()
}

/// How far below the screen's centre the avatar slot's centre sits, so beat two
/// can move the hero from the centre into the slot.
fn avatar_center_offset(data: &LaunchData) -> f32 {
    let panel = if data.error {
        PROGRESS_ERROR_HEIGHT
    } else {
        PROGRESS_HEIGHT
    };
    let body_height = AVATAR_SLOT
        + NAME_GAP
        + NAME_BOX
        + INFO_GAP
        + INFO_BOX
        + PROGRESS_GAP
        + panel
        + LOGIN_GAP
        + LOGIN_HEIGHT
        + BUTTON_GAP
        + BUTTON_HEIGHT;

    body_height / 2.0 + COLUMN_RISE - AVATAR_SLOT / 2.0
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
    use super::{LaunchData, ProgressKind, avatar_center_offset};

    #[test]
    fn every_progress_kind_round_trips_through_its_name() {
        for kind in [
            ProgressKind::WaitingTasks,
            ProgressKind::Preparing,
            ProgressKind::RefreshAccount,
            ProgressKind::VerifyFiles,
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
    fn the_new_stages_have_their_own_description() {
        let described = |kind| {
            LaunchData {
                progress_kind: kind,
                ..LaunchData::default()
            }
            .description()
            .into_owned()
        };

        assert_eq!(
            described(ProgressKind::WaitingTasks),
            "Waiting for other tasks to finish"
        );
        assert_eq!(
            described(ProgressKind::RefreshAccount),
            "Refreshing account"
        );
        assert_eq!(described(ProgressKind::VerifyFiles), "Verifying game files");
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

    #[test]
    fn the_avatar_starts_above_its_slot_centre() {
        // Body heights 344px and 336px put the slot centre 162px and 158px above
        // the screen's centre.
        assert_eq!(avatar_center_offset(&LaunchData::default()), 162.0);
        assert_eq!(
            avatar_center_offset(&LaunchData {
                error: true,
                ..LaunchData::default()
            }),
            158.0
        );
    }
}
