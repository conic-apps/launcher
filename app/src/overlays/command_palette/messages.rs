// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! Command palette messages, update dispatch, keyboard subscription, and
//! overlay view builder.

use iced::keyboard::{Key, key};
use iced::{Subscription, Task};
use instance::Instance;

use crate::overlays::command_palette::CommandPaletteOverlay;
use crate::overlays::content::controller::{resolve_icon, unknown_icon};
use crate::overlays::content::model::PendingImage;
use crate::shared::Shared;

use super::controller::CommandPalette;
use super::items::{Mode, RemoteResult, Row, Source};
use super::search;

/// The command palette's messages: the presses a surface reports, the keys a subscription
/// maps, and the two beats it waits for.
#[derive(Clone)]
pub enum Message {
    /// `Ctrl`/`⌘` + `/`, the app-wide binding whose handler is the command palette's.
    Toggle,
    /// The title bar opens the command palette.
    Open,
    /// The scrim, or a command that finishes its work.
    Close,
    /// The field's new value: the user typed.
    QueryChanged(String),
    /// Escape with text in the field.
    ClearQuery,
    /// Escape with an empty field, or Backspace on one, outside the root mode.
    BackToRoot,
    /// `ArrowUp` (`-1`) and `ArrowDown` (`1`).
    MoveSelection(i32),
    /// Backspace, which is the way out of a sub-mode only while the field is
    /// empty: with text in it the field edits and the command palette does nothing.
    Backspace,
    /// Escape: clear the query, leave the sub-mode, or close and go home.
    Escape,
    /// The 250ms debounce's beat, carrying the count that makes it current.
    Search(u64),
    /// A search answer, carrying the token the request went out under.
    Results {
        token: u64,
        results: Vec<RemoteResult>,
        failed: bool,
    },
    /// The project icons the results' icon pass decoded.
    Icons {
        token: u64,
        icons: Vec<(usize, Option<PendingImage>)>,
    },
    /// Enter, acting on the selected row.
    Submit,
    /// The instance list [`CommandPalette::open`] read.
    Instances(Vec<Instance>),
}

impl std::fmt::Debug for Message {
    /// `Instance` carries no `Debug` and the shell's messages are `Debug`, so its
    /// list is reported by its length.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Toggle => f.write_str("Toggle"),
            Self::Open => f.write_str(crate::localization::command_palette::command_text::open()),
            Self::Close => f.write_str(crate::localization::command_palette::command_text::close()),
            Self::QueryChanged(query) => f.debug_tuple("QueryChanged").field(query).finish(),
            Self::ClearQuery => f.write_str("ClearQuery"),
            Self::BackToRoot => f.write_str("BackToRoot"),
            Self::MoveSelection(delta) => f.debug_tuple("MoveSelection").field(delta).finish(),
            Self::Backspace => f.write_str("Backspace"),
            Self::Escape => f.write_str("Escape"),
            Self::Search(beat) => f.debug_tuple("Search").field(beat).finish(),
            Self::Results {
                token,
                results,
                failed,
            } => f
                .debug_struct("Results")
                .field("token", token)
                .field("results", &results.len())
                .field("failed", failed)
                .finish(),
            Self::Icons { token, icons } => f
                .debug_struct("Icons")
                .field("token", token)
                .field("icons", &icons.len())
                .finish(),
            Self::Submit => f.write_str("Submit"),
            Self::Instances(instances) => f
                .debug_tuple(crate::localization::command_palette::command_text::instances())
                .field(&instances.len())
                .finish(),
        }
    }
}

/// Applies one of the command palette's messages.
///
/// The presses that reach another surface are not messages: [`CommandPalette::click`]
/// and [`CommandPalette::perform`] return the [`super::items::Action`] for the shell to carry
/// out, which a message has nowhere to put.
pub fn update(
    command_palette: &mut CommandPalette,
    shared: &mut Shared,
    message: Message,
) -> Task<Message> {
    match message {
        Message::Toggle => command_palette.toggle(),
        Message::Open => {
            if command_palette.visible() {
                Task::none()
            } else {
                command_palette.open()
            }
        }
        Message::Close => {
            command_palette.close();

            Task::none()
        }
        Message::QueryChanged(query) => {
            if query == command_palette.query() {
                // A Backspace on an empty field in a sub-mode arrives as the same
                // query; the field's own no-op edit must not republish the list.
                if query.is_empty()
                    && command_palette.visible()
                    && command_palette.mode() != Mode::Root
                {
                    command_palette.back_to_root();
                }
                return Task::none();
            }
            command_palette.query_changed(query)
        }
        Message::ClearQuery => command_palette.clear_query(),
        Message::Submit => Task::none(),
        Message::BackToRoot => {
            command_palette.back_to_root();

            Task::none()
        }
        // The arrows belong to the command palette only while it is up: at rest they move
        // the game screen's instance selection, which is the shell's binding.
        Message::MoveSelection(_) if !command_palette.visible() => Task::none(),
        Message::MoveSelection(delta) => {
            command_palette.move_selection(delta);

            Task::none()
        }
        Message::Backspace => {
            if command_palette.visible()
                && command_palette.keyword().is_empty()
                && command_palette.mode() != Mode::Root
            {
                command_palette.back_to_root();
            }

            Task::none()
        }
        Message::Escape => {
            if !command_palette.visible() {
                return Task::none();
            }

            if !command_palette.query().is_empty() {
                return command_palette.clear_query();
            }

            if command_palette.mode() != Mode::Root {
                command_palette.back_to_root();

                return Task::none();
            }

            command_palette.close();
            shared.navigation.escape();

            Task::none()
        }
        // The beat settles the search's state and asks the site client for its
        // answer.
        Message::Search(beat) => {
            let Some(request) = command_palette.search(beat) else {
                return Task::none();
            };
            let token = request.token;
            Task::perform(
                async move {
                    let search = match request.source {
                        Source::CurseForge => search::search_curseforge(&request.keyword).await,
                        Source::Modrinth => search::search_modrinth(&request.keyword).await,
                    };
                    match search {
                        Ok(results) => (token, results, false),
                        Err(error) => {
                            log::error!("command palette search failed: {error}");
                            (token, Vec::new(), true)
                        }
                    }
                },
                |(token, results, failed)| Message::Results {
                    token,
                    results,
                    failed,
                },
            )
        }
        Message::Results {
            token,
            results,
            failed,
        } => {
            if !command_palette.accepts_token(token) {
                return Task::none();
            }
            let wanted: Vec<(usize, String)> = results
                .iter()
                .enumerate()
                .filter(|(_, result)| !result.icon_url.is_empty())
                .map(|(index, result)| (index, result.icon_url.clone()))
                .collect();
            command_palette.apply_results(token, results, failed);
            if wanted.is_empty() {
                return Task::none();
            }
            Task::perform(search::fetch_icons(wanted), move |icons| Message::Icons {
                token,
                icons,
            })
        }
        Message::Icons { token, icons } => {
            if !command_palette.accepts_token(token) {
                return Task::none();
            }
            let icons = icons
                .into_iter()
                .map(|(index, image)| {
                    let handle = image.and_then(resolve_icon).or_else(unknown_icon);
                    (index, handle)
                })
                .collect();
            command_palette.apply_icons(icons);
            Task::none()
        }
        Message::Instances(instances) => {
            command_palette.open_with(instances);

            Task::none()
        }
    }
}

/// The command palette's keys, as a subscription.
///
/// `iced::keyboard`'s only subscription is `listen`, which reports the events no
/// Backspace while it has focus. `event::listen_with` is the same listener with
/// the captured events kept, so the keys below arrive whether the command palette
/// input has focus or not.
///
/// Enter is not here: the command palette input's own submit handles it, and
/// catching it twice would launch twice.
pub fn subscription() -> Subscription<Message> {
    iced::event::listen_with(on_key)
}

fn on_key(
    event: iced::Event,
    status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    let iced::Event::Keyboard(iced::keyboard::Event::KeyPressed { key, modifiers, .. }) = event
    else {
        return None;
    };

    // The command key is the command key on macOS and control everywhere else,
    // which is iced's `command`.
    if modifiers.command() && key.as_ref() == Key::Character("/") {
        return Some(Message::Toggle);
    }

    match key.as_ref() {
        Key::Named(key::Named::Escape) => Some(Message::Escape),
        // A focused command palette input handles Backspace itself; the command palette only
        // sees keys the input left alone.
        Key::Named(key::Named::Backspace) if matches!(status, iced::event::Status::Ignored) => {
            Some(Message::Backspace)
        }
        Key::Named(key::Named::Enter) if matches!(status, iced::event::Status::Ignored) => {
            Some(Message::Submit)
        }
        Key::Named(key::Named::ArrowUp) => Some(Message::MoveSelection(-1)),
        Key::Named(key::Named::ArrowDown) => Some(Message::MoveSelection(1)),
        _ => None,
    }
}

/// The overlay the layer draws.
///
/// `hovered` is the row the pointer is over — the layer's own, since the pointer
/// is not the selection — and `window_width` is what the panel sizes against.
pub fn command_palette(
    state: &CommandPalette,
    hovered: Option<usize>,
    window_width: f32,
) -> CommandPaletteOverlay {
    let hovered = hovered
        .and_then(|index| state.key_of(index))
        .unwrap_or_default();

    CommandPaletteOverlay::new()
        .visible(state.visible())
        .mode(state.mode())
        .source(state.source())
        .target_name(state.target_name())
        .query(state.query())
        .items(state.rows().iter().map(Row::item).collect())
        .items_content_height(state.content_height())
        .selected_key(state.selected_key())
        .hovered_key(hovered)
        .selected_action_kind(state.selected_action_kind())
        .online_searching(state.searching())
        .online_error(state.error())
        .query_empty(state.keyword().is_empty())
        .window_width(window_width)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlays::command_palette::{ActionKind, EmptyKind, SectionKind, TitleKind};
    use crate::screens::Screen;

    fn instance(id: &str, name: &str) -> Instance {
        Instance {
            id: id.to_owned(),
            config: instance::InstanceConfig::new(name, "1.21"),
            ..Instance::default()
        }
    }

    fn opened(instances: Vec<Instance>) -> CommandPalette {
        let mut command_palette = CommandPalette::default();
        command_palette.open_with(instances);

        command_palette
    }

    fn shared() -> Shared {
        Shared::new(config::Config::default())
    }

    #[test]
    fn escape_empties_the_query_before_it_leaves_the_mode() {
        let mut shared = shared();
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());

        let _ = update(&mut command_palette, &mut shared, Message::Escape);

        assert_eq!(command_palette.query(), "");
        assert_eq!(command_palette.mode(), Mode::SearchOnline);

        let _ = update(&mut command_palette, &mut shared, Message::Escape);

        assert_eq!(command_palette.mode(), Mode::Root);
        assert!(command_palette.visible());
    }

    #[test]
    fn escape_at_the_root_closes_and_goes_home() {
        let mut shared = shared();
        shared.navigation.current = Screen::Launch;
        let mut command_palette = opened(Vec::new());

        let _ = update(&mut command_palette, &mut shared, Message::Escape);

        assert!(!command_palette.visible());
        assert_eq!(shared.navigation.current, Screen::Game);
    }

    #[test]
    fn backspace_leaves_a_sub_mode_only_while_the_field_is_empty() {
        let mut shared = shared();
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::LaunchInstance, Source::Modrinth);

        let _ = command_palette.query_changed("world".to_owned());
        let _ = update(&mut command_palette, &mut shared, Message::Backspace);
        assert_eq!(command_palette.mode(), Mode::LaunchInstance);

        let _ = command_palette.query_changed(String::new());
        let _ = update(&mut command_palette, &mut shared, Message::Backspace);
        assert_eq!(command_palette.mode(), Mode::Root);
    }

    #[test]
    fn the_arrows_are_the_palettes_only_while_it_is_up() {
        let mut shared = shared();
        let mut command_palette = opened(Vec::new());
        command_palette.close();

        let _ = update(&mut command_palette, &mut shared, Message::MoveSelection(1));

        assert_eq!(command_palette.selected_key(), "launch-instance");
    }

    #[test]
    fn the_strings_follow_the_mode_and_the_site() {
        assert_eq!(
            super::super::placeholder_text(Mode::Root, Source::Modrinth),
            "Search commands or instances…"
        );
        assert_eq!(
            super::super::placeholder_text(Mode::SearchOnline, Source::CurseForge),
            "Search on CurseForge…"
        );
        assert_eq!(
            super::super::breadcrumb_text(Mode::InstanceActions, Source::Modrinth, "World"),
            "World"
        );
        assert_eq!(
            super::super::breadcrumb_text(Mode::SearchOnline, Source::Modrinth, ""),
            "Search on Modrinth"
        );
        assert_eq!(
            super::super::empty_text(EmptyKind::TypeToSearch, Source::Modrinth),
            "Type keywords to search on Modrinth"
        );
        assert_eq!(
            super::super::empty_text(EmptyKind::Failed, Source::Modrinth),
            "Search failed, please try again"
        );
        assert_eq!(
            super::super::title_text(TitleKind::AddAccount, "Add game profile"),
            "Add game profile"
        );
        assert_eq!(super::super::title_text(TitleKind::None, "World"), "World");
        assert_eq!(super::super::author_text("jellysquid"), "by jellysquid");
        assert_eq!(super::super::author_text(""), "");
        assert_eq!(
            super::super::section_text(SectionKind::Commands),
            "Commands"
        );
        assert_eq!(super::super::section_text(SectionKind::None), "");
        assert_eq!(super::super::action_text(ActionKind::Launch), "Launch");
        assert_eq!(super::super::action_text(ActionKind::None), "");
    }

    #[test]
    fn the_overlay_is_built_from_the_projection() {
        let mut command_palette = opened(vec![instance("abc", "World")]);

        // The overlay keeps its fields to itself, so what a test can check is that
        // every mode builds one and that it answers the empty state's chain from
        // the inputs above.
        let overlay = super::command_palette(&command_palette, None, 840.0);
        assert_eq!(overlay.empty_kind(), EmptyKind::None);

        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let overlay = super::command_palette(&command_palette, None, 840.0);
        assert_eq!(overlay.empty_kind(), EmptyKind::TypeToSearch);

        // The pointer's row is drawn by key; off the rows there is none.
        assert_eq!(command_palette.key_of(0), None);
        assert_eq!(command_palette.key_of(99), None);
    }

    #[test]
    fn the_subscription_maps_the_keys_the_palette_owns() {
        let escape = key_event(
            Key::Named(key::Named::Escape),
            iced::keyboard::Modifiers::default(),
        );
        assert!(matches!(escape, Some(Message::Escape)));

        let down = key_event(
            Key::Named(key::Named::ArrowDown),
            iced::keyboard::Modifiers::default(),
        );
        assert!(matches!(down, Some(Message::MoveSelection(1))));

        let backspace = key_event(
            Key::Named(key::Named::Backspace),
            iced::keyboard::Modifiers::default(),
        );
        assert!(matches!(backspace, Some(Message::Backspace)));

        let toggle = key_event(
            Key::Character("/".into()),
            iced::keyboard::Modifiers::COMMAND,
        );
        assert!(matches!(toggle, Some(Message::Toggle)));

        // A plain `/` is typing, not the shortcut.
        let typed = key_event(
            Key::Character("/".into()),
            iced::keyboard::Modifiers::default(),
        );
        assert!(typed.is_none());
    }

    fn key_event(key: Key, modifiers: iced::keyboard::Modifiers) -> Option<Message> {
        on_key(
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key,
                physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
                location: iced::keyboard::Location::Standard,
                modifiers,
                text: None,
                repeat: false,
            }),
            iced::event::Status::Ignored,
            iced::window::Id::unique(),
        )
    }
}
