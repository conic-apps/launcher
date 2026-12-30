// Conic Launcher
// Copyright 2022-2026 ConicMC developers. All rights reserved.
// SPDX-License-Identifier: GPL-3.0-only

//! The command palette's state, actions, search debounce and shell bindings.

use std::time::Duration;

use iced::Task;
use iced::widget::image::Handle;
use instance::{Instance, SortBy};

use crate::overlays::command_palette::{ActionKind, EmptyKind, SectionKind};
use crate::screens::{Navigation, Screen};
use crate::shared::{Dialog, Dialogs};

use super::items::{
    Command, Row, command_row, commands, instance_command_row, instance_commands, instance_row,
    loader_name,
};

pub use super::items::{
    Action, InstanceCommandKind, Mode, RemoteResult, Source, Span, Viewport, reveal,
};
pub use super::messages::{Message, command_palette, subscription, update};
pub(crate) use super::shell::{command_palette_focus, command_palette_unfocus};

pub const SEARCH_DELAY: Duration = Duration::from_millis(250);

pub const SEARCH_LIMIT: usize = 20;

pub const ICON_TIMEOUT: Duration = Duration::from_secs(10);

pub const LABEL_HEIGHT: f32 = 23.0;

pub const ROW_HEIGHT: f32 = 40.0;

pub const ROW_HEIGHT_TAGGED: f32 = 46.0;

/// The instance an "instance-actions" sub-menu belongs to, and the name the
/// breadcrumb shows for it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Target {
    id: String,
    name: String,
}

/// The search a live debounce beat asks for, for its client to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    /// The token the answer must come back under; [`CommandPalette::apply_results`]
    /// drops one for any other.
    pub token: u64,
    /// The trimmed query.
    pub keyword: String,
    pub source: Source,
}

/// Everything here is either a projection of the domain or a choice the command palette
/// alone reads. The pointer's row and the list's scroll are not: both are
/// transient, so they stay with the layer that draws them.
#[derive(Clone, Default)]
pub struct CommandPalette {
    visible: bool,
    mode: Mode,
    source: Source,
    query: String,
    target: Option<Target>,
    /// The rows on screen, each carrying its heading's height and its offset.
    rows: Vec<Row>,
    /// The online search's rows, which the list draws while the mode is online.
    results: Vec<Row>,
    /// The instance list, read on the way in.
    instances: Vec<Instance>,
    selected: usize,
    /// The key of the selected row: the selection is *drawn* by key, so a list
    /// that changes under a stable index still marks the row it had.
    selected_key: String,
    /// Bumped whenever the selected key changes, which is when the layer reveals
    /// the row.
    selected_seq: u64,
    /// Bumped whenever the list is replaced, which is when the layer scrolls back
    /// to the top.
    items_seq: u64,
    searching: bool,
    error: bool,
    /// Bumped on every search, so an answer for a request the user has typed past
    /// is dropped.
    token: u64,
    /// The live debounce deadline: a beat carrying an older count is one a later
    /// keystroke overtook.
    beat: u64,
}

impl CommandPalette {
    pub fn visible(&self) -> bool {
        self.visible
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn source(&self) -> Source {
        self.source
    }

    /// The field's text, untrimmed.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// The trimmed query — the keyword as a search takes it.
    pub fn keyword(&self) -> &str {
        self.query.trim()
    }

    pub(super) fn rows(&self) -> &[Row] {
        &self.rows
    }

    pub fn content_height(&self) -> f32 {
        self.rows
            .iter()
            .map(|row| row.label_height() + row.row_height())
            .sum()
    }

    pub fn selected_key(&self) -> &str {
        &self.selected_key
    }

    pub fn selected_action_kind(&self) -> ActionKind {
        self.rows
            .get(self.selected)
            .map_or(ActionKind::None, |row| row.action_kind)
    }

    pub fn perform_selected(
        &mut self,
        dialogs: &mut Dialogs,
        navigation: &mut Navigation,
    ) -> Option<Action> {
        let selected = self.selected;

        self.perform(dialogs, navigation, selected)
    }

    pub fn selected_span(&self) -> Option<Span> {
        self.rows.get(self.selected).map(Row::span)
    }

    /// Whether `token` is still the search the command palette is waiting for.
    pub fn accepts_token(&self, token: u64) -> bool {
        token == self.token
    }

    pub fn empty_kind(&self) -> EmptyKind {
        if self.mode == Mode::InstanceActions && self.rows.is_empty() {
            return EmptyKind::NoMatches;
        }
        if self.mode != Mode::SearchOnline {
            return EmptyKind::None;
        }
        if self.searching {
            return EmptyKind::Searching;
        }
        if self.keyword().is_empty() {
            return EmptyKind::TypeToSearch;
        }
        if self.error {
            return EmptyKind::Failed;
        }
        EmptyKind::None
    }

    /// The key of the row at `index`, which is what the pointer's row is drawn
    /// against, because the pointer is not the selection.
    pub fn key_of(&self, index: usize) -> Option<&str> {
        self.rows.get(index).map(|row| row.key.as_str())
    }

    pub fn searching(&self) -> bool {
        self.searching
    }

    pub fn error(&self) -> bool {
        self.error
    }

    pub fn items_seq(&self) -> u64 {
        self.items_seq
    }

    pub fn selected_seq(&self) -> u64 {
        self.selected_seq
    }

    /// The instance the sub-menu belongs to, which the breadcrumb shows.
    pub fn target_name(&self) -> &str {
        self.target
            .as_ref()
            .map_or("", |target| target.name.as_str())
    }

    /// Opens the command palette: reads the instance list on the runtime, then resets the
    /// projection when it lands.
    pub fn open(&mut self) -> Task<Message> {
        // Read from the crate rather than borrowed from the game screen's rows,
        // which are the grouped, filtered model and not the instance list the
        // command palette filters. `list_instances` sorts by last played itself.
        Task::perform(
            async {
                instance::list_instances(SortBy::Playtime)
                    .await
                    .unwrap_or_default()
            },
            Message::Instances,
        )
    }

    /// The reset [`CommandPalette::open`] performs, for a list already read.
    pub fn open_with(&mut self, instances: Vec<Instance>) {
        self.instances = instances;
        self.mode = Mode::Root;
        self.source = Source::Modrinth;
        self.target = None;
        self.results.clear();
        self.searching = false;
        self.error = false;
        self.token += 1;
        self.beat += 1;
        self.query.clear();
        self.visible = true;
        self.publish(true);
    }

    pub fn close(&mut self) {
        self.visible = false;
    }

    /// The `Ctrl`/`⌘` + `/` shortcut.
    pub fn toggle(&mut self) -> Task<Message> {
        if self.visible {
            self.close();

            Task::none()
        } else {
            self.open()
        }
    }

    /// Opens a sub-mode of the root: the way in and the way back are one level.
    pub fn enter_mode(&mut self, mode: Mode, source: Source) {
        self.target = None;
        self.set_mode(mode, source);
    }

    /// Opens one instance's five operations, in place of the row that was
    /// chosen. The instance is not selected here: that happens when one of the
    /// operations is chosen, so backing out leaves the game screen where it was.
    pub fn enter_instance_actions(&mut self, id: String, name: String) {
        self.selected = 0;
        self.target = Some(Target { id, name });
        self.set_mode(Mode::InstanceActions, Source::Modrinth);
    }

    pub fn back_to_root(&mut self) {
        self.enter_mode(Mode::Root, self.source);
    }

    fn set_mode(&mut self, mode: Mode, source: Source) {
        self.mode = mode;
        self.source = source;
        self.reset_search();
        self.query.clear();
        self.beat += 1;
        self.publish(true);
    }

    /// The user typed: the selection goes back to the first row, an emptied query
    /// resets the results at once rather than 250ms later, and the deadline is
    /// armed.
    pub fn query_changed(&mut self, query: String) -> Task<Message> {
        self.query = query;
        self.selected = 0;

        if self.mode == Mode::SearchOnline && self.keyword().is_empty() {
            self.reset_search();
        }

        self.publish(true);
        self.arm()
    }

    pub fn clear_query(&mut self) -> Task<Message> {
        self.query_changed(String::new())
    }

    fn arm(&mut self) -> Task<Message> {
        self.beat += 1;
        let beat = self.beat;

        Task::perform(
            async move { tokio::time::sleep(SEARCH_DELAY).await },
            move |()| Message::Search(beat),
        )
    }

    /// `ArrowUp` (`-1`) and `ArrowDown` (`1`), wrapping at both ends.
    pub fn move_selection(&mut self, delta: i32) {
        let count = self.rows.len();
        if count == 0 {
            return;
        }

        let next = (self.selected as i32 + delta).rem_euclid(count as i32) as usize;
        self.select(next);
    }

    /// Moves the selection to `index`, ignoring one past the end.
    pub fn select(&mut self, index: usize) {
        if index >= self.rows.len() {
            return;
        }

        self.selected = index;
        self.push_selection();
    }

    /// A press on a row: the first moves the selection to it, the second opens it.
    /// Enter opens the selection outright, so the pointer and the keyboard reach
    /// the same row in the same two steps.
    pub fn click(
        &mut self,
        dialogs: &mut Dialogs,
        navigation: &mut Navigation,
        index: usize,
    ) -> Option<Action> {
        if index >= self.rows.len() {
            return None;
        }

        if self.selected != index {
            self.select(index);

            return None;
        }

        self.perform(dialogs, navigation, index)
    }

    pub fn perform(
        &mut self,
        dialogs: &mut Dialogs,
        navigation: &mut Navigation,
        index: usize,
    ) -> Option<Action> {
        if index < self.rows.len() {
            self.select(index);
        }

        let action = self.rows.get(index).map(|row| row.action.clone())?;

        match action {
            Action::None => None,
            Action::EnterMode { mode, source } => {
                self.enter_mode(mode, source);

                None
            }
            Action::CreateInstance => {
                self.close();
                dialogs.open = Some(Dialog::CreateInstance);

                None
            }
            Action::AddAccount => {
                self.close();
                dialogs.open = Some(Dialog::AccountAdd);

                None
            }
            // The instance is selected *before* the command palette closes, so the screen
            // behind has already been told by the time the command palette is gone. Both
            // the selection and the launch are the game screen's and the launch
            // flow's.
            Action::LaunchInstance { .. } => {
                self.close();

                Some(action)
            }
            Action::EnterInstanceActions { id, name } => {
                self.enter_instance_actions(id, name);

                None
            }
            Action::InstanceCommand { ref kind, .. } => {
                self.close();
                // Every operation but launch is one of the game screen's buttons,
                // and the command palette opens from the title bar on every screen — so
                // bring that screen up before it reads its own state.
                if !matches!(kind, InstanceCommandKind::Launch) {
                    self.up_to_game(navigation);
                }

                Some(action)
            }
            Action::OpenProject { .. } => {
                self.close();
                // The detail panels are mounted by the game screen, so the screen
                // has to be there before the id is set.
                self.up_to_game(navigation);

                Some(action)
            }
        }
    }

    fn up_to_game(&self, navigation: &mut Navigation) {
        if navigation.current != Screen::Game {
            navigation.navigate(Screen::Game);
        }
    }

    fn push_selection(&mut self) {
        let key = self
            .rows
            .get(self.selected)
            .map(|row| row.key.clone())
            .unwrap_or_default();
        let moved = key != self.selected_key;

        self.selected_key = key;
        if moved {
            self.selected_seq += 1;
        }
    }

    /// Puts the rows on screen.
    ///
    /// `reset_scroll` is set when the query, mode or results change, but not when
    /// only icons land: re-running it there would throw the reader back to the
    /// top every time an image arrived.
    fn publish(&mut self, reset_scroll: bool) {
        let query = self.query.trim().to_lowercase();
        let mut rows = self.build(&query);

        // Each row's offset, and the height of the whole list, so the layer can
        // cap the results area and reveal the selection.
        let mut offset = 0.0;
        for row in &mut rows {
            row.row_y = offset;
            offset += row.label_height() + row.row_height();
        }

        self.rows = rows;

        if self.selected >= self.rows.len() {
            self.selected = 0;
        }

        if reset_scroll {
            self.items_seq += 1;
        }

        self.push_selection();
    }

    /// The rows the current mode and query make.
    fn build(&self, query: &str) -> Vec<Row> {
        match self.mode {
            Mode::LaunchInstance => self
                .filtered(query)
                .into_iter()
                .map(|instance| instance_row(instance, true))
                .collect(),
            Mode::InstanceActions => {
                let id = self.target.as_ref().map_or("", |target| target.id.as_str());

                instance_commands()
                    .iter()
                    .filter(|command| {
                        query.is_empty() || command.title.to_lowercase().contains(query)
                    })
                    .map(|command| instance_command_row(command, id))
                    .collect()
            }
            Mode::SearchOnline => self
                .results
                .iter()
                .cloned()
                .enumerate()
                .map(|(index, mut row)| {
                    // The heading belongs to the first row alone.
                    row.section_kind = if index == 0 {
                        SectionKind::Results
                    } else {
                        SectionKind::None
                    };
                    row
                })
                .collect(),
            Mode::Root => {
                // The commands whose title contains the query, or — when none of
                // them does — the instances. It matches the *source* string; the
                // row still shows the translation, resolved by `Row::item`.
                let commands = commands();
                let matched: Vec<&Command> = commands
                    .iter()
                    .filter(|command| {
                        query.is_empty() || command.title.to_lowercase().contains(query)
                    })
                    .collect();

                if matched.is_empty() {
                    self.filtered(query)
                        .into_iter()
                        .enumerate()
                        .map(|(index, instance)| {
                            let mut row = instance_row(instance, false);
                            row.section_kind = if index == 0 {
                                SectionKind::Instances
                            } else {
                                SectionKind::None
                            };
                            row
                        })
                        .collect()
                } else {
                    matched
                        .iter()
                        .enumerate()
                        .map(|(index, command)| command_row(command, index == 0))
                        .collect()
                }
            }
        }
    }

    /// The instances whose name, Minecraft version or loader contains the query,
    /// most recently played first. A never-played instance has no time, so it
    /// sorts last.
    fn filtered(&self, query: &str) -> Vec<&Instance> {
        let mut instances: Vec<&Instance> = self
            .instances
            .iter()
            .filter(|instance| {
                query.is_empty()
                    || [
                        instance.config.name.as_str(),
                        instance.config.runtime.minecraft.as_str(),
                        loader_name(instance).as_str(),
                    ]
                    .iter()
                    .any(|field| field.to_lowercase().contains(query))
            })
            .collect();

        instances.sort_by_key(|instance| std::cmp::Reverse(instance.last_played));
        instances
    }

    /// The icons the icon pass decoded, by their row in the results. The list is
    /// republished without a scroll reset: the rows did not move.
    #[cfg(test)]
    pub fn attach_icons(&mut self, icons: Vec<(usize, Handle)>) {
        self.apply_icons(icons.into_iter().map(|(i, icon)| (i, Some(icon))).collect());
    }

    /// The decoded icons, including the fetches that produced nothing, which
    /// fall back to the cached or unknown picture.
    pub fn apply_icons(&mut self, icons: Vec<(usize, Option<Handle>)>) {
        for (index, icon) in icons {
            if let Some(row) = self.results.get_mut(index) {
                row.icon_image = icon;
            }
        }

        self.publish(false);
    }

    /// The 250ms beat landed: whether the request it makes is still the one the
    /// user is waiting for.
    ///
    /// Settles the state a live search beat changes and returns its request.
    pub fn search(&mut self, beat: u64) -> Option<Request> {
        if beat != self.beat || self.mode != Mode::SearchOnline {
            return None;
        }

        let keyword = self.keyword().to_owned();
        if keyword.is_empty() {
            self.reset_search();

            return None;
        }

        self.token += 1;
        self.searching = true;
        self.error = false;

        Some(Request {
            token: self.token,
            keyword,
            source: self.source,
        })
    }

    /// Shows a landed search, unless the user has typed past it, before the answer
    /// becomes the list.
    pub fn apply_results(&mut self, token: u64, results: Vec<RemoteResult>, failed: bool) {
        if token != self.token {
            return;
        }

        self.results = results.iter().map(RemoteResult::to_row).collect();
        self.searching = false;
        self.error = failed;
        // The results changed, so the selection goes back to the first row.
        self.selected = 0;
        self.publish(true);
    }

    /// Clears the results, the spinner and the error, and makes every request in
    /// flight stale.
    fn reset_search(&mut self) {
        self.token += 1;
        self.results.clear();
        self.searching = false;
        self.error = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::overlays::command_palette::SubtitleKind;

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

    fn keys(command_palette: &CommandPalette) -> Vec<&str> {
        command_palette
            .rows()
            .iter()
            .map(|row| row.key.as_str())
            .collect()
    }

    fn remote(title: &str) -> RemoteResult {
        RemoteResult {
            key: format!("modrinth-{title}"),
            title: title.to_owned(),
            author: "author".to_owned(),
            icon_url: String::new(),
            loaders: Vec::new(),
            subtitle_kind: SubtitleKind::Mod,
            platform: Source::Modrinth,
            id: title.to_owned(),
        }
    }

    #[test]
    fn the_root_mode_offers_the_five_commands() {
        let command_palette = opened(vec![instance("abc", "World")]);

        assert_eq!(command_palette.mode(), Mode::Root);
        assert_eq!(
            keys(&command_palette),
            [
                "launch-instance",
                "create-instance",
                "add-account",
                "search-modrinth",
                "search-curseforge",
            ]
        );
        // The heading belongs to the first row alone.
        assert_eq!(
            command_palette.rows()[0].section_kind,
            SectionKind::Commands
        );
        assert_eq!(command_palette.rows()[1].section_kind, SectionKind::None);
        assert_eq!(command_palette.selected_key(), "launch-instance");
    }

    #[test]
    fn a_query_the_commands_do_not_match_falls_through_to_the_instances() {
        let mut command_palette = opened(vec![instance("abc", "World"), instance("def", "Nether")]);

        let _ = command_palette.query_changed("world".to_owned());

        assert_eq!(keys(&command_palette), ["instance-abc"]);
        assert_eq!(
            command_palette.rows()[0].section_kind,
            SectionKind::Instances
        );
        assert_eq!(command_palette.rows()[0].action_kind, ActionKind::Open);
        assert!(matches!(
            command_palette.rows()[0].action,
            Action::EnterInstanceActions { ref id, ref name } if id == "abc" && name == "World"
        ));
    }

    #[test]
    fn an_instance_matches_on_its_loader_as_well_as_its_name() {
        let instance = Instance {
            id: "abc".to_owned(),
            config: instance::InstanceConfig {
                runtime: instance::InstanceRuntime {
                    mod_loader_type: Some(instance::ModLoaderType::Fabric),
                    ..instance::InstanceRuntime::default()
                },
                ..instance::InstanceConfig::new("World", "1.21")
            },
            ..Instance::default()
        };
        let mut command_palette = opened(vec![instance]);

        let _ = command_palette.query_changed("fabric".to_owned());

        assert_eq!(keys(&command_palette), ["instance-abc"]);
    }

    #[test]
    fn the_launch_mode_lists_the_instances_alone() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::LaunchInstance, Source::Modrinth);

        assert_eq!(command_palette.mode(), Mode::LaunchInstance);
        assert_eq!(keys(&command_palette), ["instance-abc"]);
        assert_eq!(command_palette.rows()[0].action_kind, ActionKind::Launch);
        assert!(!command_palette.rows()[0].has_children);
        assert!(matches!(
            command_palette.rows()[0].action,
            Action::LaunchInstance { ref id } if id == "abc"
        ));
    }

    #[test]
    fn an_instance_sub_menu_offers_its_five_operations() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());

        assert_eq!(command_palette.mode(), Mode::InstanceActions);
        assert_eq!(command_palette.target_name(), "World");
        assert_eq!(instance_commands().len(), 5);
        assert_eq!(command_palette.rows().len(), 5);

        for (row, command) in command_palette.rows().iter().zip(&instance_commands()) {
            assert_eq!(row.key, command.key);
            assert_eq!(row.action_kind, ActionKind::Open);
            assert!(matches!(
                row.action,
                Action::InstanceCommand { ref id, .. } if id == "abc"
            ));
        }
    }

    #[test]
    fn the_sub_menu_filters_its_operations() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());

        let _ = command_palette.query_changed("mods".to_owned());

        assert_eq!(keys(&command_palette), ["instance-mods"]);
    }

    #[test]
    fn back_to_root_empties_the_query_and_forgets_the_instance() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());

        command_palette.back_to_root();

        assert_eq!(command_palette.mode(), Mode::Root);
        assert_eq!(command_palette.query(), "");
        assert_eq!(command_palette.target_name(), "");
    }

    #[test]
    fn the_selection_wraps_at_both_ends() {
        let mut command_palette = opened(Vec::new());

        assert_eq!(command_palette.selected_key(), "launch-instance");

        command_palette.move_selection(-1);
        assert_eq!(command_palette.selected_key(), "search-curseforge");

        command_palette.move_selection(1);
        assert_eq!(command_palette.selected_key(), "launch-instance");
    }

    #[test]
    fn the_selection_sequence_only_moves_with_the_key() {
        let mut command_palette = opened(Vec::new());
        let at_rest = command_palette.selected_seq();

        command_palette.select(0);
        assert_eq!(command_palette.selected_seq(), at_rest);

        command_palette.move_selection(1);
        assert_eq!(command_palette.selected_seq(), at_rest + 1);

        // The same key reached through the list's own moves is not a move.
        command_palette.move_selection(-1);
        let moved = command_palette.selected_seq();
        command_palette.select(0);
        assert_eq!(command_palette.selected_seq(), moved);
    }

    #[test]
    fn a_replaced_list_asks_the_layer_to_scroll_back_to_the_top() {
        let mut command_palette = opened(Vec::new());
        let at_rest = command_palette.items_seq();

        let _ = command_palette.query_changed("launch".to_owned());
        let typed = command_palette.items_seq();
        assert!(typed > at_rest);

        // Only the icons landing must not move the list.
        command_palette.attach_icons(Vec::new());
        assert_eq!(command_palette.items_seq(), typed);
    }

    #[test]
    fn the_content_height_sums_headings_and_rows() {
        let mut command_palette = opened(Vec::new());
        let _ = command_palette.query_changed(String::new());

        // Five commands, the first of them headed.
        assert_eq!(
            command_palette.content_height(),
            LABEL_HEIGHT + ROW_HEIGHT * 5.0
        );

        let mut tagged = opened(Vec::new());
        tagged.enter_mode(Mode::SearchOnline, Source::Modrinth);
        tagged.apply_results(
            tagged.token,
            vec![RemoteResult {
                key: "modrinth-1".to_owned(),
                title: "Sodium".to_owned(),
                author: "jellysquid".to_owned(),
                icon_url: String::new(),
                loaders: vec!["fabric".to_owned()],
                subtitle_kind: SubtitleKind::Mod,
                platform: Source::Modrinth,
                id: "1".to_owned(),
            }],
            false,
        );

        assert_eq!(tagged.content_height(), LABEL_HEIGHT + ROW_HEIGHT_TAGGED);
    }

    #[test]
    fn root_instance_rows_open_the_action_menu() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::Root, Source::Modrinth);

        // The root mode shows the commands while they match; a query none of them
        // matches is what reveals the instances.
        let _ = command_palette.query_changed("world".to_owned());

        assert_eq!(command_palette.rows()[0].action_kind, ActionKind::Open);
        assert!(command_palette.rows()[0].has_children);
        assert!(matches!(
            command_palette.rows()[0].action,
            Action::EnterInstanceActions { ref id, ref name }
                if id == "abc" && name == "World"
        ));
    }

    #[test]
    fn a_dialog_command_closes_the_palette_and_raises_the_dialog() {
        let mut command_palette = opened(Vec::new());
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation::default();

        let action = command_palette.perform(&mut dialogs, &mut navigation, 1);

        assert!(action.is_none());
        assert!(!command_palette.visible());
        assert_eq!(dialogs.open, Some(Dialog::CreateInstance));
    }

    #[test]
    fn a_launch_row_is_reported_to_the_shell() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_mode(Mode::LaunchInstance, Source::Modrinth);
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation::default();

        let action = command_palette.perform(&mut dialogs, &mut navigation, 0);

        assert!(!command_palette.visible());
        assert_eq!(
            action,
            Some(Action::LaunchInstance {
                id: "abc".to_owned()
            })
        );
    }

    #[test]
    fn an_instance_operation_brings_the_game_screen_up_first() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());
        // The settings operation, which is the game screen's own button.
        command_palette.select(1);
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation {
            current: Screen::Setup,
            ..Navigation::default()
        };

        let action = command_palette.perform(&mut dialogs, &mut navigation, 1);

        assert_eq!(navigation.current, Screen::Game);
        assert!(matches!(
            action,
            Some(Action::InstanceCommand {
                kind: InstanceCommandKind::Settings,
                ..
            })
        ));
    }

    #[test]
    fn launch_does_not_move_the_screen_because_the_launch_flow_does() {
        let mut command_palette = opened(vec![instance("abc", "World")]);
        command_palette.enter_instance_actions("abc".to_owned(), "World".to_owned());
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation {
            current: Screen::Setup,
            ..Navigation::default()
        };

        command_palette.perform(&mut dialogs, &mut navigation, 0);

        assert_eq!(navigation.current, Screen::Setup);
    }

    #[test]
    fn a_press_selects_and_a_second_press_opens() {
        let mut command_palette = opened(Vec::new());
        let mut dialogs = Dialogs::default();
        let mut navigation = Navigation::default();

        assert!(
            command_palette
                .click(&mut dialogs, &mut navigation, 1)
                .is_none()
        );
        assert_eq!(command_palette.selected_key(), "create-instance");

        let action = command_palette.click(&mut dialogs, &mut navigation, 1);

        assert!(action.is_none());
        assert_eq!(dialogs.open, Some(Dialog::CreateInstance));
    }

    #[test]
    fn a_live_beat_asks_for_the_search_and_a_stale_one_does_not() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());

        // A beat a later keystroke overtook.
        assert_eq!(command_palette.search(command_palette.beat - 1), None);
        assert!(!command_palette.searching());

        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        assert_eq!(request.keyword, "sodium");
        assert_eq!(request.source, Source::Modrinth);
        assert!(command_palette.searching());
    }

    #[test]
    fn the_beat_is_noop_outside_the_online_mode() {
        let mut command_palette = opened(Vec::new());
        let _ = command_palette.query_changed("launch".to_owned());

        assert_eq!(command_palette.search(command_palette.beat), None);
        assert!(!command_palette.searching());
    }

    #[test]
    fn an_answer_to_a_request_nobody_waits_for_is_dropped() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());
        let first = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        // The user types on and the next beat searches for the newer keyword, so
        // the first request's answer is one nobody waits for any more.
        let _ = command_palette.query_changed("lithium".to_owned());
        let second = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");
        assert_ne!(first.token, second.token);

        command_palette.apply_results(first.token, vec![remote("sodium")], false);

        assert!(command_palette.searching());
        assert!(command_palette.rows().is_empty());

        command_palette.apply_results(second.token, vec![remote("lithium")], false);

        assert_eq!(keys(&command_palette), ["modrinth-lithium"]);
    }

    #[test]
    fn a_landed_search_becomes_the_list_and_the_selection_returns_to_the_top() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("s".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        command_palette.apply_results(
            request.token,
            vec![remote("sodium"), remote("shader")],
            false,
        );

        assert_eq!(
            keys(&command_palette),
            ["modrinth-sodium", "modrinth-shader"]
        );
        assert_eq!(command_palette.rows()[0].section_kind, SectionKind::Results);
        assert_eq!(command_palette.rows()[1].section_kind, SectionKind::None);
        assert_eq!(command_palette.selected_key(), "modrinth-sodium");
        assert!(!command_palette.searching());
    }

    #[test]
    fn a_failed_search_keeps_its_error() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");

        command_palette.apply_results(request.token, Vec::new(), true);

        assert!(command_palette.error());
        assert!(!command_palette.searching());
    }

    #[test]
    fn an_emptied_query_resets_the_search_at_once() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("sodium".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");
        command_palette.apply_results(request.token, vec![remote("sodium")], false);

        let _ = command_palette.query_changed(String::new());

        assert!(!command_palette.searching());
        assert!(command_palette.rows().is_empty());
    }

    #[test]
    fn icons_land_without_moving_the_list() {
        let mut command_palette = opened(Vec::new());
        command_palette.enter_mode(Mode::SearchOnline, Source::Modrinth);
        let _ = command_palette.query_changed("s".to_owned());
        let request = command_palette
            .search(command_palette.beat)
            .expect("a live beat searches");
        let mut result = remote("sodium");
        result.icon_url = "https://example.invalid/sodium.png".to_owned();
        command_palette.apply_results(request.token, vec![result], false);
        let typed = command_palette.items_seq();

        command_palette.attach_icons(vec![(0, Handle::from_bytes(vec![0u8; 4]))]);

        assert_eq!(command_palette.items_seq(), typed);
        assert!(command_palette.rows()[0].icon_image.is_some());
        // A URL is what the row is drawn broken on, whether or not the bitmap
        // arrived.
        assert!(!command_palette.rows()[0].icon_url.is_empty());
    }
}
