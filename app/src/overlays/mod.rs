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
//! * **The three layers iced may not need.** The `.slint` drew its floating list
//!   and its tooltips as app-root overlays because the language has no popup;
//!   iced's `pick_list` and `tooltip` draw their own, in the tree. Both are still
//!   mounted here from `Shared`, so a surface that wants the old behaviour gets
//!   it, and neither is a live caller yet — which is a difference in how the two
//!   frameworks place a popup, not a missing feature.
//! * `Scrim`'s `wanted` flags come from `OverlayShadow`, which is computed from
//!   the layers themselves in the `.slint`; here the shell sets the two flags on
//!   the way in, which is the same value one step earlier.

// These were a library's public API until they moved in here; a binary crate has
// no exported surface, so every re-export reads as unused.
#![allow(unused_imports)]
// The design system and the overlay surfaces were a library: a binary crate has no
// exported surface, so what only the audit hooks render reads as dead.
#![allow(dead_code)]

use iced::Size;
use iced::widget::stack;
use iced::{Element, Length, Padding};

use crate::graphics::Tokens;
use crate::graphics::components::Scrim;
use crate::overlays::account_details::AccountDetailsRoot;
use crate::overlays::account_summary::AccountSummaryRoot;
use crate::overlays::command_palette::CommandPaletteOverlay;
use crate::overlays::crash::crash_root::CrashRoot;
use crate::overlays::description_tooltip::DescriptionTooltipOverlay;
use crate::overlays::dialog_root::DialogRoot;
use crate::overlays::dropdown_overlay::DropdownOverlay;
use crate::overlays::instance_menu::InstanceMenuOverlay;
use crate::overlays::music_player::MusicPlayerOverlay;
use crate::overlays::notifications::{NotificationOverlay, NotificationToasts};
use crate::overlays::tooltip_overlay::TooltipOverlay;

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
    Settings(crate::overlays::settings::Message),
    /// The per-instance settings drawer was closed from outside it.
    InstanceSettingsClosed,
    /// One of the per-instance drawer's rows.
    InstanceSettingsEdit(crate::overlays::instance_settings::Message),
    /// The command palette's own.
    Palette(crate::overlays::command_palette::Message),
    /// The music player's own.
    Music(crate::overlays::music_player::Message),
    /// The news browser's own.
    News(crate::overlays::news::news_root::Message),
    /// The account panel's own.
    AccountDetails(crate::overlays::account_details::Message),
    /// The account chip's menu.
    AccountSummary(crate::overlays::account_summary::Message),
    /// The notification centre's own.
    Notifications(crate::overlays::notifications::Message),
    /// The crash prompt's own.
    Crash(crate::overlays::crash::crash_root::Message),
    /// A floating dropdown list.
    Dropdown(crate::overlays::dropdown_overlay::Message),
    /// The instance list's context menu.
    InstanceMenu(crate::overlays::instance_menu::Message),
    /// The description tooltip's own, which reports whether its panel is hovered.
    DescriptionTooltip(crate::overlays::description_tooltip::Message),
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

/// Which layers are still mounted while their leave animation plays.
///
/// Visibility and lifetime are separate, as in osu's `VisibilityContainer`: the
/// shell reports the open flag for the scrim and draw states, and keeps the
/// element in the tree until its own phase machine has finished leaving.
#[derive(Debug, Clone, Copy, Default)]
pub struct Retain {
    pub settings: bool,
    pub news: bool,
    pub account_details: bool,
    pub content: bool,
    pub crash: bool,
    pub account_summary: bool,
    pub music: bool,
    pub multiplayer: bool,
    pub palette: bool,
    pub dropdown: bool,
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
    /// `ContentState.open-panel != ""`.
    pub content_open: bool,
    /// `InstanceSettingsState.visible`.
    pub instance_settings_open: bool,
    /// `SettingsShell.active-section`. The drawer reads it from `Shared` now that the
    /// binding composes it, so this is a record of the state and not a draw input.
    #[allow(dead_code)]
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
    /// `InstanceMenu.visible`.
    pub instance_menu_open: bool,
    /// `Dropdown`: the floating list a select opens.
    pub dropdown: crate::shared::DropdownState,
    /// The two tooltips' own state.
    pub tooltip: Option<crate::shared::Tooltip>,
    /// …and the description tooltip's.
    pub description_tooltip: Option<crate::shared::DescriptionTooltip>,
    /// Which layers are still mounted while their exit plays.
    pub retain: Retain,
    /// The two dims.
    pub shadow: Shadow,
    /// The window the panels are measured against. The browser is composed by its
    /// binding now, which reads the size itself, so this is a record.
    #[allow(dead_code)]
    pub window_size: Size,
}

impl OverlayData {
    /// `OverlayShadow.app-open`: true while an app-root layer is up and the
    /// palette has not taken the dim over.
    pub fn app_shadow(&self) -> bool {
        !self.palette_shadow()
            && (self.shadow.app
                || self.settings_open
                || self.news_open
                || self.music_open
                || self.account_details_open
                || self.account_summary_open
                || self.notifications_open
                || self.crash_visible)
    }

    /// `OverlayShadow.palette-open`.
    pub fn palette_shadow(&self) -> bool {
        self.shadow.palette || self.palette_open
    }

    /// `OverlayShadow.screen-open`: the game screen's own panels own the dim
    /// while no app-root layer or palette is above them.
    pub fn screen_shadow(&self) -> bool {
        !self.palette_shadow()
            && !self.app_shadow()
            && (self.content_open || self.instance_settings_open)
    }
}

/// The app-root layers, in `app.slint`'s order.
///
/// Each layer is held rather than built per frame because most of the ports draw
/// from `&self`; the shell configures one through its own builders and assigns it
/// here, the way it would write a global.
pub struct Overlays<'a> {
    /// The content manager's filter form, while a remote list is open.
    pub filter_panel: Option<crate::overlays::content::filter_panel::FilterPanel>,
    /// `MusicState` and the player panel.
    pub music: MusicPlayerOverlay,
    /// `CommandPaletteState`, likewise.
    pub palette: CommandPaletteOverlay,
    /// `AccountDetailsState` and the account page.
    pub account_details: AccountDetailsRoot<'a>,
    /// `AccountSummaryState` and the chip's menu.
    pub account_summary: AccountSummaryRoot,
    /// `NotificationState`, the centre and its floating previews.
    pub notifications: NotificationOverlay,
    /// The floating previews.
    pub toasts: NotificationToasts,
    /// `CrashState`.
    pub crash: CrashRoot,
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
    /// The drawer's eight titles. The binding composes the drawer itself, so this
    /// is only what a caller can hand over; it is kept for that caller.
    #[allow(dead_code)]
    settings_titles: [&'a str; 8],
}

impl<'a> Overlays<'a> {
    /// The layers with nothing open: every panel at its `.slint` defaults.
    pub fn new(tokens: Tokens, settings_titles: [&'a str; 8]) -> Self {
        let _ = tokens;
        Self {
            filter_panel: None,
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
    /// Replaces the notification centre and its previews.
    pub fn set_notifications(&mut self, centre: NotificationOverlay, toasts: NotificationToasts) {
        self.notifications = centre;
        self.toasts = toasts;
    }

    /// Replaces the content manager's filter form.
    pub fn set_filter_panel(
        &mut self,
        filter: crate::overlays::content::filter_panel::FilterPanel,
    ) {
        self.filter_panel = Some(filter);
    }

    /// Replaces the crash prompt the layer mounts.
    pub fn set_crash(&mut self, crash: CrashRoot) {
        self.crash = crash;
    }

    /// Replaces the account page the layer mounts.
    pub fn set_account_details(&mut self, details: AccountDetailsRoot<'a>) {
        self.account_details = details;
    }

    /// Replaces the account summary the layer mounts.
    pub fn set_account_summary(&mut self, summary: AccountSummaryRoot) {
        self.account_summary = summary;
    }

    /// Replaces the instance list's context menu.
    pub fn set_instance_menu(&mut self, menu: InstanceMenuOverlay) {
        self.instance_menu = menu;
    }

    /// Replaces the music player the layer mounts.
    pub fn set_music(&mut self, music: MusicPlayerOverlay) {
        self.music = music;
    }

    /// Replaces the palette the layer mounts.
    pub fn set_palette(&mut self, palette: CommandPaletteOverlay) {
        self.palette = palette;
    }

    pub fn set_data(&mut self, data: OverlayData) {
        self.data = data;
    }

    /// Rebuilds the three layers that hold their own state from what the shell
    /// now knows: the floating list and the two tooltips are configured rather
    /// than built per frame, because each draws from `&self` and an element cannot
    /// outlive the widget it came from.
    pub fn sync(&mut self, shared: &crate::shared::Shared) {
        let dropdown = &shared.dropdown;

        self.dropdown = DropdownOverlay::new()
            .open(dropdown.open)
            .account_mode(dropdown.account_mode)
            .current(dropdown.current.clone())
            .options(dropdown.options.clone())
            .anchor(dropdown.anchor.0, dropdown.anchor.1, dropdown.anchor.2);

        let tooltip = shared.tooltips.generic.clone().unwrap_or_default();

        self.tooltip = TooltipOverlay::new().text(tooltip.text).shown(true);

        let description = shared.tooltips.description.clone().unwrap_or_default();

        self.description_tooltip = DescriptionTooltipOverlay::new()
            .text(description.text)
            .shown(true);
    }

    /// Every layer, in the order the `.slint` declares them.
    ///
    /// The caller stacks this above the window background and the screens, which
    /// is the two layers `app.slint` puts first.
    /// The layers between the screens and the dialogs, which is the order
    /// `app.slint` declares: the screens first, then the dim and the panels above
    /// them, then the title bar — which is why the bar is a parameter and not part
    /// of the caller's screen column.
    #[allow(clippy::too_many_arguments)]
    pub fn view<'b, M: 'b>(
        &'b self,
        tokens: Tokens,
        screens: Element<'b, M>,
        instance_settings: Option<Element<'b, M>>,
        content: Option<Element<'b, M>>,
        settings: Option<Element<'b, M>>,
        news: Option<Element<'b, M>>,
        title_bar: Element<'b, M>,
        dialogs: Element<'b, M>,
        wrap: impl Fn(Message) -> M + Copy + 'b,
    ) -> Element<'b, M> {
        // Filling: `stack!` shrinks by default and would clamp every layer to the
        // base layer's intrinsic size.
        let mut layers = stack![].width(Length::Fill).height(Length::Fill);

        layers = layers.push(screens);

        // The screen's own dim stays mounted so its fade plays in both
        // directions. `OverlayShadow.screen-open` puts it above the screen and
        // below the game-screen panels.
        layers = layers.push(Element::from(
            Scrim::new().wanted(self.data.screen_shadow()),
        ));

        // `game-screen.slint` mounts the per-instance drawer and, above it, the
        // content manager: both sit over the screen and under the app root's own
        // layers, so the bar, the palette and the dialogs still cover them.
        if let Some(instance_settings) = instance_settings {
            layers = layers.push(instance_settings);
        }

        if let Some(content) = content {
            layers = layers.push(content);
        }

        // The dim under the app root's own layers, starting below the title bar
        // so the bar keeps its ink. It is mounted at rest as well: mounting it
        // only once an overlay opens would start every fade already at its end.
        layers = layers.push(Element::from(Scrim::new().wanted(self.data.app_shadow())));

        // The drawer is composed by its binding, which owns the eight sections and
        // the footer; this layer only mounts it. A drawer drawn from the component
        // alone would be eight headings over nothing.
        // `app.slint` mounts the drawer at `y: title-bar-height` like the other
        // full-window panels: without the band its first section row sits under the
        // bar and the sidebar looks like it has seven entries.
        if let Some(settings) = settings.filter(|_| self.data.retain.settings) {
            layers = layers.push(below_bar(settings));
        }

        if self.data.retain.dropdown {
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

        if self.data.description_tooltip.is_some() {
            layers = layers.push(
                self.description_tooltip
                    .view(tokens)
                    .map(move |inner| wrap(Message::DescriptionTooltip(inner))),
            );
        }

        // The four layers that `app.slint` mounts at `y: title-bar-height` with
        // the window's remaining height, so the bar stays above them: the music
        // card, the browser, the account page and the centre.
        if self.data.retain.music {
            layers = layers.push(below_bar(
                self.music
                    .view(tokens)
                    .map(move |inner| wrap(Message::Music(inner))),
            ));
        }

        // The browser is composed by its binding — the list's cards, its title and
        // its kind — and mounted here.
        if let Some(news) = news.filter(|_| self.data.retain.news) {
            layers = layers.push(below_bar(news));
        }

        if self.data.retain.account_details {
            layers = layers.push(below_bar(
                self.account_details
                    .view(tokens)
                    .map(move |inner| wrap(Message::AccountDetails(inner))),
            ));
        }

        if self.data.retain.account_summary {
            layers = layers.push(
                self.account_summary
                    .view(tokens)
                    .map(move |inner| wrap(Message::AccountSummary(inner))),
            );
        }

        layers = layers.push(below_bar(Element::from(
            self.notifications
                .view(tokens)
                .map(move |inner| wrap(Message::Notifications(inner))),
        )));

        // The floating previews ride above the centre panel but under the bar.
        layers = layers.push(below_bar(Element::from(
            self.toasts
                .view(tokens)
                .map(move |inner| wrap(Message::Notifications(inner))),
        )));

        // `CrashRoot` is mounted at `y: title-bar-height` too.
        if self.data.retain.crash {
            layers = layers.push(below_bar(
                self.crash
                    .view(tokens)
                    .map(move |inner| wrap(Message::Crash(inner))),
            ));
        }

        // The bar is mounted between the two halves: above the notification, news
        // and music layers so it stays reachable, below the palette and the
        // dialogs, whose dims cover it.
        layers = layers.push(title_bar);

        // The palette's dim covers the title bar, so it is drawn above the bar and
        // not in the shared layer below it. It stays mounted for the same reason
        // as the app scrim.
        layers = layers.push(Element::from(
            Scrim::new().wanted(self.data.palette_shadow()),
        ));

        // The overlay is built by the palette's binding, which resolves every key
        // against the catalogue and knows the selection; the layer mounts what it
        // was last handed.
        if self.data.retain.palette {
            layers = layers.push(
                self.palette
                    .view(tokens)
                    .map(move |inner| wrap(Message::Palette(inner))),
            );
        }

        // The dialogs, above the palette and the music player. The binding builds
        // the root: each prompt is mounted on its layer whether it is up or not.
        layers = layers.push(dialogs);

        if self.data.tooltip.is_some() {
            layers = layers.push(self.tooltip.view(tokens).map(|never| match never {}));
        }

        layers.width(Length::Fill).height(Length::Fill).into()
    }
}

/// A layer that `app.slint` mounts at `y: title-bar-height`, filling what is left
/// of the window. iced has no `y` on a child, so the band is a padding instead.
fn below_bar<'a, M: 'a>(element: Element<'a, M>) -> Element<'a, M> {
    iced::widget::container(element)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(Padding {
            top: crate::window::title_bar::HEIGHT,
            ..Padding::ZERO
        })
        .into()
}

// The surfaces themselves, one module per `ui/overlays/` file. They read no
// application state and hold none: a caller passes the data in and receives the
// surface's own messages back.
pub mod account_add;
pub mod account_details;
pub mod account_summary;
pub mod command_palette;
pub mod content;
pub mod crash;
pub mod create_instance;
pub mod description_tooltip;
pub mod dialog_root;
pub mod dialogs;
pub mod dropdown_overlay;
pub mod instance_menu;
pub mod instance_settings;
pub mod multiplayer;
pub mod music_player;
pub mod news;
pub mod notifications;
pub mod overlay_panel;
pub mod pressable_fill;
pub mod settings;
pub mod tooltip_overlay;
