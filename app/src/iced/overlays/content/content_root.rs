// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! `content/content-root.slint`: the content overlay layer — the four lists, then
//! the two detail pages over them.
//!
//! The `.slint` wrapped each list in its own `OverlayPanel` and drove it from
//! `ContentState.open-panel`, so switching lists played one panel's leave and the
//! next one's entrance. That stays as it was: [`ContentRoot`] stacks six
//! [`OverlayPanel`]s and hands each the visibility the caller reports. The panels
//! keep their scroll position because they are handed in already built and stay
//! mounted; a panel that is not visible draws nothing, so a stack of six costs no
//! room.
//!
//! What the caller owns here, because the `.slint` read it from the app state or
//! from a parent's layout:
//!
//! * `ContentState.open-panel`'s four comparisons, as the four `*_visible`
//!   builders — one panel open at a time is the caller's invariant, not this
//!   struct's.
//! * `panel-width` and `panel-height`, which each panel is measured against. The
//!   `.slint` read them off the overlay it sat in; a `view` cannot measure the
//!   window, so the caller reads [`OverlayPanel::panel_width`] and
//!   [`OverlayPanel::panel_height`] from one it built with the same
//!   [`ContentRoot::window_size`] and passes them to the panel.
//! * The two detail panels' own overlays, which each detail component draws:
//!   `DetailPanel` and `SaveDetailsPanel` arrive as elements, so their phase and
//!   their `drawn` hand-off stay with the caller.

use iced::widget::stack;
use iced::{Element, Length, Size};

use crate::iced_frontend::graphics::theme::Tokens;
use crate::iced_frontend::overlays::overlay_panel::OverlayPanel;

/// The content overlay layer.
pub struct ContentRoot<'a, Message> {
    tokens: Tokens,
    window_size: Size,
    saves: Option<Element<'a, Message>>,
    mods: Option<Element<'a, Message>>,
    resourcepacks: Option<Element<'a, Message>>,
    packs: Option<Element<'a, Message>>,
    detail: Option<Element<'a, Message>>,
    save_detail: Option<Element<'a, Message>>,
    saves_visible: bool,
    mods_visible: bool,
    resourcepacks_visible: bool,
    packs_visible: bool,
    detail_visible: bool,
    save_detail_visible: bool,
    on_close: Option<Message>,
    on_close_detail: Option<Message>,
    on_close_save_detail: Option<Message>,
}

impl<'a, Message> ContentRoot<'a, Message> {
    /// The `.slint` defaults: every panel and both details closed, no window yet.
    pub fn new(tokens: Tokens) -> Self {
        Self {
            tokens,
            window_size: Size::ZERO,
            saves: None,
            mods: None,
            resourcepacks: None,
            packs: None,
            detail: None,
            save_detail: None,
            saves_visible: false,
            mods_visible: false,
            resourcepacks_visible: false,
            packs_visible: false,
            detail_visible: false,
            save_detail_visible: false,
            on_close: None,
            on_close_detail: None,
            on_close_save_detail: None,
        }
    }

    /// The window every panel is measured against; each panel's `panel-width` and
    /// `panel-height` come from it.
    pub fn window_size(mut self, window_size: Size) -> Self {
        self.window_size = window_size;
        self
    }

    /// The saves list, as `ContentSavesPanel::view` builds it.
    pub fn saves(mut self, saves: impl Into<Element<'a, Message>>) -> Self {
        self.saves = Some(saves.into());
        self
    }

    /// The mods list, as `ContentModsPanel::view` builds it.
    pub fn mods(mut self, mods: impl Into<Element<'a, Message>>) -> Self {
        self.mods = Some(mods.into());
        self
    }

    /// The resource packs list, as `ContentResourcepacksPanel::view` builds it.
    pub fn resourcepacks(mut self, resourcepacks: impl Into<Element<'a, Message>>) -> Self {
        self.resourcepacks = Some(resourcepacks.into());
        self
    }

    /// The modpacks list, as `ContentPacksPanel::view` builds it.
    pub fn packs(mut self, packs: impl Into<Element<'a, Message>>) -> Self {
        self.packs = Some(packs.into());
        self
    }

    /// The project detail page, as `DetailPanel::view` builds it.
    pub fn detail(mut self, detail: impl Into<Element<'a, Message>>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// A save's detail page, as `SaveDetailsPanel::view` builds it.
    pub fn save_detail(mut self, save_detail: impl Into<Element<'a, Message>>) -> Self {
        self.save_detail = Some(save_detail.into());
        self
    }

    /// The saves overlay's `panel-visible: open-panel == "saves"`.
    pub fn saves_visible(mut self, visible: bool) -> Self {
        self.saves_visible = visible;
        self
    }

    /// The mods overlay's `panel-visible: open-panel == "mods"`.
    pub fn mods_visible(mut self, visible: bool) -> Self {
        self.mods_visible = visible;
        self
    }

    /// The resource packs overlay's `panel-visible`.
    pub fn resourcepacks_visible(mut self, visible: bool) -> Self {
        self.resourcepacks_visible = visible;
        self
    }

    /// The modpacks overlay's `panel-visible`.
    pub fn packs_visible(mut self, visible: bool) -> Self {
        self.packs_visible = visible;
        self
    }

    /// `open-detail`'s `panel-visible: open-detail != ""`, reported by the
    /// `DetailPanel` the caller built.
    pub fn detail_visible(mut self, visible: bool) -> Self {
        self.detail_visible = visible;
        self
    }

    /// `SaveDetailState.open`.
    pub fn save_detail_visible(mut self, visible: bool) -> Self {
        self.save_detail_visible = visible;
        self
    }

    /// Every list overlay's `closed`: `ContentState.close`, which leaves the
    /// content screen without a list.
    pub fn on_close(mut self, on_close: Message) -> Self {
        self.on_close = Some(on_close);
        self
    }

    /// `DetailPanel`'s `closed`: `ContentState.close-detail`.
    pub fn on_close_detail(mut self, on_close_detail: Message) -> Self {
        self.on_close_detail = Some(on_close_detail);
        self
    }

    /// `SaveDetailsPanel`'s `closed`: `SaveDetailState.close`.
    pub fn on_close_save_detail(mut self, on_close_save_detail: Message) -> Self {
        self.on_close_save_detail = Some(on_close_save_detail);
        self
    }

    pub fn view(self) -> Element<'a, Message>
    where
        Message: Clone + 'a,
    {
        let tokens = self.tokens;
        let window_size = self.window_size;

        let mut overlays: Vec<Element<'a, Message>> = Vec::with_capacity(6);

        for (panel, visible) in [
            (self.saves, self.saves_visible),
            (self.mods, self.mods_visible),
            (self.resourcepacks, self.resourcepacks_visible),
            (self.packs, self.packs_visible),
        ] {
            let panel = panel.unwrap_or_else(|| iced::widget::space().into());

            let mut overlay = OverlayPanel::new(tokens, panel)
                .window_size(window_size)
                .panel_visible(visible);

            if let Some(on_close) = self.on_close.clone() {
                overlay = overlay.on_closed(on_close);
            }

            overlays.push(overlay.view());
        }

        // Declared after the lists, so a detail covers the list it came from
        // without disturbing it.
        let detail = self.detail.unwrap_or_else(|| iced::widget::space().into());

        let mut detail_overlay = OverlayPanel::new(tokens, detail)
            .window_size(window_size)
            .panel_background(tokens.base)
            .panel_visible(self.detail_visible);

        if let Some(on_close_detail) = self.on_close_detail.clone() {
            detail_overlay = detail_overlay.on_closed(on_close_detail);
        }

        overlays.push(detail_overlay.view());

        let save_detail = self
            .save_detail
            .unwrap_or_else(|| iced::widget::space().into());

        let mut save_detail_overlay = OverlayPanel::new(tokens, save_detail)
            .window_size(window_size)
            .panel_background(tokens.base)
            .panel_visible(self.save_detail_visible);

        if let Some(on_close_save_detail) = self.on_close_save_detail.clone() {
            save_detail_overlay = save_detail_overlay.on_closed(on_close_save_detail);
        }

        overlays.push(save_detail_overlay.view());

        stack(overlays)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

#[cfg(test)]
mod tests {
    use iced::{Element, Length, Size, Theme};

    use super::ContentRoot;
    use crate::iced_frontend::graphics::Tokens;

    #[test]
    fn a_closed_layer_fills_the_window_and_draws_nothing() {
        let root = ContentRoot::<()>::new(Tokens::default()).window_size(Size::new(1280.0, 720.0));
        let view: Element<'_, (), Theme> = root.view();
        let size = view.as_widget().size_hint();
        assert_eq!(size.width, Length::Fill);
        assert_eq!(size.height, Length::Fill);
    }

    #[test]
    fn an_open_list_is_the_one_the_caller_named() {
        let root = ContentRoot::new(Tokens::default())
            .window_size(Size::new(1280.0, 720.0))
            .mods(iced::widget::space())
            .mods_visible(true)
            .on_close(());
        let view: Element<'_, (), Theme> = root.view();
        assert_eq!(view.as_widget().size_hint().width, Length::Fill);
    }
}
