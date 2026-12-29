// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The content manager's overlay, composed from the open panel and detail views.

use crate::graphics::Tokens;
use crate::graphics::widgets::display::header_bar::ContentSource;
use crate::overlays::content::{
    details_panel, markdown_body, mods_panel, packs_panel, resourcepacks_panel, save_details_panel,
    saves_panel,
};
use crate::overlays::overlay_panel::OverlayPanel;
use iced::widget::{space, stack};
use iced::{Element, Length, Size};

use crate::overlays::content::controller::{Content, Grid, Message as Binding, Panel};
use crate::overlays::state::Message;

const MODS_SOURCES: &[ContentSource] = &[
    ContentSource::Local,
    ContentSource::Modrinth,
    ContentSource::CurseForge,
];
const RESOURCE_PACKS_SOURCES: &[ContentSource] = &[
    ContentSource::Local,
    ContentSource::Modrinth,
    ContentSource::CurseForge,
];
const PACKS_SOURCES: &[ContentSource] = &[ContentSource::Modrinth, ContentSource::CurseForge];

/// The filter form's presses, in the content controller's words.
fn filter_binding(message: crate::overlays::content::filter_panel::Message) -> Binding {
    use crate::overlays::content::filter_panel::Message as Filter;

    match message {
        Filter::Input(query) => Binding::Input(query),
        Filter::Search => Binding::Search,
        Filter::ChipClicked(value) => Binding::ChipClicked(value),
        Filter::VersionPagePrev => Binding::VersionPagePrev,
        Filter::VersionPageNext => Binding::VersionPageNext,
        Filter::ChipMeasured(_, _) => Binding::Search,
    }
}

/// The overlay, at `window_size`, drawing whichever of the four panels is open.
pub fn view<'a>(
    content: &'a Content,
    tokens: Tokens,
    window_size: Size,
    world_map: &'a crate::overlays::content::world_map_data::WorldMapBinding,
) -> Element<'a, Message> {
    // `ContentRoot` is mounted inside the game screen, below the title bar's
    // 44px, so its own height is the window less that band.
    let panel_height = (window_size.height - crate::window::title_bar::HEIGHT).max(0.0);
    let panel_size = Size::new(window_size.width, panel_height);
    let probe: OverlayPanel<'_, Message> =
        OverlayPanel::new(tokens, iced::widget::Space::new()).window_size(panel_size);
    let panel_width = probe.panel_width();

    let mounted = content.mounted_panel();
    let search = content.search();
    let build_filter_panel = || {
        content
            .filter_panel()
            .filters_loading(search.loading)
            .available_width((panel_width - 48.0 - 2.0 * 8.0 - 52.0 - 10.0).max(0.0))
    };

    let saves: Element<'a, Message> = if mounted == Some(Panel::Saves) {
        saves_panel::ContentSavesPanel::new(tokens)
            .empty_height(panel_height)
            .loading(content.local_loading(Grid::Saves))
            .cards(&content.saves.cards)
            .grid_height(content.saves.height)
            .scroll_back(content.scroll_back())
            .view()
            .map(|message| {
                Message::Content(match message {
                    saves_panel::Message::OpenSave(folder) => Binding::OpenSave(folder),
                    saves_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                    saves_panel::Message::RequestDeleteSave(folder, name) => {
                        Binding::RequestDeleteSave { folder, name }
                    }
                    saves_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                    saves_panel::Message::OpenLink(url) => Binding::OpenUrl(url),
                    saves_panel::Message::Scrolled {
                        offset,
                        viewport,
                        content,
                    } => Binding::Scrolled {
                        offset,
                        viewport,
                        content,
                    },
                    saves_panel::Message::ScrollToTop => Binding::ScrollToTop,
                })
            })
    } else {
        space().width(Length::Fill).height(Length::Fill).into()
    };

    let mods: Element<'a, Message> = if mounted == Some(Panel::Mods) {
        let mut panel = mods_panel::ContentModsPanel::new(tokens)
            .empty_height(panel_height)
            .sources(MODS_SOURCES)
            .source(content.source())
            .local_loading(content.local_loading(Grid::LocalMods))
            .filters_loading(search.loading)
            .filters_failed(search.failed)
            .local_cards(&content.local_mods.cards)
            .local_grid_height(content.local_mods.height)
            .remote_cards(&content.remote.cards)
            .remote_loading(content.remote_loading())
            .remote_loading_more(content.remote_loading_more())
            .remote_failed(content.remote_failed())
            .remote_offline(content.remote_offline())
            .remote_grid_height(content.remote.height)
            .scroll_back(content.scroll_back());
        if content.source() != ContentSource::Local {
            panel = panel.filter_panel(
                build_filter_panel()
                    .view(tokens)
                    .map(mods_panel::Message::Filter),
            );
        }
        panel.view().map(|message| {
            if let mods_panel::Message::Filter(inner) = message {
                return Message::Content(filter_binding(inner));
            }

            Message::Content(match message {
                mods_panel::Message::Filter(_) => Binding::Search,
                mods_panel::Message::SourceSelected(source) => Binding::SetSource(source),
                mods_panel::Message::SelectCard(id) => Binding::OpenDetail(id),
                mods_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                mods_panel::Message::DeleteSave(id) => Binding::DeleteLocal(id),
                mods_panel::Message::OpenUrl(url) => Binding::OpenUrl(url),
                mods_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                mods_panel::Message::Search => Binding::Search,
                mods_panel::Message::Retry => Binding::Retry,
                mods_panel::Message::Scrolled {
                    offset,
                    viewport,
                    content,
                } => Binding::Scrolled {
                    offset,
                    viewport,
                    content,
                },
                mods_panel::Message::ScrollToTop => Binding::ScrollToTop,
            })
        })
    } else {
        space().width(Length::Fill).height(Length::Fill).into()
    };

    let resourcepacks: Element<'a, Message> = if mounted == Some(Panel::ResourcePacks) {
        let mut panel = resourcepacks_panel::ContentResourcepacksPanel::new(tokens)
            .empty_height(panel_height)
            .sources(RESOURCE_PACKS_SOURCES)
            .source(content.source())
            .local_loading(content.local_loading(Grid::LocalResourcePacks))
            .filters_loading(search.loading)
            .filters_failed(search.failed)
            .local_cards(&content.local_resourcepacks.cards)
            .local_grid_height(content.local_resourcepacks.height)
            .remote_cards(&content.remote.cards)
            .remote_loading(content.remote_loading())
            .remote_loading_more(content.remote_loading_more())
            .remote_failed(content.remote_failed())
            .remote_offline(content.remote_offline())
            .remote_grid_height(content.remote.height)
            .scroll_back(content.scroll_back());
        if content.source() != ContentSource::Local {
            panel = panel.filter_panel(
                build_filter_panel()
                    .view(tokens)
                    .map(resourcepacks_panel::Message::Filter),
            );
        }
        panel.view().map(|message| {
            if let resourcepacks_panel::Message::Filter(inner) = message {
                return Message::Content(filter_binding(inner));
            }

            Message::Content(match message {
                resourcepacks_panel::Message::Filter(_) => Binding::Search,
                resourcepacks_panel::Message::SourceSelected(source) => Binding::SetSource(source),
                resourcepacks_panel::Message::SelectCard(id) => Binding::OpenDetail(id),
                resourcepacks_panel::Message::OpenPath(path) => Binding::OpenPath(path),
                resourcepacks_panel::Message::DeleteSave(id) => Binding::DeleteLocal(id),
                resourcepacks_panel::Message::OpenUrl(url) => Binding::OpenUrl(url),
                resourcepacks_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                resourcepacks_panel::Message::Search => Binding::Search,
                resourcepacks_panel::Message::Retry => Binding::Retry,
                resourcepacks_panel::Message::Scrolled {
                    offset,
                    viewport,
                    content,
                } => Binding::Scrolled {
                    offset,
                    viewport,
                    content,
                },
                resourcepacks_panel::Message::ScrollToTop => Binding::ScrollToTop,
            })
        })
    } else {
        space().width(Length::Fill).height(Length::Fill).into()
    };

    let packs: Element<'a, Message> = if mounted == Some(Panel::Packs) {
        packs_panel::ContentPacksPanel::new(tokens)
            .sources(PACKS_SOURCES)
            .source(content.source())
            .filters_loading(search.loading)
            .filters_failed(search.failed)
            .filter_panel(
                build_filter_panel()
                    .view(tokens)
                    .map(packs_panel::Message::Filter),
            )
            .remote_cards(&content.remote.cards)
            .remote_loading(content.remote_loading())
            .remote_loading_more(content.remote_loading_more())
            .remote_failed(content.remote_failed())
            .remote_offline(content.remote_offline())
            .remote_grid_height(content.remote.height)
            .scroll_back(content.scroll_back())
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
                    packs_panel::Message::DeleteFile(id, _) => Binding::DeleteLocal(id),
                    packs_panel::Message::OpenUrl(url) => Binding::OpenUrl(url),
                    packs_panel::Message::ToggleFavorite(id) => Binding::ToggleFavorite(id),
                    packs_panel::Message::Search => Binding::Search,
                    packs_panel::Message::Retry => Binding::Retry,
                    packs_panel::Message::Scrolled {
                        offset,
                        viewport,
                        content,
                    } => Binding::Scrolled {
                        offset,
                        viewport,
                        content,
                    },
                    packs_panel::Message::ScrollToTop => Binding::ScrollToTop,
                })
            })
    } else {
        space().width(Length::Fill).height(Length::Fill).into()
    };

    let remote_visible = content.remote_detail_visible();
    let save_visible = content.save_detail_visible();

    let detail_panel: Element<'a, Message> = if let Some(local) = content.local_mod_detail() {
        let body = details_panel::DetailBody::new(tokens)
            .remote_kind(crate::overlays::content::model::RemoteKind::Mods)
            .local_only(true)
            .title(local.name.clone())
            .icon(local.icon.clone())
            .icon_loading(local.icon_loading)
            .description(local.description.clone())
            .installed(true)
            .installed_version(local.version.clone())
            .installed_file_name(local.file_name())
            .mod_disabled(local.disabled)
            .view();

        details_panel::DetailPanel::new(tokens, body)
            .open(remote_visible)
            .window_size(panel_size)
            .view()
            .map(|message| {
                Message::Content(match message {
                    details_panel::Message::Close => Binding::CloseDetail,
                    details_panel::Message::Remove => Binding::Remove,
                    details_panel::Message::ToggleDisabled => Binding::ToggleDisabled,
                    details_panel::Message::OpenInstalledFolder => Binding::OpenInstalledFolder,
                    _ => Binding::CloseDetail,
                })
            })
    } else if let Some(card) = content.open_card() {
        let kind = content.kind();
        let mut detail = details_panel::DetailBody::new(tokens)
            .platform(content.detail_platform())
            .remote_kind(kind)
            .loading(content.detail_loading())
            .title(card.title.clone())
            .icon(card.icon.clone())
            .icon_loading(card.icon_loading)
            .project_url(card.link.clone())
            .description(card.description.clone())
            .favorited(content.detail_favorited())
            .can_remove(kind != crate::overlays::content::model::RemoteKind::Packs)
            .checking_installed(content.detail_checking_installed())
            .operating(content.detail_operating())
            .progress(content.detail_progress())
            .progress_max(content.detail_progress_max())
            .progress_text(content.detail_progress_text().to_owned())
            .installed_file_name(content.detail_installed_file_name())
            .mod_disabled(content.detail_mod_disabled())
            .upgrade_version(content.detail_upgrade_version());

        let document = content
            .detail
            .as_ref()
            .and_then(|detail| detail.body.as_ref());
        if let Some(loaded) = content.detail.as_ref() {
            detail = detail
                .title(loaded.title.clone())
                .icon(loaded.icon.clone())
                .icon_loading(loaded.icon_loading)
                .description(loaded.description.clone())
                .source(loaded.source_url.clone())
                .source_label(loaded.source_label.clone())
                .source_is_github(loaded.source_is_github)
                .downloads(loaded.downloads.clone())
                .followers(loaded.followers.clone())
                .has_followers(loaded.has_followers)
                .gallery(&loaded.gallery);
            if !loaded.project_url.is_empty() {
                detail = detail.project_url(loaded.project_url.clone());
            }
        }

        if let Some((installed, _)) = content.detail_installed.as_ref() {
            detail = detail.installed(*installed);
            let version = content.detail_installed_version();
            if !version.is_empty() {
                detail = detail.installed_version(version);
            }
        }

        if let Some(document) = document {
            detail = detail.body(
                markdown_body::MarkdownBody::new(tokens, document)
                    .sections_open(&content.detail_sections)
                    .images(&content.detail_body_images)
                    .loading_images(&content.detail_body_images_loading)
                    .view()
                    .map(|message| match message {
                        markdown_body::Message::LinkClicked(url) => {
                            details_panel::Message::LinkClicked(url)
                        }
                        markdown_body::Message::SectionToggled(index) => {
                            details_panel::Message::SectionToggled(index)
                        }
                        markdown_body::Message::Resized(_) => {
                            details_panel::Message::SectionToggled(usize::MAX)
                        }
                    }),
            );
        }

        let body = detail.view();
        let id = card.id.clone();

        details_panel::DetailPanel::new(tokens, body)
            .open(remote_visible)
            .window_size(panel_size)
            .view()
            .map(move |message| {
                Message::Content(match message {
                    details_panel::Message::OpenSource(url)
                    | details_panel::Message::LinkClicked(url) => Binding::OpenUrl(url),
                    details_panel::Message::Close => Binding::CloseDetail,
                    details_panel::Message::SectionToggled(index) => {
                        Binding::ToggleDetailSection(index)
                    }
                    details_panel::Message::ToggleFavorite => Binding::ToggleFavorite(id.clone()),
                    details_panel::Message::Download => Binding::Download,
                    details_panel::Message::SwitchVersion => Binding::SwitchVersion,
                    details_panel::Message::Upgrade => Binding::Upgrade,
                    details_panel::Message::ToggleDisabled => Binding::ToggleDisabled,
                    details_panel::Message::OpenInstalledFolder => Binding::OpenInstalledFolder,
                    details_panel::Message::Remove => Binding::Remove,
                    details_panel::Message::RequestCancel => Binding::RequestCancel,
                })
            })
    } else {
        space().into()
    };

    let save_detail_panel: Element<'a, Message> = if let Some(detail) = &content.save_detail {
        save_details_panel::SaveDetailsPanel::new(tokens, detail)
            .live_map(world_map.view())
            .open(save_visible)
            .window_size(panel_size)
            .view()
            .map(|message| {
                Message::Content(match message {
                    save_details_panel::Message::Close => Binding::CloseDetail,
                    save_details_panel::Message::OpenPath(folder) => Binding::OpenPath(folder),
                    save_details_panel::Message::Map(message) => Binding::Map(message),
                })
            })
    } else {
        space().into()
    };

    let close = Message::Content(Binding::Close);
    let mut overlays: Vec<Element<'a, Message>> = Vec::with_capacity(6);

    for (panel, visible) in [
        (saves, content.panel() == Some(Panel::Saves)),
        (mods, content.panel() == Some(Panel::Mods)),
        (resourcepacks, content.panel() == Some(Panel::ResourcePacks)),
        (packs, content.panel() == Some(Panel::Packs)),
    ] {
        overlays.push(
            OverlayPanel::new(tokens, panel)
                .window_size(panel_size)
                .panel_visible(visible)
                .on_closed(close.clone())
                .view(),
        );
    }

    overlays.push(detail_panel);
    overlays.push(save_detail_panel);

    let root: Element<'a, Message> = stack(overlays)
        .width(Length::Fill)
        .height(Length::Fill)
        .into();

    // `GameScreen` mounts `ContentRoot` inside the screen stack, below the title
    // bar's 44px.
    iced::widget::container(root)
        .width(iced::Length::Fill)
        .height(iced::Length::Fill)
        .padding(iced::Padding {
            top: crate::screens::game::TITLE_BAR_HEIGHT,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        })
        .into()
}
