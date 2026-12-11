// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The content manager's overlay, composed from the binding's four grids.
//!
//! The composition lives here rather than in `bindings::content` because
//! `ContentRoot` clones the message it hands to each panel's backdrop, so its
//! message has to be `Clone` — and it is the shell's message that is, which is why
//! the panels are mapped into it here and not into the binding's own.
//!
//! What is not composed yet: the two detail panels. Their bodies are
//! `details_panel` and `save_details_panel`, and what feeds them is the card that
//! was opened — the binding knows which card, not yet the rows either body draws,
//! so the slots stay empty and are named as the last piece of this overlay.

use crate::iced_frontend::graphics::Tokens;
use crate::iced_frontend::overlays::content::filter_panel::FilterPanel;
use crate::iced_frontend::overlays::content::{
    content_root::ContentRoot, details_panel, markdown_body, mods_panel, packs_panel,
    resourcepacks_panel, save_details_panel, saves_panel,
};
use iced::{Element, Size};

use super::app::Message;
use super::bindings::content::{Content, Message as Binding, Panel};

/// The filter form's presses, in the content binding's words.
fn filter_binding(
    message: crate::iced_frontend::overlays::content::filter_panel::Message,
) -> Binding {
    use crate::iced_frontend::overlays::content::filter_panel::Message as Filter;

    match message {
        Filter::Input(query) => Binding::Input(query),
        Filter::Search => Binding::Search,
        Filter::ChipClicked(value) => Binding::ChipClicked(value),
        Filter::VersionPagePrev => Binding::VersionPagePrev,
        Filter::VersionPageNext => Binding::VersionPageNext,
        // The form measures a chip to wrap its row; the binding already knows the
        // heights, so a measurement has nothing to say.
        Filter::ChipMeasured(_, _) => Binding::Search,
    }
}

/// The overlay, at `window_size`, drawing whichever of the four panels is open.
pub fn view<'a>(
    content: &'a Content,
    tokens: Tokens,
    window_size: Size,
    catalog: &'a crate::iced_frontend::i18n::Catalog,
    filter: Option<&'a FilterPanel>,
    world_map: &'a crate::iced_frontend::bindings::world_map::WorldMapBinding,
) -> Element<'a, Message> {
    // The `.slint` hands each panel the enclosing `OverlayPanel`'s own size, which
    // is the window less its margin; a panel built without one is zero-sized and
    // draws nothing.
    let probe: crate::iced_frontend::overlays::overlay_panel::OverlayPanel<'_, Message> =
        crate::iced_frontend::overlays::overlay_panel::OverlayPanel::new(
            tokens,
            iced::widget::Space::new(),
        )
        .window_size(window_size);
    let panel_width = probe.panel_width();
    let panel_height = window_size.height;

    let saves = saves_panel::ContentSavesPanel::new(tokens)
        .panel_width(panel_width)
        .panel_height(panel_height)
        .title(catalog.t("ContentSavesPanel", "Saves").to_owned())
        .empty_description(
            catalog
                .t(
                    "ContentSavesPanel",
                    "Consider launching the game and creating some saves",
                )
                .to_owned(),
        )
        .cards(&content.saves.cards)
        .grid_height(content.saves.height)
        .view()
        .map(|message| {
            Message::Content(match message {
                // The save's detail panel is the piece this overlay still owes, so
                // opening one has nowhere to go yet.
                saves_panel::Message::OpenSave(folder) => Binding::OpenSave(folder),
                saves_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                saves_panel::Message::RequestDeleteSave(folder, name) => {
                    Binding::RequestDeleteSave { folder, name }
                }
                saves_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                saves_panel::Message::OpenLink(url) => Binding::OpenPath(url),
            })
        });

    let mods = mods_panel::ContentModsPanel::new(tokens)
        .panel_width(panel_width)
        .panel_height(panel_height)
        .title(catalog.t("ContentModsPanel", "Mods").to_owned())
        // `ContentState.source` decides whether the remote half — its filter form
        // and its cards — is up at all.
        .source(content.source())
        .filter_panel(filter.map_or_else(
            || iced::widget::space().into(),
            |panel| panel.view(tokens).map(mods_panel::Message::Filter),
        ))
        .local_cards(&content.local_mods.cards)
        .local_grid_height(content.local_mods.height)
        .remote_cards(&content.remote.cards)
        .remote_loading(content.remote_loading)
        .remote_failed(content.remote_failed)
        .remote_offline(content.remote_offline)
        .remote_grid_height(content.remote.height)
        .view()
        .map(|message| {
            // `Filter` is the one arm that is already a binding message.
            if let mods_panel::Message::Filter(inner) = message {
                return Message::Content(filter_binding(inner));
            }

            Message::Content(match message {
                mods_panel::Message::Filter(_) => Binding::Search,
                mods_panel::Message::SourceSelected(source) => Binding::SetSource(source),
                mods_panel::Message::SelectCard(id) => Binding::OpenDetail(id),
                mods_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                mods_panel::Message::OpenUrl(url) => Binding::OpenPath(url),
                mods_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                mods_panel::Message::Search => Binding::Search,
                mods_panel::Message::Retry => Binding::Retry,
                mods_panel::Message::PageChange(page) => Binding::GoToPage(page),
                mods_panel::Message::DeleteSave(folder) => Binding::OpenPath(folder),
            })
        });

    let resourcepacks = resourcepacks_panel::ContentResourcepacksPanel::new(tokens)
        .panel_width(panel_width)
        .panel_height(panel_height)
        .title(
            catalog
                .t("ContentResourcepacksPanel", "Resource Packs")
                .to_owned(),
        )
        .source(content.source())
        .filter_panel(filter.map_or_else(
            || iced::widget::space().into(),
            |panel| panel.view(tokens).map(resourcepacks_panel::Message::Filter),
        ))
        .local_cards(&content.local_resourcepacks.cards)
        .local_grid_height(content.local_resourcepacks.height)
        .remote_cards(&content.remote.cards)
        .remote_loading(content.remote_loading)
        .remote_failed(content.remote_failed)
        .remote_offline(content.remote_offline)
        .remote_grid_height(content.remote.height)
        .view()
        .map(|message| {
            if let resourcepacks_panel::Message::Filter(inner) = message {
                return Message::Content(filter_binding(inner));
            }

            Message::Content(match message {
                resourcepacks_panel::Message::Filter(_) => Binding::Search,
                resourcepacks_panel::Message::SourceSelected(source) => Binding::SetSource(source),
                resourcepacks_panel::Message::SelectCard(id) => Binding::OpenDetail(id),
                resourcepacks_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                resourcepacks_panel::Message::OpenUrl(url) => Binding::OpenPath(url),
                resourcepacks_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                resourcepacks_panel::Message::Search => Binding::Search,
                resourcepacks_panel::Message::Retry => Binding::Retry,
                resourcepacks_panel::Message::PageChange(page) => Binding::GoToPage(page),
                resourcepacks_panel::Message::DeleteSave(folder) => Binding::OpenPath(folder),
            })
        });

    let packs = packs_panel::ContentPacksPanel::new(tokens)
        .panel_width(panel_width)
        .panel_height(panel_height)
        .title(catalog.t("ContentPacksPanel", "Modpacks").to_owned())
        .source(content.source())
        .filter_panel(filter.map_or_else(
            || iced::widget::space().into(),
            |panel| panel.view(tokens).map(packs_panel::Message::Filter),
        ))
        .remote_cards(&content.remote.cards)
        .remote_loading(content.remote_loading)
        .remote_failed(content.remote_failed)
        .remote_offline(content.remote_offline)
        .remote_grid_height(content.remote.height)
        .view()
        .map(|message| {
            if let packs_panel::Message::Filter(inner) = message {
                return Message::Content(filter_binding(inner));
            }

            Message::Content(match message {
                packs_panel::Message::Filter(_) => Binding::Search,
                packs_panel::Message::SourceSelected(source) => Binding::SetSource(source),
                packs_panel::Message::SelectCard(id) => Binding::OpenDetail(id),
                packs_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                packs_panel::Message::OpenUrl(url) => Binding::OpenPath(url),
                packs_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                packs_panel::Message::Search => Binding::Search,
                packs_panel::Message::Retry => Binding::Retry,
                packs_panel::Message::PageChange(page) => Binding::GoToPage(page),
                // No counterpart: the domain crates have no use case for deleting
                // a modpack's file.
                packs_panel::Message::DeleteFile(_, _) => return Message::ContentIgnored,
            })
        });

    // The project detail draws what the card already carries. Its gallery and its
    // version rows come from the request the card's own page makes, which the
    // binding files as a parsed list rather than as one item's detail — that is
    // the last piece of this overlay.
    let mut root = ContentRoot::new(tokens)
        .window_size(window_size)
        .saves(saves)
        .mods(mods)
        .resourcepacks(resourcepacks)
        .packs(packs)
        .saves_visible(content.panel() == Some(Panel::Saves))
        .mods_visible(content.panel() == Some(Panel::Mods))
        .resourcepacks_visible(content.panel() == Some(Panel::ResourcePacks))
        .packs_visible(content.panel() == Some(Panel::Packs))
        .on_close(Message::Content(Binding::Close))
        .on_close_detail(Message::Content(Binding::CloseDetail));

    if let Some(card) = &content.open_card() {
        let mut detail = details_panel::DetailBody::new(tokens)
            .title(card.title.clone())
            .icon(card.icon.clone())
            .description(card.description.clone())
            .favorited(card.favorited);

        // The fetched half: what the project's own page adds to the card the list
        // already had. The body is the one element iced measures, so it is built
        // here from the parsed document.
        let document = content
            .detail
            .as_ref()
            .and_then(|detail| detail.body.as_ref());
        if let Some(loaded) = content.detail.as_ref() {
            detail = detail
                .title(loaded.title.clone())
                .icon(loaded.icon.clone())
                .description(loaded.description.clone())
                .source(loaded.source_url.clone())
                .source_label(loaded.source_label.clone())
                .source_is_github(loaded.source_is_github)
                .downloads(loaded.downloads.clone())
                .followers(loaded.followers.clone())
                .has_followers(loaded.has_followers)
                .gallery(&loaded.gallery);
        }

        // `detail-installed-version`: the line under the pill, which the disk's
        // answer fills in after the page.
        if let Some((installed, version)) = content.detail_installed.as_ref() {
            detail = detail.installed(*installed).installed_text(
                crate::iced_frontend::i18n::tr("DetailBody", "Installed: {}")
                    .replace("{}", version),
            );
        }

        // The body's own three presses are the panel's: a link opens, a
        // `<details>` row toggles, and a re-wrap is iced's to do.
        if let Some(document) = document {
            detail = detail.body(
                markdown_body::MarkdownBody::new(tokens, document)
                    .view()
                    .map(|message| match message {
                        markdown_body::Message::LinkClicked(url) => {
                            details_panel::Message::LinkClicked(url)
                        }
                        markdown_body::Message::SectionToggled(index) => {
                            details_panel::Message::SectionToggled(index)
                        }
                        // iced relays a document out itself; nothing produces this.
                        markdown_body::Message::Resized(_) => {
                            details_panel::Message::SectionToggled(usize::MAX)
                        }
                    }),
            );
        }

        let body = detail.view();

        let id = card.id.clone();

        let panel = details_panel::DetailPanel::new(tokens, body)
            .open(true)
            .window_size(window_size)
            .view()
            .map(move |message| {
                Message::Content(match message {
                    details_panel::Message::OpenSource(url)
                    | details_panel::Message::LinkClicked(url) => Binding::OpenPath(url),
                    details_panel::Message::Close => Binding::CloseDetail,
                    // A `<details>` row in the body is the body's own state.
                    details_panel::Message::SectionToggled(_) => return Message::ContentIgnored,
                    details_panel::Message::ToggleFavorite => Binding::ToggleFavorite(id.clone()),
                    // The install and the cancel are the content-install use case's,
                    // which has no iced caller yet; the panel reports them and the
                    // shell names that rather than pretending to act.
                    details_panel::Message::Download
                    | details_panel::Message::Remove
                    | details_panel::Message::RequestCancel => return Message::ContentIgnored,
                })
            });

        root = root
            .detail(panel)
            .detail_visible(true)
            .on_close_detail(Message::Content(Binding::CloseDetail));
    }

    if let Some(detail) = &content.save_detail {
        let panel = save_details_panel::SaveDetailsPanel::new(tokens, detail)
            .live_map(world_map.view(&detail.folder, &detail.instance_id))
            .open(true)
            .window_size(window_size)
            .view()
            .map(|message| {
                Message::Content(match message {
                    save_details_panel::Message::Close => Binding::CloseDetail,
                    save_details_panel::Message::OpenPath(folder) => Binding::OpenPath(folder),
                    save_details_panel::Message::Map(message) => Binding::Map(message),
                })
            });

        root = root
            .save_detail(panel)
            .save_detail_visible(true)
            .on_close_save_detail(Message::Content(Binding::CloseDetail));
    }

    // `app.slint` mounts the screens below the title bar's 44px and the content
    // layer with them, so the panel's own top edge is under the bar.
    iced::widget::container(root.view())
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .padding(iced::Padding {
            top: super::screens::game::TITLE_BAR_HEIGHT,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .into()
}
