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
//! * `Scrim`'s `wanted` flags are computed by the shell from the open layers and
//!   passed in with the layer elements.

// These were a library's public API until they moved in here; a binary crate has
// no exported surface, so every re-export reads as unused.
#![allow(unused_imports)]
// The design system and the overlay surfaces were a library: a binary crate has no
// exported surface, so what only the audit hooks render reads as dead.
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
    News(crate::overlays::news::Message),
    /// The account panel's own.
    AccountDetails(crate::overlays::account_details::Message),
    /// The account chip's menu.
    AccountSummary(crate::overlays::account_summary::Message),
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
    /// The window background and the screens.
    pub screens: Element<'a, M>,
    /// The per-instance settings drawer, mounted under the content manager.
    pub instance_settings: Option<Element<'a, M>>,
    /// The content manager.
    pub content: Option<Element<'a, M>>,
    /// Whether the screen scrim is up.
    pub screen_shadow: bool,
    /// Whether the app scrim is up.
    pub app_shadow: bool,
    /// Whether the palette scrim is up.
    pub palette_shadow: bool,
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
    /// The notification centre.
    pub notifications: Element<'a, M>,
    /// The notification previews.
    pub toasts: Element<'a, M>,
    /// The crash prompt.
    pub crash: Option<Element<'a, M>>,
    /// The title bar.
    pub title_bar: Element<'a, M>,
    /// The command palette.
    pub palette: Option<Element<'a, M>>,
    /// The dialogs.
    pub dialogs: Element<'a, M>,
    /// The generic tooltip.
    pub tooltip: Option<Element<'a, M>>,
}

/// Assembles the layers in `app.slint`'s order.
pub fn view<'a, M: 'a>(layers: Layers<'a, M>) -> Element<'a, M> {
    let mut stack = stack![]
        .width(Length::Fill)
        .height(Length::Fill)
        .push(layers.screens)
        .push(Element::from(Scrim::new().wanted(layers.screen_shadow)));

    if let Some(instance_settings) = layers.instance_settings {
        stack = stack.push(instance_settings);
    }

    if let Some(content) = layers.content {
        stack = stack.push(content);
    }

    stack = stack.push(Element::from(Scrim::new().wanted(layers.app_shadow)));

    if let Some(settings) = layers.settings {
        stack = stack.push(below_bar(settings));
    }

    if let Some(dropdown) = layers.dropdown {
        stack = stack.push(dropdown);
    }

    if let Some(instance_menu) = layers.instance_menu {
        stack = stack.push(instance_menu);
    }

    if let Some(description_tooltip) = layers.description_tooltip {
        stack = stack.push(description_tooltip);
    }

    if let Some(music) = layers.music {
        stack = stack.push(below_bar(music));
    }

    if let Some(news) = layers.news {
        stack = stack.push(below_bar(news));
    }

    if let Some(account_details) = layers.account_details {
        stack = stack.push(below_bar(account_details));
    }

    if let Some(account_summary) = layers.account_summary {
        stack = stack.push(account_summary);
    }

    stack = stack
        .push(below_bar(layers.notifications))
        .push(below_bar(layers.toasts));

    if let Some(crash) = layers.crash {
        stack = stack.push(below_bar(crash));
    }

    stack = stack
        .push(layers.title_bar)
        .push(Element::from(Scrim::new().wanted(layers.palette_shadow)));

    if let Some(palette) = layers.palette {
        stack = stack.push(palette);
    }

    stack = stack.push(layers.dialogs);

    if let Some(tooltip) = layers.tooltip {
        stack = stack.push(tooltip);
    }

    stack.width(Length::Fill).height(Length::Fill).into()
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
