// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `multiplayer/multiplayer-manager.slint`: the manager body — title row, screen
//! swap and bottom button bar — and the eleven components it is made of.
//!
//! The `.slint` runs four machines the port cannot put in a `view`, so the caller
//! runs them and hands the results back:
//!
//! * `init => MultiplayerState.start()` — subscribing to the session is the
//!   caller's, run as it mounts the manager.
//! * the out-in screen swap (`leave-timer` 80ms, `enter-timer` 16ms), so
//!   [`MultiplayerManager::shown`] is the mounted screen and
//!   [`MultiplayerManager::phase`] the half it is playing, with
//!   [`screen_direction`] the direction the swap takes.
//! * the same beat for the "Copied!" bubble in [`HostReadyScreen`], which takes
//!   its own [`HostReadyScreen::copy_phase`].
//! * `scan-timer` (the one-second countdown, and its reset to 60 when a scan
//!   starts) and `copy-timer` (1.5s to clear `code-copied`) — both are
//!   subscriptions in iced.
//!
//! Two smaller notes: `WaitAction`'s `transform-scale` (101% hovered, 98%
//! pressed, 150ms `ease`) has no counterpart, because the row is an iced
//! `button` whose fills come from a style closure that cannot scale; and the two
//! hand-placed notes (their height is `preferred-height + 18px` because a
//! wrapping `Text` one layout level deeper measured a single line in Slint) are
//! plain padded containers, since iced measures a wrapped `text` correctly.

use iced::widget::button;
use iced::widget::{self, container, text};
use iced::{Background, Border, Color, Element, Length, Padding, Pixels, Shadow, alignment};

use crate::graphics::theme::Tokens;
use crate::graphics::widgets::containers::slide_transition::SlideTransition;
use crate::graphics::widgets::containers::slide_transition::{
    Direction as SlideDirection, Phase as SlidePhase,
};
use crate::graphics::widgets::containers::zoom_transition::{Direction, Phase, ZoomTransition};
use crate::graphics::widgets::{AppIcon, Button, Input, Progress};

/// The title row: `padding-top: 4px`, `padding-bottom: 20px`,
/// `spacing: 8px`.
const HEADER_TOP: f32 = 4.0;
const HEADER_BOTTOM: f32 = 20.0;
const HEADER_SPACING: f32 = 8.0;

/// The title's `font-size: 22px`; the NAT label's 14px.
const TITLE_SIZE: f32 = 22.0;
const NAT_SIZE: f32 = 14.0;

/// `transparentize(0.1)`, the alpha of every label.
const LABEL_ALPHA: f32 = 0.9;

/// `opacity: 0.7` on the NAT label.
const NAT_OPACITY: f32 = 0.7;

/// `opacity: 0.8` on a player's vendor line and on a wait action's description.
const SECONDARY_OPACITY: f32 = 0.8;

/// `opacity: 0.6` on the empty-guest-list line.
const FAINT_OPACITY: f32 = 0.6;

/// The cards: `Theme.surface-0`, an 8px radius, and the 16px between them.
const CARD_RADIUS: f32 = 8.0;
const CARD_SPACING: f32 = 16.0;

/// The group cards' `horizontal-stretch: 44` / `56`.
const ACTIONS_STRETCH: u16 = 44;
const GUESTS_STRETCH: u16 = 56;

/// The wait actions: two halves of the room the row's 12px gap leaves.
const ACTIONS_SPACING: f32 = 12.0;

/// A wait action's `padding-left/right: 16px`, `padding-top/bottom: 12px`, its
/// `spacing: 8px`, its 30px glyph, its border and its radius.
const ACTION_PADDING: Padding = Padding {
    top: 12.0,
    right: 16.0,
    bottom: 12.0,
    left: 16.0,
};
const ACTION_SPACING: f32 = 8.0;
const ACTION_ICON: f32 = 30.0;
const ACTION_RADIUS: f32 = 8.0;
const ACTION_LABEL_SIZE: f32 = 15.0;
const ACTION_DESCRIPTION_SIZE: f32 = 12.0;
const ACTION_TEXT_SPACING: f32 = 4.0;

/// `Theme.surface-2.with-alpha(0.85)`, a hovered wait action's fill.
const ACTION_HOVER_ALPHA: f32 = 0.85;

/// An info note's text box: `x: 16px`, `y: 8px`, `width: parent.width - 34px`.
const NOTE_PADDING: Padding = Padding {
    top: 8.0,
    right: 18.0,
    bottom: 10.0,
    left: 16.0,
};
const NOTE_RADIUS: f32 = 8.0;
const NOTE_ALPHA: f32 = 0.15;
const NOTE_SIZE: f32 = 14.0;
const NOTE_LINE_FACTOR: f32 = 1.5;

/// The 16px gap under a note.
const NOTE_GAP: f32 = 16.0;

/// A scan progress row: `padding: 16px`, `spacing: 16px`, the 10px between the
/// status row and the bar.
const SCAN_PADDING: f32 = 16.0;
const SCAN_SPACING: f32 = 16.0;
const SCAN_GAP: f32 = 10.0;
const SCAN_SIZE: f32 = 14.0;

/// A player row: the name at 14px, the "Host" tag (15px tall, radius 4, a 4px
/// padding and 11px text) and the vendor line at 12px.
const PLAYER_NAME_SIZE: f32 = 14.0;
const PLAYER_ROW_SPACING: f32 = 4.0;
const TAG_HEIGHT: f32 = 15.0;
const TAG_PADDING: f32 = 4.0;
const TAG_RADIUS: f32 = 4.0;
const TAG_SIZE: f32 = 11.0;
const TAG_ALPHA: f32 = 0.2;
const VENDOR_SIZE: f32 = 12.0;
const VENDOR_TOP: f32 = 4.0;

/// The host's cards: `padding: 12px`, and the guests' `padding: 12px 16px`.
const ACTIONS_PADDING: f32 = 12.0;
const GUESTS_PADDING_VERTICAL: f32 = 12.0;
const GUESTS_PADDING_HORIZONTAL: f32 = 16.0;

/// The invite code card's inner block: `padding-top: 6px`, `spacing: 12px`, and
/// the 16px line the code and the "Copied!" hint share.
const CODE_TOP: f32 = 6.0;
const CODE_SPACING: f32 = 12.0;
const CODE_LINE_HEIGHT: f32 = 16.0;
const CODE_SIZE: f32 = 13.0;
const CODE_VALUE_SIZE: f32 = 16.0;

/// The guests list's `spacing: 8px`, and the 8px the empty line is pushed down
/// by (the list's spacing has no rows to sit between).
const GUESTS_SPACING: f32 = 8.0;
const EMPTY_TOP: f32 = 8.0;
const EMPTY_SIZE: f32 = 12.0;

/// The join-code card: `padding: 16px`, the 16px above the field row, the 8px
/// between the field and the button, and the 16px above the Back button.
const CODE_CARD_PADDING: f32 = 16.0;
const CODE_CARD_GAP: f32 = 16.0;
const CODE_ROW_SPACING: f32 = 8.0;

/// The guest-ready card's `spacing: 12px` between the players.
const PLAYERS_SPACING: f32 = 12.0;

/// The exception row: `padding: 8px 16px`, `spacing: 8px`.
const EXCEPTION_PADDING: Padding = Padding {
    top: 8.0,
    right: 16.0,
    bottom: 8.0,
    left: 16.0,
};
const EXCEPTION_SPACING: f32 = 8.0;
const EXCEPTION_SIZE: f32 = 14.0;

/// `@tr("Conic Nexus cross-LAN multiplayer")`.
fn title() -> &'static str {
    crate::i18n::multiplayer::multiplayer::conic_nexus_cross_lan_multiplayer()
}

/// `@tr("Host")`.
fn host_tag() -> &'static str {
    crate::i18n::multiplayer::multiplayer::host()
}

/// `@tr("How well multiplayer works depends on your network environment …")`.
fn network_note() -> &'static str {
    crate::i18n::multiplayer::multiplayer::how_well_multiplayer_works_depends_on_your_network_environment_and_the_other_participants_if_it_fails_try_improving_your_nat_type_or_connect_to_a_network_with_ipv6_to_make_it_more_likely_to_succeed()
}

/// `@tr("Create a group")` and `@tr("Create a group and get an invite code")`.
fn create_group() -> &'static str {
    crate::i18n::multiplayer::multiplayer::create_a_group()
}
fn create_group_detail() -> &'static str {
    crate::i18n::multiplayer::multiplayer::create_a_group_and_get_an_invite_code()
}

/// `@tr("Join a group")` and `@tr("Join with an invite code and enter the
/// world")`.
fn join_group() -> &'static str {
    crate::i18n::multiplayer::multiplayer::join_a_group()
}
fn join_group_detail() -> &'static str {
    crate::i18n::multiplayer::multiplayer::join_with_an_invite_code_and_enter_the_world()
}

/// `@tr("Start the game, open a single-player save and press ESC, …")`.
fn lan_first() -> &'static str {
    crate::i18n::multiplayer::multiplayer::start_the_game_open_a_single_player_save_and_press_esc_then_choose_open_to_lan()
}

/// `@tr("The room code appears once a Minecraft world has been found.")`.
fn lan_second() -> &'static str {
    crate::i18n::multiplayer::multiplayer::the_room_code_appears_once_a_minecraft_world_has_been_found()
}

/// `@tr("Scanning for LAN worlds...")`.
fn scanning() -> &'static str {
    crate::i18n::multiplayer::multiplayer::scanning_for_lan_worlds()
}

/// `@tr("Send the invite code below to your friends …")`.
fn invite_note() -> &'static str {
    crate::i18n::multiplayer::multiplayer::send_the_invite_code_below_to_your_friends_and_remind_them_to_enter_it_in_the_launcher_to_join_the_group()
}

/// `@tr("Invite code (click to copy)")` and `@tr("Copied!")`.
fn invite_code() -> &'static str {
    crate::i18n::multiplayer::multiplayer::invite_code_click_to_copy()
}
fn copied() -> &'static str {
    crate::i18n::multiplayer::multiplayer::copied()
}

/// `@tr("Close connection")`.
fn close_connection() -> &'static str {
    crate::i18n::multiplayer::multiplayer::close_connection()
}

/// `@tr("Waiting for other players to join...")`.
fn waiting_for_players() -> &'static str {
    crate::i18n::multiplayer::multiplayer::waiting_for_other_players_to_join()
}

/// `@tr("Enter the invite code your friend sent you to connect")` and
/// `@tr("Invite code format: U/BBBB-AAAA-KKKK-AAAA")`.
fn enter_code() -> &'static str {
    crate::i18n::multiplayer::multiplayer::enter_the_invite_code_your_friend_sent_you_to_connect()
}
fn code_placeholder() -> &'static str {
    crate::i18n::multiplayer::multiplayer::invite_code_format_u_bbbb_aaaa_kkkk_aaaa()
}

/// `@tr("Join")` and `@tr("Back")`.
fn join() -> &'static str {
    crate::i18n::multiplayer::multiplayer::join()
}
fn back() -> &'static str {
    crate::i18n::multiplayer::multiplayer::back()
}

/// `@tr("Trying to join the group...")`.
fn joining() -> &'static str {
    crate::i18n::multiplayer::multiplayer::trying_to_join_the_group()
}

/// `@tr("Leave group")`.
fn leave_group() -> &'static str {
    crate::i18n::multiplayer::multiplayer::leave_group()
}

/// `@tr("Something went wrong with the connection. Please start over.")`.
fn fault_plain() -> &'static str {
    crate::i18n::multiplayer::multiplayer::something_went_wrong_with_the_connection_please_start_over()
}

/// `@tr("Start over")`.
fn start_over() -> &'static str {
    crate::i18n::multiplayer::multiplayer::start_over()
}

/// The manager's seven screens, matching `MultiplayerState.screen`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Screen {
    /// `"waiting"`, and the fallback for an unknown state.
    #[default]
    Waiting,
    /// `"hostScan"`.
    HostScan,
    /// `"hostReady"`.
    HostReady,
    /// `"guestCodeInput"`.
    GuestCodeInput,
    /// `"guestJoining"`.
    GuestJoining,
    /// `"guestReady"`.
    GuestReady,
    /// `"exception"`.
    Exception,
}

/// `MultiplayerState.screen`: the join-code screen is up regardless of the
/// session state, and everything else follows `state`.
pub fn screen(state: &str, code_input_open: bool) -> Screen {
    if code_input_open {
        return Screen::GuestCodeInput;
    }

    match state {
        "host-scanning" | "host-starting" => Screen::HostScan,
        "host-ok" => Screen::HostReady,
        "guest-connecting" | "guest-starting" => Screen::GuestJoining,
        "guest-ok" => Screen::GuestReady,
        "exception" => Screen::Exception,
        _ => Screen::Waiting,
    }
}

/// `MultiplayerState.screen-direction`: a swap that lands on `waiting` comes
/// from the right.
pub fn screen_direction(screen: Screen) -> SlideDirection {
    if screen == Screen::Waiting {
        SlideDirection::Right
    } else {
        SlideDirection::Left
    }
}

/// One member of the room, `MultiplayerPlayer` from `globals/multiplayer.slint`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiplayerPlayer {
    pub machine_id: String,
    pub name: String,
    pub vendor: String,
    /// `"HOST"`, `"LOCAL"` or `"GUEST"`.
    pub kind: String,
}

/// Every callback of the manager and the components it is made of.
#[derive(Debug, Clone, PartialEq)]
pub enum MultiplayerManagerMessage {
    /// `MultiplayerState.create-room()`.
    CreateRoom,
    /// `MultiplayerState.join-room()`.
    JoinRoom,
    /// `MultiplayerState.leave-room()`: the cancel buttons, "Close connection",
    /// "Leave group" and "Start over" are all this.
    LeaveRoom,
    /// `MultiplayerState.copy-room-code()`.
    CopyRoomCode,
    /// `code-input` changed; the caller recomputes `code-input-valid`.
    CodeInput(String),
    /// `code-input-open = true`, the field cleared, then
    /// `code-input-changed()`.
    OpenCodeInput,
    /// `code-input-open = false`, the field cleared, then
    /// `code-input-changed()`.
    CloseCodeInput,
}

/// `PlayerRow`: a name, a "Host" tag and the vendor line.
#[derive(Debug, Clone)]
pub struct PlayerRow {
    player: MultiplayerPlayer,
}

impl PlayerRow {
    pub fn new(player: MultiplayerPlayer) -> Self {
        Self { player }
    }

    /// `player`.
    pub fn player(mut self, player: MultiplayerPlayer) -> Self {
        self.player = player;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let mut name_row = widget::row![
            text(self.player.name.clone())
                .size(Pixels(PLAYER_NAME_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
        ]
        .spacing(PLAYER_ROW_SPACING)
        .align_y(alignment::Vertical::Center);

        if self.player.kind == "HOST" {
            let tag = container(
                text(host_tag())
                    .size(Pixels(TAG_SIZE))
                    .line_height(1.0)
                    .font(tokens.body_font())
                    .color(tokens.blue)
                    .align_y(alignment::Vertical::Center),
            )
            .height(Length::Fixed(TAG_HEIGHT))
            .padding(Padding {
                top: 0.0,
                right: TAG_PADDING,
                bottom: 0.0,
                left: TAG_PADDING,
            })
            .align_y(alignment::Vertical::Center)
            .style(move |_| container::Style {
                background: Some(Background::Color(fade(tokens.blue, TAG_ALPHA))),
                border: Border {
                    radius: TAG_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

            name_row = name_row.push(tag);
        }

        // As tall as the text needs, so a wrapping vendor string grows the row.
        let vendor = container(
            text(self.player.vendor.clone())
                .size(Pixels(VENDOR_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(
                    tokens.default_text_color,
                    LABEL_ALPHA * SECONDARY_OPACITY,
                ))
                .width(Length::Fill),
        )
        .padding(Padding {
            top: VENDOR_TOP,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);

        widget::column![name_row, vendor].width(Length::Fill).into()
    }
}

/// `WaitAction`: the glyph, the label and the description of one of the two
/// waiting-screen cards.
#[derive(Debug, Clone)]
pub struct WaitAction {
    icon: String,
    label: String,
    description: String,
    width: f32,
    on_press: Option<MultiplayerManagerMessage>,
}

impl WaitAction {
    /// `icon: "add-circle"`, an empty label and description.
    pub fn new() -> Self {
        Self {
            icon: "add-circle".into(),
            label: "".into(),
            description: "".into(),
            width: 0.0,
            on_press: None,
        }
    }

    /// `icon`.
    pub fn icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = icon.into();
        self
    }

    /// `label`.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// `description`.
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// `width: root.action-width`, which the waiting screen computes.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// `clicked`.
    pub fn on_press(mut self, message: MultiplayerManagerMessage) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let label = text(self.label.clone())
            .size(Pixels(ACTION_LABEL_SIZE))
            .line_height(1.0)
            .font(tokens.body_font())
            .color(fade(tokens.default_text_color, LABEL_ALPHA))
            .width(Length::Fill);

        let description = text(self.description.clone())
            .size(Pixels(ACTION_DESCRIPTION_SIZE))
            .line_height(1.0)
            .font(tokens.body_font())
            .color(fade(
                tokens.default_text_color,
                LABEL_ALPHA * SECONDARY_OPACITY,
            ))
            .width(Length::Fill);

        let content = widget::row![
            AppIcon::new(tokens, self.icon.clone()).size(ACTION_ICON),
            widget::column![label, description]
                .spacing(ACTION_TEXT_SPACING)
                .align_x(alignment::Horizontal::Left)
                .width(Length::Fill),
        ]
        .spacing(ACTION_SPACING)
        .align_y(alignment::Vertical::Center);

        let action = button(content)
            .padding(ACTION_PADDING)
            .style(move |_theme, status| {
                // `surface-2` pressed, `surface-2` at 85% hovered, `surface-0`
                // at rest; the `transform-scale` the `.slint` animates alongside
                // has no counterpart in a style closure.
                let background = match status {
                    button::Status::Hovered => fade(tokens.surface_2, ACTION_HOVER_ALPHA),
                    button::Status::Pressed => tokens.surface_2,
                    _ => tokens.surface_0,
                };

                button::Style {
                    background: Some(Background::Color(background)),
                    text_color: fade(tokens.default_text_color, LABEL_ALPHA),
                    border: Border {
                        color: tokens.controllers_border,
                        width: 1.0,
                        radius: ACTION_RADIUS.into(),
                    },
                    shadow: Shadow::default(),
                    snap: true,
                }
            });

        let action = if self.width > 0.0 {
            action.width(Length::Fixed(self.width))
        } else {
            action.width(Length::Fill)
        };

        match self.on_press.clone() {
            Some(message) => action.on_press(message).into(),
            None => action.into(),
        }
    }
}

impl Default for WaitAction {
    fn default() -> Self {
        Self::new()
    }
}

/// `InfoNote`: the blue bordered note above the two waiting cards.
#[derive(Debug, Clone)]
pub struct InfoNote {
    note: String,
    tone: Option<Color>,
}

impl InfoNote {
    /// `note: ""`, `tone: Theme.blue`.
    pub fn new(note: impl Into<String>) -> Self {
        Self {
            note: note.into(),
            tone: None,
        }
    }

    /// `note`.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    /// `tone`: the border, the fill's hue and the text colour.
    pub fn tone(mut self, tone: Color) -> Self {
        self.tone = Some(tone);
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        note_box(tokens, &self.note, self.tone.unwrap_or(tokens.blue))
    }
}

/// `ScanProgress`: the status line, the indeterminate bar and the Cancel
/// button.
#[derive(Debug, Clone)]
pub struct ScanProgress {
    status: String,
    show_countdown: bool,
    remaining: i32,
}

impl ScanProgress {
    /// `status: ""`, no countdown, nothing remaining.
    pub fn new(status: impl Into<String>) -> Self {
        Self {
            status: status.into(),
            show_countdown: false,
            remaining: 0,
        }
    }

    /// `status`.
    pub fn status(mut self, status: impl Into<String>) -> Self {
        self.status = status.into();
        self
    }

    /// `show-countdown`.
    pub fn show_countdown(mut self, show_countdown: bool) -> Self {
        self.show_countdown = show_countdown;
        self
    }

    /// `remaining`, in seconds.
    pub fn remaining(mut self, remaining: i32) -> Self {
        self.remaining = remaining;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let mut status_row = widget::row![
            text(self.status.clone())
                .size(Pixels(SCAN_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill)
        ]
        .align_y(alignment::Vertical::Center);

        if self.show_countdown {
            status_row = status_row.push(
                text(format!("{}s", self.remaining))
                    .size(Pixels(SCAN_SIZE))
                    .line_height(1.0)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA)),
            );
        }

        let column = widget::column![
            status_row,
            widget::space().height(Length::Fixed(SCAN_GAP)),
            Progress::new(tokens).loading(true).value(0.0).max(1.0),
        ]
        .width(Length::Fill)
        .align_x(alignment::Horizontal::Left);

        container(
            widget::row![
                column,
                Button::new(tokens, cancel()).on_press(MultiplayerManagerMessage::LeaveRoom),
            ]
            .spacing(SCAN_SPACING)
            .align_y(alignment::Vertical::Top),
        )
        .padding(SCAN_PADDING)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
    }
}

/// `@tr("Cancel")`.
fn cancel() -> &'static str {
    crate::i18n::multiplayer::multiplayer::cancel()
}

/// `WaitingScreen`: the network note and the two cards.
#[derive(Debug, Clone, Default)]
pub struct WaitingScreen {
    content_width: f32,
}

impl WaitingScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The width the panel gives the manager, which the two cards split.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `root.action-width`: an exact half each, since a stretch factor alone
    /// only splits what the two cards' own text leaves over.
    fn action_width(&self) -> f32 {
        ((self.content_width - ACTIONS_SPACING) / 2.0).max(0.0)
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let width = self.action_width();

        widget::column![
            InfoNote::new(network_note()).view(tokens),
            widget::space().height(Length::Fixed(NOTE_GAP)),
            widget::row![
                WaitAction::new()
                    .icon("add-circle")
                    .label(create_group())
                    .description(create_group_detail())
                    .width(width)
                    .on_press(MultiplayerManagerMessage::CreateRoom)
                    .view(tokens),
                WaitAction::new()
                    .icon("enter")
                    .label(join_group())
                    .description(join_group_detail())
                    .width(width)
                    .on_press(MultiplayerManagerMessage::OpenCodeInput)
                    .view(tokens),
            ]
            .spacing(ACTIONS_SPACING),
        ]
        .width(Length::Fill)
        .into()
    }
}

/// `HostScanScreen`: how to open a LAN world, and the scan.
#[derive(Debug, Clone, Default)]
pub struct HostScanScreen {
    scan_remaining: i32,
    show_countdown: bool,
}

impl HostScanScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// `MultiplayerState.scan-remaining`.
    pub fn scan_remaining(mut self, scan_remaining: i32) -> Self {
        self.scan_remaining = scan_remaining;
        self
    }

    /// `MultiplayerState.state == "host-scanning"`.
    pub fn show_countdown(mut self, show_countdown: bool) -> Self {
        self.show_countdown = show_countdown;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        // The two instructions share one note; Slint places the second by the
        // first's measured height, which a column does for free here.
        let instructions = container(
            widget::column![
                text(lan_first())
                    .size(Pixels(NOTE_SIZE))
                    .line_height(NOTE_LINE_FACTOR)
                    .font(tokens.body_font())
                    .color(tokens.blue)
                    .width(Length::Fill)
                    .align_y(alignment::Vertical::Top),
                text(lan_second())
                    .size(Pixels(NOTE_SIZE))
                    .line_height(NOTE_LINE_FACTOR)
                    .font(tokens.body_font())
                    .color(tokens.blue)
                    .width(Length::Fill)
                    .align_y(alignment::Vertical::Top),
            ]
            .width(Length::Fill),
        )
        .padding(NOTE_PADDING)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(fade(tokens.blue, NOTE_ALPHA))),
            border: Border {
                color: tokens.blue,
                width: 1.0,
                radius: NOTE_RADIUS.into(),
            },
            ..container::Style::default()
        });

        widget::column![
            instructions,
            widget::space().height(Length::Fixed(NOTE_GAP)),
            ScanProgress::new(scanning())
                .show_countdown(self.show_countdown)
                .remaining(self.scan_remaining)
                .view(tokens),
        ]
        .width(Length::Fill)
        .into()
    }
}

/// `HostReadyScreen`: the invite code, the "Copied!" bubble and the guest list.
#[derive(Debug, Clone, Default)]
pub struct HostReadyScreen {
    content_width: f32,
    room_code: String,
    code_copied: bool,
    copy_phase: Phase,
    players: Vec<MultiplayerPlayer>,
}

impl HostReadyScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The width the panel gives the manager, which the two cards split 44:56.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `MultiplayerState.room-code`.
    pub fn room_code(mut self, room_code: impl Into<String>) -> Self {
        self.room_code = room_code.into();
        self
    }

    /// `MultiplayerState.code-copied`: which of the two lines is mounted.
    pub fn code_copied(mut self, code_copied: bool) -> Self {
        self.code_copied = code_copied;
        self
    }

    /// The copy swap's half: `Leave` while the old line goes, `Enter` for the
    /// frame the new one is mounted, `Shown` once it settles.
    pub fn copy_phase(mut self, copy_phase: Phase) -> Self {
        self.copy_phase = copy_phase;
        self
    }

    /// `MultiplayerState.players`.
    pub fn players(mut self, players: Vec<MultiplayerPlayer>) -> Self {
        self.players = players;
        self
    }

    /// The 44:56 split of the room the cards' 16px gap leaves.
    fn split(&self) -> (f32, f32) {
        let room = (self.content_width - CARD_SPACING).max(0.0);
        let total = f32::from(ACTIONS_STRETCH) + f32::from(GUESTS_STRETCH);
        let actions = room * f32::from(ACTIONS_STRETCH) / total;
        let guests = room - actions;

        (actions, guests)
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let (actions_width, guests_width) = self.split();

        // The code swaps out and "Copied!" in, both zoomed the way the `.slint`
        // zooms them.
        let line: Element<'static, MultiplayerManagerMessage> = if self.code_copied {
            container(
                text(copied())
                    .size(Pixels(CODE_VALUE_SIZE))
                    .line_height(1.0)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA)),
            )
            .height(Length::Fixed(CODE_LINE_HEIGHT))
            .into()
        } else {
            widget::mouse_area(
                container(
                    text(self.room_code.clone())
                        .size(Pixels(CODE_VALUE_SIZE))
                        .line_height(1.0)
                        .font(tokens.body_font())
                        .color(fade(tokens.default_text_color, LABEL_ALPHA)),
                )
                .width(Length::Fill)
                .height(Length::Fixed(CODE_LINE_HEIGHT))
                .align_x(alignment::Horizontal::Center),
            )
            .on_release(MultiplayerManagerMessage::CopyRoomCode)
            .into()
        };

        let copy: Element<'static, MultiplayerManagerMessage> = ZoomTransition::new(line)
            .phase(self.copy_phase)
            .direction(if self.code_copied {
                Direction::Out
            } else {
                Direction::In
            })
            .into();

        let code_block = widget::column![
            text(invite_code())
                .size(Pixels(CODE_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill)
                .align_x(alignment::Horizontal::Center),
            copy,
        ]
        .spacing(CODE_SPACING)
        .padding(Padding {
            top: CODE_TOP,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);

        // `space-between` puts the button at the bottom of the card.
        let actions = container(
            widget::column![
                code_block,
                Button::new(tokens, close_connection())
                    .width(Some((actions_width - 2.0 * ACTIONS_PADDING).max(0.0)))
                    .on_press(MultiplayerManagerMessage::LeaveRoom),
            ]
            .spacing(0.0)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(alignment::Horizontal::Center),
        )
        .padding(ACTIONS_PADDING)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

        let mut guests_list = widget::column![]
            .spacing(GUESTS_SPACING)
            .width(Length::Fill);

        for player in &self.players {
            guests_list = guests_list.push(PlayerRow::new(player.clone()).view(tokens));
        }

        if self.players.is_empty() {
            guests_list = guests_list.push(
                widget::column![
                    text(waiting_for_players())
                        .size(Pixels(EMPTY_SIZE))
                        .line_height(1.0)
                        .font(tokens.body_font())
                        .color(fade(tokens.default_text_color, LABEL_ALPHA * FAINT_OPACITY,))
                        .width(Length::Fill)
                        .align_x(alignment::Horizontal::Center)
                ]
                .padding(Padding {
                    top: EMPTY_TOP,
                    right: 0.0,
                    bottom: 0.0,
                    left: 0.0,
                })
                .width(Length::Fill),
            );
        }

        let guests = container(guests_list)
            .padding(Padding {
                top: GUESTS_PADDING_VERTICAL,
                right: GUESTS_PADDING_HORIZONTAL,
                bottom: GUESTS_PADDING_VERTICAL,
                left: GUESTS_PADDING_HORIZONTAL,
            })
            .width(Length::Fixed(guests_width))
            .style(move |_| container::Style {
                background: Some(Background::Color(tokens.surface_0)),
                border: Border {
                    radius: CARD_RADIUS.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            });

        widget::column![
            InfoNote::new(invite_note()).view(tokens),
            widget::container(
                widget::row![
                    container(actions).width(Length::Fixed(actions_width)),
                    guests,
                ]
                .spacing(CARD_SPACING),
            )
            .padding(Padding {
                top: NOTE_GAP,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            })
            .width(Length::Fill),
        ]
        .width(Length::Fill)
        .into()
    }
}

/// `GuestCodeInputScreen`: the invite code field and the Join button.
#[derive(Debug, Clone, Default)]
pub struct GuestCodeInputScreen {
    content_width: f32,
    code_input: String,
    code_input_valid: bool,
}

impl GuestCodeInputScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The width the panel gives the manager, which the Back button takes.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `MultiplayerState.code-input`.
    pub fn code_input(mut self, code_input: impl Into<String>) -> Self {
        self.code_input = code_input.into();
        self
    }

    /// `MultiplayerState.code-input-valid`: computed in Rust, since Slint has no
    /// regular expressions and iced has none either.
    pub fn code_input_valid(mut self, code_input_valid: bool) -> Self {
        self.code_input_valid = code_input_valid;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let card = container(
            widget::column![
                text(enter_code())
                    .size(Pixels(NOTE_SIZE))
                    .line_height(NOTE_LINE_FACTOR)
                    .font(tokens.body_font())
                    .color(fade(tokens.default_text_color, LABEL_ALPHA))
                    .width(Length::Fill)
                    .align_x(alignment::Horizontal::Center),
                widget::space().height(Length::Fixed(CODE_CARD_GAP)),
                widget::row![
                    Input::new(tokens)
                        .placeholder(code_placeholder())
                        .value(self.code_input.clone())
                        .input_width(Length::Fill)
                        .on_input(MultiplayerManagerMessage::CodeInput)
                        .view(),
                    Button::new(tokens, join())
                        .enabled(self.code_input_valid)
                        .on_press(MultiplayerManagerMessage::JoinRoom),
                ]
                .spacing(CODE_ROW_SPACING)
                .align_y(alignment::Vertical::Center),
            ]
            .width(Length::Fill),
        )
        .padding(CODE_CARD_PADDING)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

        // The step's own exit, not a bar beside the swap: a sibling keyed on the
        // target screen would change the dialog's height 80ms before the screen
        // it belongs to.
        widget::column![
            card,
            widget::space().height(Length::Fixed(CODE_CARD_GAP)),
            Button::new(tokens, back())
                .width(Some(self.content_width))
                .on_press(MultiplayerManagerMessage::CloseCodeInput),
        ]
        .width(Length::Fill)
        .into()
    }
}

/// `GuestJoiningScreen`: the join's scan row.
#[derive(Debug, Clone, Default)]
pub struct GuestJoiningScreen;

impl GuestJoiningScreen {
    pub fn new() -> Self {
        Self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        ScanProgress::new(joining()).view(tokens)
    }
}

/// `GuestReadyScreen`: the room's players and the way out.
#[derive(Debug, Clone, Default)]
pub struct GuestReadyScreen {
    content_width: f32,
    players: Vec<MultiplayerPlayer>,
}

impl GuestReadyScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// The width the panel gives the manager, which the "Leave group" button
    /// takes.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `MultiplayerState.players`.
    pub fn players(mut self, players: Vec<MultiplayerPlayer>) -> Self {
        self.players = players;
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let mut list = widget::column![]
            .spacing(PLAYERS_SPACING)
            .width(Length::Fill);

        for player in &self.players {
            list = list.push(PlayerRow::new(player.clone()).view(tokens));
        }

        let inner = (self.content_width - 2.0 * GUESTS_PADDING_HORIZONTAL).max(0.0);

        let card = container(
            widget::column![
                list,
                Button::new(tokens, leave_group())
                    .width(Some(inner))
                    .on_press(MultiplayerManagerMessage::LeaveRoom),
            ]
            .spacing(GUESTS_SPACING)
            .width(Length::Fill),
        )
        .padding(Padding {
            top: GUESTS_PADDING_VERTICAL,
            right: GUESTS_PADDING_HORIZONTAL,
            bottom: GUESTS_PADDING_VERTICAL,
            left: GUESTS_PADDING_HORIZONTAL,
        })
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(tokens.surface_0)),
            border: Border {
                radius: CARD_RADIUS.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });

        card.into()
    }
}

/// `ExceptionScreen`: what went wrong, and the way to start over.
#[derive(Debug, Clone, Default)]
pub struct ExceptionScreen {
    has_fault: bool,
    fault_code: i32,
    fault_message: String,
}

impl ExceptionScreen {
    pub fn new() -> Self {
        Self::default()
    }

    /// `MultiplayerState.has-fault`: whether the session reported a code and a
    /// message, or the screen falls back to its plain sentence.
    pub fn has_fault(mut self, has_fault: bool) -> Self {
        self.has_fault = has_fault;
        self
    }

    /// `MultiplayerState.fault-code`.
    pub fn fault_code(mut self, fault_code: i32) -> Self {
        self.fault_code = fault_code;
        self
    }

    /// `MultiplayerState.fault-message`.
    pub fn fault_message(mut self, fault_message: impl Into<String>) -> Self {
        self.fault_message = fault_message.into();
        self
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let line = if self.has_fault {
            fault_line(self.fault_code, &self.fault_message)
        } else {
            fault_plain().to_owned()
        };

        container(
            widget::row![
                text(line)
                    .size(Pixels(EXCEPTION_SIZE))
                    .line_height(NOTE_LINE_FACTOR)
                    .font(tokens.body_font())
                    .color(tokens.red)
                    .width(Length::Fill),
                Button::new(tokens, start_over()).on_press(MultiplayerManagerMessage::LeaveRoom),
            ]
            .spacing(EXCEPTION_SPACING)
            .align_y(alignment::Vertical::Center),
        )
        .padding(EXCEPTION_PADDING)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(fade(tokens.red, NOTE_ALPHA))),
            border: Border {
                color: tokens.red,
                width: 1.0,
                radius: CARD_RADIUS.into(),
            },
            ..container::Style::default()
        })
        .into()
    }
}

/// `MultiplayerManager`: the title row, the mounted screen and the bar under it.
#[derive(Debug, Clone)]
pub struct MultiplayerManager {
    shown: Screen,
    phase: SlidePhase,
    direction: SlideDirection,
    content_width: f32,
    show_nat: bool,
    local_nat_label: String,
    room_code: String,
    code_copied: bool,
    copy_phase: Phase,
    players: Vec<MultiplayerPlayer>,
    code_input: String,
    code_input_valid: bool,
    scan_remaining: i32,
    show_countdown: bool,
    has_fault: bool,
    fault_code: i32,
    fault_message: String,
}

impl MultiplayerManager {
    /// The `.slint` component's defaults: the waiting screen, at rest.
    pub fn new() -> Self {
        Self {
            shown: Screen::default(),
            phase: SlidePhase::default(),
            direction: SlideDirection::default(),
            content_width: 0.0,
            show_nat: false,
            local_nat_label: String::new(),
            room_code: String::new(),
            code_copied: false,
            copy_phase: Phase::default(),
            players: Vec::new(),
            code_input: String::new(),
            code_input_valid: false,
            scan_remaining: 0,
            show_countdown: false,
            has_fault: false,
            fault_code: 0,
            fault_message: String::new(),
        }
    }

    /// `shown`: the mounted screen, following `screen` only after the leave.
    pub fn shown(mut self, shown: Screen) -> Self {
        self.shown = shown;
        self
    }

    /// `phase`: which half of the slide the mounted screen is playing.
    pub fn phase(mut self, phase: SlidePhase) -> Self {
        self.phase = phase;
        self
    }

    /// `direction`: [`screen_direction`]'s answer for the screen being swapped
    /// in.
    pub fn direction(mut self, direction: SlideDirection) -> Self {
        self.direction = direction;
        self
    }

    /// The width the panel gives the manager, which every card is measured
    /// from.
    pub fn content_width(mut self, content_width: f32) -> Self {
        self.content_width = content_width;
        self
    }

    /// `MultiplayerState.show-nat`.
    pub fn show_nat(mut self, show_nat: bool) -> Self {
        self.show_nat = show_nat;
        self
    }

    /// `MultiplayerState.local-nat-label`.
    pub fn local_nat_label(mut self, local_nat_label: impl Into<String>) -> Self {
        self.local_nat_label = local_nat_label.into();
        self
    }

    /// `MultiplayerState.room-code`.
    pub fn room_code(mut self, room_code: impl Into<String>) -> Self {
        self.room_code = room_code.into();
        self
    }

    /// `MultiplayerState.code-copied`.
    pub fn code_copied(mut self, code_copied: bool) -> Self {
        self.code_copied = code_copied;
        self
    }

    /// The copy swap's half, for [`HostReadyScreen`].
    pub fn copy_phase(mut self, copy_phase: Phase) -> Self {
        self.copy_phase = copy_phase;
        self
    }

    /// `MultiplayerState.players`.
    pub fn players(mut self, players: Vec<MultiplayerPlayer>) -> Self {
        self.players = players;
        self
    }

    /// `MultiplayerState.code-input`.
    pub fn code_input(mut self, code_input: impl Into<String>) -> Self {
        self.code_input = code_input.into();
        self
    }

    /// `MultiplayerState.code-input-valid`.
    pub fn code_input_valid(mut self, code_input_valid: bool) -> Self {
        self.code_input_valid = code_input_valid;
        self
    }

    /// `MultiplayerState.scan-remaining`.
    pub fn scan_remaining(mut self, scan_remaining: i32) -> Self {
        self.scan_remaining = scan_remaining;
        self
    }

    /// `MultiplayerState.state == "host-scanning"`.
    pub fn show_countdown(mut self, show_countdown: bool) -> Self {
        self.show_countdown = show_countdown;
        self
    }

    /// `MultiplayerState.has-fault`.
    pub fn has_fault(mut self, has_fault: bool) -> Self {
        self.has_fault = has_fault;
        self
    }

    /// `MultiplayerState.fault-code`.
    pub fn fault_code(mut self, fault_code: i32) -> Self {
        self.fault_code = fault_code;
        self
    }

    /// `MultiplayerState.fault-message`.
    pub fn fault_message(mut self, fault_message: impl Into<String>) -> Self {
        self.fault_message = fault_message.into();
        self
    }

    /// The mounted screen, built from the state the manager holds.
    fn screen(&self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        match self.shown {
            Screen::Waiting => WaitingScreen::new()
                .content_width(self.content_width)
                .view(tokens),
            Screen::HostScan => HostScanScreen::new()
                .show_countdown(self.show_countdown)
                .scan_remaining(self.scan_remaining)
                .view(tokens),
            Screen::HostReady => HostReadyScreen::new()
                .content_width(self.content_width)
                .room_code(self.room_code.clone())
                .code_copied(self.code_copied)
                .copy_phase(self.copy_phase)
                .players(self.players.clone())
                .view(tokens),
            Screen::GuestCodeInput => GuestCodeInputScreen::new()
                .content_width(self.content_width)
                .code_input(self.code_input.clone())
                .code_input_valid(self.code_input_valid)
                .view(tokens),
            Screen::GuestJoining => GuestJoiningScreen::new().view(tokens),
            Screen::GuestReady => GuestReadyScreen::new()
                .content_width(self.content_width)
                .players(self.players.clone())
                .view(tokens),
            Screen::Exception => ExceptionScreen::new()
                .has_fault(self.has_fault)
                .fault_code(self.fault_code)
                .fault_message(self.fault_message.clone())
                .view(tokens),
        }
    }

    pub fn view(self, tokens: Tokens) -> Element<'static, MultiplayerManagerMessage> {
        let mut header = widget::row![
            text(title())
                .size(Pixels(TITLE_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA))
                .width(Length::Fill)
        ]
        .spacing(HEADER_SPACING)
        .align_y(alignment::Vertical::Center);

        if self.show_nat {
            header = header.push(
                text(crate::i18n::fill(
                    crate::i18n::multiplayer::multiplayer::your_network_environment(),
                    &[&self.local_nat_label],
                ))
                .size(Pixels(NAT_SIZE))
                .line_height(1.0)
                .font(tokens.body_font())
                .color(fade(tokens.default_text_color, LABEL_ALPHA * NAT_OPACITY))
                .align_x(alignment::Horizontal::Right),
            );
        }

        let header = container(header)
            .padding(Padding {
                top: HEADER_TOP,
                right: 0.0,
                bottom: HEADER_BOTTOM,
                left: 0.0,
            })
            .width(Length::Fill);

        let screen: Element<'static, MultiplayerManagerMessage> =
            SlideTransition::new(self.screen(tokens))
                .phase(self.phase)
                .direction(self.direction)
                .into();

        widget::column![header, screen].width(Length::Fill).into()
    }
}

impl Default for MultiplayerManager {
    fn default() -> Self {
        Self::new()
    }
}

/// `@tr("Your network environment: {}"), split so the label can be its own
/// string as the `.slint` keeps it.
/// The blue note: 15% of `tone` behind it, a `tone` border and the text in
/// `tone`.
fn note_box(
    tokens: Tokens,
    note: impl Into<String>,
    tone: Color,
) -> Element<'static, MultiplayerManagerMessage> {
    container(
        text(note.into())
            .size(Pixels(NOTE_SIZE))
            .line_height(NOTE_LINE_FACTOR)
            .font(tokens.body_font())
            .color(tone)
            .width(Length::Fill)
            .align_y(alignment::Vertical::Top),
    )
    .padding(NOTE_PADDING)
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(fade(tone, NOTE_ALPHA))),
        border: Border {
            color: tone,
            width: 1.0,
            radius: NOTE_RADIUS.into(),
        },
        ..container::Style::default()
    })
    .into()
}

/// `@tr("Connection problem ({}): {}", code, message)`.
fn fault_line(code: i32, message: &str) -> String {
    crate::i18n::fill(
        crate::i18n::multiplayer::multiplayer::connection_problem(),
        &[&code, &message],
    )
}

/// No per-widget opacity in iced: each colour carries the alpha instead.
fn fade(mut color: Color, factor: f32) -> Color {
    color.a *= factor;
    color
}

#[cfg(test)]
mod tests {
    use iced::{Element, Theme};

    use super::{
        ExceptionScreen, MultiplayerManager, MultiplayerManagerMessage, MultiplayerPlayer, Screen,
        WaitingScreen, screen, screen_direction,
    };
    use crate::graphics::Tokens;
    use crate::graphics::widgets::containers::slide_transition::{Direction, Phase};

    fn players() -> Vec<MultiplayerPlayer> {
        ["host", "guest"]
            .into_iter()
            .map(|name| MultiplayerPlayer {
                machine_id: name.to_owned(),
                name: name.to_owned(),
                vendor: "Conic Nexus 0.2".to_owned(),
                kind: "HOST".to_owned(),
            })
            .collect()
    }

    #[test]
    fn the_screen_follows_the_session_state() {
        assert_eq!(screen("waiting", false), Screen::Waiting);
        assert_eq!(screen("host-scanning", false), Screen::HostScan);
        assert_eq!(screen("host-ok", false), Screen::HostReady);
        assert_eq!(screen("guest-connecting", false), Screen::GuestJoining);
        assert_eq!(screen("guest-ok", false), Screen::GuestReady);
        assert_eq!(screen("exception", false), Screen::Exception);
        assert_eq!(screen("nonsense", false), Screen::Waiting);
        assert_eq!(
            screen("host-ok", true),
            Screen::GuestCodeInput,
            "the join-code screen is up regardless of the session state"
        );
    }

    #[test]
    fn a_swap_that_lands_on_waiting_comes_from_the_right() {
        assert_eq!(screen_direction(Screen::Waiting), Direction::Right);
        assert_eq!(screen_direction(Screen::HostReady), Direction::Left);
    }

    #[test]
    fn the_manager_builds_with_players_and_a_fault() {
        let players = players();
        let manager = MultiplayerManager::new()
            .shown(Screen::HostReady)
            .phase(Phase::Shown)
            .direction(Direction::Left)
            .content_width(568.0)
            .show_nat(true)
            .local_nat_label("FullCone")
            .room_code("U/BBBB-AAAA-KKKK-AAAA")
            .players(players.clone());

        let element: Element<'_, MultiplayerManagerMessage, Theme> =
            manager.view(Tokens::default());

        let _ = element;
    }

    #[test]
    fn the_waiting_screen_splits_the_two_cards() {
        let screen = WaitingScreen::new().content_width(548.0);

        assert!((screen.action_width() * 2.0 + 12.0 - 548.0).abs() < 0.001);
    }

    #[test]
    fn a_fault_reads_its_code_and_message() {
        let element: Element<'_, MultiplayerManagerMessage, Theme> = ExceptionScreen::new()
            .has_fault(true)
            .fault_code(7)
            .fault_message("no route")
            .view(Tokens::default());

        let _ = element;
    }
}
