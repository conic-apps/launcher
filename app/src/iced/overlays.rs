// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `app.slint`'s overlay layers: the surfaces the app root mounts over every
//! screen, in the order the `.slint` declares them.
//!
//! The order is the z-order, and it is load-bearing. The title bar sits above the
//! notification, news and music layers so it stays reachable, but below the
//! command palette and the dialogs, whose dims cover it; the generic tooltip is
//! above everything, including the dialogs. A `stack!` draws in the order it is
//! given, so the list below is the `.slint`'s declaration order, and the two
//! scrims are placed where their `z` puts them.
//!
//! Every layer is built from this struct's flags and data each frame rather than
//! stored: an overlay is a description of its state, so holding one would mean
//! holding a stale copy of it.
//!
//! What a `view` cannot express, and what stands in:
//!
//! * The `z` numbers. iced stacks by order, not by a number, so they become the
//!   order below and nothing else — a layer that needs to move has to move here.
//! * `Animation` on the quit flow (`quit-alpha`, `quit-scale` over 250ms, then a
//!   `Timer` that closes 500ms later): the shell's, and recorded in
//!   `screens/mod.rs`'s screen-swap note.
//! * `Scrim`'s `wanted` flags come from `OverlayShadow`, which is computed from
//!   the layers themselves in the `.slint`; here the shell sets the two flags on
//!   the way in, which is the same value one step earlier.

use iced::Size;
use iced::widget::stack;
use iced::{Element, Length};

use conic_iced_ui::Tokens;
use conic_iced_ui::components::Scrim;
use conic_iced_ui::components::overlays::account_details::AccountDetailsRoot;
use conic_iced_ui::components::overlays::account_summary::AccountSummaryRoot;
use conic_iced_ui::components::overlays::command_palette::CommandPaletteOverlay;
use conic_iced_ui::components::overlays::crash::crash_root::CrashRoot;
use conic_iced_ui::components::overlays::description_tooltip::DescriptionTooltipOverlay;
use conic_iced_ui::components::overlays::dialog_root::DialogRoot;
use conic_iced_ui::components::overlays::dropdown_overlay::DropdownOverlay;
use conic_iced_ui::components::overlays::instance_menu::InstanceMenuOverlay;
use conic_iced_ui::components::overlays::music_player::MusicPlayerOverlay;
use conic_iced_ui::components::overlays::news::news_root::NewsRoot;
use conic_iced_ui::components::overlays::notifications::{NotificationOverlay, NotificationToasts};
use conic_iced_ui::components::overlays::settings::SettingsOverlay;
use conic_iced_ui::components::overlays::tooltip_overlay::TooltipOverlay;

/// The title bar's height, which is where the layers below the bar start and
/// where the bar's own row is reserved.
const TITLE_BAR_HEIGHT: f32 = 44.0;

/// The overlay layer's messages: one per surface that reports anything.
///
/// Each payload is the layer's own message type: what a press inside the settings
/// drawer or the news browser means is that component's to say, and the app's to
/// act on.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub enum Message {
    /// A press on the app-root scrim.
    AppScrim,
    /// A press on the palette's scrim.
    PaletteScrim,
    /// The settings drawer's own.
    Settings(conic_iced_ui::components::overlays::settings::Message),
    /// The command palette's own.
    Palette(conic_iced_ui::components::overlays::command_palette::Message),
    /// The music player's own.
    Music(conic_iced_ui::components::overlays::music_player::Message),
    /// The news browser's own.
    News(conic_iced_ui::components::overlays::news::news_root::Message),
    /// The account panel's own.
    AccountDetails(conic_iced_ui::components::overlays::account_details::Message),
    /// The account chip's menu.
    AccountSummary(conic_iced_ui::components::overlays::account_summary::Message),
    /// The notification centre's own.
    Notifications(conic_iced_ui::components::overlays::notifications::Message),
    /// The crash prompt's own.
    Crash(conic_iced_ui::components::overlays::crash::crash_root::Message),
    /// A floating dropdown list.
    Dropdown(conic_iced_ui::components::overlays::dropdown_overlay::Message),
    /// The instance list's context menu.
    InstanceMenu(conic_iced_ui::components::overlays::instance_menu::Message),
    /// The description tooltip's own, which reports whether its panel is hovered.
    DescriptionTooltip(conic_iced_ui::components::overlays::description_tooltip::Message),
    /// A dialog raised over everything. `DialogRoot` takes each dialog's own
    /// element, so what a press inside one reports is the dialog's type, mapped
    /// in by the shell that built it.
    Dialog,
}

/// `OverlayShadow`: which of the two dims is up.
#[derive(Debug, Clone, Copy, Default)]
pub struct Shadow {
    /// `app-open`: a settings, news, music, account or notification layer is open.
    pub app: bool,
    /// `palette-open`: the command palette is up, and its dim covers the title
    /// bar as well.
    pub palette: bool,
}

/// The state every app-root layer reads.
///
/// Every field is one of the `.slint` globals' properties: `SettingsShell`,
/// `CommandPaletteState`, `MusicState`, `NewsState`, `AccountDetailsState`,
/// `AccountSummaryState`, `NotificationState`, `CrashState` and the two
/// `Dropdown`/`InstanceMenu` overlays. The values themselves are the app's to
/// fill in; this struct is the shape they travel in.
#[derive(Debug, Clone, Default)]
pub struct OverlayData {
    /// `SettingsShell.overlay-open`.
    pub settings_open: bool,
    /// `SettingsShell.active-section`.
    pub settings_section: usize,
    /// `CommandPaletteState.visible`.
    pub palette_open: bool,
    /// `MusicState.visible`.
    pub music_open: bool,
    /// `NewsState.visible`.
    pub news_open: bool,
    /// `AccountDetailsState.visible`.
    pub account_details_open: bool,
    /// `AccountSummaryState.visible`.
    pub account_summary_open: bool,
    /// `NotificationState.visible`.
    pub notifications_open: bool,
    /// `NotificationState.clearing` lives on the widget itself
    /// ([`NotificationOverlay::clearing`]), since it is the layer's own state and
    /// not a question of whether the layer is mounted.
    /// `CrashState.visible`.
    pub crash_visible: bool,
    /// `Dropdown.open`.
    pub dropdown_open: bool,
    /// `InstanceMenu.visible`.
    pub instance_menu_open: bool,
    /// The tooltip's own.
    pub tooltip_visible: bool,
    /// The description tooltip's own.
    pub description_tooltip_visible: bool,
    /// The two dims.
    pub shadow: Shadow,
    /// The window the panels are measured against.
    pub window_size: Size,
}

impl OverlayData {
    /// `OverlayShadow.app-open`: true while any of the five layers below the bar
    /// is up.
    pub fn app_shadow(&self) -> bool {
        self.shadow.app
            || self.settings_open
            || self.news_open
            || self.music_open
            || self.account_details_open
            || self.notifications_open
    }

    /// `OverlayShadow.palette-open`.
    pub fn palette_shadow(&self) -> bool {
        self.shadow.palette || self.palette_open
    }
}

/// The app-root layers, in `app.slint`'s order.
///
/// Each layer is held rather than built per frame because most of the ports draw
/// from `&self`; the shell configures one through its own builders and assigns it
/// here, the way it would write a global.
pub struct Overlays<'a> {
    /// `MusicState` and the player panel.
    pub music: MusicPlayerOverlay,
    /// `CommandPaletteState`, likewise.
    pub palette: CommandPaletteOverlay,
    /// `AccountDetailsState` and the account page.
    pub account_details: AccountDetailsRoot<'a>,
    /// `AccountSummaryState` and the chip's menu.
    pub account_summary: AccountSummaryRoot<'a>,
    /// `NotificationState`, the centre and its floating previews.
    pub notifications: NotificationOverlay,
    /// The floating previews.
    pub toasts: NotificationToasts,
    /// `CrashState`.
    pub crash: CrashRoot<'a>,
    /// `Dropdown` and its floating list.
    pub dropdown: DropdownOverlay,
    /// `InstanceMenu` and its context menu.
    pub instance_menu: InstanceMenuOverlay,
    /// `TooltipState`.
    pub tooltip: TooltipOverlay,
    /// The description tooltip.
    pub description_tooltip: DescriptionTooltipOverlay,
    data: OverlayData,
    /// The settings drawer's eight section titles.
    settings_titles: [&'a str; 8],
}

impl<'a> Overlays<'a> {
    /// The layers with nothing open: every panel at its `.slint` defaults.
    pub fn new(tokens: Tokens, settings_titles: [&'a str; 8]) -> Self {
        let _ = tokens;
        Self {
            palette: CommandPaletteOverlay::new(),
            music: MusicPlayerOverlay::new(),
            account_details: AccountDetailsRoot::new(),
            account_summary: AccountSummaryRoot::new().top(TITLE_BAR_HEIGHT),
            notifications: NotificationOverlay::new(),
            toasts: NotificationToasts::new(),
            crash: CrashRoot::new(),
            dropdown: DropdownOverlay::new(),
            instance_menu: InstanceMenuOverlay::new(),
            tooltip: TooltipOverlay::new(),
            description_tooltip: DescriptionTooltipOverlay::new(),
            data: OverlayData::default(),
            settings_titles,
        }
    }

    /// The flags the layers read.
    #[allow(dead_code)] // the shell assigns them in place instead
    pub fn data(mut self, data: OverlayData) -> Self {
        self.data = data;
        self
    }

    /// The flags, replaced in place.
    pub fn set_data(&mut self, data: OverlayData) {
        self.data = data;
    }

    /// Every layer, in the order the `.slint` declares them.
    ///
    /// The caller stacks this above the window background and the screens, which
    /// is the two layers `app.slint` puts first.
    /// The layers between the screens and the dialogs, which is the order
    /// `app.slint` declares: the screens first, then the dim and the panels above
    /// them, then the title bar — which is why the bar is a parameter and not part
    /// of the caller's screen column.
    pub fn view<'b, M: 'b>(
        &'b self,
        tokens: Tokens,
        screens: Element<'b, M>,
        content: Option<Element<'b, M>>,
        title_bar: Element<'b, M>,
        dialogs: DialogRoot<'b, M>,
        wrap: impl Fn(Message) -> M + Copy + 'b,
    ) -> Element<'b, M> {
        let mut layers = stack![];

        layers = layers.push(screens);

        // The content manager draws over the screens and under everything else, so
        // the bar, the palette and the dialogs still cover it.
        if let Some(content) = content {
            layers = layers.push(content);
        }

        // The dim under the app root's own layers, starting below the title bar so
        // the bar keeps its ink.
        if self.data.app_shadow() {
            layers = layers.push(
                Element::from(Scrim::new().wanted(true)).map(move |()| wrap(Message::AppScrim)),
            );
        }

        if self.data.settings_open {
            layers = layers.push(
                SettingsOverlay::new(tokens, self.settings_titles)
                    .open(true)
                    .active_index(self.data.settings_section)
                    .view()
                    .map(move |inner| wrap(Message::Settings(inner))),
            );
        }

        if self.data.dropdown_open {
            layers = layers.push(
                self.dropdown
                    .view(tokens)
                    .map(move |inner| wrap(Message::Dropdown(inner))),
            );
        }

        if self.data.instance_menu_open {
            layers = layers.push(
                self.instance_menu
                    .view(tokens)
                    .map(move |inner| wrap(Message::InstanceMenu(inner))),
            );
        }

        if self.data.description_tooltip_visible {
            layers = layers.push(
                self.description_tooltip
                    .view(tokens)
                    .map(move |inner| wrap(Message::DescriptionTooltip(inner))),
            );
        }

        if self.data.music_open {
            layers = layers.push(
                self.music
                    .view(tokens)
                    .map(move |inner| wrap(Message::Music(inner))),
            );
        }

        if self.data.news_open {
            layers = layers.push(
                NewsRoot::new(tokens)
                    .window_size(self.data.window_size)
                    .view()
                    .map(move |inner| wrap(Message::News(inner))),
            );
        }

        if self.data.account_details_open {
            layers = layers.push(
                self.account_details
                    .view(tokens)
                    .map(move |inner| wrap(Message::AccountDetails(inner))),
            );
        }

        if self.data.account_summary_open {
            layers = layers.push(
                self.account_summary
                    .view(tokens)
                    .map(move |inner| wrap(Message::AccountSummary(inner))),
            );
        }

        if self.data.notifications_open {
            layers = layers.push(
                self.notifications
                    .view(tokens)
                    .map(move |inner| wrap(Message::Notifications(inner))),
            );
        }

        // The floating previews ride above the centre panel but under the bar.
        layers = layers.push(Element::from(
            self.toasts
                .view(tokens)
                .map(move |inner| wrap(Message::Notifications(inner))),
        ));

        if self.data.crash_visible {
            layers = layers.push(
                self.crash
                    .view(tokens)
                    .map(move |inner| wrap(Message::Crash(inner))),
            );
        }

        // The bar is mounted between the two halves: above the notification, news
        // and music layers so it stays reachable, below the palette and the
        // dialogs, whose dims cover it.
        layers = layers.push(title_bar);

        // The palette's dim covers the title bar, so it is drawn above the bar and
        // not in the shared layer below it.
        if self.data.palette_shadow() {
            layers = layers.push(
                Element::from(Scrim::new().wanted(true)).map(move |()| wrap(Message::PaletteScrim)),
            );
        }

        if self.data.palette_open {
            layers = layers.push(
                self.palette
                    .view(tokens)
                    .map(move |inner| wrap(Message::Palette(inner))),
            );
        }

        // The dialogs, above the palette and the music player.
        layers = layers.push(dialogs.view());

        if self.data.tooltip_visible {
            layers = layers.push(self.tooltip.view(tokens).map(|never| match never {}));
        }

        layers.width(Length::Fill).height(Length::Fill).into()
    }
}
