// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The overlay layers: the surfaces the app root mounts over every screen, in
//! their z-order.
//!
//! The order is load-bearing. The title bar sits above the notification, news and
//! music layers so it stays reachable, but below the command palette and the
//! dialogs, whose dims cover it; the generic tooltip is above everything. A
//! `stack!` draws in the order it is given, so the list in [`view`] is the layer
//! order, and the scrims are placed where their z-order puts them.
//!
//! iced stacks by order rather than by a `z` number, so a layer that needs to move
//! has to move in [`view`]. The screen-only scrim is mounted in `screens/mod.rs`
//! over the screen slots and below this stack. The dropdown and the tooltips are
//! app-root overlays so no clipping container cuts them off.

// The binary crate has no exported surface, so re-exports and audit hooks read
// as unused.
#![allow(unused_imports)]
#![allow(dead_code)]

use iced::widget::stack;
use iced::{Element, Length, Padding};

use crate::graphics::widgets::Scrim;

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
    /// A press on the command palette's scrim.
    CommandPaletteScrim,
    /// The settings drawer's own.
    Settings(crate::overlays::settings::Message),
    /// The per-instance settings drawer was closed from outside it.
    InstanceSettingsClosed,
    /// One of the per-instance drawer's rows.
    InstanceSettingsEdit(crate::overlays::instance_settings::Message),
    /// The command palette's own.
    CommandPalette(crate::overlays::command_palette::Message),
    /// The music player's own.
    Music(crate::overlays::music_player::Message),
    /// The news browser's own.
    News(crate::overlays::news::Message),
    /// The account panel's own.
    AccountDetails(crate::overlays::account_details::Message),
    /// The account chip's menu.
    AccountSummary(crate::overlays::account_summary::Message),
    /// The add-account overlay's own.
    AccountAdd(crate::overlays::account_add::OverlayMessage),
    /// The notification centre's own.
    Notifications(crate::overlays::notifications::Message),
    /// The crash prompt's own.
    Crash(crate::overlays::crash::controller::Message),
    /// A floating dropdown list.
    Dropdown(crate::overlays::dropdown_overlay::Message),
    /// The instance list's context menu.
    InstanceMenu(crate::overlays::instance_menu::Message),
    /// The description tooltip's own, which reports whether its panel is hovered.
    DescriptionTooltip(crate::overlays::description_tooltip::Message),
}

/// The layers one frame draws, already built from the shell's state.
///
/// Every field is an element for this frame; the shell owns the state and builds
/// the surfaces again on the next one.
pub struct Layers<'a, M> {
    /// The per-instance settings drawer, mounted under the content manager.
    pub instance_settings: Option<Element<'a, M>>,
    /// The content manager.
    pub content: Option<Element<'a, M>>,
    /// Whether the whole-window scrim is up.
    pub window_shadow: bool,
    /// The settings drawer.
    pub settings: Option<Element<'a, M>>,
    /// The floating dropdown list.
    pub dropdown: Option<Element<'a, M>>,
    /// The instance list's context menu.
    pub instance_menu: Option<Element<'a, M>>,
    /// The description tooltip.
    pub description_tooltip: Option<Element<'a, M>>,
    /// The music player's card.
    pub music: Option<Element<'a, M>>,
    /// The news browser and its changelog detail.
    pub news: Option<Element<'a, M>>,
    /// The account page.
    pub account_details: Option<Element<'a, M>>,
    /// The account chip's menu.
    pub account_summary: Option<Element<'a, M>>,
    /// The add-account overlay.
    pub account_add: Option<Element<'a, M>>,
    /// The notification centre.
    pub notifications: Element<'a, M>,
    /// The notification previews.
    pub toasts: Element<'a, M>,
    /// The crash prompt.
    pub crash: Option<Element<'a, M>>,
    /// The title bar.
    pub title_bar: Element<'a, M>,
    /// The command palette.
    pub command_palette: Option<Element<'a, M>>,
    /// The dialogs.
    pub dialogs: Element<'a, M>,
    /// The generic tooltip.
    pub tooltip: Option<Element<'a, M>>,
}

/// Assembles the layers in order.
pub fn view<'a, M: 'a>(layers: Layers<'a, M>) -> Element<'a, M> {
    let stack = stack![]
        .width(Length::Fill)
        .height(Length::Fill)
        .push(layer_slot(layers.instance_settings))
        .push(layer_slot(layers.content))
        .push(below_bar(layer_slot(layers.settings)))
        .push(layer_slot(layers.dropdown))
        .push(layer_slot(layers.instance_menu))
        .push(layer_slot(layers.description_tooltip))
        .push(below_bar(layer_slot(layers.music)))
        .push(below_bar(layer_slot(layers.news)))
        .push(below_bar(layer_slot(layers.account_details)))
        .push(layer_slot(layers.account_summary))
        .push(layer_slot(layers.account_add))
        .push(below_bar(layers.notifications))
        .push(below_bar(layers.toasts))
        .push(below_bar(layer_slot(layers.crash)))
        .push(layers.title_bar)
        .push(Element::from(Scrim::new().wanted(layers.window_shadow)))
        .push(layer_slot(layers.command_palette))
        .push(layers.dialogs)
        .push(layer_slot(layers.tooltip));

    stack.width(Length::Fill).height(Length::Fill).into()
}

/// A layer's fixed slot: every optional surface keeps a placeholder when it is
/// absent, so an overlay appearing or leaving never shifts a sibling's widget
/// tree and replays its entrance animation.
fn layer_slot<'a, M: 'a>(layer: Option<Element<'a, M>>) -> Element<'a, M> {
    // iced pairs child state trees by position, so a missing layer must keep its
    // slot or later layers would replay their animations.
    layer.unwrap_or_else(|| {
        iced::widget::Space::new()
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    })
}

/// A layer mounted below the title bar, filling what is left of the window. iced
/// has no `y` on a child, so the band is a padding instead.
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

// The surfaces themselves, one module each. They read no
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
pub mod state;
pub mod tooltip_overlay;
